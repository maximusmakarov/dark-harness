//! Settings endpoints: active model/provider, Brave search, UI defaults and the
//! desktop updater view.
//!
//! These handlers are the only writers of the user layer (`config.yaml`); the
//! shared file helpers live here too, because every other module reads the same
//! document through `read_user_config`.

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use dshr_agent::TurnPreset;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{AppState, authorize, models_api};

/// Provider routes the CLI can build; the settings screen may only pick one.
const PROVIDER_ROUTES: [&str; 6] = [
    "deepseek",
    "deepseek-account",
    "deepseek-official",
    "openai",
    "openai-compatible",
    "routerai",
];

pub(crate) fn read_user_config(home: &std::path::Path) -> Value {
    dshr_config::read_user_config(home)
}

fn write_user_config(home: &std::path::Path, value: &Value) -> std::io::Result<()> {
    dshr_config::write_user_config(home, value)
}

/// File holding the revision of the user config layer written through the
/// Quality/UI API. `config.yaml` itself is schema-checked with
/// `deny_unknown_fields`, so the counter lives next to it.
const CONFIG_REVISION_FILE: &str = "config.revision";

/// Durable intent recorded before `config.yaml` is renamed into place. A
/// crash between the two renames leaves `config.yaml` new and
/// `config.revision` old; the marker lets `read_config_revision` finish the
/// pending bump before any reader or writer is served (TLA
/// `SettingsWrite!ConfigRevisionAtomic`, counterexample
/// `formal/counterexamples/SettingsWriteCrashWindow.cfg`).
const CONFIG_REVISION_PENDING_FILE: &str = "config.revision.pending";

fn config_revision_path(home: &std::path::Path) -> std::path::PathBuf {
    home.join(CONFIG_REVISION_FILE)
}

fn config_revision_pending_path(home: &std::path::Path) -> std::path::PathBuf {
    home.join(CONFIG_REVISION_PENDING_FILE)
}

fn write_revision_file(path: &std::path::Path, revision: u64) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, format!("{revision}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&temporary, path)?;
    Ok(())
}

fn read_stored_revision(home: &std::path::Path) -> u64 {
    std::fs::read_to_string(config_revision_path(home))
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

/// Current revision of the user config layer (0 before the first fenced write).
///
/// If a previous fenced write died after renaming `config.yaml` but before
/// bumping `config.revision`, the pending marker is completed here first, so
/// the new config is never observable under the old revision.
#[must_use]
pub(crate) fn read_config_revision(home: &std::path::Path) -> u64 {
    let stored = read_stored_revision(home);
    let pending_path = config_revision_pending_path(home);
    let Some(pending) = std::fs::read_to_string(&pending_path)
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok())
    else {
        return stored;
    };
    if pending > stored && write_config_revision(home, pending).is_err() {
        // Keep the marker: the next reader retries the recovery.
        return stored;
    }
    let _ = std::fs::remove_file(&pending_path);
    pending.max(stored)
}

fn write_config_revision(home: &std::path::Path, revision: u64) -> std::io::Result<()> {
    write_revision_file(&config_revision_path(home), revision)
}

fn write_pending_revision(home: &std::path::Path, revision: u64) -> std::io::Result<()> {
    write_revision_file(&config_revision_pending_path(home), revision)
}

/// Error reply for the fenced Quality/UI config writes: a stale revision is
/// `409 {error, revision}` so the shell can reload and retry.
pub(crate) struct SettingsError {
    status: StatusCode,
    message: String,
    revision: Option<u64>,
}

impl SettingsError {
    fn conflict(expected: u64, actual: u64) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            message: format!(
                "settings changed elsewhere (expected revision {expected}, stored {actual})"
            ),
            revision: Some(actual),
        }
    }

    fn internal(error: impl std::fmt::Display) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: format!("write user config: {error}"),
            revision: None,
        }
    }
}

impl From<StatusCode> for SettingsError {
    fn from(status: StatusCode) -> Self {
        Self {
            status,
            message: status
                .canonical_reason()
                .unwrap_or("request failed")
                .to_owned(),
            revision: None,
        }
    }
}

impl IntoResponse for SettingsError {
    fn into_response(self) -> Response {
        let mut body = json!({ "error": self.message });
        if let Some(revision) = self.revision {
            body["revision"] = json!(revision);
        }
        (self.status, Json(body)).into_response()
    }
}

/// Writes the user layer under the revision fence and bumps the revision.
///
/// The caller holds `state.settings_lock()`, so the read-modify-write and the
/// bump are serialized inside the server process. A stale `expected` is
/// refused before any file is touched.
fn save_user_config_fenced(
    home: &std::path::Path,
    config: &Value,
    expected: Option<u64>,
) -> Result<u64, SettingsError> {
    let current = read_config_revision(home);
    if let Some(expected) = expected
        && expected != current
    {
        return Err(SettingsError::conflict(expected, current));
    }
    let next = current.saturating_add(1);
    // Write-ahead intent: recovery (`read_config_revision`) completes the bump
    // if the process dies after config.yaml is renamed and before the revision
    // file is.
    write_pending_revision(home, next).map_err(SettingsError::internal)?;
    if let Err(error) = write_user_config(home, config) {
        let _ = std::fs::remove_file(config_revision_pending_path(home));
        return Err(SettingsError::internal(error));
    }
    if let Err(error) = write_config_revision(home, next) {
        // Keep the pending marker: the next reader finishes the bump.
        return Err(SettingsError::internal(error));
    }
    let _ = std::fs::remove_file(config_revision_pending_path(home));
    Ok(next)
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct RevisionQuery {
    #[serde(default)]
    expected_revision: Option<u64>,
}

fn valid_model(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && !value
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
}

fn valid_base_url(value: &str) -> bool {
    value.len() <= 2048
        && (value.starts_with("https://") || value.starts_with("http://"))
        && !value.chars().any(char::is_whitespace)
}

/// Rejects a level the selected model does not declare.
///
/// The profile is the only place that knows which levels a model offers, so a
/// model it does not describe can only be checked against the tool-wide level
/// list. Refusing here means an unsupported level never reaches a restart that
/// would fail to start the server.
fn validate_reasoning_level(
    document: &dshr_config::ModelsDocument,
    provider: &str,
    model: &str,
    level: &str,
) -> Result<(), StatusCode> {
    let Some(entry) = document
        .providers
        .get(provider)
        .and_then(|profile| profile.models.iter().find(|entry| entry.id == model))
    else {
        return if dshr_config::REASONING_LEVELS.contains(&level) {
            Ok(())
        } else {
            Err(StatusCode::BAD_REQUEST)
        };
    };
    entry
        .reasoning_effort_value(Some(level))
        .map(|_| ())
        .map_err(|_| StatusCode::BAD_REQUEST)
}

pub(crate) async fn get_model_config(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let config = read_user_config(&state.config.home);
    let base_url = config["model"]["base_url"].as_str().map(str::to_owned);
    // `provider` is the route persisted in the user layer (editable); the live
    // process may run another one, e.g. the replay provider behind a cassette.
    let configured = config["model"]["provider"].as_str().unwrap_or_default();
    let provider = if PROVIDER_ROUTES.contains(&configured) {
        configured
    } else {
        ""
    };
    // The stored level, not its wire value: `models.yaml` owns the mapping and
    // only `dshr serve` resolves it against the profile.
    let reasoning_effort = config["model"]["reasoning_effort"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned);
    let active = state.provider();
    Ok(Json(json!({
        "provider": provider,
        "active_provider": active.name(),
        "model": active.model(),
        "base_url": base_url,
        "reasoning_effort": reasoning_effort,
        "routes": PROVIDER_ROUTES,
        "note": "credentials are read from the environment; a route, model or key change applies without a restart",
    })))
}

#[derive(Debug, Deserialize)]
pub(crate) struct ModelConfigRequest {
    provider: String,
    model: String,
    #[serde(default)]
    base_url: Option<String>,
    /// Selected reasoning level, or absent/empty for the harness default
    /// (high on DeepSeek, the provider default on models without levels).
    #[serde(default)]
    reasoning_effort: Option<String>,
}

pub(crate) async fn set_model_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ModelConfigRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let document = dshr_config::ModelsDocument::load(&state.config.home)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    // A catalog route is always selectable; a hand-declared one (or any route
    // with a stored profile) is selectable because the runtime can resolve it.
    if (!PROVIDER_ROUTES.contains(&body.provider.as_str())
        && !document.providers.contains_key(&body.provider))
        || !valid_model(&body.model)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    // A non-empty model list is the provider's contract: the active model must
    // be one of its rows, so a removed model cannot be activated by a stale page.
    if let Some(profile) = document.providers.get(&body.provider)
        && !profile.models.is_empty()
        && !profile.models.iter().any(|model| model.id == body.model)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if let Some(url) = body.base_url.as_deref()
        && !url.is_empty()
        && !valid_base_url(url)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let reasoning_effort = body
        .reasoning_effort
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Some(level) = reasoning_effort.as_deref() {
        validate_reasoning_level(&document, &body.provider, &body.model, level)?;
    }
    // Model/UI/Quality edits all live in config.yaml: they must share the
    // process settings lock and the revision fence, otherwise a concurrent
    // model save and quality save lose one field (TLA `SettingsWrite!
    // NoLostUpdate`). The guard is dropped before `apply_settings`, which
    // takes the same lock itself.
    let (revision, config) = {
        let _guard = state.settings_lock().await;
        let mut config = read_user_config(&state.config.home);
        let root = config
            .as_object_mut()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
        let model = root
            .entry("model")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or(StatusCode::BAD_REQUEST)?;
        model.insert("provider".into(), json!(body.provider));
        model.insert("name".into(), json!(body.model));
        match body.base_url.filter(|url| !url.is_empty()) {
            Some(url) => model.insert("base_url".into(), json!(url)),
            None => model.remove("base_url"),
        };
        match reasoning_effort {
            Some(level) => model.insert("reasoning_effort".into(), json!(level)),
            None => model.remove("reasoning_effort"),
        };
        let revision = save_user_config_fenced(&state.config.home, &config, None)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        (revision, config)
    };
    let apply = models_api::apply_settings(&state).await;
    Ok(Json(json!({
        "ok": true,
        "revision": revision,
        // Kept for older clients; live reload means a restart is never needed.
        "restart_required": false,
        "applied": apply.applied,
        "active_provider": apply.active_provider,
        "apply_error": apply.apply_error,
        "apply_error_key": apply.apply_error.as_ref().map(|_| "settings.apply_failed"),
        "apply_error_fallback": apply.apply_error_fallback,
        "provider": config["model"]["provider"],
        "model": config["model"]["name"],
        "reasoning_effort": config["model"]["reasoning_effort"],
    })))
}

/// Brave Search settings for the `web_search` tool. The environment wins over
/// the stored key, exactly like the provider from_env paths.
#[derive(Debug, Deserialize)]
pub(crate) struct SearchConfigRequest {
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    base_url: Option<String>,
}

pub(crate) fn search_settings(home: &std::path::Path) -> (Option<String>, Option<String>) {
    let env_key = std::env::var("BRAVE_SEARCH_API_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let config = read_user_config(home);
    let stored_key = config["search"]["api_key"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned);
    let stored_base = config["search"]["base_url"]
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned);
    (env_key.or(stored_key), stored_base)
}

fn mask_secret(value: &str) -> String {
    if value.is_empty() {
        String::new()
    } else if value.len() <= 8 {
        "•".repeat(value.len())
    } else {
        format!("{}…{}", &value[..4], &value[value.len() - 4..])
    }
}

pub(crate) async fn get_search_config(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let env_configured = std::env::var("BRAVE_SEARCH_API_KEY")
        .ok()
        .is_some_and(|value| !value.trim().is_empty());
    let config = read_user_config(&state.config.home);
    let stored = config["search"]["api_key"].as_str().unwrap_or_default();
    Ok(Json(json!({
        "configured": env_configured || !stored.trim().is_empty(),
        "source": if env_configured { "env" } else if !stored.trim().is_empty() { "config" } else { "" },
        "api_key_masked": mask_secret(stored),
        "base_url": config["search"]["base_url"].as_str().unwrap_or_default(),
        "env_override": env_configured,
    })))
}

pub(crate) async fn set_search_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SearchConfigRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let key = body.api_key.unwrap_or_default().trim().to_owned();
    if key.len() > 512 || key.chars().any(char::is_whitespace) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let base = body.base_url.unwrap_or_default().trim().to_owned();
    if !base.is_empty() && !valid_base_url(&base) {
        return Err(StatusCode::BAD_REQUEST);
    }
    // Same settings lock/fence as UI/Quality/Model writes: the search block is
    // modified as a read-modify-write of the shared config.yaml.
    let revision = {
        let _guard = state.settings_lock().await;
        let mut config = read_user_config(&state.config.home);
        if !config.is_object() {
            config = json!({});
        }
        let search = config
            .as_object_mut()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?
            .entry("search")
            .or_insert_with(|| json!({}));
        let search = search.as_object_mut().ok_or(StatusCode::BAD_REQUEST)?;
        if key.is_empty() {
            search.remove("api_key");
        } else {
            search.insert("api_key".into(), json!(key));
        }
        if base.is_empty() {
            search.remove("base_url");
        } else {
            search.insert("base_url".into(), json!(base));
        }
        save_user_config_fenced(&state.config.home, &config, None)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    };
    let (key, base) = search_settings(&state.config.home);
    state.tools().register(dshr_tools::WebSearchTool::new(
        key,
        base.unwrap_or_else(|| "https://api.search.brave.com/res/v1/web/search".to_owned()),
    ));
    Ok(Json(json!({"ok": true, "revision": revision})))
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct UiConfigRequest {
    language: Option<String>,
    credential_onboarding: Option<bool>,
    default_preset: Option<String>,
    enter_to_send: Option<bool>,
    #[serde(default)]
    expected_revision: Option<u64>,
}

/// Effective `ui.*` values from the merged config (defaults → profile →
/// bundles → user → patches). Shared by `GET /v1/config/ui` and `/v1/health`
/// so both surfaces report the same values, including profile/bundle layers.
pub(crate) struct EffectiveUi {
    pub language: String,
    pub credential_onboarding: bool,
    pub default_preset: String,
    pub enter_to_send: bool,
}

pub(crate) fn effective_ui(state: &AppState) -> EffectiveUi {
    let merged = dshr_config::ConfigLoader::new(&state.config.home, &state.config.profile)
        .load()
        .ok()
        .map(|loaded| loaded.config);
    if let Some(config) = merged {
        return EffectiveUi {
            language: config.ui.language,
            credential_onboarding: config.ui.credential_onboarding,
            default_preset: config.ui.default_preset,
            enter_to_send: config.ui.enter_to_send,
        };
    }
    let user = read_user_config(&state.config.home);
    let ui = &user["ui"];
    EffectiveUi {
        language: ui["language"]
            .as_str()
            .unwrap_or(&state.config.language)
            .to_owned(),
        credential_onboarding: ui["credential_onboarding"].as_bool().unwrap_or(true),
        default_preset: ui["default_preset"].as_str().unwrap_or("coding").to_owned(),
        enter_to_send: ui["enter_to_send"].as_bool().unwrap_or(true),
    }
}

/// The General and Agent-presets sections read `ui.*` from the merged config;
/// the reply mirrors the same defaults the rest of the server applies and
/// carries the revision fence.
pub(crate) async fn get_ui_config(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    // Read config and revision under the same lock as the writers: without it
    // a GET could pair the new config with the old revision (torn snapshot).
    let _guard = state.settings_lock().await;
    let ui = effective_ui(&state);
    Ok(Json(json!({
        "revision": read_config_revision(&state.config.home),
        "language": ui.language,
        "credential_onboarding": ui.credential_onboarding,
        "default_preset": ui.default_preset,
        "enter_to_send": ui.enter_to_send,
    })))
}

/// Writes one or more `ui.*` fields through the user layer. The language and
/// preset are small closed sets; the onboarding flag stays additive so older
/// clients keep sending only the language.
pub(crate) async fn set_ui_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RevisionQuery>,
    Json(body): Json<UiConfigRequest>,
) -> Result<Json<Value>, SettingsError> {
    authorize(&state, &headers, None)?;
    if body.language.is_none()
        && body.credential_onboarding.is_none()
        && body.default_preset.is_none()
        && body.enter_to_send.is_none()
    {
        return Err(StatusCode::BAD_REQUEST.into());
    }
    let expected_revision = body.expected_revision.or(query.expected_revision);
    // Settings writes are read-modify-write; share the model settings lock so
    // two tabs cannot drop each other's fields.
    let _guard = state.settings_lock().await;
    let mut config = read_user_config(&state.config.home);
    if !config.is_object() {
        config = json!({});
    }
    let ui = config
        .as_object_mut()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?
        .entry("ui")
        .or_insert_with(|| json!({}));
    let ui = ui.as_object_mut().ok_or(StatusCode::BAD_REQUEST)?;
    if let Some(value) = body.language {
        // DSH 0.3.0-rc.4 ships eight locales; a regional tag maps to its
        // language (pt-PT -> pt, zh-CN -> zh) and unknown values are refused.
        let raw = value.trim().to_ascii_lowercase().replace('_', "-");
        let base = raw.split('-').next().unwrap_or_default();
        if !matches!(base, "en" | "zh" | "ja" | "es" | "fr" | "de" | "ru" | "pt") {
            return Err(StatusCode::BAD_REQUEST.into());
        }
        ui.insert("language".into(), json!(base));
    }
    if let Some(flag) = body.credential_onboarding {
        ui.insert("credential_onboarding".into(), json!(flag));
    }
    if let Some(flag) = body.enter_to_send {
        ui.insert("enter_to_send".into(), json!(flag));
    }
    if let Some(value) = body.default_preset {
        let preset = TurnPreset::from_key(value.trim()).ok_or(StatusCode::BAD_REQUEST)?;
        ui.insert("default_preset".into(), json!(preset.key()));
    }
    let revision = save_user_config_fenced(&state.config.home, &config, expected_revision)?;
    let effective = effective_ui(&state);
    Ok(Json(json!({
        "ok": true,
        "revision": revision,
        "language": effective.language,
        "default_preset": effective.default_preset,
    })))
}

/// Read-only view of the desktop shell's updater state. The desktop process
/// owns check/download/install; the web General only reports what it wrote to
/// `<home>/desktop-update-state.json`, so the two surfaces cannot disagree.
fn desktop_unlock_path(home: &std::path::Path) -> std::path::PathBuf {
    home.join("desktop-update-nightly-unlocked")
}

fn desktop_nightly_unlocked(home: &std::path::Path) -> bool {
    std::fs::read_to_string(desktop_unlock_path(home))
        .ok()
        .is_some_and(|value| value.trim() == "1")
}

fn desktop_update_state(home: &std::path::Path) -> Value {
    let status_path = home.join("desktop-update-state.json");
    let status = std::fs::read_to_string(&status_path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let unlocked = desktop_nightly_unlocked(home);
    let channel = std::fs::read_to_string(home.join("desktop-update-channel"))
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| {
            value == "stable" || value == "beta" || (value == "nightly" && unlocked)
        })
        .unwrap_or_else(|| "stable".to_owned());
    json!({
        "available": status.is_some(),
        "channel": channel,
        "unlocked": unlocked,
        "status": status,
    })
}

pub(crate) async fn desktop_update(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    Ok(Json(desktop_update_state(&state.config.home)))
}

#[derive(Debug, Deserialize)]
pub(crate) struct DesktopChannelRequest {
    channel: String,
}

/// `POST /v1/desktop/channel`: the Web-hosted Desktop shell stores the same
/// `desktop-update-channel` document as the Tauri command. Nightly requires
/// the persisted unlock marker.
pub(crate) async fn set_desktop_channel(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<DesktopChannelRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let channel = body.channel.trim();
    if !matches!(channel, "stable" | "beta" | "nightly") {
        return Err(StatusCode::BAD_REQUEST);
    }
    if channel == "nightly" && !desktop_nightly_unlocked(&state.config.home) {
        return Err(StatusCode::FORBIDDEN);
    }
    std::fs::write(
        state.config.home.join("desktop-update-channel"),
        format!("{channel}\n"),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(desktop_update_state(&state.config.home)))
}

/// `POST /v1/desktop/unlock-nightly`: persist the operator unlock confirmation.
pub(crate) async fn unlock_desktop_nightly(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    std::fs::create_dir_all(&state.config.home).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    std::fs::write(desktop_unlock_path(&state.config.home), "1\n")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(desktop_update_state(&state.config.home)))
}

/// Runtime limits the server applies to the next turn.
///
/// Resolved from the same merged configuration the CLI uses (defaults →
/// profile → bundles → user → patches), with explicit `serve` flags on top;
/// the user layer is therefore live without a restart and profile/bundle
/// values no longer diverge between CLI and server.
pub(crate) struct EffectiveQuality {
    pub(crate) max_steps: usize,
    pub(crate) max_tokens: u32,
    pub(crate) output_limit_chars: usize,
    pub(crate) compaction: dshr_config::CompactionSettings,
}

pub(crate) fn effective_quality(state: &AppState) -> EffectiveQuality {
    let merged = dshr_config::ConfigLoader::new(&state.config.home, &state.config.profile)
        .load()
        .ok()
        .map(|loaded| loaded.config);
    let overrides = state.quality_overrides();
    let max_steps = overrides
        .max_steps
        .or_else(|| merged.as_ref().and_then(|config| config.agent.max_steps))
        .unwrap_or(state.config.max_steps)
        .max(1);
    let max_tokens = overrides
        .max_tokens
        .or_else(|| merged.as_ref().and_then(|config| config.agent.max_tokens))
        .unwrap_or(state.config.max_tokens)
        .max(1);
    let output_limit_chars = merged.as_ref().map_or(state.config.output_limit, |config| {
        config.tools.output_limit_chars
    });
    let compaction = merged
        .as_ref()
        .map_or_else(dshr_config::CompactionSettings::default, |config| {
            config.agent.compaction.clone()
        });
    EffectiveQuality {
        max_steps,
        max_tokens,
        output_limit_chars,
        compaction,
    }
}

fn quality_payload(state: &AppState) -> Value {
    let quality = effective_quality(state);
    let (route, model, base_url, configured_effort) = models_api::active_model(state);
    let document = dshr_config::ModelsDocument::load_lenient(&state.config.home)
        .ok()
        .map(|(document, _warnings)| document);
    let choices: Vec<String> = document
        .as_ref()
        .and_then(|document| document.resolve(&route, base_url.as_deref()))
        .and_then(|resolved| {
            resolved
                .models
                .iter()
                .find(|entry| entry.id == model)
                .cloned()
        })
        .map(|entry| {
            entry
                .reasoning_levels()
                .into_iter()
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let user = read_user_config(&state.config.home);
    let raw_effort = user
        .get("model")
        .and_then(|value| value.get("reasoning_effort"));
    let (effective_effort, effort_source) = match raw_effort.and_then(Value::as_str) {
        Some(value) if value.trim().is_empty() => (None, "provider-default"),
        Some(value) => (Some(value.trim().to_owned()), "config"),
        None => {
            if configured_effort.is_some() || choices.iter().any(|level| level == "high") {
                let level = configured_effort
                    .clone()
                    .unwrap_or_else(|| "high".to_owned());
                (Some(level), "default")
            } else {
                (None, "provider-default")
            }
        }
    };
    let agents: Vec<Value> =
        dshr_prompt::discover_agents_files(&state.config.workspace, &state.config.home)
            .unwrap_or_default()
            .into_iter()
            .map(|file| json!({"path": file.path.display().to_string()}))
            .collect();
    let registry = dshr_skills::SkillRegistry::discover(&[
        state.config.home.join("skills"),
        state.config.workspace.join(".dshr/skills"),
    ]);
    let skills: Vec<Value> = registry
        .catalog()
        .into_iter()
        .map(|(name, description)| {
            let path = registry
                .get(&name)
                .map(|skill| skill.path.display().to_string())
                .unwrap_or_default();
            json!({"name": name, "description": description, "path": path})
        })
        .collect();
    let defaults = dshr_config::CompactionSettings::default();
    json!({
        "revision": read_config_revision(&state.config.home),
        "model": model,
        "provider": route,
        "max_steps": quality.max_steps,
        "max_tokens": quality.max_tokens,
        "output_limit_chars": quality.output_limit_chars,
        "compaction": {
            "threshold_tokens": quality.compaction.threshold_tokens,
            "keep_last_turns": quality.compaction.keep_last_turns,
            "max_summary_tokens": quality.compaction.max_summary_tokens,
        },
        "defaults": {
            "max_steps": state.config.max_steps,
            "max_tokens": state.config.max_tokens,
            "output_limit_chars": state.config.output_limit,
            "compaction": {
                "threshold_tokens": defaults.threshold_tokens,
                "keep_last_turns": defaults.keep_last_turns,
                "max_summary_tokens": defaults.max_summary_tokens,
            },
        },
        "reasoning_effort": {
            "level": effective_effort,
            "source": effort_source,
            "choices": choices,
        },
        "instructions": {
            "agents": agents,
            "skills": skills,
        },
    })
}

pub(crate) async fn get_quality_config(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    // Same snapshot guarantee as get_ui_config: revision + effective values
    // come from one committed write.
    let _guard = state.settings_lock().await;
    Ok(Json(quality_payload(&state)))
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct QualityConfigRequest {
    #[serde(default)]
    max_steps: Option<u64>,
    #[serde(default)]
    max_tokens: Option<u64>,
    #[serde(default)]
    output_limit_chars: Option<u64>,
    #[serde(default)]
    compaction_threshold_tokens: Option<u64>,
    #[serde(default)]
    compaction_keep_last_turns: Option<u64>,
    #[serde(default)]
    compaction_max_summary_tokens: Option<u64>,
    #[serde(default)]
    reset: bool,
    #[serde(default)]
    expected_revision: Option<u64>,
}

fn in_range(value: Option<u64>, low: u64, high: u64) -> Result<Option<u64>, StatusCode> {
    match value {
        Some(value) if (low..=high).contains(&value) => Ok(Some(value)),
        Some(_) => Err(StatusCode::BAD_REQUEST),
        None => Ok(None),
    }
}

pub(crate) async fn set_quality_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<RevisionQuery>,
    Json(body): Json<QualityConfigRequest>,
) -> Result<Json<Value>, SettingsError> {
    authorize(&state, &headers, None)?;
    let _guard = state.settings_lock().await;
    let max_steps = in_range(body.max_steps, 1, 200)?;
    let max_tokens = in_range(body.max_tokens, 1, 1_000_000)?;
    let output_limit = in_range(body.output_limit_chars, 1024, 1_000_000)?;
    let threshold = in_range(body.compaction_threshold_tokens, 1_000, 1_000_000)?;
    let keep_turns = in_range(body.compaction_keep_last_turns, 1, 100)?;
    let summary_tokens = in_range(body.compaction_max_summary_tokens, 64, 16_384)?;
    if !body.reset
        && max_steps.is_none()
        && max_tokens.is_none()
        && output_limit.is_none()
        && threshold.is_none()
        && keep_turns.is_none()
        && summary_tokens.is_none()
    {
        return Err(StatusCode::BAD_REQUEST.into());
    }
    let expected_revision = body.expected_revision.or(query.expected_revision);
    let mut config = read_user_config(&state.config.home);
    if !config.is_object() {
        config = json!({});
    }
    let root = config
        .as_object_mut()
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    if body.reset {
        if let Some(agent) = root.get_mut("agent").and_then(Value::as_object_mut) {
            agent.remove("max_steps");
            agent.remove("max_tokens");
            agent.remove("compaction");
        }
        if root
            .get("agent")
            .and_then(Value::as_object)
            .is_some_and(serde_json::Map::is_empty)
        {
            root.remove("agent");
        }
        if let Some(tools) = root.get_mut("tools").and_then(Value::as_object_mut) {
            tools.remove("output_limit_chars");
        }
        if root
            .get("tools")
            .and_then(Value::as_object)
            .is_some_and(serde_json::Map::is_empty)
        {
            root.remove("tools");
        }
    } else {
        let agent = root
            .entry("agent")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .ok_or(StatusCode::BAD_REQUEST)?;
        if let Some(value) = max_steps {
            agent.insert("max_steps".into(), json!(value));
        }
        if let Some(value) = max_tokens {
            agent.insert("max_tokens".into(), json!(value));
        }
        if threshold.is_some() || keep_turns.is_some() || summary_tokens.is_some() {
            let compaction = agent
                .entry("compaction")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or(StatusCode::BAD_REQUEST)?;
            if let Some(value) = threshold {
                compaction.insert("threshold_tokens".into(), json!(value));
            }
            if let Some(value) = keep_turns {
                compaction.insert("keep_last_turns".into(), json!(value));
            }
            if let Some(value) = summary_tokens {
                compaction.insert("max_summary_tokens".into(), json!(value));
            }
        }
        if let Some(value) = output_limit {
            root.entry("tools")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or(StatusCode::BAD_REQUEST)?
                .insert("output_limit_chars".into(), json!(value));
        }
    }
    save_user_config_fenced(&state.config.home, &config, expected_revision)?;
    Ok(Json(quality_payload(&state)))
}
