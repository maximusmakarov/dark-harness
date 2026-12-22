//! Host-side agent preset roster for the Settings page (`I1-07`).
//!
//! The roster is the real `dshr_agent::TurnPreset` registry (coding, plan,
//! question, orchestration) plus the two coding-tools presets the official UI
//! gates on `Show coding view` (`ui-settings.enabled`): PTC and Minimal. A
//! `creator` action starts a real new Session titled Creator with the
//! orchestration preset. `read` returns the actual composed configuration of
//! a preset (role, system prompt, tool allowlist, default state) as YAML —
//! not a synthesized placeholder.

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use dshr_agent::TurnPreset;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{AppState, authorize, host_settings, settings_api};

/// Tool names each Host role may call; mirrors the allowlist branches in
/// `TurnPreset::allows` and is rendered into the read-only configuration.
const ALL_TOOLS: &[&str] = &[
    "apply_patch",
    "bash",
    "edit",
    "glob",
    "grep",
    "present",
    "read",
    "todo",
    "web_fetch",
    "web_search",
    "write",
    "ask_user",
    "subagent",
    "workflow",
];

fn coding_tools_enabled(state: &AppState) -> bool {
    let document = host_settings::describe(&state.config.home);
    document["namespaces"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["ns"] == "ui-settings"))
        .and_then(|row| row["value"]["enabled"].as_bool())
        .unwrap_or(true)
}

fn preset_row(id: &str, name: &str, preset: TurnPreset, requires_coding: bool) -> Value {
    json!({
        "id": id,
        "name": name,
        "label": name,
        "description": preset.description(),
        "role": preset.role(),
        "turnPreset": preset.key(),
        "builtin": true,
        "requiresCodingTools": requires_coding,
    })
}

/// Official 0.3.0-rc.4 roster on this Host: Standard and Chat are always
/// available; PTC and Minimal require Show coding view; Creator lives in the
/// Custom group as an action that starts a real orchestration turn.
fn roster(state: &AppState) -> Vec<Value> {
    let mut rows = vec![
        preset_row("standard", "Standard", TurnPreset::Coding, false),
        preset_row("chat", "Chat", TurnPreset::Question, false),
    ];
    if coding_tools_enabled(state) {
        rows.push(preset_row("ptc", "PTC", TurnPreset::Coding, true));
        rows.push(preset_row("minimal", "Minimal", TurnPreset::Coding, true));
    }
    rows
}

fn aliased_turn_preset(id: &str) -> Option<TurnPreset> {
    match id {
        "standard" | "coding" | "ptc" | "minimal" => Some(TurnPreset::Coding),
        "chat" | "question" => Some(TurnPreset::Question),
        "creator" | "orchestration" => Some(TurnPreset::Orchestration),
        "plan" => Some(TurnPreset::Plan),
        other => TurnPreset::from_key(other),
    }
}

/// Normalizes older Host `ui.default_preset` values to the official roster ids.
fn normalize_preset_id(value: &str) -> String {
    match value {
        "standard" | "coding" => "standard".to_owned(),
        "ptc" => "ptc".to_owned(),
        "minimal" => "minimal".to_owned(),
        "chat" | "question" => "chat".to_owned(),
        "creator" | "orchestration" => "creator".to_owned(),
        "plan" => "standard".to_owned(),
        other => other.to_owned(),
    }
}

fn stored_default(state: &AppState) -> String {
    let describe = host_settings::describe(&state.config.home);
    let stored = describe["namespaces"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["ns"] == "agent-preset-registry"))
        .and_then(|row| row["value"]["selectedDefault"].as_str())
        .map(normalize_preset_id);
    let config = settings_api::read_user_config(&state.config.home);
    let configured = config["ui"]["default_preset"]
        .as_str()
        .map(normalize_preset_id);
    stored
        .or(configured)
        .unwrap_or_else(|| "standard".to_owned())
}

/// The selected default, corrected when coding-tools gating removed it.
fn effective_default(state: &AppState, rows: &[Value]) -> String {
    let candidate = stored_default(state);
    let available = rows.iter().any(|row| row["id"] == candidate);
    if available {
        return candidate;
    }
    let fallback = "standard";
    // Show coding view OFF: a PTC/Minimal default is reset to Standard.
    let _ = host_settings::set_user_value(
        state,
        "agent-preset-registry",
        json!({ "selectedDefault": fallback }),
    );
    let _ = write_config_default(state, fallback);
    fallback.to_owned()
}

fn write_config_default(state: &AppState, id: &str) -> bool {
    let Some(preset) = aliased_turn_preset(id) else {
        return false;
    };
    let mut config = settings_api::read_user_config(&state.config.home);
    if !config.is_object() {
        config = json!({});
    }
    let Some(root) = config.as_object_mut() else {
        return false;
    };
    let ui = root.entry("ui").or_insert_with(|| json!({}));
    if let Some(ui) = ui.as_object_mut() {
        ui.insert("default_preset".into(), json!(preset.key()));
    }
    dshr_config::write_user_config(&state.config.home, &config).is_ok()
}

fn snapshot(state: &AppState) -> Value {
    let rows = roster(state);
    let default = effective_default(state, &rows);
    let custom: Vec<Value> = Vec::new();
    json!({
        "default": default,
        "selectedDefault": default,
        "presets": rows,
        "groups": [
            { "id": "builtin", "label": "Built-in", "presets": rows },
            { "id": "custom", "label": "Custom", "presets": custom },
        ],
        "actions": [
            { "id": "creator", "label": "Creator", "enabled": true, "description": "Start a new Creator task with the orchestration preset." }
        ],
        "codingTools": coding_tools_enabled(state),
        "source": "dshr-agent TurnPreset registry",
    })
}

/// `GET /v1/agent-presets/list`: the real Host roster and default.
pub(crate) async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    Ok(Json(snapshot(&state)))
}

fn yaml_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| format!("\"{value}\""))
}

fn preset_configuration(state: &AppState, id: &str) -> Option<Value> {
    let rows = roster(state);
    let row = rows.iter().find(|row| row["id"] == id)?;
    let turn_key = row["turnPreset"].as_str().unwrap_or(id);
    let preset = TurnPreset::from_key(turn_key)?;
    let tools: Vec<&str> = ALL_TOOLS
        .iter()
        .copied()
        .filter(|tool| preset.allows(tool))
        .collect();
    let default = effective_default(state, &rows) == id;
    let yaml = format!(
        "id: {id}\nname: {name}\nkind: {kind}\nrole: {role}\nrequiresCodingTools: {requires}\nturnPreset: {turn}\ndefault: {default}\ndescription: {description}\nsystemPrompt: {prompt}\nallowedTools:\n{tools}\n",
        id = yaml_string(id),
        name = yaml_string(row["name"].as_str().unwrap_or(id)),
        kind = if row["builtin"].as_bool().unwrap_or(false) {
            "built-in"
        } else {
            "custom"
        },
        role = yaml_string(preset.role()),
        requires = row["requiresCodingTools"].as_bool().unwrap_or(false),
        turn = yaml_string(preset.key()),
        default = default,
        description = yaml_string(preset.description()),
        prompt = yaml_string(preset.system_prompt()),
        tools = tools
            .iter()
            .map(|tool| format!("  - {}", yaml_string(tool)))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    Some(json!({
        "id": id,
        "builtin": row["builtin"].as_bool().unwrap_or(false),
        "yaml": yaml,
        "configuration": {
            "id": id,
            "role": preset.role(),
            "turnPreset": preset.key(),
            "description": preset.description(),
            "systemPrompt": preset.system_prompt(),
            "allowedTools": tools,
            "default": default,
            "requiresCodingTools": row["requiresCodingTools"].as_bool().unwrap_or(false),
            "source": "dshr-agent::TurnPreset",
        },
    }))
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReadQuery {
    #[serde(default)]
    id: Option<String>,
}

/// `GET /v1/agent-presets/read?id=…`: actual read-only composed configuration.
pub(crate) async fn read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ReadQuery>,
) -> Response {
    if let Err(status) = authorize(&state, &headers, None) {
        return status.into_response();
    }
    let id = query
        .id
        .unwrap_or_else(|| effective_default(&state, &roster(&state)));
    match preset_configuration(&state, &id) {
        Some(value) => Json(value).into_response(),
        None => (StatusCode::NOT_FOUND, Json(json!({"error":"agent-preset/not-found","message":"preset is not in the Host roster"}))).into_response(),
    }
}

/// `GET /v1/agent-presets/composed`: the roster recomputed with the current
/// defaults, composed configuration and selected default.
pub(crate) async fn composed(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let mut value = snapshot(&state);
    let rows = value["presets"].as_array().cloned().unwrap_or_default();
    let configs: Vec<Value> = rows
        .iter()
        .filter_map(|row| {
            row["id"]
                .as_str()
                .and_then(|id| preset_configuration(&state, id))
        })
        .collect();
    value["configurations"] = Value::Array(configs);
    Ok(Json(value))
}

#[derive(Debug, Deserialize)]
pub(crate) struct SelectRequest {
    id: String,
}

/// `POST /v1/agent-presets/select`: persist the default (`selectedDefault`
/// in the settings document and `ui.default_preset` in config.yaml).
pub(crate) async fn select(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SelectRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    authorize(&state, &headers, None).map_err(|status| {
        (
            status,
            Json(json!({"error":"agent-preset/unauthorized","message":"unauthorized"})),
        )
    })?;
    let rows = roster(&state);
    if !rows.iter().any(|row| row["id"] == body.id) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(
                json!({"error":"agent-preset/unavailable","message":"preset is not available in the current roster"}),
            ),
        ));
    }
    let _guard = state.settings_lock().await;
    host_settings::set_user_value(
        &state,
        "agent-preset-registry",
        json!({ "selectedDefault": body.id }),
    )
    .map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"agent-preset/store-failed","message":format!("{error:?}")})),
        )
    })?;
    write_config_default(&state, &body.id);
    Ok(Json(snapshot(&state)))
}

/// `POST /v1/agent-presets/creator`: start a real new Session with the Host
/// orchestration preset. The sidebar session list picks it up through the
/// normal `/v1/sessions` feed.
pub(crate) async fn creator(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    authorize(&state, &headers, None).map_err(|status| {
        (
            status,
            Json(json!({"error":"agent-preset/unauthorized","message":"unauthorized"})),
        )
    })?;
    let provider = state.provider();
    let cwd = state.config.workspace.display().to_string();
    let mut session = state
        .store
        .create(provider.name(), provider.model(), &cwd)
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"agent-preset/creator-failed","message":error.to_string()})),
            )
        })?;
    session = state
        .store
        .set_title(session.header.id.as_str(), "Creator")
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"agent-preset/creator-failed","message":error.to_string()})),
            )
        })?;
    session = state
        .store
        .set_permission(
            session.header.id.as_str(),
            Some(TurnPreset::Orchestration.key()),
            None,
        )
        .map_err(|error| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"agent-preset/creator-failed","message":error.to_string()})),
            )
        })?;
    let session_id = session.header.id.as_str().to_owned();
    let started = crate::turn_api::start_turn(
        State(state.clone()),
        axum::extract::Path(session_id.clone()),
        headers,
        Json(crate::turn_api::TurnRequest {
            prompt: "Create a new reusable agent preset for this workspace: propose its name, purpose, instructions and allowed tools, then save it as a custom preset.".to_owned(),
            preset: Some("orchestration".to_owned()),
            access: None,
            acknowledge: None,
            attachments: Vec::new(),
        }),
    )
    .await
    .map_err(|status| {
        (
            status,
            Json(json!({"error": "agent-preset/creator-failed", "message": "the Creator turn was refused"})),
        )
    })?;
    Ok(Json(json!({
        "ok": true,
        "sessionId": session_id,
        "title": "Creator",
        "preset": "orchestration",
        "turnStarted": started.0.get("accepted").and_then(Value::as_bool).unwrap_or(false),
    })))
}
