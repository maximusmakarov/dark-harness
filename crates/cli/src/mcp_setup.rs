use std::path::{Path, PathBuf};

use dshr_config::Config;
use dshr_llm::LlmProvider;
use dshr_mcp::{McpSandbox, McpServerSpec, connect_server_with_sampling};
use dshr_tools::ToolRegistry;
use futures_util::future::join_all;

/// Sandbox policy for one configured stdio server.
///
/// The policy is built from `mcp.servers[].sandbox`; `danger-full-access` is
/// an explicit opt-out. HTTP servers have no local process and ignore it.
fn sandbox_for(
    server: &dshr_config::McpServerConfig,
    workspace: &Path,
    sandbox_config: &dshr_config::SandboxConfig,
) -> McpSandbox {
    let mut readable_roots = Vec::new();
    // The Windows AppContainer can read only what it is granted. Grant the
    // executable's directory (resolved through PATH for a bare command) and a
    // configured cwd; Unix backends already read the whole disk. Granting every
    // PATH entry made the AppContainer builder propagate an inheritable ACE
    // through tool-cache trees (tens of seconds on a cold runner), while the
    // child still reads system directories through their default ACLs.
    let command = Path::new(&server.command);
    if command.is_absolute() {
        if let Some(parent) = command.parent() {
            readable_roots.push(parent.to_path_buf());
        }
    } else if let Some(dir) = resolve_on_path(command) {
        readable_roots.push(dir);
    } else if let Some(path) = std::env::var_os("PATH") {
        // Fall back to the old broad grant if the command cannot be resolved
        // here; the child will report its own "not found" error.
        readable_roots.extend(
            std::env::split_paths(&path)
                .filter(|dir| !dir.as_os_str().is_empty())
                .collect::<Vec<PathBuf>>(),
        );
    }
    if let Some(cwd) = &server.cwd {
        readable_roots.push(cwd.clone());
    }
    let mut policy = sandbox_config.build_policy(
        server.sandbox.mode,
        workspace.to_path_buf(),
        server.sandbox.network,
    );
    for root in readable_roots {
        if !policy.readable_roots.contains(&root) {
            policy.readable_roots.push(root);
        }
    }
    McpSandbox::Confined(policy)
}

/// Directory containing a bare command name, found the same way the child
/// process will find it on PATH. Absolute commands keep their explicit parent.
fn resolve_on_path(command: &Path) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let extensions: &[&str] = if cfg!(windows) {
        &["", ".exe", ".cmd", ".bat", ".com"]
    } else {
        &[""]
    };
    for dir in std::env::split_paths(&path).filter(|dir| !dir.as_os_str().is_empty()) {
        for extension in extensions {
            let candidate = dir.join(format!("{}{extension}", command.to_string_lossy()));
            if candidate.is_file() {
                return Some(dir);
            }
        }
    }
    None
}

/// Connects configured MCP servers and registers their namespaced tools.
///
/// A failing server is logged and skipped: partial availability is better than
/// refusing to start the harness.
pub async fn register(
    registry: &mut ToolRegistry,
    config: &Config,
    sampling: Option<std::sync::Arc<dyn LlmProvider>>,
) {
    if crate::runtime_flags::safe_mode() {
        tracing::warn!("safe mode: skipping MCP plugins");
        return;
    }
    let enabled = config
        .mcp
        .servers
        .iter()
        .filter(|server| server.enabled)
        .collect::<Vec<_>>();
    let workspace = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // Servers start independently. Connecting them one by one made startup the
    // sum of every server's handshake (a single slow HTTP server delayed the
    // whole window); join_all polls them together and keeps the configured
    // registration order for the resulting tool list.
    let specs = enabled.into_iter().map(|server| {
        let spec = McpServerSpec {
            name: server.name.clone(),
            command: server.command.clone(),
            args: server.args.clone(),
            env: server.env.clone(),
            cwd: server.cwd.clone(),
            url: server.url.clone(),
            headers: server.headers.clone(),
            ca_bundle: server.ca_bundle.clone(),
            oauth: server.oauth.as_ref().map(|oauth| dshr_mcp::McpOAuthSpec {
                token_url: oauth.token_url.clone(),
                client_id: oauth.client_id.clone(),
                client_secret: oauth.client_secret.clone(),
                scope: oauth.scope.clone(),
            }),
            sandbox: sandbox_for(server, &workspace, &config.sandbox),
            startup_timeout_secs: server.sandbox.startup_timeout_secs,
        };
        (server.name.clone(), spec)
    });
    let connections = specs.map(|(name, spec)| {
        let sampling = sampling.clone();
        async move {
            let result = connect_server_with_sampling(spec, sampling).await;
            (name, result)
        }
    });
    for (name, result) in join_all(connections).await {
        match result {
            Ok((_client, tools)) => {
                let count = tools.len();
                for tool in tools {
                    registry.register_arc(tool);
                }
                tracing::info!(server = %name, count, "MCP server connected");
            }
            Err(error) => {
                tracing::warn!(
                    server = %name,
                    error = %error,
                    "MCP server unavailable"
                );
            }
        }
    }
}
