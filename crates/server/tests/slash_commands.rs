use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use dshr_agent::PermissionMode;
use dshr_llm::{StopReason, StreamChunk};
use dshr_llm_mock::ScriptedProvider;
use dshr_server::{AppState, ServerConfig, router};
use dshr_session_jsonl::SessionStore;
use dshr_tools::ToolRegistry;
use serde_json::{Value, json};
use tower::ServiceExt;

fn state(dir: &std::path::Path) -> AppState {
    let provider = Arc::new(ScriptedProvider::new(
        "test-model",
        vec![vec![
            StreamChunk::Start {
                model: "test-model".into(),
            },
            StreamChunk::TextDelta {
                text: "pong".into(),
            },
            StreamChunk::Done {
                stop_reason: StopReason::EndTurn,
            },
        ]],
    ));
    AppState::new(
        ServerConfig {
            bind: "127.0.0.1:0".parse().expect("addr"),
            token: "test-token".into(),
            workspace: PathBuf::from(dir),
            mode: PermissionMode::DangerFull,
            system_prompt: "test".into(),
            max_steps: 4,
            max_tokens: 64,
            output_limit: 10_000,
            rate_limit_per_min: 0,
            auto_title: false,
            home: dir.to_path_buf(),
            profile: "default".into(),
            cordis_plugins: Vec::new(),
            plugins: None,
            allow_plugin_routes_lan: false,
            allow_unsafe_eval: false,
            internal_token: None,
            wasm: None,
            language: "en".into(),
            sandbox: dshr_config::SandboxConfig::default(),
        },
        provider,
        Arc::new(ToolRegistry::with_builtin()),
        Arc::new(SessionStore::new(dir.join("sessions"))),
    )
}

async fn call_json(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let request = request
        .header("content-type", "application/json")
        .body(if body.is_null() {
            Body::empty()
        } else {
            Body::from(body.to_string())
        })
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, value)
}

async fn create_session(app: &axum::Router) -> String {
    let (status, created) =
        call_json(app, "POST", "/v1/sessions", Some("test-token"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{created}");
    created["session"]["id"].as_str().expect("id").to_owned()
}

#[tokio::test]
async fn catalog_matches_dsh_0_3_0_rc_4_descriptors() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;
    let (status, body) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}/commands"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let commands = body["commands"].as_array().expect("commands");
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|row| row["name"].as_str())
        .collect();
    assert_eq!(
        names,
        [
            "goal",
            "plan",
            "feedback",
            "compact",
            "permission",
            "export"
        ]
    );
    assert_eq!(commands[0]["definitionId"], "@deepseek-ai/dsh-command-goal");
    assert_eq!(commands[0]["input"]["attachments"], true);
    assert_eq!(
        commands[0]["input"]["hint"],
        "[<objective>|clear|edit <objective>|pause|resume]"
    );
    assert_eq!(commands[1]["definitionId"], "@deepseek-ai/dsh-plan-mode");
    assert_eq!(commands[1]["input"]["hint"], "[off|message]");
    assert_eq!(
        commands[2]["definitionId"],
        "@deepseek-ai/dsh-command-feedback"
    );
    assert_eq!(commands[2]["input"]["hint"], "<text>");
    assert!(commands[3].get("input").is_none(), "compact takes no input");
    assert_eq!(
        commands[4]["definitionId"],
        "@deepseek-ai/dsh-permission-presets"
    );
    assert_eq!(commands[4]["input"]["hint"], "<preset>");
    assert_eq!(
        commands[5]["definitionId"],
        "@deepseek-ai/dsh-session-log-export"
    );
    assert!(commands[5].get("input").is_none(), "export takes no input");
}

#[tokio::test]
async fn command_routes_require_auth_and_an_existing_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let (status, _) = call_json(
        &app,
        "GET",
        "/v1/sessions/missing/commands",
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call_json(
        &app,
        "POST",
        "/v1/sessions/missing/commands/execute",
        Some("test-token"),
        json!({"line": "/export", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let id = create_session(&app).await;
    let (status, _) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}/commands"),
        None,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn export_and_compact_execute_without_a_user_message() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;

    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/export", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["matched"], true);
    assert_eq!(body["result"]["kind"], "success");
    assert_eq!(body["result"]["text"], "Session log download requested.");

    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/compact", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["kind"], "success");
    assert_eq!(body["result"]["text"], "No compactable history yet.");

    // A command line never enters the transcript as a user message.
    let (_, session) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(session["messages"].as_array().expect("messages").len(), 0);

    // `/export`'s browser download is a ZIP archive named after the session.
    let request = Request::builder()
        .method("GET")
        .uri(format!(
            "/v1/sessions/{id}/export?token=test-token&format=zip"
        ))
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/zip")
    );
    assert!(
        response
            .headers()
            .get("content-disposition")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.contains(&format!("{id}.zip"))),
        "attachment filename"
    );
    let archive = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("archive");
    assert!(archive.starts_with(b"PK\x03\x04"), "zip magic");
}

#[tokio::test]
async fn permission_preset_applies_to_the_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;
    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/permission read-only", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["kind"], "success", "{body}");
    let (_, permission) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}/permission"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(permission["access"], "read_only");
    // Unknown presets are a handler error, not a silent success.
    let (_, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/permission nope", "attachments": []}),
    )
    .await;
    assert_eq!(body["result"]["kind"], "error");
}

#[tokio::test]
async fn plan_switches_to_plan_preset_and_restores_previous_preset() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;

    let (status, _) = call_json(
        &app,
        "PUT",
        &format!("/v1/sessions/{id}/permission"),
        Some("test-token"),
        json!({"preset": "coding"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, before) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(before["session"]["preset"], "coding");

    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/plan", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["kind"], "success", "{body}");
    let (_, during) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(during["session"]["preset"], "plan");
    assert!(
        during["system_prompt"]
            .as_str()
            .expect("system prompt")
            .to_lowercase()
            .contains("plan"),
        "the Plan preset policy reaches the next turn: {during}"
    );
    let (_, permission) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}/permission"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(permission["preset"], "plan");

    let (_, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/plan off", "attachments": []}),
    )
    .await;
    assert_eq!(body["result"]["kind"], "success", "{body}");
    let (_, after) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(after["session"]["preset"], "coding");
}

#[tokio::test]
async fn plan_message_starts_a_turn_under_the_plan_preset() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;

    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/plan inspect first", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["kind"], "success", "{body}");

    // The normal turn handler received the message; wait for its reply.
    let mut session = Value::Null;
    for _ in 0..100 {
        let (_, value) = call_json(
            &app,
            "GET",
            &format!("/v1/sessions/{id}"),
            Some("test-token"),
            Value::Null,
        )
        .await;
        session = value;
        if session["messages"]
            .as_array()
            .is_some_and(|messages| !messages.is_empty())
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(session["session"]["preset"], "plan");
    let messages = session["messages"].as_array().expect("messages");
    assert!(
        messages.iter().any(|message| {
            message["role"] == "user"
                && message["content"].as_array().is_some_and(|blocks| {
                    blocks.iter().any(|block| {
                        block["text"]
                            .as_str()
                            .is_some_and(|text| text.contains("inspect first"))
                    })
                })
        }),
        "the /plan message becomes a normal user turn: {session}"
    );
    assert!(
        messages
            .iter()
            .any(|message| message["role"] == "assistant"),
        "the next turn runs under the plan preset: {session}"
    );
    assert!(
        messages
            .iter()
            .all(|message| !format!("{message}").contains("/plan inspect first")),
        "the command line itself never enters the transcript"
    );
}

#[tokio::test]
async fn feedback_is_recorded_to_the_feedback_store() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;
    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/feedback the menu works", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["result"]["kind"], "success", "{body}");
    let text = std::fs::read_to_string(dir.path().join("feedback.jsonl"))
        .expect("feedback store written before the success");
    let entry: Value = serde_json::from_str(text.lines().last().expect("line")).expect("json");
    assert_eq!(entry["kind"], "feedback");
    assert_eq!(entry["session_id"], id);
    assert_eq!(entry["text"], "the menu works");

    // Empty feedback is refused and appends nothing.
    let before = text.lines().count();
    let (_, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/feedback", "attachments": []}),
    )
    .await;
    assert_eq!(body["result"]["kind"], "error", "{body}");
    assert_eq!(
        std::fs::read_to_string(dir.path().join("feedback.jsonl"))
            .expect("store")
            .lines()
            .count(),
        before
    );

    // A store write failure is reported explicitly, never a false success.
    let store_path = dir.path().join("feedback.jsonl");
    std::fs::remove_file(&store_path).expect("remove store");
    std::fs::create_dir(&store_path).expect("block store path");
    let (_, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/feedback cannot record", "attachments": []}),
    )
    .await;
    assert_eq!(body["result"]["kind"], "error", "{body}");
    assert!(
        body["result"]["text"]
            .as_str()
            .is_some_and(|text| text.contains("not recorded")),
        "{body}"
    );
}

#[tokio::test]
async fn goal_is_reported_as_unsupported_not_false_success() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;
    for line in ["/goal ship the fix", "/goal", "/goal clear"] {
        let (status, body) = call_json(
            &app,
            "POST",
            &format!("/v1/sessions/{id}/commands/execute"),
            Some("test-token"),
            json!({"line": line, "attachments": []}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{line}: {body}");
        assert_eq!(body["matched"], true, "{line}: {body}");
        assert_eq!(body["result"]["kind"], "error", "{line}: {body}");
        assert!(
            body["result"]["text"]
                .as_str()
                .is_some_and(|text| text.contains("not supported")),
            "{line}: {body}"
        );
    }
}

#[tokio::test]
async fn attachments_are_refused_for_commands_without_input_attachments() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;
    let (_, initial) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}/permission"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    let (_, initial_session) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    for line in [
        "/compact",
        "/feedback the menu works",
        "/permission read-only",
        "/export",
        "/plan off",
        "/plan inspect first",
    ] {
        let (status, body) = call_json(
            &app,
            "POST",
            &format!("/v1/sessions/{id}/commands/execute"),
            Some("test-token"),
            json!({"line": line, "attachments": [{"type": "file", "receiptId": "r1"}]}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{line}: {body}");
        assert_eq!(body["matched"], true, "{line}: {body}");
        assert_eq!(body["result"]["kind"], "error", "{line}: {body}");
        assert!(
            body["result"]["text"]
                .as_str()
                .is_some_and(|text| text.contains("Attachments")),
            "{line}: {body}"
        );
    }
    let (_, after) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}/permission"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(after, initial, "refused commands change nothing");
    assert!(
        !dir.path().join("feedback.jsonl").exists(),
        "refused feedback writes no store entry"
    );
    let (_, session) = call_json(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Value::Null,
    )
    .await;
    assert_eq!(
        session["messages"].as_array().expect("messages").len(),
        0,
        "refused /plan message starts no turn"
    );
    assert_eq!(
        session["session"]["preset"], initial_session["session"]["preset"],
        "refused /plan changes no preset"
    );
}

#[tokio::test]
async fn unknown_command_is_not_matched() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let id = create_session(&app).await;
    let (status, body) = call_json(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/commands/execute"),
        Some("test-token"),
        json!({"line": "/unknown foo", "attachments": []}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["matched"], false, "{body}");
}
