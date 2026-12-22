//! Session API: CRUD, export and the live feeds.
//!
//! Extracted from the server root (W2). Only metadata leaves the server through
//! the internal snapshot (prompts and message content never do), and every
//! mutation publishes the updated summary to the shell and sidecar feeds.

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Json;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::Response;
use axum::response::sse::{Event, KeepAlive, Sse};
use dshr_agent::{PermissionMode, TurnPreset};
use dshr_llm::{ContentBlock, Role, Usage};
use dshr_session::SessionEvent;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::broadcast;

use crate::{AppState, auth, authorize, not_found, read_user_config};

#[derive(Debug, Deserialize, Default)]
pub(crate) struct CreateSessionRequest {
    title: Option<String>,
    /// Project folder for the new session; defaults to the server workspace.
    #[serde(default)]
    cwd: Option<String>,
}

pub(crate) async fn create_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateSessionRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let cwd = match body
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        Some(path) => {
            let folder = std::path::PathBuf::from(path);
            if !folder.is_absolute() {
                return Err(StatusCode::BAD_REQUEST);
            }
            let folder = tokio::fs::canonicalize(&folder)
                .await
                .map_err(|_| StatusCode::BAD_REQUEST)?;
            if !folder.is_dir() {
                return Err(StatusCode::BAD_REQUEST);
            }
            folder.display().to_string()
        }
        None => state.config.workspace.display().to_string(),
    };
    let provider = state.provider();
    let mut session = state
        .store
        .create(provider.name(), provider.model(), &cwd)
        .map_err(not_found)?;
    // New sessions inherit the home's default role even when the client is not
    // the web shell (the shell would apply it later through /permission).
    let default_preset = read_user_config(&state.config.home)["ui"]["default_preset"]
        .as_str()
        .and_then(TurnPreset::from_key)
        .unwrap_or(TurnPreset::Coding);
    // New sessions start with the Settings default access
    // (`permission.defaultPreset`); the server-wide read-only mode still wins.
    let default_access = if state.config.mode == PermissionMode::ReadOnly {
        Some("read_only")
    } else if state.config.mode == PermissionMode::DangerFull
        && !crate::host_settings::permission_default_explicit(&state.config.home)
    {
        // Untouched fresh-home default on a --danger server: leave access unset
        // so the session inherits the server mode (existing access contract).
        None
    } else {
        Some(crate::host_settings::permission_default_access(
            &state.config.home,
        ))
    };
    session = state
        .store
        .set_permission(
            session.header.id.as_str(),
            Some(default_preset.key()),
            default_access,
        )
        .map_err(not_found)?;
    if let Some(title) = &body.title {
        session = state
            .store
            .set_title(session.header.id.as_str(), title)
            .map_err(not_found)?;
    }
    let _ = state.runtime(session.header.id.as_str()).await;
    publish_session(&state, session.header.id.as_str()).await;
    Ok(Json(json!({"session": session.header})))
}

#[derive(Debug, Deserialize)]
pub(crate) struct RenameSessionRequest {
    title: String,
}

/// Renames a session; the title lives in the journal header and the sidebar
/// feed receives the updated summary.
pub(crate) async fn rename_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<RenameSessionRequest>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let title = body.title.trim();
    if title.is_empty() || title.chars().count() > 200 || title.chars().any(char::is_control) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let session = state.store.set_title(&id, title).map_err(not_found)?;
    publish_session(&state, &id).await;
    Ok(Json(json!({ "session": session.header })))
}

pub(crate) fn clip_for_export(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut clipped: String = text.chars().take(limit).collect();
    clipped.push_str("\n… (truncated)");
    clipped
}

/// Markdown transcript: readable text, reasoning in a disclosure, tool calls
/// and results as fenced blocks. Images are referenced, not inlined.
fn session_markdown(session: &dshr_session::Session) -> String {
    let title = session
        .header
        .title
        .as_deref()
        .filter(|title| !title.trim().is_empty())
        .unwrap_or("Session");
    let mut out = format!(
        "# {title}\n\n- **Session:** `{}`\n- **Created:** {}\n- **Model:** `{}` / `{}`\n- **Turns:** {}\n\n---\n\n",
        session.header.id,
        session.header.created_at,
        session.header.provider,
        session.header.model,
        session.turn_count(),
    );
    for message in session.derive_messages() {
        let who = match message.role {
            Role::System => "System",
            Role::User => "User",
            Role::Assistant => "Assistant",
            Role::Tool => "Tool",
        };
        out.push_str(&format!("## {who}\n\n"));
        for block in message.content {
            match block {
                ContentBlock::Text { text } => out.push_str(&format!("{text}\n\n")),
                ContentBlock::Thinking { text } => out.push_str(&format!(
                    "<details><summary>Reasoning</summary>\n\n{text}\n\n</details>\n\n"
                )),
                ContentBlock::ToolUse { name, input, .. } => {
                    let input =
                        serde_json::to_string_pretty(&input).unwrap_or_else(|_| input.to_string());
                    out.push_str(&format!("**Tool `{name}`**\n\n```json\n{input}\n```\n\n"));
                }
                ContentBlock::ToolResult {
                    content, is_error, ..
                } => {
                    let label = if is_error {
                        "Tool result (error)"
                    } else {
                        "Tool result"
                    };
                    out.push_str(&format!(
                        "**{label}**\n\n```\n{}\n```\n\n",
                        clip_for_export(&content, 4000)
                    ));
                }
                ContentBlock::Image { media_type, .. } => {
                    out.push_str(&format!("_[image: {media_type}]_\n\n"));
                }
                ContentBlock::Audio { media_type, .. } => {
                    out.push_str(&format!("_[audio: {media_type}]_\n\n"));
                }
            }
        }
    }
    out
}

/// Package a session log as a one-entry ZIP archive, the download shape of
/// the reference `/export` command (`dsh-session-log-export`). The Markdown
/// representation stays available without `format=zip` for existing clients.
fn session_zip(id: &str, markdown: &str) -> Result<Vec<u8>, StatusCode> {
    use std::io::{Cursor, Write as _};
    let cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer
        .start_file(format!("{id}.md"), options)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    writer
        .write_all(markdown.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let cursor = writer
        .finish()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(cursor.into_inner())
}

pub(crate) async fn export_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, StatusCode> {
    authorize(&state, &headers, query.get("token").map(String::as_str))?;
    let session = state.store.open(&id).map_err(not_found)?;
    let markdown = session_markdown(&session);
    if query.get("format").map(String::as_str) == Some("zip") {
        let archive = session_zip(&id, &markdown)?;
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/zip")
            .header(
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{id}.zip\""),
            )
            .header(header::CACHE_CONTROL, "no-store")
            .body(Body::from(archive))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR);
    }
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/markdown; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{id}.md\""),
        )
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from(markdown))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub(crate) async fn delete_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    authorize(&state, &headers, None)?;
    let runtime = state.runtime(&id).await;
    if runtime.busy.load(Ordering::SeqCst) {
        return Err(StatusCode::CONFLICT);
    }
    state.store.delete(&id).map_err(not_found)?;
    state.forget_runtime(&id).await;
    state.forget_session_summary(&id).await;
    // Tell attached shells to drop the row without a full refresh.
    let _ = state.feed.send(json!({ "removed": id }));
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn list_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let sessions = state
        .session_summaries()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let busy = state.busy_session_ids().await;
    let pending = state.pending_session_kinds().await;
    let mut values = Vec::with_capacity(sessions.len());
    for summary in sessions {
        let running = busy.iter().any(|id| id == summary.id.as_str());
        let mut value =
            serde_json::to_value(&summary).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        if let Some(object) = value.as_object_mut() {
            object.insert("running".to_owned(), json!(running));
            object.insert(
                "pending".to_owned(),
                json!(pending.get(summary.id.as_str())),
            );
        }
        values.push(value);
    }
    Ok(Json(json!({"sessions": values})))
}

pub(crate) async fn get_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let session = state.store.open(&id).map_err(not_found)?;
    let mut usage = Usage::default();
    let mut last_input_tokens = 0;
    let mut steps = 0_u64;
    let mut llm_ms = 0_u64;
    for event in &session.events {
        if let dshr_session::SessionEvent::AssistantMessage {
            usage: event_usage,
            latency_ms,
            ..
        } = event
        {
            usage.merge(*event_usage);
            last_input_tokens = event_usage.input_tokens;
            steps += 1;
            llm_ms = llm_ms.saturating_add(latency_ms.unwrap_or(0));
        }
    }
    let preset = session
        .header
        .preset
        .as_deref()
        .and_then(TurnPreset::from_key);
    let system_prompt = preset.map_or_else(
        || state.config.system_prompt.clone(),
        |role| format!("{}\n\n{}", state.config.system_prompt, role.system_prompt()),
    );
    Ok(Json(json!({
        "session": session.header,
        "system_prompt": system_prompt,
        "messages": session.derive_messages(),
        // Terminal outcome per journal turn: the derived messages cannot tell
        // a failed/cancelled/interrupted turn from a completed one (I3-04,
        // I3-10). The shell maps these onto `turn/end` reasons.
        "turn_results": turn_results(&session),
        "usage": {
            "input_tokens": usage.input_tokens,
            "output_tokens": usage.output_tokens,
            "cache_creation_input_tokens": usage.cache_creation_input_tokens,
            "cache_read_input_tokens": usage.cache_read_input_tokens,
            "last_input_tokens": last_input_tokens,
            "steps": steps,
            "llm_ms": llm_ms,
        },
    })))
}

/// One entry per journal turn that has a terminal `turn_end`:
/// `{turn, reason: "completed"|"aborted"|"interrupted"|"error", error?}`.
/// `reason` values follow the official transcript vocabulary consumed by
/// `ui-chat`; an `assistant_attempt` error becomes the visible message.
fn turn_results(session: &dshr_session::Session) -> Vec<Value> {
    use dshr_session::SessionEvent as E;
    use dshr_session::TurnEndReason;

    let mut ordinals: HashMap<String, usize> = HashMap::new();
    let mut next_ordinal = 0_usize;
    let mut attempts: HashMap<String, String> = HashMap::new();
    let mut results = Vec::new();
    for event in &session.events {
        match event {
            E::TurnStart { turn, .. } => {
                let key = turn.as_str().to_owned();
                ordinals.entry(key).or_insert_with(|| {
                    next_ordinal += 1;
                    next_ordinal
                });
            }
            E::AssistantAttempt { turn, error, .. } => {
                attempts.insert(turn.as_str().to_owned(), error.clone());
            }
            E::TurnEnd { turn, reason, .. } => {
                let key = turn.as_str().to_owned();
                let ordinal = ordinals.get(&key).copied().unwrap_or(0);
                let attempt = attempts.get(&key).cloned().unwrap_or_default();
                let value = match reason {
                    TurnEndReason::Completed => {
                        json!({"turn": ordinal, "reason": "completed"})
                    }
                    TurnEndReason::Cancelled => json!({"turn": ordinal, "reason": "aborted"}),
                    TurnEndReason::MaxSteps => json!({
                        "turn": ordinal,
                        "reason": "error",
                        "error": {
                            "message": "maximum steps reached; the turn stopped early",
                            "code": "MAX_STEPS",
                        },
                    }),
                    TurnEndReason::Error => {
                        if attempt.starts_with(crate::reconcile::INTERRUPTED_PREFIX) {
                            json!({"turn": ordinal, "reason": "interrupted"})
                        } else {
                            let message = if attempt.trim().is_empty() {
                                "the model request failed".to_owned()
                            } else {
                                attempt
                            };
                            let lowered = message.to_ascii_lowercase();
                            let code =
                                if lowered.contains("timeout") || lowered.contains("timed out") {
                                    "TIMEOUT"
                                } else if lowered.contains("cancel") {
                                    "CANCELLED"
                                } else {
                                    "TURN_ERROR"
                                };
                            json!({
                                "turn": ordinal,
                                "reason": "error",
                                "error": {"message": message, "code": code},
                            })
                        }
                    }
                };
                results.push(value);
            }
            _ => {}
        }
    }
    results
}

pub(crate) async fn internal_agents(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let (agents, revision) = state.agents.snapshot();
    Ok(Json(json!({ "agents": agents, "revision": revision })))
}

/// C1.1: one snapshot of dshr sessions for a plugin host half.
///
/// The sidecar builds `sessions`/`sessionProjections` services from this
/// payload; only recent sessions, usage fields, lineage and the bounded
/// `turnOutline` previews (DSH reference budgets: 50/120 characters) are sent.
/// Full prompts, message content and tool results stay on the server.
pub(crate) async fn internal_session_snapshot(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let summaries = state
        .session_summaries()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let store = Arc::clone(&state.store);
    let sessions = tokio::task::spawn_blocking(move || {
        summaries
            .iter()
            .take(50)
            .filter_map(|summary| {
                store
                    .open(summary.id.as_str())
                    .ok()
                    .map(|session| session_summary_entry(&session, &store))
            })
            .collect::<Vec<Value>>()
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(json!({ "sessions": sessions })))
}

/// C5.3: one session entry in the internal snapshot shape.
fn session_summary_entry(
    session: &dshr_session::Session,
    store: &dshr_session_jsonl::SessionStore,
) -> Value {
    let mut usage_events = Vec::new();
    let mut llm_ms = 0_u64;
    let mut turns_detail: Vec<Value> = Vec::new();
    for event in &session.events {
        if let dshr_session::SessionEvent::AssistantMessage {
            seq,
            at,
            turn,
            usage,
            latency_ms,
            ..
        } = event
        {
            let latency = latency_ms.unwrap_or(0);
            llm_ms = llm_ms.saturating_add(latency);
            usage_events.push(json!({
                "seq": seq,
                "at": at,
                "turn": turn.as_str(),
                "input_tokens": usage.input_tokens,
                "output_tokens": usage.output_tokens,
                "cache_creation_input_tokens": usage.cache_creation_input_tokens,
                "cache_read_input_tokens": usage.cache_read_input_tokens,
                "latency_ms": latency,
            }));
            // C5.4b: per-turn history, so projections do not lose the turn
            // boundaries when several steps belong to one turn.
            let key = turn.as_str();
            match turns_detail
                .iter_mut()
                .find(|entry| entry["turn"].as_str() == Some(key))
            {
                Some(entry) => {
                    entry["steps"] = json!(entry["steps"].as_u64().unwrap_or(0) + 1);
                    entry["llm_ms"] = json!(entry["llm_ms"].as_u64().unwrap_or(0) + latency);
                    entry["input_tokens"] =
                        json!(entry["input_tokens"].as_u64().unwrap_or(0) + usage.input_tokens);
                    entry["output_tokens"] =
                        json!(entry["output_tokens"].as_u64().unwrap_or(0) + usage.output_tokens);
                }
                None => turns_detail.push(json!({
                    "turn": key,
                    "steps": 1,
                    "llm_ms": latency,
                    "input_tokens": usage.input_tokens,
                    "output_tokens": usage.output_tokens,
                })),
            }
        }
    }
    let last_seq = session
        .events
        .iter()
        .map(SessionEvent::seq)
        .max()
        .map_or(-1_i64, |seq| i64::try_from(seq).unwrap_or(i64::MAX));
    json!({
        "id": session.header.id.as_str(),
        "title": session.header.title,
        "created_at": session.header.created_at,
        "cwd": session.header.cwd,
        "model": session.header.model,
        "turns": session.turn_count(),
        "steps": usage_events.len(),
        "llm_ms": llm_ms,
        "turns_detail": turns_detail,
        "usage_events": usage_events,
        "turn_outline": turn_outline(session),
        "events": redacted_event_log(session),
        "last_seq": last_seq,
        "parent_session": session.header.parent_session,
        "origin": session.header.origin,
        "delegation_depth": session.header.delegation_depth,
        "root_session": thread_root(store, session),
    })
}

/// Redacted event-log shape shared by the internal snapshot and the JSON-RPC
/// event-log/thread reads. Every journal event keeps its `seq`, DSH-like
/// `type`, timestamp, stable `turn_id` and turn ordinal, but message content
/// and tool results only travel as bounded previews (50/120 characters) or
/// metadata; full prompts, messages and tool results stay on the server.
pub(crate) fn redacted_event_log(session: &dshr_session::Session) -> Vec<Value> {
    use dshr_session::SessionEvent as E;

    let mut turn_ordinals: HashMap<String, usize> = HashMap::new();
    let mut next_ordinal = 0_usize;
    for event in &session.events {
        if let E::TurnStart { turn, .. } = event {
            let key = turn.as_str().to_owned();
            if let std::collections::hash_map::Entry::Vacant(entry) = turn_ordinals.entry(key) {
                next_ordinal += 1;
                entry.insert(next_ordinal);
            }
        }
    }

    let mut events = Vec::with_capacity(session.events.len());
    for event in &session.events {
        let seq = event.seq();
        let at = event.at();
        let mut value = match event {
            E::SessionCreated {
                provider,
                model,
                cwd,
                ..
            } => json!({
                "seq": seq,
                "type": "session/created",
                "at": at,
                "provider": provider,
                "model": model,
                "cwd": cwd,
            }),
            E::TurnStart { turn, .. } => json!({
                "seq": seq,
                "type": "turn/start",
                "at": at,
                "turn_id": turn.as_str(),
                "turn": turn_ordinals.get(turn.as_str()),
            }),
            E::UserMessage { turn, content, .. } => json!({
                "seq": seq,
                "type": "user/message",
                "at": at,
                "turn_id": turn.as_str(),
                "turn": turn_ordinals.get(turn.as_str()),
                "preview": preview_text(content, 50),
                "source": {"kind": "user"},
            }),
            E::AssistantMessage {
                turn,
                content,
                usage,
                stop_reason,
                latency_ms,
                ..
            } => {
                let tool_calls: Vec<Value> = content
                    .iter()
                    .filter_map(|block| match block {
                        ContentBlock::ToolUse { id, name, .. } => {
                            Some(json!({"call_id": id, "name": name}))
                        }
                        _ => None,
                    })
                    .collect();
                json!({
                    "seq": seq,
                    "type": "assistant/message",
                    "at": at,
                    "turn_id": turn.as_str(),
                    "turn": turn_ordinals.get(turn.as_str()),
                    "preview": preview_text(content, 120),
                    "usage": {
                        "input_tokens": usage.input_tokens,
                        "output_tokens": usage.output_tokens,
                        "cache_creation_input_tokens": usage.cache_creation_input_tokens,
                        "cache_read_input_tokens": usage.cache_read_input_tokens,
                    },
                    "latency_ms": latency_ms.unwrap_or(0),
                    "stop_reason": stop_reason.as_ref().and_then(|reason| serde_json::to_value(reason).ok()),
                    "tool_calls": tool_calls,
                })
            }
            E::AssistantAttempt { turn, .. } => json!({
                "seq": seq,
                "type": "assistant/attempt",
                "at": at,
                "turn_id": turn.as_str(),
                "turn": turn_ordinals.get(turn.as_str()),
            }),
            E::ToolResult {
                turn,
                tool_call_id,
                name,
                is_error,
                ..
            } => json!({
                "seq": seq,
                "type": "tool/result",
                "at": at,
                "turn_id": turn.as_str(),
                "turn": turn_ordinals.get(turn.as_str()),
                "tool_call_id": tool_call_id,
                "name": name,
                "is_error": is_error,
            }),
            E::Compaction {
                replaced_until_seq, ..
            } => json!({
                "seq": seq,
                "type": "compaction",
                "at": at,
                "replaced_until_seq": replaced_until_seq,
            }),
            E::TurnEnd { turn, reason, .. } => json!({
                "seq": seq,
                "type": "turn/end",
                "at": at,
                "turn_id": turn.as_str(),
                "turn": turn_ordinals.get(turn.as_str()),
                "reason": serde_json::to_value(reason).ok(),
            }),
        };
        // A malformed journal may carry an event before its turn/start; keep
        // the stable TurnId and omit only the derived ordinal.
        if value.get("turn").is_some_and(Value::is_null)
            && let Some(object) = value.as_object_mut()
        {
            object.remove("turn");
        }
        events.push(value);
    }
    events
}

/// Full redacted thread view for one Session: lineage (root, ancestors and all
/// descendants present in the store), direct children, and the redacted event
/// log of every session in the tree. `side` and `rewind` origins travel as
/// written in the journal header; `TurnId`s stay the durable journal ids.
pub(crate) fn session_thread(
    store: &dshr_session_jsonl::SessionStore,
    id: &str,
) -> dshr_core::Result<Value> {
    let target = store.open(id)?;
    let mut sessions: HashMap<String, dshr_session::Session> = HashMap::new();
    if let Ok(summaries) = store.list() {
        for summary in summaries {
            if let Ok(session) = store.open(summary.id.as_str()) {
                sessions.insert(session.header.id.as_str().to_owned(), session);
            }
        }
    }
    sessions.insert(target.header.id.as_str().to_owned(), target.clone());

    let target_id = target.header.id.as_str().to_owned();
    let mut ancestors: Vec<String> = Vec::new();
    let mut cursor = target
        .header
        .parent_session
        .as_ref()
        .map(|parent| parent.as_str().to_owned());
    for _ in 0..64 {
        let Some(parent_id) = cursor else { break };
        let next = sessions
            .get(&parent_id)
            .and_then(|session| session.header.parent_session.as_ref())
            .map(|parent| parent.as_str().to_owned());
        ancestors.push(parent_id);
        cursor = next;
    }
    ancestors.reverse();
    let root_id = ancestors
        .first()
        .cloned()
        .unwrap_or_else(|| target_id.clone());

    // Collect the whole tree under the root: every descendant of the root,
    // including the target's own subtree. Missing parents stop the walk.
    let mut children_by_parent: HashMap<String, Vec<String>> = HashMap::new();
    for session in sessions.values() {
        if let Some(parent) = &session.header.parent_session {
            children_by_parent
                .entry(parent.as_str().to_owned())
                .or_default()
                .push(session.header.id.as_str().to_owned());
        }
    }
    for children in children_by_parent.values_mut() {
        children.sort();
    }
    let mut lineage_ids: Vec<String> = Vec::new();
    let mut queue: std::collections::VecDeque<String> = std::collections::VecDeque::new();
    queue.push_back(root_id.clone());
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    while let Some(current) = queue.pop_front() {
        if !seen.insert(current.clone()) {
            continue;
        }
        lineage_ids.push(current.clone());
        if let Some(children) = children_by_parent.get(&current) {
            for child in children {
                queue.push_back(child.clone());
            }
        }
    }
    let direct_children: Vec<Value> = children_by_parent
        .get(&target_id)
        .into_iter()
        .flatten()
        .filter_map(|child| sessions.get(child))
        .map(|session| {
            json!({
                "id": session.header.id.as_str(),
                "title": session.header.title,
                "origin": session.header.origin,
                "parent_session": session.header.parent_session,
                "delegation_depth": session.header.delegation_depth,
                "last_seq": session.events.last().map_or(-1_i64, |event| i64::try_from(event.seq()).unwrap_or(i64::MAX)),
            })
        })
        .collect();
    let lineage: Vec<Value> = lineage_ids
        .iter()
        .filter_map(|session_id| sessions.get(session_id))
        .map(|session| {
            json!({
                "session": session.header,
                "events": redacted_event_log(session),
                "last_seq": session.events.last().map_or(-1_i64, |event| i64::try_from(event.seq()).unwrap_or(i64::MAX)),
            })
        })
        .collect();
    Ok(json!({
        "session": target.header,
        "root_session": root_id,
        "parent_session": target.header.parent_session,
        "origin": target.header.origin,
        "delegation_depth": target.header.delegation_depth,
        "ancestors": ancestors,
        "children": direct_children,
        "lineage": lineage,
        "last_seq": target.events.last().map_or(-1_i64, |event| i64::try_from(event.seq()).unwrap_or(i64::MAX)),
    }))
}

/// DSH `turnOutline` fold: every started turn with its `turn/start` seq and
/// bounded first-human-prompt / settled-response previews.
fn turn_outline(session: &dshr_session::Session) -> Vec<Value> {
    let mut turns: Vec<Value> = Vec::new();
    let mut turn_ids: Vec<String> = Vec::new();
    let mut draft = String::new();
    for event in &session.events {
        match event {
            SessionEvent::TurnStart { seq, turn, .. } => {
                let id = turn.as_str().to_owned();
                draft.clear();
                if turn_ids.iter().any(|existing| existing == &id) {
                    continue;
                }
                turn_ids.push(id.clone());
                turns.push(json!({
                    "turn": turns.len() + 1,
                    "seq": seq,
                    "turn_id": id,
                    "prompt": "",
                    "response": "",
                }));
            }
            SessionEvent::UserMessage { content, .. } => {
                if let Some(last) = turns.last_mut()
                    && last["prompt"].as_str().is_some_and(str::is_empty)
                {
                    let preview = preview_text(content, 50);
                    if !preview.is_empty() {
                        last["prompt"] = json!(preview);
                    }
                }
            }
            SessionEvent::AssistantMessage { content, .. } => {
                let preview = preview_text(content, 120);
                if !preview.is_empty() {
                    draft = preview;
                }
            }
            SessionEvent::TurnEnd { .. } => {
                if let Some(last) = turns.last_mut()
                    && !draft.is_empty()
                {
                    last["response"] = json!(std::mem::take(&mut draft));
                } else {
                    draft.clear();
                }
            }
            _ => {}
        }
    }
    turns
}

/// Space-join text blocks, collapse whitespace and cap at `limit` with a
/// trailing ellipsis when clipped (the DSH chat rail preview rule).
fn preview_text(content: &[ContentBlock], limit: usize) -> String {
    let mut text = String::new();
    let mut unread = false;
    let budget = limit.saturating_mul(2);
    for block in content {
        let ContentBlock::Text { text: block_text } = block else {
            continue;
        };
        if text.chars().count() >= budget {
            unread = true;
            break;
        }
        let remaining = budget - text.chars().count();
        let clipped = block_text.chars().count() > remaining;
        let chunk: String = if clipped {
            block_text.chars().take(remaining).collect()
        } else {
            block_text.clone()
        };
        if !text.is_empty() && !chunk.is_empty() {
            text.push(' ');
        }
        text.push_str(&chunk);
        if clipped {
            unread = true;
            break;
        }
    }
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > limit.saturating_sub(1) {
        let trimmed: String = collapsed
            .chars()
            .take(limit.saturating_sub(1))
            .collect::<String>()
            .trim_end()
            .to_owned();
        return format!("{trimmed}…");
    }
    if unread {
        return format!("{collapsed}…");
    }
    collapsed
}

/// Follows `parent_session` links to the thread root (bounded against cycles).
fn thread_root(
    store: &dshr_session_jsonl::SessionStore,
    session: &dshr_session::Session,
) -> String {
    let mut current = session.header.clone();
    for _ in 0..64 {
        let Some(parent) = current.parent_session.as_ref() else {
            return current.id.as_str().to_owned();
        };
        match store.open(parent.as_str()) {
            Ok(parent_session) => current = parent_session.header,
            Err(_) => return parent.as_str().to_owned(),
        }
    }
    current.id.as_str().to_owned()
}

/// C5.3: pushes the current summary of one session to every listener.
///
/// Called after a session is created, renamed or finishes a turn, so the
/// internal feed carries the same shape as the snapshot and the sidecar can
/// apply it incrementally.
pub(crate) async fn publish_session(state: &AppState, id: &str) {
    let store = Arc::clone(&state.store);
    let id = id.to_owned();
    let Ok(Some((summary, entry))) = tokio::task::spawn_blocking(move || {
        let session = store.open(&id).ok()?;
        Some((session.summary(), session_summary_entry(&session, &store)))
    })
    .await
    else {
        return;
    };
    state.cache_session(summary).await;
    let _ = state
        .feed
        .send(json!({"type": "session", "session": entry}));
}

/// C5.5: service calls from a plugin host half carry the per-run internal token
/// instead of the user's bearer token.
/// C5.3: live internal session feed (SSE).
///
/// Same token as the snapshot; `resync` is emitted when a listener fell behind,
/// so it can hydrate again instead of losing updates silently.
pub(crate) async fn internal_session_events(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    Ok(Sse::new(session_feed_stream(state.feed.subscribe())).keep_alive(KeepAlive::default()))
}

/// C5.4: the same feed for the shell, under the ordinary bearer token.
pub(crate) async fn session_feed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    authorize(&state, &headers, query.get("token").map(String::as_str))?;
    Ok(Sse::new(session_feed_stream(state.feed.subscribe())).keep_alive(KeepAlive::default()))
}

/// Models-page live feed: `providers` snapshots, `apply_error` diagnostics and
/// a `resync` marker when a slow listener missed events.
pub(crate) async fn provider_events_feed(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    authorize(&state, &headers, query.get("token").map(String::as_str))?;
    Ok(
        Sse::new(provider_feed_stream(state.provider_events.subscribe()))
            .keep_alive(KeepAlive::default()),
    )
}

fn provider_feed_stream(
    mut receiver: broadcast::Receiver<Value>,
) -> impl futures_util::Stream<Item = Result<Event, Infallible>> {
    async_stream::stream! {
        loop {
            match receiver.recv().await {
                Ok(value) => {
                    let name = value
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or("providers");
                    yield Ok(Event::default().event(name).data(value.to_string()));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    yield Ok(Event::default().event("resync").data("{\"reason\":\"lagged\"}"));
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    }
}

/// One stream shape for both feeds: `session` frames plus a `resync` marker when
/// a slow listener missed events, so it can hydrate again.
fn session_feed_stream(
    mut receiver: broadcast::Receiver<Value>,
) -> impl futures_util::Stream<Item = Result<Event, Infallible>> {
    async_stream::stream! {
        loop {
            match receiver.recv().await {
                Ok(value) => {
                    yield Ok(Event::default().event("session").data(value.to_string()));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    yield Ok(Event::default().event("resync").data("{\"reason\":\"lagged\"}"));
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    }
}
