//! Official DSH optional/on-demand bundles and recommendations: catalog
//! listing, compatibility marking, and install guards.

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

const TOKEN: &str = "official-token";

fn state(dir: &std::path::Path, cordis_plugins: Vec<(String, bool)>) -> AppState {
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
            profile: "default".into(),
            cordis_plugins,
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

fn entry<'a>(entries: &'a [Value], package: &str) -> &'a Value {
    entries
        .iter()
        .find(|entry| entry["package"] == package)
        .unwrap_or_else(|| panic!("missing official entry {package}"))
}

#[tokio::test]
async fn lists_official_bundles_with_compatibility_and_recommendations() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path(), Vec::new()));
    let (status, body) = call(&app, "GET", "/v1/plugins/official", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body["source"]
            .as_str()
            .is_some_and(|source| source.contains("dsh-official-bundles")),
        "{body}"
    );
    let entries = body["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 30, "{body}");
    assert!(
        body["verified"]
            .as_str()
            .is_some_and(|verified| !verified.is_empty()),
        "{body}"
    );
    assert!(
        body["verified_against"]
            .as_str()
            .is_some_and(|against| against.contains("0.3.0-rc.1")),
        "{body}"
    );
    for entry in entries {
        assert_eq!(entry["verified"], true, "{entry}");
        if entry["compatible"].as_bool() == Some(true) {
            assert_eq!(entry["installable"], true, "{entry}");
            assert!(
                entry["install"]["specs"]
                    .as_array()
                    .is_some_and(|specs| !specs.is_empty()),
                "{entry}"
            );
            assert!(entry["reason"].is_null(), "{entry}");
            assert!(entry["owner"].is_null(), "{entry}");
        } else {
            assert_eq!(entry["compatible"], false, "{entry}");
            assert_eq!(entry["installable"], false, "{entry}");
            assert!(entry["install"].is_null(), "{entry}");
            assert!(
                entry["reason"]
                    .as_str()
                    .is_some_and(|reason| !reason.is_empty()),
                "{entry}"
            );
            assert!(
                entry["owner"]
                    .as_str()
                    .is_some_and(|owner| !owner.is_empty()),
                "{entry}"
            );
            assert!(
                entry["missing"]
                    .as_array()
                    .is_some_and(|missing| !missing.is_empty()),
                "{entry}"
            );
            assert!(
                !entry["reason"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("client UI runtime (C-full), which dshr does not provide"),
                "stale client-UI reason: {entry}"
            );
        }
    }
    let badge = entry(entries, "@deepseek-ai/dsh-experimental-badge-skill-bundle");
    assert_eq!(badge["kind"], "optional");
    assert_eq!(badge["compatible"], true);
    assert_eq!(badge["installable"], true);
    assert_eq!(badge["verified"], true);
    assert_eq!(badge["recommended"], true);
    assert_eq!(badge["installed"], false);
    assert_eq!(
        badge["install"]["packages"][0]["spec"],
        "@deepseek-ai/dsh-skill-badge@0.3.0-rc.1"
    );
    assert_eq!(
        badge["install"]["packages"][0]["name"],
        "@deepseek-ai/dsh-skill-badge"
    );
    assert!(badge["reason"].is_null(), "{badge}");
    assert!(badge["owner"].is_null(), "{badge}");
    assert!(badge["title"]["en"].as_str().is_some(), "{badge}");
    assert!(badge["description"]["ru"].as_str().is_some(), "{badge}");

    let cua = entry(entries, "@deepseek-ai/dsh-cua-bundle");
    assert_eq!(cua["kind"], "optional");
    assert_eq!(cua["compatible"], false);
    assert_eq!(cua["installable"], false);
    assert!(cua["install"].is_null(), "{cua}");
    assert!(
        cua["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("computer-use")),
        "{cua}"
    );
    assert_eq!(cua["owner"], "dshr-runtime", "{cua}");
    assert!(
        cua["missing"]
            .as_array()
            .is_some_and(|missing| missing.iter().any(|value| value == "native-computer-use")),
        "{cua}"
    );

    let codex = entry(entries, "@deepseek-ai/dsh-subagent-codex");
    assert_eq!(codex["kind"], "on-demand");
    assert_eq!(codex["compatible"], false);
    assert_eq!(codex["recommended"], false);
    assert_eq!(codex["owner"], "dshr-runtime", "{codex}");
    assert!(
        codex["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("subagent")),
        "{codex}"
    );

    let notion = entry(entries, "@deepseek-ai/dsh-notion");
    assert_eq!(notion["kind"], "connector");
    assert_eq!(notion["compatible"], false);
    assert_eq!(notion["recommended"], true);
    assert_eq!(notion["owner"], "dshr-host", "{notion}");
    assert!(
        notion["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("mcpManager")),
        "{notion}"
    );

    let recommendations = body["recommendations"].as_array().expect("recommendations");
    assert!(!recommendations.is_empty(), "{body}");
    assert!(
        recommendations
            .iter()
            .all(|entry| entry["recommended"] == true),
        "{body}"
    );
    assert!(
        recommendations
            .iter()
            .any(|entry| entry["package"] == "@deepseek-ai/dsh-experimental-badge-skill-bundle"),
        "{body}"
    );
    assert!(
        !recommendations
            .iter()
            .any(|entry| entry["package"] == "@deepseek-ai/dsh-subagent-codex"),
        "{body}"
    );

    let (status, body) = call(&app, "GET", "/v1/plugins/recommendations", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["recommendations"].as_array().map(Vec::len),
        Some(recommendations.len())
    );
}

#[tokio::test]
async fn marks_installed_official_runtime_and_refuses_incompatible_installs() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(
        dir.path(),
        vec![("@deepseek-ai/dsh-skill-badge".to_owned(), true)],
    ));
    let (status, body) = call(&app, "GET", "/v1/plugins/official", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let badge = entry(
        body["entries"].as_array().expect("entries"),
        "@deepseek-ai/dsh-experimental-badge-skill-bundle",
    );
    assert_eq!(badge["installed"], true, "{badge}");

    // The dedicated endpoint reports the incompatible entry's reason.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/official/install",
        Some(json!({"name": "@deepseek-ai/dsh-cua-bundle"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["compatible"], false);
    assert_eq!(body["package"], "@deepseek-ai/dsh-cua-bundle");
    assert!(
        body["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("computer-use")),
        "{body}"
    );
    assert_eq!(body["owner"], "dshr-runtime", "{body}");

    // The generic installer applies the same official compatibility guard.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/install",
        Some(json!({"name": "@deepseek-ai/dsh-cua-bundle"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["error"]
            .as_str()
            .is_some_and(|error| error.contains("computer-use")),
        "{body}"
    );

    // Unknown names are not official bundles.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/official/install",
        Some(json!({"name": "some-third-party-plugin"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

#[tokio::test]
async fn install_endpoint_accepts_a_compatible_official_bundle() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path(), Vec::new()));
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/official/install",
        Some(json!({"name": "@deepseek-ai/dsh-experimental-badge-skill-bundle"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["compatible"], true);
    assert_eq!(
        body["package"],
        "@deepseek-ai/dsh-experimental-badge-skill-bundle"
    );
    assert_eq!(body["specs"][0], "@deepseek-ai/dsh-skill-badge@0.3.0-rc.1");
}
