//! Quality settings endpoint: effective limits, live user-layer writes, reset
//! to server defaults and the discovered instruction/skill inventory.
//!
//! TLA model: `formal/SettingsWrite.tla` — `NoLostUpdate`,
//! `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`,
//! `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes`
//! (`SettingsWrite.cfg`; crash-window counterexample in
//! `formal/counterexamples/SettingsWriteCrashWindow.cfg`).

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use dshr_agent::PermissionMode;
use dshr_llm::{LlmProvider, StreamChunk};
use dshr_llm_mock::ScriptedProvider;
use dshr_server::{AppState, ServerConfig, router};
use dshr_session_jsonl::SessionStore;
use dshr_tools::ToolRegistry;
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "quality-token";

fn state(dir: &std::path::Path) -> AppState {
    state_with_profile(dir, "default")
}

fn state_with_profile(dir: &std::path::Path, profile: &str) -> AppState {
    let provider = Arc::new(ScriptedProvider::new(
        "test-model",
        vec![vec![StreamChunk::Done {
            stop_reason: dshr_llm::StopReason::EndTurn,
        }]],
    ));
    AppState::new(
        ServerConfig {
            bind: "127.0.0.1:0".parse().expect("addr"),
            token: TOKEN.into(),
            workspace: PathBuf::from(dir),
            mode: PermissionMode::DangerFull,
            system_prompt: "test".into(),
            max_steps: 64,
            max_tokens: 4096,
            output_limit: 30_000,
            rate_limit_per_min: 0,
            auto_title: false,
            home: dir.to_path_buf(),
            profile: profile.into(),
            cordis_plugins: Vec::new(),
            plugins: None,
            allow_plugin_routes_lan: false,
            allow_unsafe_eval: false,
            internal_token: None,
            wasm: None,
            language: "en".into(),
            sandbox: dshr_config::SandboxConfig::default(),
        },
        provider as Arc<dyn LlmProvider>,
        Arc::new(ToolRegistry::with_builtin()),
        Arc::new(SessionStore::new(dir.join("sessions"))),
    )
}

fn write(path: &std::path::Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent");
    }
    std::fs::write(path, text).expect("write");
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let value = if bytes.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}))
    };
    (status, value)
}

#[tokio::test]
async fn reports_effective_limits_and_the_recommended_reasoning_default() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "model:\n  provider: deepseek-account\n  name: deepseek-flash\n",
    )
    .expect("seed");
    std::fs::write(dir.path().join("AGENTS.md"), "project rules\n").expect("agents");
    let skill = dir.path().join(".dshr/skills/demo");
    std::fs::create_dir_all(&skill).expect("skill dir");
    std::fs::write(skill.join("SKILL.md"), "demo skill\n").expect("skill file");
    let app = router(state(dir.path()));

    let (status, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["max_steps"], 64);
    assert_eq!(body["max_tokens"], 4096);
    assert_eq!(body["output_limit_chars"], 30_000);
    assert_eq!(body["compaction"]["threshold_tokens"], 100_000);
    assert_eq!(body["compaction"]["keep_last_turns"], 2);
    assert_eq!(body["compaction"]["max_summary_tokens"], 1024);
    assert_eq!(body["reasoning_effort"]["level"], "high");
    assert_eq!(body["reasoning_effort"]["source"], "default");
    let agents = body["instructions"]["agents"].as_array().expect("agents");
    assert!(
        agents.iter().any(|entry| entry["path"]
            .as_str()
            .unwrap_or_default()
            .ends_with("AGENTS.md")),
        "{body}"
    );
    let skills = body["instructions"]["skills"].as_array().expect("skills");
    assert!(skills.iter().any(|entry| entry["name"] == "demo"), "{body}");
}

#[tokio::test]
async fn saves_limits_live_and_resets_to_server_defaults() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "version: 1\nsession:\n  auto_title: true\n",
    )
    .expect("seed");
    let app = router(state(dir.path()));

    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({
            "max_steps": 12,
            "max_tokens": 8192,
            "output_limit_chars": 20000,
            "compaction_threshold_tokens": 50000,
            "compaction_keep_last_turns": 3,
            "compaction_max_summary_tokens": 2048
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["max_steps"], 12);
    assert_eq!(body["max_tokens"], 8192);
    assert_eq!(body["output_limit_chars"], 20000);
    assert_eq!(body["compaction"]["threshold_tokens"], 50000);
    assert_eq!(body["compaction"]["keep_last_turns"], 3);
    assert_eq!(body["compaction"]["max_summary_tokens"], 2048);

    // Other sections of the user layer survive the write.
    let stored: Value = serde_saphyr::from_str(
        &std::fs::read_to_string(dir.path().join("config.yaml")).expect("config"),
    )
    .expect("yaml");
    assert_eq!(stored["session"]["auto_title"], true);
    assert_eq!(stored["agent"]["max_steps"], 12);
    assert_eq!(stored["tools"]["output_limit_chars"], 20000);

    let (status, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["max_steps"], 12);

    let (status, _) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"reset": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["max_steps"], 64);
    assert_eq!(body["max_tokens"], 4096);
    assert_eq!(body["output_limit_chars"], 30_000);
    assert_eq!(body["compaction"]["threshold_tokens"], 100_000);
    let stored: Value = serde_saphyr::from_str(
        &std::fs::read_to_string(dir.path().join("config.yaml")).expect("config"),
    )
    .expect("yaml");
    assert!(stored.get("agent").is_none(), "{stored}");
    assert!(
        stored["tools"].get("output_limit_chars").is_none(),
        "{stored}"
    );
    assert_eq!(stored["session"]["auto_title"], true);
}

#[tokio::test]
async fn effective_quality_reads_the_merged_profile_and_bundle_config() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        &dir.path().join("bundles/base/config.yaml"),
        "agent:\n  max_steps: 9\n  max_tokens: 2048\n  compaction:\n    threshold_tokens: 60000\n    keep_last_turns: 4\n    max_summary_tokens: 512\ntools:\n  output_limit_chars: 15000\n",
    );
    write(
        &dir.path().join("profiles/work/profile.yaml"),
        "bundles: [base]\nagent:\n  max_steps: 12\n  max_tokens: 8192\n  compaction:\n    threshold_tokens: 50000\n    keep_last_turns: 3\n    max_summary_tokens: 2048\ntools:\n  output_limit_chars: 20000\n",
    );
    let app = router(state_with_profile(dir.path(), "work"));

    let (status, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Profile overrides the bundle, and the server reads the same merged
    // config the CLI uses (defaults → bundles → profile → user → patches).
    assert_eq!(body["max_steps"], 12);
    assert_eq!(body["max_tokens"], 8192);
    assert_eq!(body["output_limit_chars"], 20_000);
    assert_eq!(body["compaction"]["threshold_tokens"], 50_000);
    assert_eq!(body["compaction"]["keep_last_turns"], 3);
    assert_eq!(body["compaction"]["max_summary_tokens"], 2048);

    let loaded = dshr_config::ConfigLoader::new(dir.path(), "work")
        .load()
        .expect("merged config");
    assert_eq!(
        body["max_steps"],
        loaded.config.agent.max_steps.expect("steps")
    );
    assert_eq!(
        body["max_tokens"],
        loaded.config.agent.max_tokens.expect("tokens")
    );
    assert_eq!(
        body["output_limit_chars"],
        loaded.config.tools.output_limit_chars
    );
    assert_eq!(
        body["compaction"]["threshold_tokens"],
        loaded.config.agent.compaction.threshold_tokens
    );

    // The user layer still wins over the profile for its own fields.
    std::fs::write(
        dir.path().join("config.yaml"),
        "version: 1\nagent:\n  max_tokens: 3000\n",
    )
    .expect("user config");
    let (status, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["max_tokens"], 3000);
    assert_eq!(body["max_steps"], 12);
}

#[tokio::test]
async fn quality_and_ui_writes_share_a_revision_fence() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "version: 1\nsession:\n  auto_title: true\n",
    )
    .expect("seed");
    let app = router(state(dir.path()));

    let (_, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(body["revision"], 0);

    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 12, "expected_revision": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 1);
    assert_eq!(body["max_steps"], 12);
    let written = std::fs::read_to_string(dir.path().join("config.yaml")).expect("config");

    // A stale revision is refused before touching config.yaml.
    let (status, answer) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 15, "expected_revision": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        answer["error"]
            .as_str()
            .is_some_and(|text| text.contains("revision")),
        "{answer}"
    );
    assert_eq!(answer["revision"], 1);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("config.yaml")).expect("config"),
        written
    );
    let (_, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(body["revision"], 1);
    assert_eq!(body["max_steps"], 12);

    // Quality and UI edits share config.yaml, so they share one fence.
    let (_, ui) = call(&app, "GET", "/v1/config/ui", None).await;
    assert_eq!(ui["revision"], 1);
    let (status, answer) = call(
        &app,
        "POST",
        "/v1/config/ui",
        Some(json!({"language": "en", "expected_revision": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(answer["revision"], 1);
    let (status, ui) = call(
        &app,
        "POST",
        "/v1/config/ui",
        Some(json!({"language": "en", "expected_revision": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ui}");
    assert_eq!(ui["revision"], 2);

    // The query form (`?expected_revision=`) is accepted too.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality?expected_revision=2",
        Some(json!({"max_steps": 13})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 3);
    assert_eq!(body["max_steps"], 13);

    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"reset": true, "expected_revision": 3})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 4);
    assert_eq!(body["max_steps"], 64);
}

/// I4 SettingsWrite: a crash after `config.yaml` is renamed but before
/// `config.revision` is bumped leaves a `config.revision.pending` marker.
/// The next reader must complete the pending bump before serving anything so
/// a stale writer (expected_revision = old) is refused with 409.
/// TLA: SettingsWrite!ConfigRevisionAtomic,
/// formal/counterexamples/SettingsWriteCrashWindow.cfg reproduces the pre-fix
/// behaviour (Bug = "crash_window").
#[tokio::test]
async fn a_pending_revision_marker_closes_the_config_revision_crash_window() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(
        &dir.path().join("config.yaml"),
        "version: 1\nagent:\n  max_steps: 12\n",
    );
    // State after the crash: new config.yaml, old revision, durable intent.
    write(&dir.path().join("config.revision"), "1\n");
    write(&dir.path().join("config.revision.pending"), "2\n");
    let app = router(state(dir.path()));

    // Recovery completes the pending bump before answering the read.
    let (status, body) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 2, "{body}");
    assert_eq!(body["max_steps"], 12, "{body}");
    assert!(
        !dir.path().join("config.revision.pending").exists(),
        "pending marker must be cleared after recovery"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("config.revision"))
            .expect("revision")
            .trim(),
        "2"
    );

    // A writer holding the pre-crash revision is stale now: 409, no mutation.
    let after_crash = std::fs::read_to_string(dir.path().join("config.yaml")).expect("config");
    let (status, answer) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 15, "expected_revision": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(answer["revision"], 2, "{answer}");
    assert_eq!(
        std::fs::read_to_string(dir.path().join("config.yaml")).expect("config"),
        after_crash,
        "a rejected stale write must not touch config.yaml"
    );

    // A normal fenced write leaves no pending marker behind.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 15, "expected_revision": 2})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 3, "{body}");
    assert_eq!(body["max_steps"], 15, "{body}");
    assert!(!dir.path().join("config.revision.pending").exists());
}

/// I4 SettingsWrite: model/search/UI/quality all edit the same config.yaml, so
/// they share one settings lock and one revision fence.  Before the fix a
/// model or search save neither took the lock nor bumped the revision, and a
/// concurrent quality save could drop the other field (lost update).
/// TLA: SettingsWrite!NoLostUpdate / RevisionMonotonic / StaleRejected.
#[tokio::test]
async fn model_and_search_writes_share_the_revision_fence() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(&dir.path().join("config.yaml"), "version: 1\n");
    let app = router(state(dir.path()));

    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/model",
        Some(json!({
            "provider": "openai-compatible",
            "model": "deepseek-v4-pro",
            "base_url": "https://router.example/v1",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 1, "{body}");
    assert!(!dir.path().join("config.revision.pending").exists());

    // A quality client that read revision 0 before the model save is stale.
    let (status, answer) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 12, "expected_revision": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(answer["revision"], 1, "{answer}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/quality",
        Some(json!({"max_steps": 12, "expected_revision": 1})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 2, "{body}");

    // Search saves use the same fence and preserve the other fields.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/config/search",
        Some(json!({"api_key": "sk-test-123456", "base_url": ""})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["revision"], 3, "{body}");

    let written = std::fs::read_to_string(dir.path().join("config.yaml")).expect("config");
    let parsed: Value = serde_saphyr::from_str(&written).expect("yaml");
    assert_eq!(
        parsed["model"]["provider"], "openai-compatible",
        "{written}"
    );
    assert_eq!(parsed["model"]["name"], "deepseek-v4-pro", "{written}");
    assert_eq!(parsed["agent"]["max_steps"], 12, "{written}");
    assert_eq!(parsed["search"]["api_key"], "sk-test-123456", "{written}");

    let (_, quality) = call(&app, "GET", "/v1/config/quality", None).await;
    assert_eq!(quality["revision"], 3, "{quality}");
    assert_eq!(quality["max_steps"], 12, "{quality}");
    assert!(!dir.path().join("config.revision.pending").exists());
}
