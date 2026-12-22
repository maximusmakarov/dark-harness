//! `/`-command host surface for the official React shell (I2, t4).
//!
//! Mirrors the two `remote.commands` calls the vendored official
//! `ui-commands` client makes: the session command catalog and the
//! `command.execute` transaction. The six first-party commands keep the
//! reference catalog descriptors (`definitionId`, `name`, `description`,
//! `input.hint`, `attachments`) so the official client renders the same
//! titles, descriptions, icons and argument claims as DSH 0.3.0-rc.4.
//! A command line is never logged as a user message here: execution only
//! returns the command outcome to the client.

use std::collections::{HashMap, HashSet};
use std::io::Write as _;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use dshr_agent::{PermissionMode, TurnPreset};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::security_audit::{self, FULL_ACCESS_ACK};
use crate::{AppState, authorize, not_found};

/// Previous preset per session to restore on `/plan off`. The durable session
/// header only records the active preset, so the process keeps the prior key
/// while plan mode is on.
fn plan_previous() -> &'static Mutex<HashMap<String, Option<String>>> {
    static PREVIOUS: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();
    PREVIOUS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Read the effective preset and access level of one session.
async fn preset_and_access(
    state: &AppState,
    id: &str,
) -> Result<(Option<TurnPreset>, Option<PermissionMode>), String> {
    let session = state.store.open(id).map_err(|error| error.to_string())?;
    let runtime = state.runtime(id).await;
    let preset = (*runtime.preset.lock().await).or_else(|| {
        session
            .header
            .preset
            .as_deref()
            .and_then(TurnPreset::from_key)
    });
    let access = (*runtime.access.lock().await).or_else(|| {
        session
            .header
            .access
            .as_deref()
            .and_then(PermissionMode::from_key)
    });
    Ok((preset, access))
}

/// Persist one preset in the durable header and mirror it into the runtime the
/// next turn reads.
async fn write_preset(
    state: &AppState,
    id: &str,
    preset: Option<TurnPreset>,
    access: Option<PermissionMode>,
) -> Result<(), String> {
    state
        .store
        .set_permission(
            id,
            preset.map(TurnPreset::key),
            access.map(PermissionMode::key),
        )
        .map_err(|error| error.to_string())?;
    let runtime = state.runtime(id).await;
    *runtime.preset.lock().await = preset;
    Ok(())
}

/// Switch the session to the Plan preset, remembering the preset to restore.
async fn enable_plan(state: &AppState, id: &str) -> Result<(), String> {
    let (current, access) = preset_and_access(state, id).await?;
    if current != Some(TurnPreset::Plan) {
        plan_previous()
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(id.to_owned(), current.map(|preset| preset.key().to_owned()));
    }
    write_preset(state, id, Some(TurnPreset::Plan), access).await
}

/// Leave the Plan preset and restore the preset that was active before it.
/// Returns false when plan mode was already inactive.
async fn disable_plan(state: &AppState, id: &str) -> Result<bool, String> {
    let (current, access) = preset_and_access(state, id).await?;
    if current != Some(TurnPreset::Plan) {
        return Ok(false);
    }
    let saved = plan_previous()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .remove(id);
    let restored = match saved {
        Some(previous) => previous
            .as_deref()
            .and_then(TurnPreset::from_key)
            .filter(|preset| *preset != TurnPreset::Plan),
        None => Some(TurnPreset::Coding),
    };
    write_preset(state, id, restored, access).await?;
    Ok(true)
}

/// Append one feedback remark to the home-scoped feedback store. The write is
/// flushed before the command reports success; a failure is reported as an
/// explicit "not recorded" error.
fn record_feedback(state: &AppState, id: &str, text: &str) -> Result<(), String> {
    let recorded_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let entry = json!({
        "kind": "feedback",
        "session_id": id,
        "text": text,
        "recorded_at": recorded_at,
    });
    let mut line = serde_json::to_string(&entry).map_err(|error| error.to_string())?;
    line.push('\n');
    let path = state.config.home.join("feedback.jsonl");
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| error.to_string())?;
    file.write_all(line.as_bytes())
        .map_err(|error| error.to_string())?;
    file.sync_data().map_err(|error| error.to_string())?;
    Ok(())
}

/// The descriptor list the official `CommandUiRuntime` renders as menu rows.
/// The order after the usage-ranked rows is the catalog order; the client
/// reorders the eight built-in rows into Add/Commands itself.
pub(crate) fn command_catalog() -> Value {
    json!({
        "commands": [
            {
                "definitionId": "@deepseek-ai/dsh-command-goal",
                "name": "goal",
                "description": "Set or view the goal for a long-running task",
                "input": {
                    "hint": "[<objective>|clear|edit <objective>|pause|resume]",
                    "attachments": true
                }
            },
            {
                "definitionId": "@deepseek-ai/dsh-plan-mode",
                "name": "plan",
                "description": "Enter or leave plan mode",
                "input": { "hint": "[off|message]", "attachments": true }
            },
            {
                "definitionId": "@deepseek-ai/dsh-command-feedback",
                "name": "feedback",
                "description": "Record feedback about this session",
                "input": { "hint": "<text>" }
            },
            {
                "definitionId": "@deepseek-ai/dsh-command-compact",
                "name": "compact",
                "description": "Compact older conversation history"
            },
            {
                "definitionId": "@deepseek-ai/dsh-permission-presets",
                "name": "permission",
                "description": "Switch the permission preset (sandbox mode + approval policy)",
                "input": { "hint": "<preset>" }
            },
            {
                "definitionId": "@deepseek-ai/dsh-session-log-export",
                "name": "export",
                "description": "Download this Session log as a ZIP archive"
            }
        ]
    })
}

/// The host-side command name behind a sidecar `cmd__<plugin>__<name>` tool.
fn plugin_command_name(tool_name: &str) -> Option<&str> {
    let rest = tool_name.strip_prefix("cmd__")?;
    rest.rsplit_once("__")
        .map(|(_, name)| name)
        .filter(|name| !name.is_empty())
}

/// `GET /v1/sessions/{id}/commands` — the host catalog for one session.
pub(crate) async fn list_commands(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    // A missing session is a 404, matching every other session route.
    state.store.open(&id).map_err(not_found)?;
    let mut catalog = command_catalog();
    let mut seen: HashSet<String> = catalog["commands"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|command| command["name"].as_str().map(str::to_owned))
        .collect();
    if let Some(commands) = catalog.get_mut("commands").and_then(Value::as_array_mut) {
        for tool in state.tools.definitions() {
            let Some(name) = plugin_command_name(&tool.name) else {
                continue;
            };
            if !seen.insert(name.to_owned()) {
                continue;
            }
            let mut descriptor = json!({
                "definitionId": format!("dshr-plugin:{}", tool.name),
                "name": name,
                "description": tool.description,
            });
            if let Some(meta) = tool.input_schema.get("x-dshr-command") {
                if let Some(hint) = meta.get("hint").and_then(Value::as_str) {
                    descriptor["input"] = json!({ "hint": hint });
                }
                if meta.get("attachments").and_then(Value::as_bool) == Some(true) {
                    if !descriptor["input"].is_object() {
                        descriptor["input"] = json!({});
                    }
                    descriptor["input"]["attachments"] = json!(true);
                }
            }
            commands.push(descriptor);
        }
    }
    Ok(Json(catalog))
}

#[derive(Debug, Deserialize)]
pub(crate) struct ExecuteBody {
    pub(crate) line: String,
    #[serde(default)]
    pub(crate) attachments: Vec<Value>,
}

fn outcome_success(text: impl Into<String>) -> Value {
    json!({ "kind": "success", "text": text.into() })
}

fn outcome_error(text: impl Into<String>) -> Value {
    json!({ "kind": "error", "text": text.into() })
}

fn matched(result: Value) -> Json<Value> {
    Json(json!({ "matched": true, "result": result }))
}

fn unmatched() -> Json<Value> {
    Json(json!({ "matched": false }))
}

/// Resolve the typed spelling to one of the six host command names.
fn canonical_name(name: &str) -> Option<&'static str> {
    match name {
        "goal" | "目标" => Some("goal"),
        "plan" | "计划" => Some("plan"),
        "feedback" | "反馈" => Some("feedback"),
        "compact" | "压缩" => Some("compact"),
        "permission" | "权限" => Some("permission"),
        "export" | "导出" => Some("export"),
        _ => None,
    }
}

/// Display names used when `/permission` is called without arguments.
fn permission_label(mode: Option<PermissionMode>) -> &'static str {
    match mode {
        Some(PermissionMode::ReadOnly) => "read-only",
        Some(PermissionMode::DangerFull) => "danger-full-access",
        Some(PermissionMode::AutoReview) => "auto",
        _ => "workspace-write",
    }
}

/// Map the official permission preset spellings (and Dark Harness access keys)
/// onto one access mode.
fn permission_mode(name: &str) -> Option<PermissionMode> {
    match name {
        "read-only" | "read_only" | "readonly" => Some(PermissionMode::ReadOnly),
        "workspace-write" | "workspace_write" | "workspace" => Some(PermissionMode::WorkspaceWrite),
        "danger-full-access" | "danger_full" | "full-access" | "full_access" => {
            Some(PermissionMode::DangerFull)
        }
        "auto" | "auto-review" | "auto_review" => Some(PermissionMode::AutoReview),
        _ => None,
    }
}

/// Apply one permission preset to a session (the `/permission <preset>` host
/// handler). Keeps the existing session preset and mirrors the access into the
/// runtime's live policy reader, the durable header, and the security audit.
async fn set_permission(
    state: &AppState,
    id: &str,
    requested: PermissionMode,
) -> Result<(), String> {
    let session = state.store.open(id).map_err(|error| error.to_string())?;
    let runtime = state.runtime(id).await;
    let current = (*runtime.access.lock().await).or_else(|| {
        session
            .header
            .access
            .as_deref()
            .and_then(PermissionMode::from_key)
    });
    let preset = (*runtime.preset.lock().await).or_else(|| {
        session
            .header
            .preset
            .as_deref()
            .and_then(TurnPreset::from_key)
    });
    *runtime.access.lock().await = Some(requested);
    *runtime
        .live_access
        .write()
        .unwrap_or_else(|error| error.into_inner()) = Some(requested);
    if requested == PermissionMode::DangerFull {
        crate::turn_api::approve_pending(&runtime).await;
    }
    state
        .store
        .set_permission(id, preset.map(TurnPreset::key), Some(requested.key()))
        .map_err(|error| error.to_string())?;
    if current != Some(requested) {
        security_audit::record_access_change(
            &state.config.home,
            id,
            current.map(PermissionMode::key),
            Some(requested.key()),
            (requested == PermissionMode::DangerFull).then_some(FULL_ACCESS_ACK),
        );
    }
    Ok(())
}

/// Execute one `/command` line for the session. Returns `{matched:false}` for
/// a name outside the catalog so the composer keeps its normal prompt path.
pub(crate) async fn execute_command(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<ExecuteBody>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    state.store.open(&id).map_err(not_found)?;
    let line = body.line.trim();
    let Some(rest) = line.strip_prefix('/') else {
        return Ok(unmatched());
    };
    let split = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let (typed_name, args) = rest.split_at(split);
    let args = args.trim();
    let Some(name) = canonical_name(typed_name) else {
        return execute_plugin_command(&state, &id, typed_name, args, &body.attachments).await;
    };
    let has_attachments = !body.attachments.is_empty();
    if has_attachments && matches!(name, "feedback" | "compact" | "permission" | "export") {
        return Ok(matched(outcome_error(format!(
            "Attachments are not supported by /{name}."
        ))));
    }
    let result = match name {
        "goal" => execute_goal(args),
        "plan" => execute_plan(&state, &id, args, has_attachments).await,
        "feedback" => {
            if args.is_empty() {
                outcome_error("Feedback text is required. Usage: /feedback <text>")
            } else {
                match record_feedback(&state, &id, args) {
                    Ok(()) => outcome_success("Feedback recorded."),
                    Err(error) => outcome_error(format!("Feedback was not recorded: {error}")),
                }
            }
        }
        "compact" => {
            if !args.is_empty() {
                outcome_error("Usage: /compact (no arguments)")
            } else {
                execute_compact(&state, &id).await
            }
        }
        "permission" => {
            if args.is_empty() {
                let session = state.store.open(&id).map_err(not_found)?;
                let runtime = state.runtime(&id).await;
                let current = (*runtime.access.lock().await).or_else(|| {
                    session
                        .header
                        .access
                        .as_deref()
                        .and_then(PermissionMode::from_key)
                });
                outcome_success(format!(
                    "current preset {} (available: read-only, workspace-write, danger-full-access, auto)",
                    permission_label(current)
                ))
            } else {
                match permission_mode(args) {
                    Some(mode) => match set_permission(&state, &id, mode).await {
                        Ok(()) => outcome_success(format!(
                            "Permission preset set to {}.",
                            permission_label(Some(mode))
                        )),
                        Err(error) => outcome_error(error),
                    },
                    None => outcome_error(format!(
                        "unknown preset \"{args}\" (available: read-only, workspace-write, danger-full-access, auto)"
                    )),
                }
            }
        }
        "export" => {
            if !args.is_empty() {
                outcome_error("The Web /export command does not accept a path.")
            } else {
                outcome_success("Session log download requested.")
            }
        }
        _ => return Ok(unmatched()),
    };
    Ok(matched(result))
}

fn plugin_command_tool(state: &AppState, name: &str) -> Option<String> {
    state
        .tools
        .definitions()
        .into_iter()
        .find_map(|tool| (plugin_command_name(&tool.name) == Some(name)).then_some(tool.name))
}

/// The same activation directive the AgentTeams command's agent/pre-step
/// boundary would add: `/agent-teams` is a host command, so its message must
/// instruct the captain to use the installed AgentTeams tools.
fn agent_teams_activation_directive(goal: &str) -> String {
    format!(
        "The user invoked an AgentTeams slash command. Follow the AgentTeams protocol from the installed agent_teams_* tool descriptions. Inspect existing team state with agent_teams_status when needed.\n\
Respect the current team state. Continue an existing plan or team without recreating it. Only when no current team exists, call agent_teams_create with approval=\"required\". Build the complete staged roster and DAG, then stop and ask the user to review the Web plan. Do not approve or start it in this same turn.\n\
Goal: {goal}"
    )
}

async fn submit_slash_turn(state: &AppState, id: &str, prompt: String) -> Result<(), StatusCode> {
    let token = format!("Bearer {}", state.config.token);
    let Ok(authorization) = HeaderValue::from_str(&token) else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::AUTHORIZATION, authorization);
    let request = crate::turn_api::TurnRequest {
        prompt,
        preset: None,
        access: None,
        acknowledge: None,
        attachments: Vec::new(),
    };
    crate::turn_api::start_turn(
        State(state.clone()),
        Path(id.to_owned()),
        headers,
        Json(request),
    )
    .await
    .map(|_| ())
}

/// Plugin slash commands are the `cmd__<plugin>__<name>` tools exposed by the
/// Cordis sidecar. AgentTeams' activation command is a host-command boundary:
/// it starts one captain turn carrying the directive rather than forwarding
/// the slash text as a literal prompt.
async fn execute_plugin_command(
    state: &AppState,
    id: &str,
    name: &str,
    args: &str,
    attachments: &[Value],
) -> Result<Json<Value>, StatusCode> {
    let Some(tool_name) = plugin_command_tool(state, name) else {
        return Ok(unmatched());
    };
    if name == "agent-teams" {
        if !attachments.is_empty() {
            return Ok(matched(outcome_error(
                "Attachments are not supported by /agent-teams.",
            )));
        }
        let goal = args.trim();
        if goal.is_empty() {
            return Ok(matched(outcome_error(
                "Usage: /agent-teams [--profile <name>] <goal>",
            )));
        }
        return Ok(
            match submit_slash_turn(state, id, agent_teams_activation_directive(goal)).await {
                Ok(()) => matched(outcome_success(
                    "AgentTeams activated — the captain will assemble the team.",
                )),
                Err(StatusCode::CONFLICT) => matched(outcome_error(
                    "AgentTeams was not started because the session is busy.",
                )),
                Err(status) => matched(outcome_error(format!(
                    "AgentTeams could not start the captain turn (HTTP {}).",
                    status.as_u16()
                ))),
            },
        );
    }
    let session = state.store.open(id).map_err(not_found)?;
    let cwd = if session.header.cwd.trim().is_empty() {
        state.config.workspace.clone()
    } else {
        std::path::PathBuf::from(&session.header.cwd)
    };
    let ctx = dshr_tools::ToolCtx {
        cwd,
        session_id: id.parse().map_err(|_| StatusCode::BAD_REQUEST)?,
        output_limit: crate::settings_api::effective_quality(state).output_limit_chars,
        spill_dir: state.config.workspace.join(".dshr/spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    match state
        .tools
        .execute(&tool_name, json!({ "args": args }), &ctx)
        .await
    {
        Ok(outcome) => {
            let result = match serde_json::from_str::<Value>(&outcome.content) {
                Ok(value) if value.is_object() => value,
                _ if outcome.is_error => outcome_error(outcome.content),
                _ => outcome_success(outcome.content),
            };
            Ok(matched(result))
        }
        Err(error) => Ok(matched(outcome_error(error.to_string()))),
    }
}

fn execute_goal(_args: &str) -> Value {
    outcome_error(
        "Goals are not supported in this build: there is no durable goal loop to store or read one; use /plan or a prompt instead.",
    )
}

/// `/plan` switches the session to the Plan preset and stores it durably.
/// `/plan off` restores the preset that was active before plan mode.
/// `/plan <message>` enables plan mode and starts the message as the next turn
/// through the same turn handler the composer uses; unsupported inputs get an
/// explicit error instead of being swallowed.
async fn execute_plan(state: &AppState, id: &str, args: &str, has_attachments: bool) -> Value {
    if has_attachments {
        return outcome_error(if args == "off" {
            "Attachments cannot accompany /plan off."
        } else {
            "Attachments cannot be forwarded by /plan."
        });
    }
    if args == "off" {
        return match disable_plan(state, id).await {
            Ok(true) => outcome_success("Plan mode off."),
            Ok(false) => outcome_success("Plan mode is already inactive."),
            Err(error) => outcome_error(format!("Could not leave plan mode: {error}")),
        };
    }
    if args.is_empty() {
        return match enable_plan(state, id).await {
            Ok(()) => outcome_success("Plan mode on. Use /plan off to leave."),
            Err(error) => outcome_error(format!("Could not enter plan mode: {error}")),
        };
    }
    if let Err(error) = enable_plan(state, id).await {
        return outcome_error(format!("Could not enter plan mode: {error}"));
    }
    let token = format!("Bearer {}", state.config.token);
    let Ok(authorization) = HeaderValue::from_str(&token) else {
        return outcome_error(
            "Plan mode is on, but the message could not be sent (invalid server token).",
        );
    };
    let mut headers = HeaderMap::new();
    headers.insert(header::AUTHORIZATION, authorization);
    let request = crate::turn_api::TurnRequest {
        prompt: args.to_owned(),
        preset: None,
        access: None,
        acknowledge: None,
        attachments: Vec::new(),
    };
    match crate::turn_api::start_turn(
        State(state.clone()),
        Path(id.to_owned()),
        headers,
        Json(request),
    )
    .await
    {
        Ok(_) => outcome_success("Plan mode on. Use /plan off to leave."),
        Err(StatusCode::CONFLICT) => {
            outcome_error("Plan mode is on, but the session is busy; the message was not sent.")
        }
        Err(status) => outcome_error(format!(
            "Plan mode is on, but the message could not be sent (HTTP {}).",
            status.as_u16()
        )),
    }
}

async fn execute_compact(state: &AppState, id: &str) -> Value {
    let mut session = match state.store.open(id) {
        Ok(session) => session,
        Err(error) => return outcome_error(error.to_string()),
    };
    let provider = state.provider();
    let config = dshr_compaction::CompactionConfig {
        threshold_tokens: 0,
        keep_last_turns: 1,
        max_summary_tokens: 1024,
    };
    match dshr_compaction::maybe_compact(
        provider.as_ref(),
        &mut session,
        &state.store,
        &config,
        CancellationToken::new(),
    )
    .await
    {
        Ok(true) => outcome_success("Compacted older conversation history."),
        Ok(false) => outcome_success("No compactable history yet."),
        Err(error) => outcome_error(format!("Compaction failed: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_command_names_survive_the_scoped_tool_prefix() {
        assert_eq!(
            plugin_command_name("cmd__@nanmicoder/dsh-agent-teams__agent-teams"),
            Some("agent-teams")
        );
        assert_eq!(
            plugin_command_name("cmd__my-plugin__profile-one"),
            Some("profile-one")
        );
        assert_eq!(
            plugin_command_name("cordis__my-plugin__agent_teams_status"),
            None
        );
    }

    #[test]
    fn agent_teams_activation_directive_carries_the_goal() {
        let directive = agent_teams_activation_directive("fix the failing test");
        assert!(directive.contains("Goal: fix the failing test"));
        assert!(directive.contains("approval=\"required\""));
        assert!(directive.contains("agent_teams_status"));
    }
}
