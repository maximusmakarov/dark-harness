use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use crate::provider_router;
use clap::Args;
use dshr_agent::PermissionMode;
use dshr_config::{Config, ConfigLoader};
use dshr_core::{DshrError, Result};
use dshr_llm::LlmProvider;
use dshr_prompt::PromptContext;
use dshr_sandbox::{NetworkMode as SandboxNetwork, Sandbox, SandboxMode};
use dshr_server::{QualityOverrides, ServerConfig};
use dshr_session_jsonl::SessionStore;
use dshr_skills::SkillRegistry;
use dshr_tools::{BashTool, ToolRegistry};

/// A single turn gets a bounded tool budget so an inconclusive exploratory
/// chain cannot keep issuing model requests for minutes. `--max-steps` and
/// `agent.max_steps` still override this value.
const DEFAULT_SERVE_MAX_STEPS: usize = 32;

#[derive(Debug, Args)]
pub struct ServeArgs {
    /// Bind address
    #[arg(long, default_value = "127.0.0.1")]
    pub bind: String,

    /// Port (0 selects a free port)
    #[arg(long, default_value_t = 0)]
    pub port: u16,

    /// Bearer token; generated when omitted
    #[arg(long, env = "DSHR_API_TOKEN")]
    pub token: Option<String>,

    /// Provider route override
    #[arg(long)]
    pub provider: Option<String>,

    /// Model override
    #[arg(long)]
    pub model: Option<String>,

    /// Replay a cassette instead of calling a provider
    #[arg(long, value_name = "FILE")]
    pub cassette: Option<PathBuf>,

    /// Allow shell and out-of-workspace writes without approval
    #[arg(long)]
    pub danger: bool,

    /// Start in read-only mode: tools may inspect files, but writes and shell are denied
    #[arg(long, conflicts_with = "danger")]
    pub read_only: bool,

    /// Disable built-in tools
    #[arg(long)]
    pub no_tools: bool,

    /// Maximum model requests per turn (default: agent.max_steps or 32)
    #[arg(long)]
    pub max_steps: Option<usize>,

    /// Maximum output tokens per request (default: agent.max_tokens or 4096)
    #[arg(long)]
    pub max_tokens: Option<u32>,

    /// Requests per minute per bearer token (0 disables)
    #[arg(long, env = "DSHR_RATE_LIMIT", default_value_t = 0)]
    pub rate_limit: u32,

    /// Disable Cordis plugin hot reload (entry and config watching)
    #[arg(long)]
    pub no_watch_plugins: bool,

    /// Allow plugin host routes (C1) when binding a non-loopback address
    #[arg(long)]
    pub allow_lan_plugin_routes: bool,

    /// Allow eval/new Function in plugin host frames (weakens only the frame CSP)
    #[arg(long)]
    pub allow_unsafe_eval: bool,
}

pub async fn execute(loader: &ConfigLoader, args: &ServeArgs) -> Result<u8> {
    let config = loader.load()?.config;
    if args.danger {
        eprintln!(
            "dshr: warning: --danger enables full access: tools run outside the platform sandbox and shell approvals are auto-approved"
        );
        dshr_server::security_audit::record_cli_full_access(loader.home(), "serve");
    }
    let limits = crate::agent_limits::resolve(
        &config,
        args.max_steps,
        args.max_tokens,
        DEFAULT_SERVE_MAX_STEPS,
    );
    if args.allow_unsafe_eval {
        eprintln!(
            "dshr: warning: --allow-unsafe-eval weakens plugin-frame CSP (script-src 'unsafe-eval'); the shell stays strict"
        );
    }
    let provider = build_provider(args, &config, loader.home(), limits.max_tokens)?;
    let session_dir = config
        .session
        .dir
        .clone()
        .ok_or_else(|| DshrError::config("session.dir is not resolved"))?;
    let store = Arc::new(SessionStore::new(session_dir));
    let cwd = std::env::current_dir().map_err(DshrError::Io)?;
    let cwd_string = cwd.display().to_string();

    let mut tools = if args.no_tools {
        ToolRegistry::new()
    } else {
        ToolRegistry::with_builtin()
    };
    tools.set_web_fetch_max_chars(config.tools.web_fetch_max_chars);
    let skills = Arc::new(SkillRegistry::discover(&[
        loader.home().join("skills"),
        cwd.join(".dshr/skills"),
    ]));
    // Plugin-provided skills (ADR-050) only exist when this process will host
    // sidecars, so the source is attached before the serving table is filtered
    // and bound to the supervisor once it is created.
    let skill_source = Arc::new(dshr_server::SidecarSkills::new());
    if !crate::runtime_flags::safe_mode() {
        skills.attach_source(Arc::clone(&skill_source) as Arc<dyn dshr_skills::ExternalSkills>);
    }
    if !skills.is_empty() {
        tools.register_arc(Arc::new(skills.tool()));
    }
    crate::mcp_setup::register(&mut tools, &config, Some(Arc::clone(&provider))).await;
    dshr_office::register_tools(&mut tools);
    dshr_browser::register_tools(&mut tools, Arc::new(dshr_browser::BrowserManager::new()));
    let wasm = crate::wasm_setup::manager(
        tools.clone(),
        loader.home(),
        std::path::Path::new(&cwd),
        &config.plugins,
    )?;
    wasm.sync().await;
    wasm.spawn_watch(std::time::Duration::from_secs(2));
    crate::lsp_setup::register(&mut tools, &config, cwd.clone());
    let sandbox = Arc::new(Sandbox::platform(config.sandbox.build_policy(
        if args.danger {
            SandboxMode::DangerFull
        } else {
            SandboxMode::WorkspaceWrite
        },
        cwd.clone(),
        SandboxNetwork::Deny,
    )));
    tools.register(BashTool::new(Some(Arc::clone(&sandbox))));
    let jobs = Arc::new(dshr_jobs::JobManager::with_state(
        Some(sandbox),
        loader.home().join("jobs"),
    ));
    dshr_jobs::register_tools(&mut tools, Arc::clone(&jobs));

    // Plugin tools are registered after the serving registry is filtered, so
    // the supervisor must apply the same allow/deny lists itself.
    let serving = Arc::new(tools.filtered(&config.tools.allowed, &config.tools.denied));
    let manager = if crate::runtime_flags::safe_mode() {
        None
    } else {
        let manager = dshr_cordis::CordisManager::new(
            Arc::clone(&serving),
            loader.home().to_path_buf(),
            cwd.clone(),
            dshr_cordis::manager::ToolFilter {
                allowed: config.tools.allowed.clone(),
                denied: config.tools.denied.clone(),
            },
        );
        manager.sync(crate::cordis_setup::specs(&config)).await;
        // Skill candidates follow the live plugin set: pull once after the
        // initial sync and again on every supervisor event (ADR-050).
        skill_source.attach(Arc::clone(&manager));
        dshr_server::refresh_plugin_skills(&manager, &skills).await;
        let events_skills = Arc::clone(&skills);
        let events_manager = Arc::clone(&manager);
        tokio::spawn(async move {
            let mut events = events_manager.subscribe();
            while events.recv().await.is_ok() {
                while events.try_recv().is_ok() {}
                dshr_server::refresh_plugin_skills(&events_manager, &events_skills).await;
            }
        });
        if !args.no_watch_plugins {
            let watch_loader = loader.clone();
            let refresh = Arc::new(move || {
                watch_loader
                    .load()
                    .map(|loaded| crate::cordis_setup::specs(&loaded.config))
                    .map_err(|error| error.to_string())
            });
            let _watch = manager.spawn_watch(dshr_cordis::WatchOptions {
                interval: std::time::Duration::from_millis(750),
                config_files: vec![loader.profile_path(), loader.user_path()],
                refresh: Some(refresh),
            });
        }
        Some(manager)
    };
    let system_prompt = build_system_prompt(
        loader.home(),
        &cwd_string,
        provider.name(),
        provider.model(),
        &serving,
        &skills,
    );
    let token = args
        .token
        .clone()
        .or_else(|| std::env::var("DSHR_API_TOKEN").ok())
        .unwrap_or_else(|| {
            format!(
                "{}{}",
                uuid::Uuid::new_v4().simple(),
                uuid::Uuid::new_v4().simple()
            )
        });
    let bind: SocketAddr = format!("{}:{}", args.bind, args.port)
        .parse()
        .map_err(|error| DshrError::invalid_input(format!("invalid bind address: {error}")))?;

    let reloader = build_reloader(loader, args);
    dshr_server::serve_with_quality(
        ServerConfig {
            bind,
            token,
            workspace: cwd,
            mode: if args.danger {
                PermissionMode::DangerFull
            } else if args.read_only {
                PermissionMode::ReadOnly
            } else {
                PermissionMode::WorkspaceWrite
            },
            system_prompt,
            max_steps: args.max_steps.unwrap_or(DEFAULT_SERVE_MAX_STEPS).max(1),
            max_tokens: args.max_tokens.unwrap_or(4096).max(1),
            output_limit: config.tools.output_limit_chars,
            rate_limit_per_min: args.rate_limit,
            auto_title: config.session.auto_title,
            home: loader.home().to_path_buf(),
            profile: config.profile.clone(),
            cordis_plugins: config
                .plugins
                .cordis
                .iter()
                .map(|plugin| (plugin.name.clone(), plugin.enabled))
                .collect(),
            plugins: manager,
            allow_plugin_routes_lan: args.allow_lan_plugin_routes,
            allow_unsafe_eval: args.allow_unsafe_eval,
            internal_token: None,
            wasm: Some(wasm),
            language: config.ui.language.clone(),
            sandbox: config.sandbox.clone(),
        },
        provider,
        reloader,
        serving,
        store,
        Some(jobs),
        QualityOverrides {
            max_steps: args.max_steps,
            max_tokens: args.max_tokens,
        },
    )
    .await
    .map_err(DshrError::config)?;
    Ok(0)
}

/// Builds the live-reload closure the server calls after a Models write or an
/// external file edit.
///
/// The stored `config.yaml` route wins; `--provider`/`--model` are only the
/// fallback for a configuration that names neither. Cassette replay has no
/// settings to rebuild, so it gets no reloader.
fn build_reloader(loader: &ConfigLoader, args: &ServeArgs) -> Option<dshr_server::Reloader> {
    if args.cassette.is_some() {
        return None;
    }
    let loader = loader.clone();
    let provider_flag = args.provider.clone();
    let model_flag = args.model.clone();
    let max_tokens_flag = args.max_tokens;
    Some(Arc::new(move || {
        let loaded = loader.load().map_err(|error| error.to_string())?;
        let config = loaded.config;
        let max_tokens = max_tokens_flag
            .or(config.agent.max_tokens)
            .unwrap_or(4096)
            .max(1);
        // `loader.load()` always names a provider/model because it merges the
        // defaults. The flags are the fallback for a configuration whose user
        // layer names neither, so compare against the raw user document:
        // otherwise `serve --provider ... --model ...` would be dropped on the
        // first live reload.
        let user = dshr_config::read_user_config(loader.home());
        let user_provider = user["model"]["provider"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let user_model = user["model"]["name"]
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let provider = user_provider.or_else(|| provider_flag.clone());
        let model = user_model.or_else(|| model_flag.clone());
        let request = provider_router::Request {
            cassette: None,
            provider: provider.as_deref(),
            model: model.as_deref(),
            max_tokens: Some(max_tokens),
        };
        // A missing credential yields the unconfigured placeholder instead of
        // an error: saving or deleting a key switches the running server
        // between configured and unconfigured without a restart.
        provider_router::build_or_unconfigured(&request, &config, loader.home())
            .map_err(|error| error.to_string())
    }))
}

fn build_provider(
    args: &ServeArgs,
    config: &Config,
    home: &std::path::Path,
    max_tokens: u32,
) -> Result<Arc<dyn LlmProvider>> {
    // `serve` starts on a clean home: no credential means the placeholder
    // adapter, not a startup failure. The settings API can then save a key and
    // the reloader swaps in the real provider.
    provider_router::build_or_unconfigured(
        &provider_router::Request {
            cassette: args.cassette.as_deref(),
            provider: args.provider.as_deref(),
            model: args.model.as_deref(),
            max_tokens: Some(max_tokens),
        },
        config,
        home,
    )
}

fn build_system_prompt(
    home: &std::path::Path,
    cwd: &str,
    provider: &str,
    model: &str,
    tools: &ToolRegistry,
    skills: &SkillRegistry,
) -> String {
    let today = dshr_session::now_rfc3339();
    dshr_prompt::build(&PromptContext {
        cwd: PathBuf::from(cwd),
        home: home.to_path_buf(),
        provider: provider.to_owned(),
        model: model.to_owned(),
        date: today.get(..10).unwrap_or(&today).to_owned(),
        tools: tools.names(),
        skills: skills.catalog(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(cassette: Option<PathBuf>) -> ServeArgs {
        ServeArgs {
            bind: "127.0.0.1".into(),
            port: 0,
            token: None,
            provider: Some("openai".into()),
            model: Some("flag-model".into()),
            cassette,
            danger: false,
            read_only: false,
            no_tools: true,
            max_steps: Some(2),
            max_tokens: Some(64),
            rate_limit: 0,
            no_watch_plugins: true,
            allow_lan_plugin_routes: false,
            allow_unsafe_eval: false,
        }
    }

    #[test]
    fn the_reloader_rebuilds_from_the_stored_route_not_the_flags() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            "version: 1\nmodel:\n  provider: deepseek-official\n  name: first-model\n",
        )
        .expect("config");
        std::fs::write(
            dir.path().join("credentials.json"),
            r#"{"version":1,"revision":1,"values":{"DEEPSEEK_API_KEY":"sk-test"}}"#,
        )
        .expect("credentials");
        let loader = ConfigLoader::new(dir.path(), "default");
        let reloader = build_reloader(&loader, &args(None)).expect("reloader");

        let provider = reloader().expect("first reload");
        assert_eq!(provider.model(), "first-model");

        // The stored selection wins over `--provider/--model`; a later write
        // is what changes the rebuilt adapter.
        std::fs::write(
            dir.path().join("config.yaml"),
            "version: 1\nmodel:\n  provider: deepseek-official\n  name: second-model\n",
        )
        .expect("config");
        let provider = reloader().expect("second reload");
        assert_eq!(provider.model(), "second-model");
    }

    #[test]
    fn cassette_replay_has_no_settings_reloader() {
        let dir = tempfile::tempdir().expect("tempdir");
        let loader = ConfigLoader::new(dir.path(), "default");
        assert!(build_reloader(&loader, &args(Some(dir.path().join("tape.json")))).is_none());
    }
}
