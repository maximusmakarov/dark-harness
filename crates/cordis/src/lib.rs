#![forbid(unsafe_code)]
//! Cordis/npm plugin sidecar.
//!
//! A JavaScript plugin runs in a separate `node` process. The bootstrap
//! exposes the plugin's `ctx.tool(...)` registrations as an MCP stdio server,
//! so the harness reuses the existing MCP tool pipeline. Capabilities are
//! explicit: `ctx.fs` is confined to the workspace root, `ctx.exec` and
//! `ctx.net` throw. `cordis` itself is optional at runtime; when the package is
//! installed next to the plugin the bootstrap loads it, otherwise it calls the
//! plugin's `apply(ctx)` directly.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use dshr_mcp::{McpBackend, McpServerSpec, connect_server};
use dshr_sandbox::{NetworkMode, ReadScope, SandboxMode, SandboxPolicy};
use dshr_tools::{Tool, ToolCtx, ToolError, ToolOutcome};
use serde_json::Value;
use thiserror::Error;

pub mod client;
pub mod manager;
pub mod runtime;
pub mod settings_import;

pub use client::{ClientHalf, ClientHalfError, discover_client_half};
pub use dshr_config::CordisGrants;
pub use manager::{
    CordisManager, PluginEvent, PluginSettings, PluginSkill, PluginStatus, RefreshFn,
    SettingsError, WatchOptions,
};

const BOOTSTRAP: &str = include_str!("bootstrap.mjs");

/// Product default for sidecar startup (`initialize` + `tools/list`, including
/// helper/Node/`plugin.apply`), shared with the MCP client and config.
pub const DEFAULT_STARTUP_TIMEOUT_SECS: u64 = dshr_mcp::DEFAULT_STARTUP_TIMEOUT_SECS;

#[derive(Debug, Error)]
pub enum CordisError {
    #[error("cordis plugin I/O: {0}")]
    Io(String),

    #[error("cordis sidecar: {0}")]
    Sidecar(String),

    #[error("plugin '{0}' is not configured")]
    NotConfigured(String),

    #[error("cordis settings: {0}")]
    Settings(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CordisSandbox {
    /// Run the Node sidecar behind the platform sandbox. The sidecar gets the
    /// workspace and its write grants as writable roots plus the harness
    /// `<home>/cordis` state directory; `<home>/runtimes` and the package are
    /// readable on read-restricting backends.
    Confined {
        mode: SandboxMode,
        network: NetworkMode,
        read_scope: ReadScope,
        denied_read_paths: Vec<PathBuf>,
        denied_read_names: Vec<String>,
        allow_read_roots: Vec<PathBuf>,
    },
    /// Explicit opt-out: the sidecar runs as an ordinary process and warns.
    Unconfined,
}

impl Default for CordisSandbox {
    fn default() -> Self {
        Self::Confined {
            mode: SandboxMode::WorkspaceWrite,
            network: NetworkMode::platform_default(),
            read_scope: ReadScope::Protected,
            denied_read_paths: Vec::new(),
            denied_read_names: Vec::new(),
            allow_read_roots: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CordisPluginSpec {
    pub name: String,
    pub entry: PathBuf,
    pub root: PathBuf,
    pub env: BTreeMap<String, String>,
    pub grants: dshr_config::CordisGrants,
    /// Platform sandbox policy for the sidecar process.
    pub sandbox: CordisSandbox,
    /// Startup budget in seconds for this sidecar (`initialize` + `tools/list`,
    /// including helper/Node/`plugin.apply`). Comes from
    /// `plugins.cordis[].sandbox.startup_timeout_secs` (product default 30);
    /// any other value is an explicit override that prints a warning and is
    /// forbidden in acceptance runs.
    pub startup_timeout_secs: u64,
}

impl CordisPluginSpec {
    /// Absolute plugin package directory: the entry itself when it points at a
    /// package directory, otherwise the entry's parent directory.
    #[must_use]
    pub fn package_dir(&self) -> PathBuf {
        let entry = if self.entry.is_absolute() {
            self.entry.clone()
        } else {
            self.root.join(&self.entry)
        };
        if entry.is_dir() {
            entry
        } else {
            entry.parent().map(Path::to_path_buf).unwrap_or(entry)
        }
    }

    /// Entry path resolved against the workspace root.
    #[must_use]
    pub fn resolved_entry(&self) -> PathBuf {
        if self.entry.is_absolute() {
            self.entry.clone()
        } else {
            self.root.join(&self.entry)
        }
    }
}

/// A live Cordis sidecar together with the tools it registered.
///
/// Keeping the connection alive keeps the node process alive: the backend owns
/// the child with `kill_on_drop`. Hot reload drops the connection (after
/// removing its tools) and connects a fresh process.
pub struct CordisConnection {
    pub backend: McpBackend,
    pub tools: Vec<Arc<dyn Tool>>,
}

impl std::fmt::Debug for CordisConnection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CordisConnection")
            .field("tools", &self.tools.len())
            .finish_non_exhaustive()
    }
}

/// One HTTP route a plugin host half registered on its sidecar.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SidecarHttpRoute {
    /// Path as registered (exact match).
    pub path: String,
    /// Registration kind (`exact` today).
    pub kind: String,
    /// Reference auth policy: `required` (default), `anonymous` or `deny`.
    pub auth: String,
}

/// Loopback HTTP endpoint of one sidecar plus the route table it serves.
///
/// The host never exposes the port: every request is proxied by the dshr HTTP
/// server after an allowlist check, and carries `token` so another local process
/// cannot talk to the sidecar directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidecarHttp {
    pub port: u16,
    pub token: String,
    pub routes: Vec<SidecarHttpRoute>,
    /// Exact-path protocol owners (`webServer.registerUpgrade`): dshr tunnels
    /// the upgraded connection to the sidecar, which owns negotiation.
    pub upgrades: Vec<SidecarHttpRoute>,
    /// The plugin claimed the reference fallback seat (serves unmatched paths).
    pub fallback: bool,
    /// Auth policy of the fallback seat.
    pub fallback_auth: String,
}

/// Reads the sidecar's internal route table (`__dshr_routes`).
///
/// Best effort: plugins without host routes, or a sidecar that has not started
/// its loopback server (port 0), return `None`.
pub async fn sidecar_http(connection: &CordisConnection) -> Option<SidecarHttp> {
    let result = connection
        .backend
        .call_tool(
            "__dshr_routes",
            serde_json::Value::Object(Default::default()),
        )
        .await
        .ok()?;
    if result.is_error {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(&result.content).ok()?;
    let port = u16::try_from(value.get("port")?.as_u64()?).ok()?;
    if port == 0 {
        return None;
    }
    let token = value.get("token")?.as_str()?.to_owned();
    let fallback = value
        .get("fallback")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let auth_of = |route: &serde_json::Value| {
        route
            .get("auth")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("required")
            .to_owned()
    };
    let upgrades = value
        .get("upgrades")
        .and_then(serde_json::Value::as_array)
        .map(|routes| {
            routes
                .iter()
                .filter_map(|route| {
                    Some(SidecarHttpRoute {
                        path: route.get("path")?.as_str()?.to_owned(),
                        kind: "exact".to_owned(),
                        auth: auth_of(route),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let fallback_auth = value
        .get("fallbackAuth")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("required")
        .to_owned();
    let routes = value
        .get("routes")?
        .as_array()?
        .iter()
        .filter_map(|route| {
            Some(SidecarHttpRoute {
                path: route.get("path")?.as_str()?.to_owned(),
                kind: route
                    .get("kind")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("exact")
                    .to_owned(),
                auth: auth_of(route),
            })
        })
        .collect();
    Some(SidecarHttp {
        port,
        token,
        routes,
        upgrades,
        fallback,
        fallback_auth,
    })
}

/// Connects a Cordis plugin sidecar and returns its tools, named
/// `cordis__<plugin>__<tool>`.
pub async fn connect(spec: CordisPluginSpec, home: &Path) -> Result<CordisConnection, CordisError> {
    let startup_timeout_secs = spec.startup_timeout_secs;
    connect_with_startup_timeout(spec, home, startup_timeout_secs).await
}

/// Connects a Cordis plugin sidecar with an explicit startup budget
/// (`initialize` + `tools/list`, including helper/Node/plugin.apply time).
/// `startup_timeout_secs` comes from `plugin.sandbox.startup_timeout_secs`
/// (product default 30 s); any other value warns in the MCP client.
pub async fn connect_with_startup_timeout(
    spec: CordisPluginSpec,
    home: &Path,
    startup_timeout_secs: u64,
) -> Result<CordisConnection, CordisError> {
    // Opt-in phase timing (`DSHR_CORDIS_TIMING=1`) separates helper setup,
    // Node start, plugin.apply, `initialize` and `tools/list`.
    let timing = std::env::var_os("DSHR_CORDIS_TIMING").is_some();
    let started = std::time::Instant::now();
    let mark = |phase: &str| {
        if timing {
            eprintln!("dshr cordis timing: {phase} {:?}", started.elapsed());
        }
    };
    // The sidecar reads settings.json during boot, so a legacy YAML document
    // must be converted before the process starts (C5.6d).
    match crate::settings_import::import_legacy_settings(home) {
        Ok(crate::settings_import::LegacyImport::Imported { namespaces }) => {
            tracing::info!(namespaces, "imported legacy cordis settings.yaml");
        }
        Ok(crate::settings_import::LegacyImport::Nothing) => {}
        Err(error) => {
            tracing::warn!(%error, "cordis legacy settings import skipped");
        }
    }
    mark("settings");
    let bootstrap = bootstrap_path(home);
    if let Some(parent) = bootstrap.parent() {
        std::fs::create_dir_all(parent).map_err(|error| CordisError::Io(error.to_string()))?;
    }
    let current = std::fs::read_to_string(&bootstrap).unwrap_or_default();
    if current != BOOTSTRAP {
        std::fs::write(&bootstrap, BOOTSTRAP)
            .map_err(|error| CordisError::Io(error.to_string()))?;
    }
    mark("bootstrap");
    // `DSHR_NODE` wins, then an installed `node` runtime pack, then PATH.
    let node = runtime::node_program(home);
    let using_path_node = node == runtime::NODE_ENGINE;
    mark("node");
    let entry = spec.resolved_entry();
    let mut env = spec.env.clone();
    env.insert("DSHR_CORDIS_ROOT".into(), spec.root.display().to_string());
    // The package directory, not the workspace root: a file plugin may live in
    // a subdirectory, and its `Config` namespace is its package name (C5.6c).
    env.insert(
        "DSHR_CORDIS_PACKAGE_DIR".into(),
        spec.package_dir().display().to_string(),
    );
    env.insert(
        "DSHR_CORDIS_GRANTS".into(),
        serde_json::to_string(&spec.grants).unwrap_or_else(|_| "{}".to_owned()),
    );
    // C1.1: the server publishes its internal session-snapshot endpoint here so
    // the sidecar can back `sessions`/`sessionProjections` services.
    env.insert(
        "DSHR_HOST_BRIDGE".into(),
        home.join("cordis").join("host.json").display().to_string(),
    );
    // t5: the row id the configEditor profile engine addresses for this
    // sidecar (`plugins.cordis[].name` in dshr config).
    env.insert("DSHR_CORDIS_ENTRY_ID".into(), spec.name.clone());
    let native_addons_allowed = env
        .get("DSHR_ALLOW_NATIVE_ADDONS")
        .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "yes"))
        || std::env::var("DSHR_ALLOW_NATIVE_ADDONS")
            .is_ok_and(|value| matches!(value.as_str(), "1" | "true" | "yes"));
    if native_addons_allowed {
        tracing::warn!(
            plugin = %spec.name,
            "DSHR_ALLOW_NATIVE_ADDONS is enabled: the sidecar may load native .node/N-API addons with user privileges"
        );
    }
    let mut node_args = Vec::new();
    if !native_addons_allowed {
        node_args.push("--no-addons".to_owned());
    }
    node_args.push(bootstrap.display().to_string());
    node_args.push(entry.display().to_string());
    let sandbox = sidecar_sandbox(&spec, home, &node);
    mark("sandbox");
    let server = McpServerSpec {
        name: format!("cordis-{}", spec.name),
        command: node,
        args: node_args,
        env,
        cwd: Some(spec.root.clone()),
        url: None,
        headers: BTreeMap::new(),
        ca_bundle: None,
        oauth: None,
        sandbox,
        startup_timeout_secs,
    };
    let connected = connect_server(server).await;
    mark("mcp-startup");
    let (backend, tools) = connected.map_err(|error| {
            // A missing `node` is the common failure when no runtime pack is
            // installed and PATH has no Node; name the fix in the error.
            let mut hint = if using_path_node {
                " (set DSHR_NODE, or install a pack: dshr runtime install node@<version> --from <archive> --sha256 <hex>)"
            } else {
                ""
            };
            // Plugins built for newer Node use APIs such as
            // `node:zlib.zstdDecompressSync`; an old pack then fails at import.
            let text = error.to_string();
            if text.contains("does not provide an export named") {
                hint = " (the plugin needs a newer Node: install a current node pack, e.g. node@24, or set DSHR_NODE)";
            }
            CordisError::Sidecar(format!("{error}{hint}"))
        })?;
    let tools = tools
        .into_iter()
        // Internal sidecar control tools (`__dshr_*`) are called by the host
        // itself, never exposed to the agent/tool registry.
        .filter(|tool| {
            let prefix = format!("mcp__cordis-{}__", spec.name);
            let short = tool.name().strip_prefix(&prefix).unwrap_or(tool.name());
            // `__dshr_*` is host control, and the MCP bridge exposes its
            // resources/prompts as pseudo-tools — neither belongs in the agent
            // tool registry for a Cordis plugin. Command tools are the exception:
            // they reach the agent as `cmd__<plugin>__<name>`.
            short.starts_with("__dshr_command__")
                || (!short.starts_with("__dshr_")
                    && !matches!(
                        short,
                        "list_resources" | "read_resource" | "list_prompts" | "get_prompt"
                    ))
        })
        .map(|tool| {
            let prefix = format!("mcp__cordis-{}__", spec.name);
            let short = tool
                .name()
                .strip_prefix(&prefix)
                .unwrap_or(tool.name())
                .to_owned();
            let name = match short.strip_prefix("__dshr_command__") {
                Some(command) => format!("cmd__{}__{command}", spec.name),
                None => format!("cordis__{}__{short}", spec.name),
            };
            Arc::new(CordisTool {
                name,
                inner: tool,
                home: home.to_path_buf(),
            }) as Arc<dyn Tool>
        })
        .collect();
    mark("ready");
    Ok(CordisConnection { backend, tools })
}

/// Builds the MCP sandbox policy for one sidecar.
///
/// `writable_roots` includes the plugin's write grants and `<home>/cordis`
/// (bootstrap state: config forms, settings, compat shims). `readable_roots`
/// matter on Windows AppContainer; Unix backends already read the whole disk.
#[must_use]
pub fn sidecar_sandbox(spec: &CordisPluginSpec, home: &Path, node: &str) -> dshr_mcp::McpSandbox {
    let (mode, network, read_scope, denied_read_paths, denied_read_names, allow_read_roots) =
        match &spec.sandbox {
            CordisSandbox::Confined {
                mode,
                network,
                read_scope,
                denied_read_paths,
                denied_read_names,
                allow_read_roots,
            } => (
                *mode,
                *network,
                *read_scope,
                denied_read_paths.clone(),
                denied_read_names.clone(),
                allow_read_roots.clone(),
            ),
            CordisSandbox::Unconfined => return dshr_mcp::McpSandbox::Unconfined,
        };
    let mut policy = SandboxPolicy {
        mode,
        workspace: spec.root.clone(),
        network,
        writable_roots: Vec::new(),
        readable_roots: Vec::new(),
        read_scope,
        denied_read_paths,
        denied_read_names,
    };
    for root in allow_read_roots {
        policy.readable_roots.push(root);
    }
    for path in &spec.grants.write {
        policy.writable_roots.push(resolve_root(&spec.root, path));
    }
    let cordis_home = home.join("cordis");
    policy.writable_roots.push(cordis_home.clone());
    for path in &spec.grants.read {
        policy.readable_roots.push(resolve_root(&spec.root, path));
    }
    let node_path = Path::new(node);
    let resolved_node = if node_path.is_absolute() {
        Some(node_path.to_path_buf())
    } else {
        std::fs::canonicalize(node).ok()
    };
    if let Some(node) = resolved_node
        && let Some(parent) = node.parent()
    {
        policy.readable_roots.push(parent.to_path_buf());
    }
    policy.readable_roots.push(home.join("runtimes"));
    policy.readable_roots.push(spec.package_dir());
    dshr_mcp::McpSandbox::Confined(policy)
}

fn resolve_root(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

#[must_use]
pub fn bootstrap_path(home: &Path) -> PathBuf {
    home.join("cordis").join("bootstrap.mjs")
}

struct CordisTool {
    name: String,
    inner: Arc<dyn Tool>,
    home: PathBuf,
}

impl CordisTool {
    fn audit(&self, result: &Result<ToolOutcome, ToolError>) {
        let directory = self.home.join("cordis");
        if std::fs::create_dir_all(&directory).is_err() {
            return;
        }
        let entry = serde_json::json!({
            "time": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0),
            "plugin": self.name.split("__").nth(1).unwrap_or(""),
            "tool": self.inner.name(),
            "ok": result.is_ok(),
            "error": result.as_ref().err().map(ToString::to_string)
        });
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(directory.join("audit.jsonl"))
        {
            use std::io::Write;
            let _ = writeln!(file, "{entry}");
        }
    }
}

#[async_trait]
impl Tool for CordisTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        self.inner.description()
    }

    fn schema(&self) -> Value {
        self.inner.schema()
    }

    async fn execute(&self, ctx: &ToolCtx, args: Value) -> Result<ToolOutcome, ToolError> {
        // Plugin commands run in the sidecar process, which has no access to the
        // host's tool context: hand them the session descriptor explicitly.
        let needs_agent = self.name.starts_with("cmd__")
            || self
                .schema()
                .get("x-dshr-agent-context")
                .and_then(Value::as_bool)
                == Some(true);
        let args = if needs_agent {
            let mut object = match args {
                Value::Object(map) => map,
                _ => serde_json::Map::new(),
            };
            object.entry("agent").or_insert_with(|| {
                serde_json::json!({
                    "id": ctx.session_id.as_str(),
                    "sessionId": ctx.session_id.as_str(),
                })
            });
            Value::Object(object)
        } else {
            args
        };
        let result = self.inner.execute(ctx, args).await;
        self.audit(&result);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dshr_mcp::McpSandbox;

    struct MockTool;

    #[async_trait]
    impl Tool for MockTool {
        fn name(&self) -> &'static str {
            "echo"
        }

        fn description(&self) -> &'static str {
            "echo"
        }

        fn schema(&self) -> Value {
            serde_json::json!({"type": "object"})
        }

        async fn execute(&self, _ctx: &ToolCtx, _args: Value) -> Result<ToolOutcome, ToolError> {
            Ok(ToolOutcome {
                content: "ok".into(),
                is_error: false,
                files: Vec::new(),
            })
        }
    }

    #[tokio::test]
    async fn writes_an_audit_entry() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path().join("home");
        std::fs::create_dir_all(&home).expect("home");
        let tool = CordisTool {
            name: "cordis__demo__echo".into(),
            inner: Arc::new(MockTool),
            home: home.clone(),
        };
        let ctx = dshr_tools::ToolCtx {
            cwd: dir.path().to_path_buf(),
            session_id: dshr_core::SessionId::new(),
            output_limit: 10_000,
            spill_dir: dir.path().join("spills"),
            cancel: tokio_util::sync::CancellationToken::new(),
            prompt: None,
        };
        tool.execute(&ctx, serde_json::json!({}))
            .await
            .expect("tool");
        let audit = std::fs::read_to_string(home.join("cordis/audit.jsonl")).expect("audit");
        assert!(audit.contains("\"plugin\":\"demo\""), "{audit}");
        assert!(audit.contains("\"tool\":\"echo\""), "{audit}");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn sidecar_sandbox_is_confined_by_default_with_required_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("ws");
        let home = dir.path().join("home");
        std::fs::create_dir_all(&root).expect("root");
        std::fs::create_dir_all(&home).expect("home");
        let spec = CordisPluginSpec {
            name: "demo".into(),
            entry: PathBuf::from("plugin.mjs"),
            root: root.clone(),
            env: BTreeMap::new(),
            grants: CordisGrants {
                read: vec![PathBuf::from("shared-read")],
                write: vec![PathBuf::from("granted-write")],
            },
            sandbox: CordisSandbox::default(),
            startup_timeout_secs: crate::DEFAULT_STARTUP_TIMEOUT_SECS,
        };
        // Absolute on both platforms: on Windows a leading `/` is rooted on
        // the current drive but `is_absolute()` is false, so the sidecar
        // policy would skip the Node parent root.
        let node = if cfg!(windows) {
            r"C:\opt\node\bin\node.exe"
        } else {
            "/opt/node/bin/node"
        };
        let node_dir = Path::new(node).parent().expect("node parent").to_path_buf();
        let McpSandbox::Confined(policy) = sidecar_sandbox(&spec, &home, node) else {
            panic!("default sidecar policy must be confined");
        };
        assert_eq!(policy.mode, SandboxMode::WorkspaceWrite);
        assert_eq!(policy.workspace, root);
        assert!(
            policy.writable_roots.contains(&root.join("granted-write")),
            "{:?}",
            policy.writable_roots
        );
        assert!(
            policy.writable_roots.contains(&home.join("cordis")),
            "{:?}",
            policy.writable_roots
        );
        assert!(
            policy.readable_roots.contains(&root.join("shared-read")),
            "{:?}",
            policy.readable_roots
        );
        assert!(
            policy.readable_roots.contains(&home.join("runtimes")),
            "{:?}",
            policy.readable_roots
        );
        assert!(
            policy.readable_roots.contains(&node_dir),
            "{:?}",
            policy.readable_roots
        );
    }

    #[test]
    fn sidecar_sandbox_unconfined_requires_the_explicit_variant() {
        let dir = tempfile::tempdir().expect("tempdir");
        let spec = CordisPluginSpec {
            name: "demo".into(),
            entry: PathBuf::from("plugin.mjs"),
            root: dir.path().to_path_buf(),
            env: BTreeMap::new(),
            grants: CordisGrants::default(),
            sandbox: CordisSandbox::Unconfined,
            startup_timeout_secs: crate::DEFAULT_STARTUP_TIMEOUT_SECS,
        };
        assert!(matches!(
            sidecar_sandbox(&spec, dir.path(), "node"),
            McpSandbox::Unconfined
        ));
    }
}
