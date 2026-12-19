#![forbid(unsafe_code)]

mod acp_cmd;
mod agent_limits;
mod cli_i18n;
mod config_cmd;
mod cordis_setup;
mod doctor;
mod dsh_import;
mod lsp_setup;
mod mcp_setup;
mod plugin_cmd;
mod prompt_cmd;
mod provider_router;
mod release_cmd;
mod run_cmd;
mod runtime_cmd;
mod runtime_flags;
mod sandbox_acl;
mod sandbox_cmd;
#[cfg_attr(not(any(target_os = "linux", target_os = "windows")), allow(dead_code))]
mod sandbox_exec;
mod schedule_cmd;
mod serve_cmd;
mod sessions;
mod subagent_runner;
mod telemetry;
mod tui_cmd;
mod wasm_setup;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use dshr_config::ConfigLoader;
use dshr_core::Result;

/// Rust-native agent harness: TUI, headless, and HTTP surfaces over one engine.
#[derive(Debug, Parser)]
#[command(name = "dshr", version, about)]
struct Cli {
    /// Harness home directory (defaults to $DSH_HOME or ~/.dshr)
    #[arg(long, global = true, env = "DSH_HOME", value_name = "DIR")]
    home: Option<PathBuf>,

    /// Profile name
    #[arg(
        long,
        global = true,
        env = "DSH_PROFILE",
        default_value = "default",
        value_name = "NAME"
    )]
    profile: String,

    /// Extra configuration layer applied after the user config (repeatable)
    #[arg(long, global = true, value_name = "FILE")]
    patch: Vec<PathBuf>,

    /// Log level for the default filter (RUST_LOG still wins)
    #[arg(long, global = true, env = "DSH_LOG", value_name = "LEVEL")]
    log_level: Option<String>,

    /// CLI language: en or ru
    #[arg(long, global = true, env = "DSHR_LANG", value_name = "LANG")]
    lang: Option<String>,

    /// Skip external plugins (MCP, Cordis, WASM) for recovery
    #[arg(long, global = true, env = "DSHR_SAFE_MODE")]
    safe_mode: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check the local installation and configuration
    Doctor(doctor::DoctorArgs),
    /// Inspect the resolved configuration
    Config(config_cmd::ConfigArgs),
    /// Send one prompt and print the streamed answer
    Run(run_cmd::RunArgs),
    /// List, show, or export sessions
    Sessions(sessions::SessionsArgs),
    /// Interactive terminal UI
    Tui(tui_cmd::TuiArgs),
    /// Print the assembled system prompt
    Prompt(prompt_cmd::PromptArgs),
    /// Manage MCP plugins
    Plugin(plugin_cmd::PluginArgs),
    /// Sign and verify release artifacts
    Release(release_cmd::ReleaseArgs),
    /// Run the HTTP/SSE server and embedded web UI
    Serve(serve_cmd::ServeArgs),
    /// Manage and run cron schedules
    Schedule(schedule_cmd::ScheduleArgs),
    /// Run the ACP v1 server over stdio
    Acp(acp_cmd::AcpArgs),
    /// Manage dedicated workspaces for the OS sandbox
    Sandbox(sandbox_cmd::SandboxArgs),
    /// Manage pinned runtime packs for plugin sidecars
    Runtime(runtime_cmd::RuntimeArgs),
}

#[tokio::main]
async fn main() -> ExitCode {
    let _ = dotenvy::dotenv();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("__sandbox-exec")) {
        return sandbox_exec::run();
    }
    let requested = cli_i18n::scan_lang();
    let matches = cli_i18n::localize(Cli::command(), requested).get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    runtime_flags::set_safe_mode(cli.safe_mode);
    dshr_i18n::set_current(
        cli.lang
            .as_deref()
            .map(dshr_i18n::Lang::parse)
            .unwrap_or(requested),
    );
    telemetry::init(cli.log_level.as_deref());

    let code = match run(cli).await {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!(
                "{}[{}]: {err}",
                dshr_i18n::current().error_label(),
                err.code()
            );
            ExitCode::from(2)
        }
    };
    telemetry::shutdown();
    code
}

async fn run(cli: Cli) -> Result<u8> {
    let home = ConfigLoader::resolve_home(cli.home)?;
    // The Windows sandbox helper must journal its ACL state under the same
    // home `dshr sandbox repair` and `dshr doctor` inspect (`--home` aware).
    dshr_sandbox::set_sandbox_home(home.clone());
    let loader = ConfigLoader::new(home.clone(), cli.profile).with_patches(cli.patch);
    // Commands that can own long-lived sandboxed helpers (MCP/Cordis
    // sidecars). Their clients are dropped before the command future
    // completes, which kills the helper via kill_on_drop without its
    // `RunGuard::finish` running; reclaim the journaled ACLs right after.
    let owns_sandboxed_helpers = matches!(
        cli.command,
        Command::Run(_)
            | Command::Prompt(_)
            | Command::Tui(_)
            | Command::Serve(_)
            | Command::Acp(_)
            | Command::Schedule(_)
            | Command::Plugin(_)
    );

    let result = match cli.command {
        Command::Doctor(args) => doctor::run(&loader, &args),
        Command::Config(args) => config_cmd::run(&loader, &args),
        Command::Run(args) => run_cmd::execute(&loader, &args).await,
        Command::Sessions(args) => sessions::execute(&loader, &args),
        Command::Tui(args) => tui_cmd::execute(&loader, &args).await,
        Command::Prompt(args) => prompt_cmd::execute(&loader, &args).await,
        Command::Plugin(args) => plugin_cmd::execute(&loader, &args).await,
        Command::Release(args) => release_cmd::execute(&args),
        Command::Serve(args) => serve_cmd::execute(&loader, &args).await,
        Command::Schedule(args) => schedule_cmd::execute(&loader, &args).await,
        Command::Acp(args) => acp_cmd::execute(&loader, &args).await,
        Command::Runtime(args) => runtime_cmd::execute(&loader, &args).await,
        Command::Sandbox(args) => sandbox_cmd::execute(&loader, &args),
    };
    if owns_sandboxed_helpers {
        // After the command future returned, its tool registry (MCP/Cordis
        // clients) is dropped and the helpers are killed. Restore the ACLs
        // they journaled without requiring a manual `dshr sandbox repair`.
        let _ = crate::sandbox_acl::reclaim_after_command(&home);
    }
    result
}
