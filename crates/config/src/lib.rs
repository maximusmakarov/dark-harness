#![forbid(unsafe_code)]
//! Layered configuration.
//!
//! Sources are applied bottom-up, each later layer deep-merging into the
//! previous one:
//!
//! ```text
//! defaults < profile (<home>/profiles/<name>/profile.yaml) < user (<home>/config.yaml) < patches
//! ```
//!
//! Maps merge recursively; scalars and arrays are replaced. Unknown keys are
//! rejected so that typos fail loudly instead of being silently ignored.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use dshr_core::{DshrError, Result};
use dshr_sandbox::{
    NetworkMode as SandboxNetworkMode, ReadScope as SandboxReadScope,
    SandboxMode as SandboxAccessMode, SandboxPolicy,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub mod credentials;
pub mod models;

pub use credentials::{
    CREDENTIALS_VERSION, CredentialDescription, CredentialSource, CredentialsDocument,
    CredentialsError, ResolvedCredential,
};
pub use models::{
    CATALOG, CatalogProvider, MODELS_VERSION, ModelEntry, ModelsDocument, ModelsError, Protocol,
    ProviderProfile, REASONING_LEVELS, ReasoningEfforts, ResolvedProvider, RetryBackoff, RetryMode,
    RetryPolicy, catalog_entry, known_route,
};

pub const CONFIG_VERSION: u32 = 1;

/// Fully resolved configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Schema version of the config document.
    pub version: u32,
    /// Profile selected for this run (informational after loading).
    pub profile: String,
    pub model: ModelConfig,
    /// Agent runtime defaults shared by the CLI and the server.
    pub agent: AgentConfig,
    pub session: SessionConfig,
    pub logging: LoggingConfig,
    pub tools: ToolsConfig,
    /// Web search provider settings (Brave Search).
    pub search: SearchConfig,
    pub mcp: McpConfig,
    pub lsp: LspConfig,
    pub ui: UiConfig,
    pub plugins: PluginsConfig,
    /// Process-sandbox read policy shared by shell jobs, MCP servers, Cordis
    /// sidecars and ACP MCP servers.
    pub sandbox: SandboxConfig,
    /// Optional bundle layers for this profile (`<home>/bundles/<name>/config.yaml`).
    #[serde(default)]
    pub bundles: Vec<String>,
    /// Bundles required by a bundle layer.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Extra patch files from the profile, relative to its directory.
    #[serde(default)]
    pub patches: Vec<PathBuf>,
    /// Bundle semantic version (for `requires: name@^1.0`).
    #[serde(default)]
    pub bundle_version: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            profile: "default".to_owned(),
            model: ModelConfig::default(),
            agent: AgentConfig::default(),
            session: SessionConfig::default(),
            logging: LoggingConfig::default(),
            tools: ToolsConfig::default(),
            search: SearchConfig::default(),
            mcp: McpConfig::default(),
            lsp: LspConfig::default(),
            ui: UiConfig::default(),
            plugins: PluginsConfig::default(),
            sandbox: SandboxConfig::default(),
            bundles: Vec::new(),
            requires: Vec::new(),
            patches: Vec::new(),
            bundle_version: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ModelConfig {
    /// Provider route, e.g. `deepseek-account` or `openai-compatible`.
    pub provider: String,
    /// Model id passed through to the provider.
    pub name: String,
    /// Optional endpoint override.
    pub base_url: Option<String>,
    /// Reasoning level selected for this model, e.g. `high`. Absent means the
    /// recommended default: `high` for models that declare it (DeepSeek
    /// Flash/Pro), the provider's own default otherwise. An explicitly empty
    /// string selects the provider default even for DeepSeek. The level must be
    /// one the model declares in `models.yaml`.
    pub reasoning_effort: Option<String>,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            provider: "deepseek-account".to_owned(),
            name: "deepseek-flash".to_owned(),
            base_url: None,
            reasoning_effort: None,
        }
    }
}

/// Agent runtime defaults. `None` fields keep each command's built-in default
/// (16 steps for CLI commands, 64 for `serve`; 4096 output tokens).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct AgentConfig {
    /// Maximum model requests in one turn.
    pub max_steps: Option<usize>,
    /// Maximum output tokens per model request.
    pub max_tokens: Option<u32>,
    /// Session compaction thresholds.
    pub compaction: CompactionSettings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct CompactionSettings {
    /// Compact when the estimated context reaches this many tokens.
    pub threshold_tokens: usize,
    /// Number of recent turns kept verbatim after compaction.
    pub keep_last_turns: usize,
    /// Upper bound for the generated summary.
    pub max_summary_tokens: u32,
}

impl Default for CompactionSettings {
    fn default() -> Self {
        Self {
            threshold_tokens: 100_000,
            keep_last_turns: 2,
            max_summary_tokens: 1024,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SessionConfig {
    /// Session store root. `None` resolves to `<home>/sessions`.
    pub dir: Option<PathBuf>,
    /// Ask the provider for a short title on the first prompt.
    pub auto_title: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LoggingConfig {
    /// One of `trace`, `debug`, `info`, `warn`, `error`.
    pub level: String,
    pub format: LogFormat,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_owned(),
            format: LogFormat::Json,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct UiConfig {
    /// UI language: `ru` or `en`.
    pub language: String,
    /// Offer the first-run DeepSeek credential step. The Desktop shell's
    /// preload marker suppresses it entirely; this switch disables only the
    /// credential step for other native shells.
    pub credential_onboarding: bool,
    /// Default role preset for new sessions: `plan`, `coding`, `question` or
    /// `orchestration`. Existing sessions keep their persisted preset.
    pub default_preset: String,
    /// Enter sends the composer text; off makes Enter a newline and leaves
    /// Ctrl/Cmd+Enter as the send shortcut.
    pub enter_to_send: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            language: "ru".to_owned(),
            credential_onboarding: true,
            default_preset: "coding".to_owned(),
            enter_to_send: true,
        }
    }
}

/// Public DSH.SO format-1 plugin-market index shipped as the default source.
/// This is a third-party, install-verified/security-audited catalog (DSH itself
/// ships no index source); the user can replace or clear it in `config.yaml`.
pub const DEFAULT_MARKET_INDEX: &str = "https://cdn.dsh.so/market/index.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct PluginsConfig {
    /// Ed25519 public keys (32-byte hex) trusted to sign WASM plugins.
    ///
    /// Setting any key turns signatures on: every WASM plugin must then carry a
    /// signature that verifies against one of these keys.
    pub trusted_keys: Vec<String>,
    /// JavaScript/Cordis plugins executed by a node sidecar.
    pub cordis: Vec<CordisPluginConfig>,
    /// DSH format-1 plugin market index sources: `https://`/`http://` JSON
    /// indexes and `git+https://`/`git+ssh://`/`git+file://` repository
    /// addresses (`?path=…&ref=…` selects the file and revision). Defaults to
    /// the public DSH.SO index ([`DEFAULT_MARKET_INDEX`]); DSH ships no index
    /// itself. Set `market_indexes: []` to remove it or replace it with a
    /// source you trust.
    pub market_indexes: Vec<String>,
    /// Allow plain-http plugin market indexes. Off by default: an index is
    /// fetched unauthenticated and can be modified in transit, so only https://
    /// sources are accepted unless the user opts in explicitly.
    pub allow_insecure_market_indexes: bool,
    /// Peer-to-peer federation of plugin reviews: this instance exports its
    /// local reviews at `/v1/plugins/reviews/federation` and aggregates the
    /// feeds listed here into `/v1/plugins/reviews`.
    pub review_federation: ReviewFederationConfig,
}

/// Federated plugin-review feeds (peer-to-peer; no central database required).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ReviewFederationConfig {
    /// Remote review feeds in the `dshr.plugin-reviews.v1` schema.
    pub sources: Vec<ReviewFederationSource>,
    /// Allow plain-http feeds. Off by default: reviews are untrusted text and
    /// plain HTTP can be modified in transit; only https:// is accepted unless
    /// the user opts in explicitly.
    pub allow_insecure_sources: bool,
    /// In-memory cache lifetime for a feed, in seconds.
    pub cache_ttl_seconds: u64,
    /// Per-feed HTTP timeout, in seconds.
    pub timeout_seconds: u64,
}

impl Default for ReviewFederationConfig {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            allow_insecure_sources: false,
            cache_ttl_seconds: 300,
            timeout_seconds: 5,
        }
    }
}

/// One federated review feed. `token_env` names an environment variable whose
/// value is sent as a bearer token when the peer requires authentication; the
/// token itself never lives in `config.yaml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ReviewFederationSource {
    pub url: String,
    pub token_env: Option<String>,
}

impl Default for PluginsConfig {
    fn default() -> Self {
        Self {
            trusted_keys: Vec::new(),
            cordis: Vec::new(),
            market_indexes: vec![DEFAULT_MARKET_INDEX.to_owned()],
            allow_insecure_market_indexes: false,
            review_federation: ReviewFederationConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SandboxConfig {
    /// File-read policy for sandboxed processes: `protected` (default) denies
    /// known secret paths/names; `unrestricted` is an explicit whole-disk
    /// opt-out.
    pub read_scope: SandboxReadScope,
    /// Extra secret paths denied in `protected` mode (a leading `~` expands to
    /// the home directory). Built-in defaults include `~/.ssh`, `~/.aws`,
    /// `~/.gnupg`, `~/.netrc`, `~/.npmrc`, `/etc/shadow` and similar.
    #[serde(default)]
    pub deny_read: Vec<PathBuf>,
    /// Extra readable roots in `protected` mode (for example another cache).
    #[serde(default)]
    pub allow_read: Vec<PathBuf>,
    /// Extra exact file/directory names denied anywhere inside readable roots
    /// (built-ins include `.env`, `credentials.json`, `secrets.*`, private SSH
    /// key names and `id_*` keys).
    #[serde(default)]
    pub deny_names: Vec<String>,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            read_scope: SandboxReadScope::Protected,
            deny_read: Vec::new(),
            allow_read: Vec::new(),
            deny_names: Vec::new(),
        }
    }
}

impl SandboxConfig {
    /// Applies the configured read policy and extra readable roots to a
    /// sandbox policy built elsewhere (MCP, Cordis, ACP callers).
    pub fn apply_to(&self, policy: &mut SandboxPolicy) {
        policy.read_scope = self.read_scope;
        policy.denied_read_paths = self.deny_read.clone();
        policy.denied_read_names = self.deny_names.clone();
        for root in &self.allow_read {
            if !policy.readable_roots.contains(root) {
                policy.readable_roots.push(root.clone());
            }
        }
    }

    /// Builds a complete sandbox policy with the configured read policy.
    #[must_use]
    pub fn build_policy(
        &self,
        mode: SandboxAccessMode,
        workspace: PathBuf,
        network: SandboxNetworkMode,
    ) -> SandboxPolicy {
        let mut policy = SandboxPolicy {
            mode,
            workspace,
            network,
            writable_roots: Vec::new(),
            readable_roots: Vec::new(),
            read_scope: self.read_scope,
            denied_read_paths: self.deny_read.clone(),
            denied_read_names: self.deny_names.clone(),
        };
        for root in &self.allow_read {
            if !policy.readable_roots.contains(root) {
                policy.readable_roots.push(root.clone());
            }
        }
        policy
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ProcessSandboxConfig {
    /// Filesystem mode of the spawned process: `read-only`, `workspace-write`
    /// (default) or `danger-full-access` (explicit opt-out; the process then
    /// runs outside the platform sandbox and a warning is printed).
    pub mode: SandboxAccessMode,
    /// Network policy of the spawned process: `allow` (default on macOS/Linux)
    /// or `deny` (default on Windows, where AppContainer cannot grant network).
    /// Requesting `allow` on Windows fails closed.
    pub network: SandboxNetworkMode,
    /// Startup budget in seconds for MCP servers and Cordis sidecars: helper
    /// setup, Node start, `initialize` and `tools/list` (`plugin.apply`). The
    /// product default is 30 s and is separate from the 30-second per-request
    /// MCP timeout, which is not configurable here. Setting any other value is
    /// an explicit override that prints a warning; acceptance runs (B8)
    /// require the default.
    pub startup_timeout_secs: u64,
}

/// Product default for MCP/Cordis startup (`initialize` + `tools/list`).
pub const DEFAULT_STARTUP_TIMEOUT_SECS: u64 = 30;
/// Largest accepted explicit startup-timeout override, in seconds.
pub const MAX_STARTUP_TIMEOUT_SECS: u64 = 600;

impl Default for ProcessSandboxConfig {
    fn default() -> Self {
        Self {
            mode: SandboxAccessMode::WorkspaceWrite,
            network: SandboxNetworkMode::platform_default(),
            startup_timeout_secs: DEFAULT_STARTUP_TIMEOUT_SECS,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct CordisPluginConfig {
    /// Stable plugin name, used in tool names.
    pub name: String,
    /// Entry file or package directory, relative to the workspace.
    pub entry: PathBuf,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Extra environment variables for the sidecar.
    pub env: BTreeMap<String, String>,
    /// Extra capability grants for the sidecar.
    #[serde(default)]
    pub grants: CordisGrants,
    /// Allow native `.node`/N-API addons in this plugin's sidecar. Blocked by
    /// default: native code runs unsandboxed with the user's privileges.
    #[serde(default)]
    pub allow_native_addons: bool,
    /// Platform sandbox policy for the Node sidecar process.
    #[serde(default)]
    pub sandbox: ProcessSandboxConfig,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct CordisGrants {
    /// Extra directories the plugin may read (relative to the workspace).
    pub read: Vec<PathBuf>,
    /// Extra directories the plugin may write (relative to the workspace).
    pub write: Vec<PathBuf>,
}

impl Default for CordisPluginConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            entry: PathBuf::new(),
            enabled: true,
            env: BTreeMap::new(),
            grants: CordisGrants::default(),
            allow_native_addons: false,
            sandbox: ProcessSandboxConfig::default(),
        }
    }
}

fn default_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    #[default]
    Json,
    Pretty,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ToolsConfig {
    /// Upper bound for concurrently executing tool calls.
    pub max_parallel: usize,
    /// Largest tool output kept in model context before spilling to a file.
    pub output_limit_chars: usize,
    /// Optional cap for `web_fetch` only; falls back to `output_limit_chars`.
    ///
    /// A large fetched page is often needed past the generic cap; raising only
    /// this tool lets the model read more of the page in one call without
    /// inflating every other tool's output.
    pub web_fetch_max_chars: Option<usize>,
    /// If non-empty, only these tools are exposed.
    pub allowed: Vec<String>,
    /// Tools removed even when allowed.
    pub denied: Vec<String>,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            max_parallel: 8,
            output_limit_chars: 30_000,
            web_fetch_max_chars: None,
            allowed: Vec::new(),
            denied: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SearchConfig {
    /// Brave Search API key for the `web_search` tool. Empty falls back to
    /// `BRAVE_SEARCH_API_KEY`.
    pub api_key: Option<String>,
    /// Optional endpoint override; empty uses the Brave default.
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct McpConfig {
    pub servers: Vec<McpServerConfig>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LspConfig {
    pub servers: Vec<LspServerConfig>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LspServerConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub extensions: Vec<String>,
    pub enabled: bool,
}

impl Default for LspServerConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            command: String::new(),
            args: Vec::new(),
            extensions: Vec::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct McpServerConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub cwd: Option<PathBuf>,
    /// Streamable HTTP endpoint; when set, `command` is ignored.
    pub url: Option<String>,
    pub headers: BTreeMap<String, String>,
    /// Optional extra PEM CA bundle for an HTTPS MCP endpoint (for example an
    /// internal self-signed root CA). Defaults to the built-in roots.
    pub ca_bundle: Option<PathBuf>,
    /// Optional OAuth client-credentials flow for HTTP servers.
    pub oauth: Option<McpOAuthConfig>,
    pub enabled: bool,
    /// Platform sandbox policy for a stdio server process. HTTP servers have
    /// no local process and ignore this field.
    #[serde(default)]
    pub sandbox: ProcessSandboxConfig,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            command: String::new(),
            args: Vec::new(),
            env: BTreeMap::new(),
            cwd: None,
            url: None,
            headers: BTreeMap::new(),
            ca_bundle: None,
            oauth: None,
            enabled: true,
            sandbox: ProcessSandboxConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct McpOAuthConfig {
    pub token_url: String,
    pub client_id: String,
    pub client_secret: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

impl Config {
    /// Validates invariants that cannot be expressed by serde alone.
    pub fn validate(&self) -> Result<()> {
        if self.version != CONFIG_VERSION {
            return Err(DshrError::config(format!(
                "unsupported config version {} (expected {CONFIG_VERSION})",
                self.version
            )));
        }
        if self.model.provider.trim().is_empty() {
            return Err(DshrError::config("model.provider must not be empty"));
        }
        if self.model.name.trim().is_empty() {
            return Err(DshrError::config("model.name must not be empty"));
        }
        if !(1..=64).contains(&self.tools.max_parallel) {
            return Err(DshrError::config(
                "tools.max_parallel must be between 1 and 64",
            ));
        }
        if !(1024..=1_000_000).contains(&self.tools.output_limit_chars) {
            return Err(DshrError::config(
                "tools.output_limit_chars must be between 1024 and 1000000",
            ));
        }
        if self
            .tools
            .web_fetch_max_chars
            .is_some_and(|limit| !(1024..=1_000_000).contains(&limit))
        {
            return Err(DshrError::config(
                "tools.web_fetch_max_chars must be between 1024 and 1000000",
            ));
        }
        if let Some(steps) = self.agent.max_steps
            && !(1..=200).contains(&steps)
        {
            return Err(DshrError::config(
                "agent.max_steps must be between 1 and 200",
            ));
        }
        if let Some(tokens) = self.agent.max_tokens
            && !(1..=1_000_000).contains(&tokens)
        {
            return Err(DshrError::config(
                "agent.max_tokens must be between 1 and 1000000",
            ));
        }
        let compaction = &self.agent.compaction;
        if !(1_000..=1_000_000).contains(&compaction.threshold_tokens) {
            return Err(DshrError::config(
                "agent.compaction.threshold_tokens must be between 1000 and 1000000",
            ));
        }
        if !(1..=100).contains(&compaction.keep_last_turns) {
            return Err(DshrError::config(
                "agent.compaction.keep_last_turns must be between 1 and 100",
            ));
        }
        if !(64..=16_384).contains(&compaction.max_summary_tokens) {
            return Err(DshrError::config(
                "agent.compaction.max_summary_tokens must be between 64 and 16384",
            ));
        }
        if !matches!(
            self.logging.level.as_str(),
            "trace" | "debug" | "info" | "warn" | "error"
        ) {
            return Err(DshrError::config(
                "logging.level must be one of trace, debug, info, warn, error",
            ));
        }
        let mut cordis_names = std::collections::BTreeSet::new();
        for plugin in &self.plugins.cordis {
            if plugin.name.trim().is_empty() {
                return Err(DshrError::config("plugins.cordis name must not be empty"));
            }
            if plugin.entry.as_os_str().is_empty() {
                return Err(DshrError::config(format!(
                    "plugins.cordis '{}' has an empty entry",
                    plugin.name
                )));
            }
            if !cordis_names.insert(plugin.name.as_str()) {
                return Err(DshrError::config(format!(
                    "duplicate plugins.cordis name '{}'",
                    plugin.name
                )));
            }
            if !(1..=MAX_STARTUP_TIMEOUT_SECS).contains(&plugin.sandbox.startup_timeout_secs) {
                return Err(DshrError::config(format!(
                    "plugins.cordis '{}' sandbox.startup_timeout_secs must be between 1 and {MAX_STARTUP_TIMEOUT_SECS}",
                    plugin.name
                )));
            }
        }
        for key in &self.plugins.trusted_keys {
            if key.len() != 64 || !key.chars().all(|character| character.is_ascii_hexdigit()) {
                return Err(DshrError::config(format!(
                    "plugins.trusted_keys entry '{key}' is not a 32-byte hex key"
                )));
            }
        }
        let mut indexes = std::collections::BTreeSet::new();
        for url in &self.plugins.market_indexes {
            let trimmed = url.trim();
            let http = trimmed.starts_with("http://") || trimmed.starts_with("https://");
            let git = trimmed.starts_with("git+https://")
                || trimmed.starts_with("git+ssh://")
                || trimmed.starts_with("git+file://");
            let valid = (http || git)
                && !trimmed.chars().any(char::is_whitespace)
                && !trimmed.contains('#');
            if !valid {
                return Err(DshrError::config(format!(
                    "plugins.market_indexes entry '{url}' must be an https:// or http:// URL, or a git+https://, git+ssh:// or git+file:// address, without a fragment"
                )));
            }
            if trimmed.starts_with("http://") && !self.plugins.allow_insecure_market_indexes {
                return Err(DshrError::config(format!(
                    "plugins.market_indexes entry '{url}' uses plain http://; set plugins.allow_insecure_market_indexes: true to allow insecure indexes"
                )));
            }
            if !indexes.insert(trimmed) {
                return Err(DshrError::config(format!(
                    "duplicate plugins.market_indexes entry '{url}'"
                )));
            }
        }
        let federation = &self.plugins.review_federation;
        if federation.sources.len() > 16 {
            return Err(DshrError::config(
                "plugins.review_federation.sources accepts at most 16 feeds",
            ));
        }
        if !(1..=86_400).contains(&federation.cache_ttl_seconds) {
            return Err(DshrError::config(
                "plugins.review_federation.cache_ttl_seconds must be between 1 and 86400",
            ));
        }
        if !(1..=30).contains(&federation.timeout_seconds) {
            return Err(DshrError::config(
                "plugins.review_federation.timeout_seconds must be between 1 and 30",
            ));
        }
        let mut review_sources = std::collections::BTreeSet::new();
        for source in &federation.sources {
            let url = source.url.trim();
            let http = url.starts_with("http://") || url.starts_with("https://");
            let without_scheme = url.split_once("://").map_or("", |(_, rest)| rest);
            let host = without_scheme.split('/').next().unwrap_or_default();
            let valid = http
                && !host.is_empty()
                && !host.contains('@')
                && !url.chars().any(char::is_whitespace)
                && !url.contains('#');
            if !valid {
                return Err(DshrError::config(format!(
                    "plugins.review_federation.sources entry '{}' must be an http:// or https:// URL without credentials or a fragment",
                    source.url
                )));
            }
            if url.starts_with("http://") && !federation.allow_insecure_sources {
                return Err(DshrError::config(format!(
                    "plugins.review_federation.sources entry '{}' uses plain http://; set plugins.review_federation.allow_insecure_sources: true to allow insecure feeds",
                    source.url
                )));
            }
            if let Some(token_env) = &source.token_env {
                let mut chars = token_env.chars();
                let valid_env = chars
                    .next()
                    .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
                    && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
                if !valid_env {
                    return Err(DshrError::config(format!(
                        "plugins.review_federation.sources token_env '{}' must be an environment variable name",
                        token_env
                    )));
                }
            }
            if !review_sources.insert(url) {
                return Err(DshrError::config(format!(
                    "duplicate plugins.review_federation.sources entry '{url}'"
                )));
            }
        }
        for server in self.lsp.servers.iter().filter(|server| server.enabled) {
            if server.name.trim().is_empty() {
                return Err(DshrError::config("lsp server name must not be empty"));
            }
            if server.command.trim().is_empty() {
                return Err(DshrError::config(format!(
                    "lsp server '{}' has an empty command",
                    server.name
                )));
            }
            if server.extensions.is_empty() {
                return Err(DshrError::config(format!(
                    "lsp server '{}' has no extensions",
                    server.name
                )));
            }
        }
        for server in self.mcp.servers.iter().filter(|server| server.enabled) {
            if server.name.trim().is_empty() {
                return Err(DshrError::config("mcp server name must not be empty"));
            }
            if server.url.is_none() && server.command.trim().is_empty() {
                return Err(DshrError::config(format!(
                    "mcp server '{}' needs either command or url",
                    server.name
                )));
            }
            if !(1..=MAX_STARTUP_TIMEOUT_SECS).contains(&server.sandbox.startup_timeout_secs) {
                return Err(DshrError::config(format!(
                    "mcp server '{}' sandbox.startup_timeout_secs must be between 1 and {MAX_STARTUP_TIMEOUT_SECS}",
                    server.name
                )));
            }
        }
        Ok(())
    }
}

/// JSON Schema for the config document, generated from the Rust types.
#[must_use]
pub fn json_schema() -> serde_json::Value {
    serde_json::to_value(schemars::schema_for!(Config)).unwrap_or(serde_json::json!({}))
}

/// Path of the user config layer (`<home>/config.yaml`).
#[must_use]
pub fn user_config_path(home: &Path) -> PathBuf {
    home.join("config.yaml")
}

/// Reads the user config layer as a JSON object; a missing or broken file is
/// treated as empty so callers can apply their own defaults.
#[must_use]
pub fn read_user_config(home: &Path) -> Value {
    std::fs::read_to_string(user_config_path(home))
        .ok()
        .and_then(|text| serde_saphyr::from_str::<Value>(&text).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}))
}

/// Writes the user config layer atomically with `0600` permissions.
pub fn write_user_config(home: &Path, value: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    let path = user_config_path(home);
    let text =
        serde_saphyr::to_string(value).map_err(|error| std::io::Error::other(error.to_string()))?;
    let temporary = path.with_extension("yaml.tmp");
    std::fs::write(&temporary, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&temporary, &path)?;
    Ok(())
}

/// One layer in the resolution chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Human-readable layer name (`defaults`, `profile`, `user`, `patch:0`, ...).
    pub layer: String,
    pub path: Option<PathBuf>,
    pub found: bool,
}

/// Result of resolving every layer.
#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub config: Config,
    pub sources: Vec<Source>,
    /// Merged document before typed deserialization, useful for diagnostics.
    pub merged: Value,
}

/// Resolves configuration files for one home/profile pair.
#[derive(Debug, Clone)]
pub struct ConfigLoader {
    home: PathBuf,
    profile: String,
    patches: Vec<PathBuf>,
}

impl ConfigLoader {
    #[must_use]
    pub fn new(home: impl Into<PathBuf>, profile: impl Into<String>) -> Self {
        Self {
            home: home.into(),
            profile: profile.into(),
            patches: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_patches(mut self, patches: Vec<PathBuf>) -> Self {
        self.patches = patches;
        self
    }

    /// `$DSH_HOME` or `~/.dshr` when no explicit path is given.
    pub fn resolve_home(explicit: Option<PathBuf>) -> Result<PathBuf> {
        if let Some(home) = explicit {
            return Ok(home);
        }
        if let Some(home) = std::env::var_os("DSH_HOME")
            && !home.is_empty()
        {
            return Ok(PathBuf::from(home));
        }
        Self::default_home()
    }

    pub fn default_home() -> Result<PathBuf> {
        dirs::home_dir()
            .map(|home| home.join(".dshr"))
            .ok_or_else(|| DshrError::config("cannot determine the home directory"))
    }

    #[must_use]
    pub fn home(&self) -> &Path {
        &self.home
    }

    #[must_use]
    pub fn profile(&self) -> &str {
        &self.profile
    }

    #[must_use]
    pub fn profile_path(&self) -> PathBuf {
        self.home
            .join("profiles")
            .join(&self.profile)
            .join("profile.yaml")
    }

    #[must_use]
    pub fn user_path(&self) -> PathBuf {
        self.home.join("config.yaml")
    }

    /// Loads and validates the merged configuration.
    pub fn load(&self) -> Result<LoadedConfig> {
        let mut sources = vec![Source {
            layer: "defaults".to_owned(),
            path: None,
            found: true,
        }];
        let mut merged = serde_json::to_value(Config::default())
            .map_err(|err| DshrError::config(format!("serialize defaults: {err}")))?;

        let profile_path = self.profile_path();
        let bundle_names = profile_bundles(&profile_path)?;
        let ordered = resolve_bundles(&self.home, &bundle_names)?;
        for name in &ordered {
            let path = self.home.join("bundles").join(name).join("config.yaml");
            merge_file(
                &mut merged,
                &path,
                format!("bundle:{name}"),
                true,
                &mut sources,
            )?;
        }
        for name in &ordered {
            let directory = self.home.join("bundles").join(name);
            for (index, patch) in profile_patches(&directory.join("config.yaml"))?
                .iter()
                .enumerate()
            {
                merge_file(
                    &mut merged,
                    patch,
                    format!("bundle-patch:{name}:{index}"),
                    true,
                    &mut sources,
                )?;
            }
        }
        merge_file(
            &mut merged,
            &profile_path,
            format!("profile:{}", self.profile),
            false,
            &mut sources,
        )?;

        merge_file(
            &mut merged,
            &self.user_path(),
            "user".to_owned(),
            false,
            &mut sources,
        )?;

        for (index, patch) in profile_patches(&profile_path)?.iter().enumerate() {
            merge_file(
                &mut merged,
                patch,
                format!("profile-patch:{index}"),
                true,
                &mut sources,
            )?;
        }

        for (index, patch) in self.patches.iter().enumerate() {
            merge_file(
                &mut merged,
                patch,
                format!("patch:{index}"),
                true,
                &mut sources,
            )?;
        }

        let mut config: Config = serde_json::from_value(merged.clone())
            .map_err(|err| DshrError::config(format!("invalid configuration document: {err}")))?;
        config.profile.clone_from(&self.profile);
        config.validate()?;

        let session_dir = config
            .session
            .dir
            .clone()
            .unwrap_or_else(|| self.home.join("sessions"));
        config.session.dir = Some(expand_path(&session_dir, &self.home)?);

        Ok(LoadedConfig {
            config,
            sources,
            merged,
        })
    }
}

fn resolve_bundles(home: &Path, names: &[String]) -> Result<Vec<String>> {
    fn visit(
        home: &Path,
        name: &str,
        stack: &mut Vec<String>,
        ordered: &mut Vec<String>,
    ) -> Result<()> {
        if ordered.iter().any(|existing| existing == name) {
            return Ok(());
        }
        if stack.iter().any(|existing| existing == name) {
            return Err(DshrError::config(format!(
                "bundle dependency cycle: {} -> {name}",
                stack.join(" -> ")
            )));
        }
        if name.is_empty() || name.contains(['/', '\\']) || name == ".." {
            return Err(DshrError::config(format!("invalid bundle name: {name}")));
        }
        let path = home.join("bundles").join(name).join("config.yaml");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| DshrError::config(format!("bundle '{name}': {error}")))?;
        let value: Value = serde_saphyr::from_str(&text)
            .map_err(|err| DshrError::config(format!("cannot parse {}: {err}", path.display())))?;
        let requires: Vec<String> = value["requires"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|value| value.as_str().map(ToOwned::to_owned))
            .collect();
        stack.push(name.to_owned());
        for dependency in requires {
            let (dependency_name, requirement) = match dependency.split_once('@') {
                Some((dependency_name, requirement)) => (dependency_name, Some(requirement)),
                None => (dependency.as_str(), None),
            };
            if let Some(requirement) = requirement {
                check_bundle_version(home, dependency_name, requirement)?;
            }
            visit(home, dependency_name, stack, ordered)?;
        }
        stack.pop();
        ordered.push(name.to_owned());
        Ok(())
    }

    let mut ordered = Vec::new();
    for name in names {
        visit(home, name, &mut Vec::new(), &mut ordered)?;
    }
    Ok(ordered)
}

fn profile_patches(path: &Path) -> Result<Vec<PathBuf>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path)?;
    let value: Value = serde_saphyr::from_str(&text)
        .map_err(|err| DshrError::config(format!("cannot parse {}: {err}", path.display())))?;
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    Ok(value["patches"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str())
        .map(|value| {
            let patch = PathBuf::from(value);
            if patch.is_absolute() {
                patch
            } else {
                base.join(patch)
            }
        })
        .collect())
}

fn check_bundle_version(home: &Path, name: &str, requirement: &str) -> Result<()> {
    let requirement = semver::VersionReq::parse(requirement).map_err(|error| {
        DshrError::config(format!(
            "bundle '{name}': invalid version requirement: {error}"
        ))
    })?;
    let path = home.join("bundles").join(name).join("config.yaml");
    let text = std::fs::read_to_string(&path)
        .map_err(|error| DshrError::config(format!("bundle '{name}': {error}")))?;
    let value: Value = serde_saphyr::from_str(&text)
        .map_err(|err| DshrError::config(format!("cannot parse {}: {err}", path.display())))?;
    let version = value["bundle_version"]
        .as_str()
        .ok_or_else(|| DshrError::config(format!("bundle '{name}' has no bundle_version")))?;
    let version = semver::Version::parse(version).map_err(|error| {
        DshrError::config(format!("bundle '{name}': invalid bundle_version: {error}"))
    })?;
    if !requirement.matches(&version) {
        return Err(DshrError::config(format!(
            "bundle '{name}' version {version} does not satisfy {requirement}"
        )));
    }
    Ok(())
}

fn profile_bundles(path: &Path) -> Result<Vec<String>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path)?;
    let value: Value = serde_saphyr::from_str(&text)
        .map_err(|err| DshrError::config(format!("cannot parse {}: {err}", path.display())))?;
    Ok(value["bundles"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str().map(ToOwned::to_owned))
        .collect())
}

fn merge_file(
    merged: &mut Value,
    path: &Path,
    layer: String,
    required: bool,
    sources: &mut Vec<Source>,
) -> Result<()> {
    if !path.exists() {
        if required {
            return Err(DshrError::config(format!(
                "patch file does not exist: {}",
                path.display()
            )));
        }
        sources.push(Source {
            layer,
            path: Some(path.to_path_buf()),
            found: false,
        });
        return Ok(());
    }

    let text = std::fs::read_to_string(path)?;
    let overlay: Value = serde_saphyr::from_str(&text)
        .map_err(|err| DshrError::config(format!("cannot parse {}: {err}", path.display())))?;
    merge(merged, overlay);
    sources.push(Source {
        layer,
        path: Some(path.to_path_buf()),
        found: true,
    });
    Ok(())
}

fn merge(base: &mut Value, overlay: Value) {
    match (base, overlay) {
        (Value::Object(base_map), Value::Object(overlay_map)) => {
            for (key, value) in overlay_map {
                match base_map.get_mut(&key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        base_map.insert(key, value);
                    }
                }
            }
        }
        (base, overlay) => *base = overlay,
    }
}

fn expand_path(path: &Path, home: &Path) -> Result<PathBuf> {
    let raw = path.to_string_lossy();
    if raw == "~" {
        return dirs::home_dir()
            .ok_or_else(|| DshrError::config("cannot determine home directory"));
    }
    if let Some(rest) = raw.strip_prefix("~/") {
        let base =
            dirs::home_dir().ok_or_else(|| DshrError::config("cannot determine home directory"))?;
        return Ok(base.join(rest));
    }
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    Ok(home.join(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(path, text).expect("write");
    }

    #[test]
    fn defaults_without_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("load");
        assert_eq!(loaded.config.version, CONFIG_VERSION);
        assert_eq!(loaded.config.model.provider, "deepseek-account");
        assert_eq!(
            loaded.config.session.dir.as_deref(),
            Some(dir.path().join("sessions").as_path())
        );
        assert_eq!(loaded.sources.len(), 3);
        assert!(!loaded.sources[1].found);
    }

    #[test]
    fn process_services_default_to_a_confined_sandbox() {
        let default = ProcessSandboxConfig::default();
        assert_eq!(default.mode, SandboxAccessMode::WorkspaceWrite);
        assert!(default.mode.is_confined());
        assert_eq!(default.network, SandboxNetworkMode::platform_default());
        assert_eq!(default.startup_timeout_secs, 30);

        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "mcp:\n  servers:\n    - name: demo\n      command: node\n      sandbox:\n        mode: read-only\n        network: deny\nplugins:\n  cordis:\n    - name: p\n      entry: plugin.mjs\n      sandbox:\n        mode: danger-full-access\n        network: allow\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .with_patches(Vec::new())
            .load()
            .expect("load");
        let server = &loaded.config.mcp.servers[0];
        assert_eq!(server.sandbox.mode, SandboxAccessMode::ReadOnly);
        assert_eq!(server.sandbox.network, SandboxNetworkMode::Deny);
        let plugin = &loaded.config.plugins.cordis[0];
        assert_eq!(plugin.sandbox.mode, SandboxAccessMode::DangerFull);
        assert_eq!(plugin.sandbox.network, SandboxNetworkMode::Allow);
    }

    #[test]
    fn process_sandbox_startup_timeout_config() {
        let default = ProcessSandboxConfig::default();
        assert_eq!(default.startup_timeout_secs, 30);

        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "mcp:\n  servers:\n    - name: demo\n      command: node\n      sandbox:\n        startup_timeout_secs: 45\nplugins:\n  cordis:\n    - name: p\n      entry: plugin.mjs\n      sandbox:\n        startup_timeout_secs: 90\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .with_patches(Vec::new())
            .load()
            .expect("load");
        assert_eq!(
            loaded.config.mcp.servers[0].sandbox.startup_timeout_secs,
            45
        );
        assert_eq!(
            loaded.config.plugins.cordis[0].sandbox.startup_timeout_secs,
            90
        );

        write(
            &dir.path().join("config.yaml"),
            "mcp:\n  servers:\n    - name: demo\n      command: node\n      sandbox:\n        startup_timeout_secs: 0\n",
        );
        let error = ConfigLoader::new(dir.path(), "default")
            .with_patches(Vec::new())
            .load()
            .expect_err("zero startup timeout must be rejected");
        assert_eq!(error.code(), "config_error");
        assert!(
            error.to_string().contains("startup_timeout_secs"),
            "{error}"
        );
    }

    #[test]
    fn unknown_sandbox_keys_fail_loudly() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "mcp:\n  servers:\n    - name: demo\n      command: node\n      sandbox:\n        mode: workspace-write\n        netwrok: allow\n",
        );
        let error = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("unknown sandbox key must fail");
        assert_eq!(error.code(), "config_error");
    }

    #[test]
    fn read_scope_defaults_to_protected_and_is_configurable() {
        let default = SandboxConfig::default();
        assert_eq!(default.read_scope, SandboxReadScope::Protected);
        assert!(default.deny_read.is_empty());
        assert!(default.allow_read.is_empty());
        assert!(default.deny_names.is_empty());
        let policy = default.build_policy(
            SandboxAccessMode::WorkspaceWrite,
            PathBuf::from("/tmp/ws"),
            SandboxNetworkMode::Deny,
        );
        assert_eq!(policy.read_scope, SandboxReadScope::Protected);

        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "sandbox:\n  read_scope: unrestricted\n  deny_read:\n    - /tmp/extra-secret\n  allow_read:\n    - /tmp/extra-cache\n  deny_names:\n    - custom.secret\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .with_patches(Vec::new())
            .load()
            .expect("load");
        let sandbox = &loaded.config.sandbox;
        assert_eq!(sandbox.read_scope, SandboxReadScope::Unrestricted);
        assert_eq!(sandbox.deny_read, vec![PathBuf::from("/tmp/extra-secret")]);
        assert_eq!(sandbox.allow_read, vec![PathBuf::from("/tmp/extra-cache")]);
        assert_eq!(sandbox.deny_names, vec!["custom.secret".to_owned()]);
        let policy = sandbox.build_policy(
            SandboxAccessMode::WorkspaceWrite,
            PathBuf::from("/tmp/ws"),
            SandboxNetworkMode::Deny,
        );
        assert_eq!(policy.read_scope, SandboxReadScope::Unrestricted);
        assert!(
            policy
                .readable_roots
                .contains(&PathBuf::from("/tmp/extra-cache"))
        );
        assert!(
            policy
                .denied_read_paths
                .contains(&PathBuf::from("/tmp/extra-secret"))
        );
        assert!(
            policy
                .denied_read_names
                .contains(&"custom.secret".to_owned())
        );
    }

    #[test]
    fn profile_and_user_merge() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("profiles/work/profile.yaml"),
            "model:\n  name: deepseek-v4-pro\nlogging:\n  level: debug\n",
        );
        write(
            &dir.path().join("config.yaml"),
            "model:\n  provider: openai-compatible\ntools:\n  max_parallel: 4\n",
        );

        let loaded = ConfigLoader::new(dir.path(), "work").load().expect("load");
        assert_eq!(loaded.config.model.name, "deepseek-v4-pro");
        assert_eq!(loaded.config.model.provider, "openai-compatible");
        assert_eq!(loaded.config.logging.level, "debug");
        assert_eq!(loaded.config.tools.max_parallel, 4);
        assert_eq!(loaded.config.profile, "work");
    }

    #[test]
    fn patch_wins_over_user() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "tools:\n  max_parallel: 4\n",
        );
        let patch = dir.path().join("override.yaml");
        write(&patch, "tools:\n  max_parallel: 2\n");

        let loaded = ConfigLoader::new(dir.path(), "default")
            .with_patches(vec![patch])
            .load()
            .expect("load");
        assert_eq!(loaded.config.tools.max_parallel, 2);
    }

    #[test]
    fn missing_patch_fails() {
        let dir = tempfile::tempdir().expect("tempdir");
        let err = ConfigLoader::new(dir.path(), "default")
            .with_patches(vec![dir.path().join("absent.yaml")])
            .load()
            .expect_err("missing patch");
        assert_eq!(err.code(), "config_error");
    }

    #[test]
    fn unknown_keys_fail_loudly() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "tools:\n  max_paralel: 4\n",
        );
        let err = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("unknown key");
        assert_eq!(err.code(), "config_error");
        assert!(err.to_string().contains("max_paralel"), "{err}");
    }

    #[test]
    fn wrong_version_is_rejected() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(&dir.path().join("config.yaml"), "version: 2\n");
        let err = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("bad version");
        assert!(err.to_string().contains("unsupported config version"));
    }

    #[test]
    fn relative_session_dir_resolves_under_home() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "session:\n  dir: state/sessions\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("load");
        assert_eq!(
            loaded.config.session.dir,
            Some(dir.path().join("state/sessions"))
        );
    }

    #[test]
    fn plugin_trust_keys_are_validated() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  trusted_keys: [not-hex]\n",
        );
        let err = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("bad key");
        assert!(err.to_string().contains("32-byte hex"), "{err}");

        let key = "11".repeat(32);
        write(
            &dir.path().join("config.yaml"),
            &format!("plugins:\n  trusted_keys: [\"{key}\"]\n"),
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("load");
        assert_eq!(loaded.config.plugins.trusted_keys, vec![key]);
    }

    #[test]
    fn http_market_indexes_require_explicit_opt_in() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  market_indexes: [\"http://insecure.example/index.json\"]\n",
        );
        let error = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("plain http index without opt-in")
            .to_string();
        assert!(error.contains("allow_insecure_market_indexes"), "{error}");

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  allow_insecure_market_indexes: true\n  market_indexes: [\"http://insecure.example/index.json\"]\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("explicit opt-in");
        assert_eq!(
            loaded.config.plugins.market_indexes,
            vec!["http://insecure.example/index.json"]
        );

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  market_indexes: [\"https://secure.example/index.json\"]\n",
        );
        ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("https stays allowed by default");

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  market_indexes: [\"git+https://github.com/team/index.git?path=market/index.json&ref=main\", \"git+ssh://git@example.com/team/index.git\"]\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("git index sources are accepted");
        assert_eq!(loaded.config.plugins.market_indexes.len(), 2);

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  market_indexes: [\"git+http://insecure.example/team/index.git\"]\n",
        );
        ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("git+http is not a supported index source");
    }

    #[test]
    fn default_market_index_can_be_replaced_or_cleared() {
        assert_eq!(
            Config::default().plugins.market_indexes,
            vec![DEFAULT_MARKET_INDEX.to_owned()]
        );
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  market_indexes: []\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("cleared default");
        assert!(loaded.config.plugins.market_indexes.is_empty());
    }

    #[test]
    fn review_federation_validates_sources_and_limits() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  review_federation:\n    sources:\n      - url: \"http://insecure.example/feed\"\n",
        );
        let error = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("plain http feed without opt-in")
            .to_string();
        assert!(error.contains("allow_insecure_sources"), "{error}");

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  review_federation:\n    allow_insecure_sources: true\n    sources:\n      - url: \"http://peer.example/feed\"\n        token_env: PEER_REVIEWS_TOKEN\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("explicit opt-in");
        assert_eq!(loaded.config.plugins.review_federation.sources.len(), 1);
        assert_eq!(
            loaded.config.plugins.review_federation.sources[0]
                .token_env
                .as_deref(),
            Some("PEER_REVIEWS_TOKEN")
        );

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  review_federation:\n    sources:\n      - url: \"https://peer.example/feed\"\n        token_env: \"BAD-NAME\"\n",
        );
        ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("invalid token_env name");

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  review_federation:\n    cache_ttl_seconds: 0\n",
        );
        ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("cache ttl range");

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  review_federation:\n    sources:\n      - url: \"https://peer.example/feed\"\n      - url: \"https://peer.example/feed\"\n",
        );
        ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("duplicate feed source");
    }

    #[test]
    fn cordis_plugins_are_validated() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  cordis:\n    - name: demo\n      entry: plugin.mjs\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("load");
        assert_eq!(loaded.config.plugins.cordis.len(), 1);
        assert!(loaded.config.plugins.cordis[0].enabled);

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  cordis:\n    - name: demo\n      entry: a.mjs\n    - name: demo\n      entry: b.mjs\n",
        );
        let error = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("duplicate names");
        assert!(error.to_string().contains("duplicate"), "{error}");

        write(
            &dir.path().join("config.yaml"),
            "plugins:\n  cordis:\n    - name: demo\n      entry: \"\"\n",
        );
        let error = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect_err("empty entry");
        assert!(error.to_string().contains("empty entry"), "{error}");
    }

    #[test]
    fn schema_has_properties() {
        let schema = json_schema();
        assert!(schema.get("properties").is_some(), "{schema}");
        assert!(schema["properties"].get("model").is_some(), "{schema}");
    }

    #[test]
    fn bundle_versions_are_checked() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path();
        write(
            &home.join("bundles/core/config.yaml"),
            "bundle_version: 1.2.0\n",
        );
        write(
            &home.join("bundles/base/config.yaml"),
            "requires: [core@^1.0]\n",
        );
        write(
            &home.join("profiles/work/profile.yaml"),
            "bundles: [base]\n",
        );
        ConfigLoader::new(home, "work").load().expect("compatible");
        write(
            &home.join("bundles/base/config.yaml"),
            "requires: [core@^2.0]\n",
        );
        let error = ConfigLoader::new(home, "work")
            .load()
            .expect_err("incompatible")
            .to_string();
        assert!(error.contains("does not satisfy"), "{error}");
    }

    #[test]
    fn bundle_patches_apply_before_the_profile() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path();
        write(
            &home.join("bundles/base/config.yaml"),
            "patches: [override.yaml]\nmodel:\n  name: bundle-model\n",
        );
        write(
            &home.join("bundles/base/override.yaml"),
            "model:\n  name: bundle-patched\n",
        );
        write(
            &home.join("profiles/work/profile.yaml"),
            "bundles: [base]\n",
        );
        let loaded = ConfigLoader::new(home, "work").load().expect("load");
        assert_eq!(loaded.config.model.name, "bundle-patched");
        assert!(
            loaded
                .sources
                .iter()
                .any(|source| source.layer == "bundle-patch:base:0")
        );

        write(
            &home.join("profiles/work/profile.yaml"),
            "bundles: [base]\nmodel:\n  name: profile-model\n",
        );
        let loaded = ConfigLoader::new(home, "work").load().expect("load");
        assert_eq!(loaded.config.model.name, "profile-model");
    }

    #[test]
    fn profile_patches_apply_after_the_user_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path();
        write(&home.join("config.yaml"), "model:\n  name: user-model\n");
        write(
            &home.join("profiles/work/profile.yaml"),
            "patches: [override.yaml]\nmodel:\n  name: profile-model\n",
        );
        write(
            &home.join("profiles/work/override.yaml"),
            "model:\n  name: patched-model\n",
        );
        let loaded = ConfigLoader::new(home, "work").load().expect("load");
        assert_eq!(loaded.config.model.name, "patched-model");
        assert!(
            loaded
                .sources
                .iter()
                .any(|source| source.layer == "profile-patch:0")
        );
    }

    #[test]
    fn bundle_dependencies_apply_in_order_and_detect_cycles() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path();
        write(
            &home.join("bundles/base/config.yaml"),
            "requires: [core]\nui:\n  language: en\n",
        );
        write(
            &home.join("bundles/core/config.yaml"),
            "session:\n  auto_title: false\n",
        );
        write(
            &home.join("profiles/work/profile.yaml"),
            "bundles: [base]\nmodel:\n  name: profile-model\n",
        );
        let loaded = ConfigLoader::new(home, "work").load().expect("load");
        assert_eq!(loaded.config.model.name, "profile-model");
        assert_eq!(loaded.config.ui.language, "en");
        assert!(!loaded.config.session.auto_title);
        let layers: Vec<_> = loaded
            .sources
            .iter()
            .map(|source| source.layer.as_str())
            .collect();
        let core = layers
            .iter()
            .position(|layer| *layer == "bundle:core")
            .expect("core");
        let base = layers
            .iter()
            .position(|layer| *layer == "bundle:base")
            .expect("base");
        assert!(core < base);

        write(&home.join("bundles/base/config.yaml"), "requires: [core]\n");
        write(&home.join("bundles/core/config.yaml"), "requires: [base]\n");
        assert!(
            ConfigLoader::new(home, "work")
                .load()
                .expect_err("cycle")
                .to_string()
                .contains("cycle")
        );
    }

    #[test]
    fn profile_bundles_apply_before_the_profile() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path();
        write(
            &home.join("bundles/base/config.yaml"),
            "model:\n  name: bundle-model\nui:\n  language: en\n",
        );
        write(
            &home.join("profiles/work/profile.yaml"),
            "bundles: [base]\nmodel:\n  name: profile-model\n",
        );
        let loaded = ConfigLoader::new(home, "work").load().expect("load");
        assert_eq!(loaded.config.model.name, "profile-model");
        assert_eq!(loaded.config.ui.language, "en");
        assert!(
            loaded
                .sources
                .iter()
                .any(|source| source.layer == "bundle:base")
        );
    }

    #[test]
    fn web_fetch_cap_is_optional_and_validated() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("config.yaml"),
            "tools:\n  web_fetch_max_chars: 60000\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "default")
            .load()
            .expect("load");
        assert_eq!(loaded.config.tools.web_fetch_max_chars, Some(60_000));

        write(
            &dir.path().join("config.yaml"),
            "tools:\n  web_fetch_max_chars: 100\n",
        );
        assert!(ConfigLoader::new(dir.path(), "default").load().is_err());
    }
}
