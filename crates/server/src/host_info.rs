//! Internal host metadata for Cordis sidecars (`/v1/internal/host-info`).
//!
//! The sidecar never receives the user bearer token; this endpoint exposes only
//! read-only metadata that plugins resolve as `agentPresets`,
//! `agentDefaultModel`, `workspaceRegistry` and `pluginPackages`.

use std::path::Path;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use dshr_agent::{PermissionMode, TurnPreset};
use serde_json::{Value, json};

use crate::{AppState, auth, settings_api, workspaces_api};

const PRESETS: [TurnPreset; 4] = [
    TurnPreset::Plan,
    TurnPreset::Coding,
    TurnPreset::Question,
    TurnPreset::Orchestration,
];

pub(crate) async fn host_info(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let user = settings_api::read_user_config(&state.config.home);
    let default_preset = user["ui"]["default_preset"]
        .as_str()
        .unwrap_or("coding")
        .to_owned();
    let provider = state.provider();
    let mut workspaces = workspaces_api::load_state(&state.config.home)
        .await?
        .workspaces;
    let current = state.config.workspace.display().to_string();
    if !workspaces.iter().any(|entry| entry.path == current) {
        workspaces.push(workspaces_api::WorkspaceEntry {
            path: current.clone(),
            title: Path::new(&current)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
        });
    }
    let presets: Vec<Value> = PRESETS
        .iter()
        .map(|preset| {
            json!({
                "key": preset.key(),
                "label": preset.label(),
                "role": preset.role(),
                "description": preset.description(),
            })
        })
        .collect();
    let plugin_packages: Vec<Value> = state
        .config
        .cordis_plugins
        .iter()
        .map(|(name, enabled)| json!({"name": name, "enabled": enabled}))
        .collect();
    let sandbox_mode = match state.config.mode {
        PermissionMode::ReadOnly => "read-only",
        PermissionMode::WorkspaceWrite | PermissionMode::AutoReview => "workspace-write",
        PermissionMode::DangerFull => "danger-full-access",
    };
    let spill_root = state
        .config
        .workspace
        .join(".dshr")
        .join("spills")
        .display()
        .to_string();
    Ok(Json(json!({
        "presets": presets,
        "defaultPreset": default_preset,
        "provider": provider.name(),
        "model": provider.model(),
        "workspaces": workspaces,
        "pluginPackages": plugin_packages,
        "workspace": current,
        "spillRoot": spill_root,
        "hostCapabilities": crate::host_capabilities::manifest(),
        "sandbox": {
            "defaultMode": sandbox_mode,
            "workspaceRoot": current,
            "additionalWritableRoots": [],
        },
    })))
}
