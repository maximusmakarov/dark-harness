//! DeepSeek chat-export import (Settings -> General -> Data management).
//!
//! This is a real Host implementation of the `deepseek-chat-import` namespace:
//! a `deepseek_data-*.zip` archive (manifest.json, chat_session_index.json,
//! chat_sessions/<id>.json) is decoded, conversations are ranked by update time
//! and the newest ones become Sessions in the chosen workspace.

use std::collections::HashMap;
use std::io::Read;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use base64::Engine as _;
use dshr_core::TurnId;
use dshr_llm::{ContentBlock, Usage};
use dshr_session::{SessionEvent, TurnEndReason};
use serde_json::{Value, json};

use crate::AppState;
use crate::authorize;

fn failure(reason: &str, message: impl Into<String>) -> Json<Value> {
    Json(json!({"ok": false, "error": {"reason": reason, "message": message.into()}}))
}

/// `GET /v1/deepseek-chat-import/limits`: the row reads this to decide whether
/// the import is served and how many Sessions fit in one run.
pub(crate) async fn limits(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    Ok(Json(json!({
        "maxSessions": 50,
        "maxEntryBytes": 16 * 1024 * 1024,
        "maxTitleBytes": 256,
        "account": false,
        "served": true,
    })))
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct ImportUpload {
    workspace: String,
    archive: String,
    #[serde(default)]
    name: Option<String>,
}

fn zip_entries(bytes: &[u8]) -> Result<HashMap<String, Vec<u8>>, String> {
    let reader = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(reader).map_err(|_| "unreadable-archive".to_owned())?;
    let mut entries = HashMap::new();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|_| "unreadable-archive".to_owned())?;
        if entry.is_dir() || entry.size() > 16 * 1024 * 1024 {
            continue;
        }
        let name = entry
            .name()
            .map_err(|_| "unreadable-archive".to_owned())?
            .into_owned();
        let mut data = Vec::with_capacity(entry.size() as usize);
        entry
            .read_to_end(&mut data)
            .map_err(|_| "unreadable-archive".to_owned())?;
        entries.insert(name, data);
    }
    Ok(entries)
}

fn fragments_text(message: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(list) = message["fragments"].as_array() {
        for fragment in list {
            let kind = fragment["type"].as_str().unwrap_or("");
            if matches!(
                kind,
                "REQUEST" | "RESPONSE" | "THINK" | "TEMPLATE_RESPONSE" | "TIP"
            ) && let Some(text) = fragment["content"].as_str()
                && !text.trim().is_empty()
            {
                parts.push(text.to_owned());
            }
        }
    }
    parts.join("\n")
}

/// `POST /v1/deepseek-chat-import/upload`: import a ZIP exported from
/// chat.deepseek.com into a registered workspace. Returns real counts and a
/// structured error object for invalid archives/manifests.
pub(crate) async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ImportUpload>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let workspace = std::path::PathBuf::from(body.workspace.trim());
    if !workspace.is_dir() {
        return Ok(failure(
            "workspace-unavailable",
            "the selected workspace is not an existing directory",
        ));
    }
    if body.archive.len() > 24 * 1024 * 1024 {
        return Ok(failure(
            "too-large",
            "the ZIP archive is too large (24 MB limit)",
        ));
    }
    let bytes = match base64::engine::general_purpose::STANDARD.decode(body.archive.trim()) {
        Ok(bytes) => bytes,
        Err(_) => {
            return Ok(failure(
                "unreadable-archive",
                "the uploaded file is not valid base64",
            ));
        }
    };
    let entries = match zip_entries(&bytes) {
        Ok(entries) => entries,
        Err(reason) => {
            return Ok(failure(
                &reason,
                "the uploaded file is not a readable deepseek_data ZIP",
            ));
        }
    };
    let manifest: Value = match entries
        .get("manifest.json")
        .and_then(|data| serde_json::from_slice(data).ok())
    {
        Some(value) => value,
        None => {
            return Ok(failure(
                "missing-manifest",
                "the archive has no readable manifest.json",
            ));
        }
    };
    if manifest["export_format_version"].as_i64() != Some(3) {
        return Ok(failure(
            "unsupported-version",
            "manifest.json must declare export_format_version 3",
        ));
    }
    let index: Value = match entries
        .get("chat_session_index.json")
        .and_then(|data| serde_json::from_slice(data).ok())
    {
        Some(value) => value,
        None => {
            return Ok(failure(
                "missing-index",
                "the archive has no readable chat_session_index.json",
            ));
        }
    };
    let mut rows: Vec<(String, String)> = index
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let id = row["id"].as_str()?.to_owned();
            let updated = row["updated_at"].as_str().unwrap_or("").to_owned();
            Some((id, updated))
        })
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    rows.dedup_by(|a, b| a.0 == b.0);
    rows.truncate(50);
    if rows.is_empty() {
        return Ok(failure(
            "no-conversations",
            "the export contains no importable conversation",
        ));
    }
    let provider = state.provider();
    let provider_name = provider.name().to_owned();
    let model_name = provider.model().to_owned();
    drop(provider);
    let mut imported = 0_usize;
    let mut skipped = 0_usize;
    for (id, _updated) in rows {
        let conversation: Value = match entries
            .get(&format!("chat_sessions/{id}.json"))
            .and_then(|data| serde_json::from_slice(data).ok())
        {
            Some(value) => value,
            None => {
                skipped += 1;
                continue;
            }
        };
        let title = conversation["title"]
            .as_str()
            .filter(|t| !t.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Imported conversation {id}"));
        let title: String = title.chars().take(120).collect();
        let mut session =
            match state
                .store
                .create(&provider_name, &model_name, &workspace.to_string_lossy())
            {
                Ok(session) => session,
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            };
        let now = jiff::Timestamp::now().to_string();
        let mut messages: Vec<(String, String)> = conversation["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|message| {
                let role = message["role"].as_str()?.to_owned();
                let text = fragments_text(message);
                if text.trim().is_empty() {
                    None
                } else {
                    Some((role, text))
                }
            })
            .collect();
        // Prefer the selected branch when ids are present, otherwise keep order.
        if let Some(selected) = conversation["current_message_id"].as_i64()
            && let Some(list) = conversation["messages"].as_array()
        {
            let mut by_id = HashMap::new();
            for message in list {
                if let Some(id) = message["id"].as_i64() {
                    by_id.insert(id, message);
                }
            }
            let mut chain = Vec::new();
            let mut cursor = Some(selected);
            while let Some(id) = cursor {
                if let Some(message) = by_id.get(&id) {
                    chain.push((*message).clone());
                    cursor = message["parent_id"].as_i64();
                } else {
                    break;
                }
            }
            chain.reverse();
            let selected_messages: Vec<(String, String)> = chain
                .iter()
                .filter_map(|message| {
                    let role = message["role"].as_str()?.to_owned();
                    let text = fragments_text(message);
                    if text.trim().is_empty() {
                        None
                    } else {
                        Some((role, text))
                    }
                })
                .collect();
            if !selected_messages.is_empty() {
                messages = selected_messages;
            }
        }
        let mut events: Vec<SessionEvent> = Vec::new();
        let mut turn: Option<TurnId> = None;
        let mut next_seq = session.next_seq();
        let push_turn_end = |events: &mut Vec<SessionEvent>, turn: &TurnId, next_seq: &mut u64| {
            events.push(SessionEvent::TurnEnd {
                seq: *next_seq,
                at: now.clone(),
                turn: turn.clone(),
                reason: TurnEndReason::Completed,
            });
            *next_seq += 1;
        };
        for (role, text) in messages {
            if role == "USER" {
                if let Some(active) = turn.take() {
                    push_turn_end(&mut events, &active, &mut next_seq);
                }
                let active = TurnId::new();
                events.push(SessionEvent::TurnStart {
                    seq: next_seq,
                    at: now.clone(),
                    turn: active.clone(),
                });
                next_seq += 1;
                events.push(SessionEvent::UserMessage {
                    seq: next_seq,
                    at: now.clone(),
                    turn: active.clone(),
                    content: vec![ContentBlock::text(text)],
                });
                next_seq += 1;
                turn = Some(active);
            } else {
                if turn.is_none() {
                    turn = Some(TurnId::new());
                    events.push(SessionEvent::TurnStart {
                        seq: next_seq,
                        at: now.clone(),
                        turn: turn.clone().unwrap(),
                    });
                    next_seq += 1;
                }
                let active = turn.clone().unwrap();
                events.push(SessionEvent::AssistantMessage {
                    seq: next_seq,
                    at: now.clone(),
                    turn: active,
                    content: vec![ContentBlock::text(text)],
                    usage: Usage::default(),
                    stop_reason: None,
                    latency_ms: None,
                });
                next_seq += 1;
            }
        }
        if let Some(active) = turn.take() {
            push_turn_end(&mut events, &active, &mut next_seq);
        }
        if state.store.append_batch(&mut session, events).is_ok() {
            // Set the title after the batch: the stale in-memory header would
            // otherwise overwrite the refreshed summary title on append.
            let _ = state.store.set_title(session.header.id.as_str(), &title);
            imported += 1;
        } else {
            skipped += 1;
        }
    }
    Ok(Json(json!({
        "ok": true,
        "result": {"imported": imported, "skipped": skipped, "total": imported + skipped},
        "workspace": workspace.to_string_lossy(),
        "fileName": body.name,
    })))
}

/// `POST /v1/deepseek-chat-import/account`: this Host has no DeepSeek account
/// service, so the source is honestly unavailable (the dialog shows it).
pub(crate) async fn account(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    Ok(failure(
        "account-unavailable",
        "DeepSeek account sign-in is not available on this Host",
    ))
}
