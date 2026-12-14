//! Client workspace preferences shared by every shell of one home.
//!
//! The file is deliberately small: absolute paths with optional titles plus
//! the session ids pinned/archived in those workspaces. Paths are validated
//! before they are stored; sessions themselves stay in the session store.

use std::path::{Path, PathBuf};

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use serde::{Deserialize, Serialize};

use crate::{AppState, authorize};

const MAX_WORKSPACES: usize = 64;
const MAX_SESSIONS: usize = 10_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkspaceEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkspaceState {
    #[serde(default)]
    pub workspaces: Vec<WorkspaceEntry>,
    #[serde(default)]
    pub pinned_session_ids: Vec<String>,
    #[serde(default)]
    pub archived_session_ids: Vec<String>,
}

fn state_path(home: &Path) -> PathBuf {
    home.join("workspaces.json")
}

fn valid_session_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 200
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
}

async fn normalize(mut state: WorkspaceState) -> Result<WorkspaceState, StatusCode> {
    if state.workspaces.len() > MAX_WORKSPACES
        || state.pinned_session_ids.len() > MAX_SESSIONS
        || state.archived_session_ids.len() > MAX_SESSIONS
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut workspaces = Vec::with_capacity(state.workspaces.len());
    for entry in state.workspaces {
        let requested = entry.path.trim();
        if requested.is_empty() || !Path::new(requested).is_absolute() {
            return Err(StatusCode::BAD_REQUEST);
        }
        let canonical = tokio::fs::canonicalize(requested)
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        let metadata = tokio::fs::metadata(&canonical)
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        if !metadata.is_dir() {
            return Err(StatusCode::BAD_REQUEST);
        }
        let had_title = entry.title.is_some();
        let title = entry
            .title
            .map(|title| title.trim().to_owned())
            .filter(|title| {
                !title.is_empty()
                    && title.chars().count() <= 200
                    && !title.chars().any(char::is_control)
            });
        if had_title && title.is_none() {
            return Err(StatusCode::BAD_REQUEST);
        }
        workspaces.push(WorkspaceEntry {
            path: canonical.to_string_lossy().into_owned(),
            title,
        });
    }
    let mut pinned = Vec::new();
    for id in state.pinned_session_ids {
        if !valid_session_id(&id) {
            return Err(StatusCode::BAD_REQUEST);
        }
        if !pinned.contains(&id) {
            pinned.push(id);
        }
    }
    let mut archived = Vec::new();
    for id in state.archived_session_ids {
        if !valid_session_id(&id) {
            return Err(StatusCode::BAD_REQUEST);
        }
        if !archived.contains(&id) {
            archived.push(id);
        }
    }
    let mut seen = std::collections::HashSet::new();
    workspaces.retain(|entry| seen.insert(entry.path.clone()));
    state.workspaces = workspaces;
    state.pinned_session_ids = pinned;
    state.archived_session_ids = archived;
    Ok(state)
}

pub(crate) async fn load_state(home: &Path) -> Result<WorkspaceState, StatusCode> {
    let path = state_path(home);
    match tokio::fs::read(&path).await {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(WorkspaceState::default()),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub(crate) async fn get_workspaces(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceState>, StatusCode> {
    authorize(&state, &headers, None)?;
    load_state(&state.config.home).await.map(Json)
}

pub(crate) async fn put_workspaces(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<WorkspaceState>,
) -> Result<Json<WorkspaceState>, StatusCode> {
    authorize(&state, &headers, None)?;
    let normalized = normalize(body).await?;
    let bytes =
        serde_json::to_vec_pretty(&normalized).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let path = state_path(&state.config.home);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    let temporary = path.with_extension("json.part");
    tokio::fs::write(&temporary, &bytes)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tokio::fs::rename(&temporary, &path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(normalized))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirectoryEntry {
    name: String,
    path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirectoryListing {
    path: String,
    parent: Option<String>,
    entries: Vec<DirectoryEntry>,
}

/// List immediate subdirectories for the workspace picker. Only directories
/// are returned; files are never exposed through this route.
pub(crate) async fn browse_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<DirectoryListing>, StatusCode> {
    authorize(&state, &headers, None)?;
    let requested = query
        .get("path")
        .map(String::as_str)
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map_or_else(|| state.config.workspace.clone(), std::path::PathBuf::from);
    if !requested.is_absolute() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let current = tokio::fs::canonicalize(&requested)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let metadata = tokio::fs::metadata(&current)
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    if !metadata.is_dir() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut entries = Vec::new();
    let mut directory = tokio::fs::read_dir(&current)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    while let Some(entry) = directory
        .next_entry()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        if entries.len() >= 500 {
            break;
        }
        let Ok(file_type) = entry.file_type().await else {
            continue;
        };
        let is_dir = if file_type.is_symlink() {
            tokio::fs::metadata(entry.path())
                .await
                .map(|meta| meta.is_dir())
                .unwrap_or(false)
        } else {
            file_type.is_dir()
        };
        if !is_dir {
            continue;
        }
        entries.push(DirectoryEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path().to_string_lossy().into_owned(),
        });
    }
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    let parent = current
        .parent()
        .filter(|parent| *parent != current)
        .map(|parent| parent.to_string_lossy().into_owned());
    Ok(Json(DirectoryListing {
        path: current.to_string_lossy().into_owned(),
        parent,
        entries,
    }))
}
