//! `dshr doctor`: honest local readiness plus an explicit live check.
//!
//! Offline (the default) the command only reads local state: the config
//! layers, the provider profile, credential *sources* (never values), the
//! sandbox backend, statically configured plugins and the desktop updater
//! state. `ready` then means "a valid config, a resolvable credential and an
//! available sandbox backend"; the credential itself is not exercised, so
//! `validated` is `false`.
//!
//! `dshr doctor --check` is the explicit live mode accepted as D-7: it makes
//! one bounded model request through the normal provider resolution and
//! reports typed `auth`/`network`/`model` checks, sets `validated: true`, and
//! decides `ready` and the exit code from the live result. `status` stays
//! `ok`/`error` (configuration validity) in both modes and the offline exit
//! code stays 0 for `status: ok` / 1 for `status: error`, so existing scripts
//! keep working. Live mode adds exit code 2 for "needs attention" (missing
//! credential, rejected credential, unreachable network, unusable model or
//! unavailable sandbox) and 1 for configuration errors.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::path::Path;
use std::time::Duration;

use clap::Args;
use dshr_config::{Config, ConfigLoader, CredentialsDocument, ModelsDocument, Protocol};
use dshr_core::Result;
use dshr_i18n::{Lang, current};
use dshr_llm::{LlmError, Message, Request as LlmRequest};
use dshr_sandbox::{Sandbox, SandboxMode, SandboxPolicy};
use futures_util::StreamExt;
use serde::Serialize;
use tokio_util::sync::CancellationToken;

/// Upper bound for the live probe; the request is cancelled when it expires.
const DEFAULT_CHECK_TIMEOUT_MS: u64 = 10_000;
const MIN_CHECK_TIMEOUT_MS: u64 = 100;
const MAX_CHECK_TIMEOUT_MS: u64 = 60_000;

/// Credential references the doctor always reports (presence only).
const CANONICAL_REFERENCES: [&str; 4] = [
    "DSH_DEEPSEEK_TOKEN",
    "DEEPSEEK_API_KEY",
    "OPENAI_API_KEY",
    "ROUTERAI_API_KEY",
];

#[derive(Debug, Args)]
pub struct DoctorArgs {
    /// Emit machine-readable JSON
    #[arg(long)]
    pub json: bool,
    /// Run explicit live checks (auth, network, model) through the configured provider
    #[arg(long)]
    pub check: bool,
    /// Report access as if the command were started with `--danger` (does not run tools)
    #[arg(long)]
    pub danger: bool,
    /// Report access as if `serve --allow-unsafe-eval` were running (does not run tools)
    #[arg(long)]
    pub allow_unsafe_eval: bool,
}

/// One fact that keeps the install from being ready, with a next action.
#[derive(Debug, Clone, Serialize)]
struct Issue {
    code: &'static str,
    severity: &'static str,
    message: String,
    action: Option<&'static str>,
}

/// One live check. `kind` is `auth`, `network` or `model`; `status` is `ok`,
/// `failed` or `skipped`.
#[derive(Debug, Clone, Serialize)]
struct Check {
    kind: &'static str,
    status: &'static str,
    code: Option<&'static str>,
    detail: Option<String>,
    action: Option<&'static str>,
}

/// Which credential the active provider uses, without the value.
#[derive(Debug, Clone, Serialize)]
struct ActiveCredential {
    route: String,
    reference: String,
    present: bool,
    /// API vocabulary: `env` or `config`.
    source: Option<&'static str>,
    /// Where it was found: `env`, `desktop.env` or `credentials.json`.
    origin: Option<&'static str>,
}

/// Presence of one reference in every source, never the value itself.
#[derive(Debug, Clone, Serialize)]
struct CredentialSourceReport {
    present: bool,
    source: Option<&'static str>,
    origin: Option<&'static str>,
    env: bool,
    desktop_env: bool,
    credentials_json: bool,
}

#[derive(Debug, Serialize)]
struct Credentials {
    dsh_deepseek_token: bool,
    deepseek_api_key: bool,
    openai_api_key: bool,
    routerai_api_key: bool,
    active: ActiveCredential,
    sources: BTreeMap<String, CredentialSourceReport>,
}

/// Structured sandbox state; `sandbox` keeps the historical one-line string.
#[derive(Debug, Clone, Serialize)]
struct SandboxInfo {
    backend: String,
    available: bool,
    network_allow_supported: bool,
    network: &'static str,
    policy: &'static str,
}

#[derive(Debug, Clone, Serialize)]
struct PluginEntry {
    kind: &'static str,
    name: String,
    enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

/// Static plugin inventory read from config/docs; nothing is started.
#[derive(Debug, Serialize)]
struct PluginsReport {
    #[serde(rename = "static")]
    static_inventory: bool,
    total: usize,
    enabled: usize,
    items: Vec<PluginEntry>,
}

/// Static desktop updater state; no update check is performed here.
#[derive(Debug, Serialize)]
struct UpdatesReport {
    #[serde(rename = "static")]
    static_state: bool,
    state_found: bool,
    channel: String,
    phase: String,
    version: Option<String>,
    error_kind: Option<String>,
    updated_at: Option<String>,
}

/// One active dangerous mode the surfaces must keep visible.
#[derive(Debug, Clone, Serialize)]
struct Banner {
    code: &'static str,
    severity: &'static str,
    detail: String,
}

/// Effective access posture: the mode a runner would use plus every dangerous
/// opt-out visible in the merged config. `mode` is `danger_full` only when
/// `doctor --danger` asks for the same posture as `serve/run/tui --danger`;
/// doctor never starts tools or a sandbox.
#[derive(Debug, Serialize)]
struct AccessReport {
    mode: &'static str,
    full_access: bool,
    unsafe_eval: bool,
    read_scope: &'static str,
    unrestricted_reads: bool,
    unconfined_sandbox: Vec<String>,
    native_addons: Vec<String>,
    insecure_market_indexes: bool,
    banners: Vec<Banner>,
}

#[derive(Debug, Serialize)]
struct Report {
    version: &'static str,
    os: &'static str,
    arch: &'static str,
    home: String,
    home_exists: bool,
    config_path: String,
    config_found: bool,
    profile: String,
    profile_path: String,
    profile_found: bool,
    provider: String,
    model: String,
    credentials: Credentials,
    sandbox: String,
    status: &'static str,
    error: Option<String>,
    ready: bool,
    configured: bool,
    validated: bool,
    issues: Vec<Issue>,
    checks: Vec<Check>,
    sandbox_info: SandboxInfo,
    /// ACL journal state (`sandbox.acl`): active/stale runs, hardened paths.
    sandbox_acl: crate::sandbox_acl::AclStatus,
    access: AccessReport,
    plugins: PluginsReport,
    updates: UpdatesReport,
}

/// Result of the single live provider probe, already classified.
enum ProbeOutcome {
    Ok,
    AuthRejected(u16),
    NetworkUnreachable(String),
    ModelFailed { detail: String },
    MissingCredentials,
    Config(String),
}

pub fn run(loader: &ConfigLoader, args: &DoctorArgs) -> Result<u8> {
    let home = loader.home().to_path_buf();
    let loaded = loader.load();
    let config = loaded.as_ref().ok().map(|loaded| &loaded.config);
    let config_error = loaded.as_ref().err().map(std::string::ToString::to_string);

    let models_document = ModelsDocument::load(&home);
    let resolved = match (config, models_document.as_ref()) {
        (Some(config), Ok(document)) => {
            document.resolve(&config.model.provider, config.model.base_url.as_deref())
        }
        _ => None,
    };
    let route = config.map_or("unknown", |config| config.model.provider.as_str());
    let primary_reference = resolved
        .as_ref()
        .and_then(|resolved| resolved.api_key_env.clone())
        .unwrap_or_else(|| default_key_reference(route).to_owned());
    let protocol = resolved.as_ref().map(|resolved| resolved.protocol);
    let candidates = credential_candidates(&primary_reference, protocol, route);

    let mut models_error = None;
    if config_error.is_none() {
        if let Err(error) = &models_document {
            models_error = Some(error.to_string());
        } else if config.is_some() && resolved.is_none() {
            models_error = Some(format!(
                "unknown provider route '{route}'; add it in Settings -> Models or use deepseek or openai-compatible"
            ));
        }
    }

    let credentials = credentials_report(
        &home,
        &models_document,
        route,
        &primary_reference,
        &candidates,
    );
    let sandbox_info = sandbox_info();
    let sandbox = sandbox_summary(&sandbox_info);
    let sandbox_acl = crate::sandbox_acl::status(&crate::sandbox_acl::resolve_root(Some(&home)));
    let access = access_report(config, args);
    let plugins = plugins_report(config, &home);
    let updates = updates_report(&home);

    let mut issues = Vec::new();
    if let Some(error) = &config_error {
        issues.push(Issue {
            code: "config_error",
            severity: "error",
            message: error.clone(),
            action: Some("fix config.yaml"),
        });
    }
    if let Some(error) = &models_error {
        issues.push(Issue {
            code: "models_error",
            severity: "error",
            message: error.clone(),
            action: Some("fix models.yaml or select a known provider in Settings -> Models"),
        });
    }
    if !credentials.active.present {
        issues.push(Issue {
            code: "credential_missing",
            severity: "error",
            message: format!(
                "no credential found for {} (checked env, desktop.env and credentials.json)",
                credentials.active.reference
            ),
            action: Some("set the variable in the environment or save a key in Settings -> Models"),
        });
    }
    if !sandbox_info.available {
        issues.push(Issue {
            code: "sandbox_unavailable",
            severity: "error",
            message: format!(
                "sandbox backend '{}' is unavailable on this host",
                sandbox_info.backend
            ),
            action: Some("see docs/LIMITATIONS and the sandbox documentation for this platform"),
        });
    }

    if sandbox_acl.health == "stale" {
        issues.push(Issue {
            code: "sandbox_acl_stale",
            severity: "warning",
            message: format!(
                "Windows sandbox ACL state needs repair: {} stale run(s), {} hardened path(s), {} orphan ACE path(s), {} unreadable state file(s)",
                sandbox_acl.stale_runs,
                sandbox_acl.hardened_paths.len(),
                sandbox_acl.orphan_ace_paths.len(),
                sandbox_acl.errors.len()
            ),
            action: Some("run `dshr sandbox repair` (add --dry-run to preview)"),
        });
    }

    let mut status: &'static str = if config_error.is_some() || models_error.is_some() {
        "error"
    } else {
        "ok"
    };
    let mut error = config_error.clone().or(models_error.clone());
    let configured = status == "ok" && credentials.active.present;
    let mut checks = Vec::new();

    if args.check {
        if status == "error" {
            checks = skipped_checks("config_error", "live checks need a valid configuration");
        } else if !credentials.active.present {
            checks = skipped_checks("credential_missing", "live checks need a credential");
        } else if let Some(config) = config {
            match live_probe(config, &home) {
                ProbeOutcome::Ok => checks = ok_checks(),
                ProbeOutcome::AuthRejected(code) => {
                    checks = auth_rejected_checks(code);
                    issues.push(Issue {
                        code: "auth_rejected",
                        severity: "error",
                        message: format!("the endpoint rejected the credential (HTTP {code})"),
                        action: Some("replace the API key or sign in again"),
                    });
                }
                ProbeOutcome::NetworkUnreachable(detail) => {
                    checks = network_unreachable_checks(&detail);
                    issues.push(Issue {
                        code: "network_unreachable",
                        severity: "error",
                        message: detail,
                        action: Some("check the network connection and the provider base URL"),
                    });
                }
                ProbeOutcome::ModelFailed { detail } => {
                    checks = model_failed_checks(&detail);
                    issues.push(Issue {
                        code: "model_unavailable",
                        severity: "error",
                        message: detail,
                        action: Some(
                            "check the model id and provider profile in Settings -> Models",
                        ),
                    });
                }
                ProbeOutcome::MissingCredentials => {
                    checks = skipped_checks("credential_missing", "live checks need a credential");
                }
                ProbeOutcome::Config(message) => {
                    status = "error";
                    error = Some(message.clone());
                    checks =
                        skipped_checks("config_error", "live checks need a valid configuration");
                    issues.push(Issue {
                        code: "config_error",
                        severity: "error",
                        message,
                        action: Some(
                            "fix the provider configuration in config.yaml or models.yaml",
                        ),
                    });
                }
            }
        }
    }

    let live_ok =
        !args.check || (checks.len() == 3 && checks.iter().all(|check| check.status == "ok"));
    let ready = configured && sandbox_info.available && live_ok;
    let validated = args.check;

    let report = Report {
        version: env!("CARGO_PKG_VERSION"),
        os: env::consts::OS,
        arch: env::consts::ARCH,
        home: home.display().to_string(),
        home_exists: home.exists(),
        config_path: loader.user_path().display().to_string(),
        config_found: loader.user_path().exists(),
        profile: loader.profile().to_owned(),
        profile_path: loader.profile_path().display().to_string(),
        profile_found: loader.profile_path().exists(),
        provider: config.map_or_else(|| "unknown".to_owned(), |c| c.model.provider.clone()),
        model: config.map_or_else(|| "unknown".to_owned(), |c| c.model.name.clone()),
        credentials,
        sandbox,
        status,
        error,
        ready,
        configured,
        validated,
        issues,
        checks,
        sandbox_info,
        sandbox_acl,
        access,
        plugins,
        updates,
    };

    if args.json {
        let json = serde_json::to_string_pretty(&report).map_err(|err| {
            dshr_core::DshrError::config(format!("serialize doctor report: {err}"))
        })?;
        println!("{json}");
    } else {
        print_human(&report);
    }

    let code = if report.status == "error" {
        1
    } else if args.check && !report.ready {
        2
    } else {
        0
    };
    Ok(code)
}

fn default_key_reference(route: &str) -> &'static str {
    match route {
        "deepseek" | "deepseek-account" => "DSH_DEEPSEEK_TOKEN",
        "deepseek-official" => "DEEPSEEK_API_KEY",
        "routerai" => "ROUTERAI_API_KEY",
        _ => "OPENAI_API_KEY",
    }
}

/// The reference and the adapter's historical fallbacks, in the same order
/// `provider_router` reads them, so "resolvable" means the same thing.
fn credential_candidates(primary: &str, protocol: Option<Protocol>, route: &str) -> Vec<String> {
    let mut candidates = vec![primary.to_owned()];
    let fallbacks: &[&str] = match protocol {
        Some(Protocol::AnthropicMessages) => &["DEEPSEEK_API_KEY", "DSH_DEEPSEEK_TOKEN"],
        Some(Protocol::OpenAiChat) => &["OPENAI_API_KEY", "ROUTERAI_API_KEY"],
        None => match route {
            "deepseek" | "deepseek-account" | "deepseek-official" => {
                &["DEEPSEEK_API_KEY", "DSH_DEEPSEEK_TOKEN"]
            }
            _ => &["OPENAI_API_KEY", "ROUTERAI_API_KEY"],
        },
    };
    for fallback in fallbacks {
        if !candidates.iter().any(|candidate| candidate == fallback) {
            candidates.push((*fallback).to_owned());
        }
    }
    candidates
}

fn credentials_report(
    home: &Path,
    models_document: &std::result::Result<ModelsDocument, dshr_config::ModelsError>,
    route: &str,
    primary_reference: &str,
    candidates: &[String],
) -> Credentials {
    let desktop_env = dshr_config::credentials::desktop_env(home);
    let stored = CredentialsDocument::load(home).unwrap_or_default();

    let mut references: BTreeSet<String> = CANONICAL_REFERENCES
        .iter()
        .map(|reference| (*reference).to_owned())
        .collect();
    references.insert(primary_reference.to_owned());
    for candidate in candidates {
        references.insert(candidate.clone());
    }
    if let Ok(document) = models_document {
        for profile in document.providers.values() {
            if let Some(reference) = &profile.api_key_env
                && !reference.trim().is_empty()
            {
                references.insert(reference.clone());
            }
        }
    }

    let mut sources = BTreeMap::new();
    for reference in references {
        let env_present = env::var_os(&reference).is_some_and(|value| !value.is_empty());
        let desktop_present = desktop_env
            .get(&reference)
            .is_some_and(|value| !value.trim().is_empty());
        let stored_present = stored
            .values
            .get(&reference)
            .is_some_and(|value| !value.trim().is_empty());
        let resolved = dshr_config::credentials::resolve(home, &reference);
        let source = resolved.as_ref().map(|resolved| resolved.source());
        sources.insert(
            reference,
            CredentialSourceReport {
                present: resolved.is_some(),
                source: source.map(dshr_config::CredentialSource::id),
                origin: source.map(dshr_config::CredentialSource::origin),
                env: env_present,
                desktop_env: desktop_present,
                credentials_json: stored_present,
            },
        );
    }

    let active_reference = candidates
        .iter()
        .find(|candidate| sources.get(*candidate).is_some_and(|report| report.present))
        .cloned()
        .unwrap_or_else(|| primary_reference.to_owned());
    let active_source = sources
        .get(&active_reference)
        .and_then(|report| report.source);
    let active_origin = sources
        .get(&active_reference)
        .and_then(|report| report.origin);
    let present = sources
        .get(&active_reference)
        .is_some_and(|report| report.present);
    let active = ActiveCredential {
        route: route.to_owned(),
        reference: active_reference,
        present,
        source: active_source,
        origin: active_origin,
    };

    let flag = |reference: &str| sources.get(reference).is_some_and(|report| report.present);
    Credentials {
        dsh_deepseek_token: flag("DSH_DEEPSEEK_TOKEN"),
        deepseek_api_key: flag("DEEPSEEK_API_KEY"),
        openai_api_key: flag("OPENAI_API_KEY"),
        routerai_api_key: flag("ROUTERAI_API_KEY"),
        active,
        sources,
    }
}

/// Effective access posture for doctor. The runner flags (`--danger`,
/// `--allow-unsafe-eval`) are mirrored as doctor query flags so a user can see
/// what the server/runner would report in `/v1/health`; dangerous values in
/// the merged config (unrestricted reads, unconfined MCP/Cordis entries,
/// native addons, plain-HTTP market indexes) are always included.
fn access_report(config: Option<&Config>, args: &DoctorArgs) -> AccessReport {
    let full_access = args.danger;
    let unsafe_eval = args.allow_unsafe_eval;
    let mut read_scope = "protected";
    let mut unrestricted_reads = false;
    let mut unconfined_sandbox = Vec::new();
    let mut native_addons = Vec::new();
    let mut insecure_market_indexes = false;
    if let Some(config) = config {
        if !config.sandbox.read_scope.is_protected() {
            read_scope = "unrestricted";
            unrestricted_reads = true;
        }
        for server in &config.mcp.servers {
            if server.enabled && server.sandbox.mode == SandboxMode::DangerFull {
                unconfined_sandbox.push(format!("mcp:{}", server.name));
            }
        }
        for plugin in &config.plugins.cordis {
            if !plugin.enabled {
                continue;
            }
            if plugin.sandbox.mode == SandboxMode::DangerFull {
                unconfined_sandbox.push(format!("cordis:{}", plugin.name));
            }
            if plugin.allow_native_addons {
                native_addons.push(format!("cordis:{}", plugin.name));
            }
        }
        insecure_market_indexes = config.plugins.allow_insecure_market_indexes
            && config
                .plugins
                .market_indexes
                .iter()
                .any(|url| url.trim().starts_with("http://"));
    }

    let mut banners = Vec::new();
    if full_access {
        banners.push(Banner {
            code: "full_access",
            severity: "danger",
            detail: "access mode danger_full: tools run without the platform sandbox and shell approvals are auto-approved".to_owned(),
        });
    }
    if unsafe_eval {
        banners.push(Banner {
            code: "unsafe_eval",
            severity: "warning",
            detail: "allow_unsafe_eval is enabled: plugin frames allow eval/new Function"
                .to_owned(),
        });
    }
    if unrestricted_reads {
        banners.push(Banner {
            code: "unrestricted_reads",
            severity: "warning",
            detail:
                "sandbox.read_scope is unrestricted: secret paths are readable by sandboxed processes"
                    .to_owned(),
        });
    }
    if !unconfined_sandbox.is_empty() {
        banners.push(Banner {
            code: "unconfined_sandbox",
            severity: "warning",
            detail: format!(
                "danger-full-access sandbox configured for: {}",
                unconfined_sandbox.join(", ")
            ),
        });
    }
    if !native_addons.is_empty() {
        banners.push(Banner {
            code: "native_addons",
            severity: "warning",
            detail: format!("native addons allowed for: {}", native_addons.join(", ")),
        });
    }
    if insecure_market_indexes {
        banners.push(Banner {
            code: "insecure_market_indexes",
            severity: "warning",
            detail: "plain-http plugin market indexes are allowed".to_owned(),
        });
    }
    AccessReport {
        mode: if full_access {
            "danger_full"
        } else {
            "workspace_write"
        },
        full_access,
        unsafe_eval,
        read_scope,
        unrestricted_reads,
        unconfined_sandbox,
        native_addons,
        insecure_market_indexes,
        banners,
    }
}

/// Reports the platform sandbox backend instead of a hard-coded value.
///
/// `available` is the same predicate `confine` checks, so "unavailable" here
/// means confined tools would fail closed on this host.
fn sandbox_info() -> SandboxInfo {
    let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(
        env::current_dir().unwrap_or_default(),
    ));
    SandboxInfo {
        backend: sandbox.backend_name().to_owned(),
        available: sandbox.backend_available(),
        network_allow_supported: sandbox.network_allow_supported(),
        network: if sandbox.network_allow_supported() {
            "allow|deny"
        } else {
            "deny-only"
        },
        policy: "workspace-write",
    }
}

/// Historical human/JSON string: `<backend> (network: ...)` or
/// `<backend> (unavailable; network: ...)`.
fn sandbox_summary(info: &SandboxInfo) -> String {
    let network = if info.network_allow_supported {
        "network: allow|deny".to_owned()
    } else {
        "network: deny-only; --network allow is rejected".to_owned()
    };
    if info.available {
        return format!("{} ({network})", info.backend);
    }
    format!("{} (unavailable; {network})", info.backend)
}

fn plugins_report(config: Option<&Config>, home: &Path) -> PluginsReport {
    let mut items = Vec::new();
    if let Some(config) = config {
        for server in &config.mcp.servers {
            items.push(PluginEntry {
                kind: "mcp",
                name: server.name.clone(),
                enabled: server.enabled,
                detail: Some(
                    if server.url.is_some() {
                        "http"
                    } else {
                        "stdio"
                    }
                    .to_owned(),
                ),
            });
        }
        for plugin in &config.plugins.cordis {
            items.push(PluginEntry {
                kind: "cordis",
                name: plugin.name.clone(),
                enabled: plugin.enabled,
                detail: None,
            });
        }
        if let Ok(policy) = dshr_wasm::SignaturePolicy::new(&config.plugins.trusted_keys) {
            let cwd = env::current_dir().unwrap_or_else(|_| home.to_path_buf());
            let dirs = [home.join("plugins"), cwd.join(".dshr/plugins")];
            for plugin in dshr_wasm::discover(&dirs, &policy) {
                let tools = plugin.tools().map_or(0, |tools| tools.len());
                items.push(PluginEntry {
                    kind: "wasm",
                    name: plugin.name().to_owned(),
                    enabled: true,
                    detail: Some(format!("{tools} tool(s)")),
                });
            }
        }
    }
    let enabled = items.iter().filter(|item| item.enabled).count();
    PluginsReport {
        static_inventory: true,
        total: items.len(),
        enabled,
        items,
    }
}

fn updates_report(home: &Path) -> UpdatesReport {
    let channel_file = std::fs::read_to_string(home.join("desktop-update-channel")).ok();
    let state_text = std::fs::read_to_string(home.join("desktop-update-state.json")).ok();
    let state: Option<serde_json::Value> =
        state_text.and_then(|text| serde_json::from_str(&text).ok());
    let state_found = state.is_some();
    let field = |name: &str| -> Option<String> {
        state
            .as_ref()
            .and_then(|value| value.get(name))
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let channel = channel_file
        .as_deref()
        .map(str::trim)
        .filter(|value| *value == "stable" || *value == "beta")
        .map(str::to_owned)
        .or_else(|| field("channel"))
        .unwrap_or_else(|| "stable".to_owned());
    UpdatesReport {
        static_state: true,
        state_found,
        channel,
        phase: field("phase").unwrap_or_else(|| "idle".to_owned()),
        version: field("version"),
        error_kind: field("errorKind"),
        updated_at: field("updatedAt"),
    }
}

fn ok_checks() -> Vec<Check> {
    ["auth", "network", "model"]
        .into_iter()
        .map(|kind| Check {
            kind,
            status: "ok",
            code: None,
            detail: None,
            action: None,
        })
        .collect()
}

fn skipped_checks(code: &'static str, detail: &str) -> Vec<Check> {
    ["auth", "network", "model"]
        .into_iter()
        .map(|kind| Check {
            kind,
            status: "skipped",
            code: Some(code),
            detail: Some(detail.to_owned()),
            action: None,
        })
        .collect()
}

fn auth_rejected_checks(status: u16) -> Vec<Check> {
    vec![
        Check {
            kind: "auth",
            status: "failed",
            code: Some("auth_rejected"),
            detail: Some(format!(
                "the endpoint rejected the credential (HTTP {status})"
            )),
            action: Some("replace the API key or sign in again"),
        },
        Check {
            kind: "network",
            status: "ok",
            code: None,
            detail: Some("the endpoint answered".to_owned()),
            action: None,
        },
        Check {
            kind: "model",
            status: "skipped",
            code: Some("auth_rejected"),
            detail: Some("the model was not tried because authentication failed".to_owned()),
            action: None,
        },
    ]
}

fn network_unreachable_checks(detail: &str) -> Vec<Check> {
    vec![
        Check {
            kind: "auth",
            status: "skipped",
            code: Some("network_unreachable"),
            detail: Some(
                "authentication was not tried because the endpoint is unreachable".to_owned(),
            ),
            action: None,
        },
        Check {
            kind: "network",
            status: "failed",
            code: Some("network_unreachable"),
            detail: Some(detail.to_owned()),
            action: Some("check the network connection and the provider base URL"),
        },
        Check {
            kind: "model",
            status: "skipped",
            code: Some("network_unreachable"),
            detail: Some("the model was not tried because the endpoint is unreachable".to_owned()),
            action: None,
        },
    ]
}

fn model_failed_checks(detail: &str) -> Vec<Check> {
    vec![
        Check {
            kind: "auth",
            status: "ok",
            code: None,
            detail: Some("the endpoint accepted the credential".to_owned()),
            action: None,
        },
        Check {
            kind: "network",
            status: "ok",
            code: None,
            detail: Some("the endpoint answered".to_owned()),
            action: None,
        },
        Check {
            kind: "model",
            status: "failed",
            code: Some("model_unavailable"),
            detail: Some(detail.to_owned()),
            action: Some("check the model id and provider profile in Settings -> Models"),
        },
    ]
}

fn check_timeout() -> Duration {
    let millis = env::var("DSHR_DOCTOR_TIMEOUT_MS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map_or(DEFAULT_CHECK_TIMEOUT_MS, |millis| {
            millis.clamp(MIN_CHECK_TIMEOUT_MS, MAX_CHECK_TIMEOUT_MS)
        });
    Duration::from_millis(millis)
}

/// Runs the async probe on a fresh thread/runtime: `run` is called from the
/// CLI's multi-thread runtime and from sync tests alike.
fn live_probe(config: &Config, home: &Path) -> ProbeOutcome {
    let config = config.clone();
    let home = home.to_path_buf();
    let timeout = check_timeout();
    let handle = std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return ProbeOutcome::NetworkUnreachable("cannot start the check runtime".to_owned());
        };
        runtime.block_on(probe_provider(&config, &home, timeout))
    });
    handle.join().unwrap_or_else(|_| {
        ProbeOutcome::NetworkUnreachable("the live check thread stopped unexpectedly".to_owned())
    })
}

async fn probe_provider(config: &Config, home: &Path, timeout: Duration) -> ProbeOutcome {
    let provider = match crate::provider_router::build(
        &crate::provider_router::Request::default(),
        config,
        home,
    ) {
        Ok(provider) => provider,
        Err(error) => {
            let message = error.to_string();
            if message.to_ascii_lowercase().contains("missing credentials") {
                return ProbeOutcome::MissingCredentials;
            }
            return ProbeOutcome::Config(message);
        }
    };
    let model = provider.model().to_owned();
    let request = LlmRequest {
        model,
        messages: vec![Message::user("Reply with OK.")],
        max_tokens: 1,
        ..LlmRequest::default()
    };
    let cancel = CancellationToken::new();
    let outcome = tokio::time::timeout(timeout, async {
        let mut stream = provider.stream(request, cancel).await?;
        match stream.next().await {
            Some(Ok(_)) => Ok(()),
            Some(Err(error)) => Err(error),
            None => Ok(()),
        }
    })
    .await;
    match outcome {
        Err(_) => {
            ProbeOutcome::NetworkUnreachable(format!("no answer within {} ms", timeout.as_millis()))
        }
        Ok(Ok(())) => ProbeOutcome::Ok,
        Ok(Err(error)) => classify_llm_error(error, provider.model()),
    }
}

/// Maps the provider error onto the typed live checks. HTTP bodies and
/// credential values are never copied into the report.
fn classify_llm_error(error: LlmError, model: &str) -> ProbeOutcome {
    match error {
        LlmError::Http { status, .. } if status == 401 || status == 403 => {
            ProbeOutcome::AuthRejected(status)
        }
        LlmError::Http { status, .. } => ProbeOutcome::ModelFailed {
            detail: format!("the endpoint answered HTTP {status} for model '{model}'"),
        },
        LlmError::Transport(message) => ProbeOutcome::NetworkUnreachable(truncate(&message, 400)),
        LlmError::Protocol(message) => ProbeOutcome::ModelFailed {
            detail: format!(
                "unusable response for model '{model}': {}",
                truncate(&message, 300)
            ),
        },
        LlmError::MissingCredentials(_) => ProbeOutcome::MissingCredentials,
        LlmError::Config(message) => ProbeOutcome::Config(format!("llm: {message}")),
        LlmError::Cancelled => {
            ProbeOutcome::NetworkUnreachable("the live check was cancelled".to_owned())
        }
    }
}

fn truncate(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    let mut out: String = value.chars().take(limit).collect();
    out.push('…');
    out
}

fn print_human(report: &Report) {
    let lang = current();
    println!("dshr doctor");
    println!("  {:<12} {}", lang.doctor_version(), report.version);
    println!(
        "  {:<12} {} {}",
        lang.doctor_platform(),
        report.os,
        report.arch
    );
    println!(
        "  {:<12} {} ({})",
        lang.doctor_home(),
        report.home,
        if report.home_exists {
            lang.present(true)
        } else {
            lang.missing()
        }
    );
    println!(
        "  {:<12} {} ({})",
        lang.doctor_config(),
        report.config_path,
        file_status(lang, report.config_found)
    );
    println!(
        "  {:<12} {}: {} ({})",
        lang.doctor_profile(),
        report.profile,
        report.profile_path,
        file_status(lang, report.profile_found)
    );
    println!(
        "  {:<12} {}/{}",
        lang.doctor_provider(),
        report.provider,
        report.model
    );
    println!(
        "  {:<12} DSH_DEEPSEEK_TOKEN={}, DEEPSEEK_API_KEY={}, OPENAI_API_KEY={}, ROUTERAI_API_KEY={}",
        lang.doctor_credentials(),
        lang.present(report.credentials.dsh_deepseek_token),
        lang.present(report.credentials.deepseek_api_key),
        lang.present(report.credentials.openai_api_key),
        lang.present(report.credentials.routerai_api_key),
    );
    println!(
        "  {:<12} {} ({})",
        "credential",
        report.credentials.active.reference,
        if report.credentials.active.present {
            report.credentials.active.origin.unwrap_or("present")
        } else {
            "missing"
        }
    );
    println!("  {:<12} {}", lang.doctor_sandbox(), report.sandbox);
    println!(
        "  {:<12} {} (active runs: {}, stale runs: {}, hardened paths: {}, orphan ACE paths: {})",
        "sandbox.acl",
        report.sandbox_acl.health,
        report.sandbox_acl.active_runs,
        report.sandbox_acl.stale_runs,
        report.sandbox_acl.hardened_paths.len(),
        report.sandbox_acl.orphan_ace_paths.len()
    );
    for path in &report.sandbox_acl.hardened_paths {
        println!("  {:<12} hardened {}", "sandbox.acl", path);
    }
    for path in &report.sandbox_acl.orphan_ace_paths {
        println!("  {:<12} orphan ACE {}", "sandbox.acl", path);
    }
    for error in &report.sandbox_acl.errors {
        println!("  {:<12} error {}", "sandbox.acl", error);
    }
    println!(
        "  {:<12} {} (read_scope: {})",
        "access", report.access.mode, report.access.read_scope
    );
    for banner in &report.access.banners {
        println!(
            "  {:<12} [{}] {}: {}",
            "banner", banner.severity, banner.code, banner.detail
        );
    }
    println!("  {:<12} {}", "ready", report.ready);
    println!("  {:<12} {}", "configured", report.configured);
    println!("  {:<12} {}", "validated", report.validated);
    if !report.checks.is_empty() {
        for check in &report.checks {
            let mut line = format!("{} {}", check.kind, check.status);
            if let Some(code) = check.code {
                line.push_str(&format!(" [{code}]"));
            }
            if let Some(detail) = &check.detail {
                line.push_str(&format!(": {detail}"));
            }
            println!("  {:<12} {line}", "check");
        }
    }
    for issue in &report.issues {
        let action = issue
            .action
            .map(|action| format!(" — {action}"))
            .unwrap_or_default();
        println!(
            "  {:<12} [{}] {}{action}",
            "issue", issue.code, issue.message
        );
    }
    if let Some(error) = &report.error {
        println!("  {:<12} {error}", lang.error_label());
    }
    println!("{}: {}", lang.doctor_status(), report.status);
}

fn file_status(lang: Lang, exists: bool) -> &'static str {
    if exists { lang.found() } else { lang.missing() }
}
