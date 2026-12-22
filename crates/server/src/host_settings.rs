//! Unified Host settings document for the official Settings surface
//! (DSH 0.3.0-rc.4 parity, I1).
//!
//! One JSON document at `<home>/settings.json` holds every namespace the
//! Settings pages edit:
//!
//! ```json
//! {"revision": 3, "namespaces": {"ui-theme": {"revision": 2, "user": {...}}}}
//! ```
//!
//! The document is the single writer-side mirror for the browser
//! `configForms` service. Reads resolve defaults -> user layer; writes carry
//! the per-namespace revision fence and answer `409 settings/conflict` with
//! the current revision so a stale editor keeps its draft and reloads.
//! A few namespaces are projected onto the older `config.yaml` fields the
//! runtime already consumes (`agent-loop.maxParallelToolCalls` ->
//! `tools.max_parallel`, `permission.defaultPreset` / `agent-preset-registry`
//! -> `ui.default_preset`), so the official pages drive real behaviour.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

use crate::{AppState, authorize, settings_api};

/// File name of the unified settings document inside the DSH home.
const SETTINGS_FILE: &str = "settings.json";

/// Serialized permissive schemastery envelope (`Schema.any().toJSON()`).
/// The Host controllers own field validation; the envelope exists so the
/// official `settings.describe` view is shape-compatible (and rehydratable).
const ANY_SCHEMA: &str = r#"{"uid":0,"refs":{"0":{"type":"any","meta":{}}}}"#;

/// Every namespace a Dark Harness Host serves, with its resolved defaults.
/// The order is the order the describe answer publishes them in.
pub(crate) fn namespace_defaults() -> Vec<(&'static str, Value)> {
    vec![
        ("ui-settings", json!({ "enabled": true })),
        (
            "ui-theme",
            json!({
                "preference": "system",
                "fontSize": 14,
                "codeFontSize": 11,
                "terminalFontSize": 13,
                "textFontFamily": "",
                "codeFontFamily": "",
                "terminalFontFamily": ""
            }),
        ),
        (
            "ui-chat",
            json!({
                "transcriptView": "detailed",
                "collapseTiming": "completion",
                "foldedReplies": "all",
                "performanceUsage": "detailed",
                "linkOpening": "sidebar"
            }),
        ),
        ("ui-conversation", json!({ "busyEnter": "queue" })),
        ("action-cards", json!({ "enabled": true })),
        (
            "ui-sidebar-documentpreview",
            json!({ "newFilePreview": false }),
        ),
        ("ui-settings-general", json!({ "welcomeNoticeVersion": 1 })),
        ("ui-settings-account", json!({})),
        ("permission", json!({ "defaultPreset": "workspace-write" })),
        ("locale", json!({})),
        (
            "bash-sandbox",
            json!({ "timeoutMs": 120000, "maxOutputBytes": 1000000 }),
        ),
        (
            "pwsh-sandbox",
            json!({ "timeoutMs": 120000, "maxOutputBytes": 1000000 }),
        ),
        ("agent-loop", json!({ "maxParallelToolCalls": 8 })),
        (
            "subagent",
            json!({ "maxDepth": 3, "maxActiveSubagents": 4 }),
        ),
        (
            "subagent-model-selection-settings",
            json!({ "enabled": false, "allowedModels": [] }),
        ),
        (
            "web",
            json!({ "searchProvider": null, "fetchProvider": null }),
        ),
        (
            "web-deepseek-api",
            json!({
                "count": 10,
                "searchBilling": "auto",
                "fetchBilling": "auto",
                "maxUses": 5
            }),
        ),
        (
            "web-search-deepseek",
            json!({
                "apiKeyEnv": "DEEPSEEK_API_KEY",
                "baseURL": "",
                "maxUses": 5
            }),
        ),
        ("session-log-deepseek", json!({ "enabled": false })),
        ("deepseek-chat-import", json!({ "enabled": true })),
        (
            "agent-preset-registry",
            json!({ "selectedDefault": "coding" }),
        ),
    ]
}

fn defaults_for(ns: &str) -> Option<Value> {
    namespace_defaults()
        .into_iter()
        .find(|(name, _)| *name == ns)
        .map(|(_, value)| value)
}

/// Namespace ids are plugin-entry-like: non-empty, bounded, no whitespace or
/// path separators. Unknown namespaces stay readable/writable as empty objects
/// so a plugin entry the browser registers through `configForms.get` works.
fn valid_namespace(ns: &str) -> bool {
    !ns.is_empty()
        && ns.len() <= 128
        && ns
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':' | '@' | '/'))
        && !ns.contains("..")
}

fn settings_path(home: &Path) -> PathBuf {
    home.join(SETTINGS_FILE)
}

fn read_document(home: &Path) -> Value {
    let path = settings_path(home);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return json!({ "revision": 0, "namespaces": {} });
    };
    let Ok(mut value) = serde_json::from_str::<Value>(&text) else {
        return json!({ "revision": 0, "namespaces": {} });
    };
    if value.get("namespaces").and_then(Value::as_object).is_none() {
        value["namespaces"] = json!({});
    }
    if value.get("revision").and_then(Value::as_u64).is_none() {
        value["revision"] = json!(0);
    }
    value
}

fn write_document(home: &Path, document: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    let path = settings_path(home);
    let temporary = path.with_extension("json.tmp");
    std::fs::write(
        &temporary,
        serde_json::to_vec_pretty(document).unwrap_or_default(),
    )?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&temporary, &path)
}

/// Whether the Host accepts writes to the settings document. A read-only home
/// (or the explicit `DSHR_SETTINGS_READONLY=1` switch used by the contract
/// tests) disables every write control in the browser.
pub(crate) fn settings_writable(home: &Path) -> bool {
    if std::env::var("DSHR_SETTINGS_READONLY")
        .ok()
        .is_some_and(|value| value == "1" || value.eq_ignore_ascii_case("true"))
    {
        return false;
    }
    match std::fs::metadata(home) {
        Ok(metadata) => !metadata.permissions().readonly(),
        Err(_) => false,
    }
}

// ---------------------------------------------------------------------------
// Typed path operations (official `SettingsPathOpView`).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub(crate) enum PathOp {
    Set {
        path: Vec<String>,
        #[serde(default)]
        value: Value,
    },
    Unset {
        path: Vec<String>,
    },
}

fn apply_ops(target: &mut Value, ops: &[PathOp]) -> Result<(), String> {
    if !target.is_object() {
        *target = json!({});
    }
    for operation in ops {
        let (path, value) = match operation {
            PathOp::Set { path, value } => (path, Some(value)),
            PathOp::Unset { path } => (path, None),
        };
        if path.is_empty() || path.iter().any(|segment| segment.is_empty()) {
            return Err("empty settings path".to_owned());
        }
        let mut cursor = &mut *target;
        for segment in &path[..path.len() - 1] {
            let Some(object) = cursor.as_object_mut() else {
                return Err("settings path crosses a non-object value".to_owned());
            };
            cursor = object.entry(segment.clone()).or_insert_with(|| json!({}));
            if !cursor.is_object() {
                *cursor = json!({});
            }
        }
        let Some(object) = cursor.as_object_mut() else {
            return Err("settings path parent is not an object".to_owned());
        };
        let last = path.last().expect("non-empty path");
        match value {
            Some(value) => {
                object.insert(last.clone(), value.clone());
            }
            None => {
                object.remove(last);
            }
        }
    }
    Ok(())
}

fn deep_merge(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Object(target), Value::Object(source)) => {
            for (key, value) in source {
                match target.get_mut(key) {
                    Some(existing) => deep_merge(existing, value),
                    None => {
                        target.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (target, source) => *target = source.clone(),
    }
}

/// One `settings.describe` namespace view.
pub(crate) fn namespace_view(home: &Path, document: &Value, ns: &str) -> Option<Value> {
    let defaults = defaults_for(ns).unwrap_or_else(|| json!({}));
    let entry = document.get("namespaces").and_then(|value| value.get(ns));
    let user = entry
        .and_then(|value| value.get("user"))
        .cloned()
        .filter(|value| !value.is_null());
    let revision = entry
        .and_then(|value| value.get("revision"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let base = project_base(home, ns, defaults.clone());
    let mut value = base.clone();
    if let Some(user) = user.as_ref() {
        deep_merge(&mut value, user);
    }
    let schema: Value = serde_json::from_str(ANY_SCHEMA).unwrap_or_else(|_| json!({}));
    let mut view = json!({
        "autoGenerate": false,
        "ns": ns,
        "schema": schema,
        "value": value,
        "base": base,
        "applies": "live",
        "secrets": [],
        "revision": revision,
    });
    if let Some(user) = user {
        view["user"] = user;
    }
    Some(view)
}

/// `config.yaml`-backed projections of the namespaces whose runtime knobs
/// already exist in Dark Harness.
fn project_base(home: &Path, ns: &str, mut defaults: Value) -> Value {
    let config = settings_api::read_user_config(home);
    match ns {
        "agent-loop" => {
            if let Some(max) = config["tools"]["max_parallel"].as_u64() {
                defaults["maxParallelToolCalls"] = json!(max);
            }
        }
        "agent-preset-registry" => {
            if let Some(preset) = config["ui"]["default_preset"].as_str() {
                defaults["selectedDefault"] = json!(preset);
            }
        }
        _ => {}
    }
    defaults
}

/// `settings.describe` answer: deployment facts and every namespace view.
pub(crate) fn describe(home: &Path) -> Value {
    let document = read_document(home);
    let writable = settings_writable(home);
    let namespaces: Vec<Value> = namespace_defaults()
        .into_iter()
        .filter_map(|(ns, _)| {
            let view = namespace_view(home, &document, ns)?;
            // A disabled optional namespace is not served at all, so its
            // settings row disappears (the import row gates on this list).
            if ns == "deepseek-chat-import" && view["value"]["enabled"] == serde_json::json!(false)
            {
                return None;
            }
            Some(view)
        })
        .collect();
    json!({
        "writable": writable,
        // The Host settings document is a local file; `open-document` only
        // accepts loopback peers (server bind address check).
        "hasDocument": loopback_host(),
        "revision": document["revision"],
        "namespaces": namespaces,
    })
}

fn loopback_host() -> bool {
    // The settings document is a local file; `open_document` re-checks that
    // this server is bound to a loopback address before launching an editor.
    true
}

/// Error reply for the settings document: `409 settings/conflict` carries the
/// stored revision so a stale editor can refresh without losing its draft.
#[derive(Debug)]
pub(crate) struct HostSettingsError {
    status: StatusCode,
    code: &'static str,
    message: String,
    revision: Option<u64>,
}

impl HostSettingsError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "settings/bad-request",
            message: message.into(),
            revision: None,
        }
    }

    fn conflict(expected: u64, actual: u64) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            code: "settings/conflict",
            message: format!(
                "settings changed elsewhere (expected revision {expected}, stored {actual})"
            ),
            revision: Some(actual),
        }
    }

    fn readonly() -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            code: "settings/read-only",
            message: "the settings document is read-only".to_owned(),
            revision: None,
        }
    }

    fn internal(error: impl std::fmt::Display) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "settings/internal",
            message: format!("write settings document: {error}"),
            revision: None,
        }
    }
}

impl IntoResponse for HostSettingsError {
    fn into_response(self) -> Response {
        let mut body = json!({
            "error": self.code,
            "code": self.code,
            "message": self.message,
        });
        if let Some(revision) = self.revision {
            body["revision"] = json!(revision);
        }
        (self.status, Json(body)).into_response()
    }
}

fn write_namespace(
    state: &AppState,
    ns: &str,
    expected: Option<u64>,
    change: impl FnOnce(&mut Value) -> Result<(), String>,
) -> Result<Value, HostSettingsError> {
    if !valid_namespace(ns) {
        return Err(HostSettingsError::bad_request("invalid settings namespace"));
    }
    if !settings_writable(&state.config.home) {
        return Err(HostSettingsError::readonly());
    }
    let mut document = read_document(&state.config.home);
    let revision = document["namespaces"][ns]["revision"].as_u64().unwrap_or(0);
    if let Some(expected) = expected
        && expected != revision
    {
        return Err(HostSettingsError::conflict(expected, revision));
    }
    let user = document["namespaces"][ns]["user"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    let mut value = Value::Object(user.clone());
    change(&mut value).map_err(HostSettingsError::bad_request)?;
    let Value::Object(updated) = value else {
        return Err(HostSettingsError::bad_request(
            "settings namespace must remain an object",
        ));
    };
    // Keep only fields the user layer actually overrides relative to the
    // incoming edits: this handler receives either a whole update value or
    // already-applied ops; `write_namespace` callers pass the resulting user
    // object. Preserve an explicitly emptied namespace as `{}`.
    let next_revision = revision.saturating_add(1);
    let global = document["revision"].as_u64().unwrap_or(0) + 1;
    {
        let namespaces = document
            .as_object_mut()
            .expect("document object")
            .entry("namespaces")
            .or_insert_with(|| json!({}));
        namespaces[ns] = json!({ "revision": next_revision, "user": updated });
    }
    document["revision"] = json!(global);
    write_document(&state.config.home, &document).map_err(HostSettingsError::internal)?;
    sync_runtime_projection(state, ns, &document);
    state.broadcast_provider_event(json!({
        "type": "settings",
        "event": "settings/document-updated",
        "ns": ns,
        "revision": next_revision,
    }));
    namespace_view(&state.config.home, &document, ns)
        .ok_or_else(|| HostSettingsError::bad_request("unknown namespace"))
}

/// Splits a namespace value into the user layer: for `update`/`replace` the
/// whole posted object becomes the user override.
fn user_layer(op: &str, ns: &str, posted: Value) -> Result<Value, HostSettingsError> {
    if !posted.is_object() {
        return Err(HostSettingsError::bad_request(format!(
            "settings {op} for {ns} must be an object"
        )));
    }
    Ok(posted)
}

/// Mirrors namespaces with real runtime knobs onto the legacy config fields.
fn sync_runtime_projection(state: &AppState, ns: &str, document: &Value) {
    let user = &document["namespaces"][ns]["user"];
    let effective;
    if let Some(map) = user.as_object() {
        let mut merged = json!({});
        for (key, value) in map {
            merged[key] = value.clone();
        }
        // Only fields whose consumers read them from the document: merge with
        // the namespace defaults so an omitted field keeps its runtime value.
        let mut base = namespace_defaults()
            .into_iter()
            .find(|(name, _)| *name == ns)
            .map(|(_, value)| value)
            .unwrap_or_else(|| json!({}));
        deep_merge(&mut base, &merged);
        effective = base;
    } else {
        effective = namespace_defaults()
            .into_iter()
            .find(|(name, _)| *name == ns)
            .map(|(_, value)| value)
            .unwrap_or_else(|| json!({}));
    }
    match ns {
        "agent-loop" => {
            if let Some(max) = effective["maxParallelToolCalls"].as_u64()
                && (1..=64).contains(&max)
            {
                let mut config = settings_api::read_user_config(&state.config.home);
                if !config.is_object() {
                    config = json!({});
                }
                if let Some(root) = config.as_object_mut() {
                    let tools = root.entry("tools").or_insert_with(|| json!({}));
                    if let Some(tools) = tools.as_object_mut() {
                        tools.insert("max_parallel".into(), json!(max));
                    }
                }
                let _ = dshr_config::write_user_config(&state.config.home, &config);
            }
        }
        "agent-preset-registry" => {
            if let Some(preset) = effective["selectedDefault"].as_str()
                && let Some(preset) = dshr_agent::TurnPreset::from_key(preset)
            {
                let mut config = settings_api::read_user_config(&state.config.home);
                if !config.is_object() {
                    config = json!({});
                }
                if let Some(root) = config.as_object_mut() {
                    let ui = root.entry("ui").or_insert_with(|| json!({}));
                    if let Some(ui) = ui.as_object_mut() {
                        ui.insert("default_preset".into(), json!(preset.key()));
                    }
                }
                let _ = dshr_config::write_user_config(&state.config.home, &config);
            }
        }
        _ => {}
    }
}

/// Write one namespace's user layer from server-owned UI code (agent-preset
/// selection, developer-tools gating). Uses the same document and revision
/// counter as `/v1/settings/mutate`.
pub(crate) fn set_user_value(
    state: &AppState,
    ns: &str,
    value: Value,
) -> Result<Value, HostSettingsError> {
    write_namespace(state, ns, None, |target| {
        *target = value;
        Ok(())
    })
}

/// Official `permission.defaultPreset` mapped to the session header access
/// key (`read_only` / `workspace_write` / `danger_full`). Unknown values fall
/// back to `workspace-write`, the fresh-home default.
pub(crate) fn permission_default_access(home: &Path) -> &'static str {
    let document = read_document(home);
    let preset = namespace_view(home, &document, "permission")
        .and_then(|view| view["value"]["defaultPreset"].as_str().map(str::to_owned))
        .unwrap_or_default();
    match preset.as_str() {
        "read-only" => "read_only",
        "danger-full-access" => "danger_full",
        _ => "workspace_write",
    }
}

/// `agent-loop.maxParallelToolCalls` resolved from the settings document
/// (defaults to 8). The agent batches parallel-safe read-only tool calls in
/// chunks of this size, so the Settings field drives real runtime behavior.
pub(crate) fn max_parallel_tool_calls(home: &Path) -> usize {
    let document = read_document(home);
    namespace_view(home, &document, "agent-loop")
        .and_then(|view| view["value"]["maxParallelToolCalls"].as_u64())
        .map(|value| value.clamp(1, 64) as usize)
        .unwrap_or(8)
}

/// Runtime values for the subagent settings page: (maxDepth,
/// maxActiveSubagents, model-selection enabled, allowed provider/model pairs).
/// The reader applies them when delegating a child agent.
pub(crate) fn subagent_runtime_settings(home: &Path) -> (u32, usize, bool, Vec<(String, String)>) {
    let document = read_document(home);
    let limits = namespace_view(home, &document, "subagent").unwrap_or(Value::Null);
    let max_depth = limits["value"]["maxDepth"].as_u64().unwrap_or(3).min(32) as u32;
    let max_active = limits["value"]["maxActiveSubagents"]
        .as_u64()
        .unwrap_or(4)
        .clamp(1, 64) as usize;
    let models =
        namespace_view(home, &document, "subagent-model-selection-settings").unwrap_or(Value::Null);
    let enabled = models["value"]["enabled"].as_bool().unwrap_or(false);
    let allowed = models["value"]["allowedModels"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some((
                        row["provider"].as_str()?.to_owned(),
                        row["model"].as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    (max_depth, max_active, enabled, allowed)
}

/// Whether `permission.defaultPreset` is an explicit user choice (not just
/// the fresh-home default). A danger-full server keeps inheriting its mode for
/// an untouched default; an explicit choice is applied like any other value.
pub(crate) fn permission_default_explicit(home: &Path) -> bool {
    let document = read_document(home);
    namespace_view(home, &document, "permission")
        .map(|view| view["user"].get("defaultPreset").is_some())
        .unwrap_or(false)
}

pub(crate) async fn get_describe(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    Ok(Json(describe(&state.config.home)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateRequest {
    ns: String,
    value: Value,
    #[serde(default, alias = "expected_revision")]
    expected_revision: Option<u64>,
}

pub(crate) async fn post_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdateRequest>,
) -> Result<Json<Value>, HostSettingsError> {
    authorize(&state, &headers, None).map_err(|status| HostSettingsError {
        status,
        code: "settings/unauthorized",
        message: "unauthorized".to_owned(),
        revision: None,
    })?;
    let expected = body.expected_revision;
    let layer = user_layer("update", &body.ns, body.value)?;
    let _guard = state.settings_lock().await;
    let view = write_namespace(&state, &body.ns, expected, |target| {
        *target = layer;
        Ok(())
    })?;
    Ok(Json(view))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MutateRequest {
    ns: String,
    ops: Vec<PathOp>,
    #[serde(default, alias = "expected_revision")]
    expected_revision: Option<u64>,
}

pub(crate) async fn post_mutate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<MutateRequest>,
) -> Result<Json<Value>, HostSettingsError> {
    authorize(&state, &headers, None).map_err(|status| HostSettingsError {
        status,
        code: "settings/unauthorized",
        message: "unauthorized".to_owned(),
        revision: None,
    })?;
    let expected = body.expected_revision;
    let _guard = state.settings_lock().await;
    let view = write_namespace(&state, &body.ns, expected, |target| {
        apply_ops(target, &body.ops)
    })?;
    Ok(Json(view))
}

/// `POST /v1/settings/open-document`: loopback only. Opens the Host settings
/// document with the platform's default text editor and answers `{opened:true}`.
pub(crate) async fn open_document(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, HostSettingsError> {
    authorize(&state, &headers, None).map_err(|status| HostSettingsError {
        status,
        code: "settings/unauthorized",
        message: "unauthorized".to_owned(),
        revision: None,
    })?;
    let local = state.config.bind.ip().is_loopback();
    if !local {
        return Err(HostSettingsError {
            status: StatusCode::FORBIDDEN,
            code: "settings/remote",
            message: "the settings document can only be opened on the Host machine".to_owned(),
            revision: None,
        });
    }
    let path = settings_path(&state.config.home);
    if !path.exists() {
        // Materialize the document so the editor opens a valid file.
        let document = read_document(&state.config.home);
        write_document(&state.config.home, &document).map_err(HostSettingsError::internal)?;
    }
    let opened = open_native(&path);
    if !opened {
        return Err(HostSettingsError {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "settings/open-failed",
            message: format!("could not open {}", path.display()),
            revision: None,
        });
    }
    Ok(Json(json!({ "opened": true })))
}

fn open_native(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-t")
            .arg(path)
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .spawn()
            .is_ok()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .is_ok()
    }
}

/// Folds `settings.update` into a replace: full replacement of the user layer.
pub(crate) async fn post_replace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdateRequest>,
) -> Result<Json<Value>, HostSettingsError> {
    post_update(State(state), headers, Json(body)).await
}
