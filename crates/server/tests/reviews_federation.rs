//! Federated plugin reviews: local storage, peer feed aggregation, source
//! attribution, deduplication and the read-only export endpoint.

use std::io::{Read, Write};
use std::net::TcpListener;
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

const TOKEN: &str = "reviews-token";

fn feed_document() -> String {
    json!({
        "schema": "dshr.plugin-reviews.v1",
        "generated_at": 1000,
        "origin": "peer",
        "plugins": {
            "cordis": {
                "reviews": [
                    {"rating": 2, "text": "remote", "at": 100}
                ]
            },
            "dsh-foo": {
                "reviews": [
                    {"rating": 5, "text": "foo", "at": 200},
                    {"rating": 5, "text": "foo", "at": 200}
                ]
            },
            "Bad Name": {
                "reviews": [{"rating": 5, "text": "invalid package", "at": 1}]
            }
        }
    })
    .to_string()
}

fn serve_feed(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        for _ in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buffer = [0u8; 4096];
            let _ = stream.read(&mut buffer);
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    format!("http://{address}/feed.json")
}

fn state(dir: &std::path::Path) -> AppState {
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
async fn aggregates_peer_feeds_and_exports_local_reviews() {
    let dir = tempfile::tempdir().expect("tempdir");
    let feed_url = serve_feed(feed_document());
    std::fs::write(
        dir.path().join("config.yaml"),
        format!(
            "version: 1\nplugins:\n  review_federation:\n    allow_insecure_sources: true\n    sources:\n      - url: \"{feed_url}\"\n"
        ),
    )
    .expect("config");
    let app = router(state(dir.path()));

    let (status, _) = call(
        &app,
        "POST",
        "/v1/plugins/review",
        Some(json!({"name": "cordis", "rating": 4, "text": "local"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(&app, "GET", "/v1/plugins/reviews?name=cordis", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["count"], 2, "{body}");
    assert_eq!(body["average"], 3.0, "{body}");
    assert_eq!(body["reviews"][0]["text"], "local");
    assert_eq!(body["reviews"][0]["source"], "local");
    assert_eq!(body["reviews"][1]["text"], "remote");
    assert_eq!(body["reviews"][1]["source"], feed_url.as_str());
    assert_eq!(body["federation"][0]["url"], feed_url.as_str());
    assert_eq!(body["federation"][0]["ok"], true);
    assert_eq!(body["federation"][0]["reviews"], 3);

    let (status, body) = call(&app, "GET", "/v1/plugins/reviews", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["plugins"]["cordis"]["count"], 2);
    assert_eq!(
        body["plugins"]["dsh-foo"]["count"], 1,
        "duplicate feed rows collapse"
    );
    assert!(body["plugins"].get("Bad Name").is_none());

    let (status, body) = call(&app, "GET", "/v1/plugins/reviews/federation", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["schema"], "dshr.plugin-reviews.v1");
    assert_eq!(body["origin"], "local");
    assert_eq!(
        body["plugins"]["cordis"]["reviews"]
            .as_array()
            .expect("reviews")
            .len(),
        1
    );
    assert!(body["plugins"].get("dsh-foo").is_none());

    let (status, body) = call(&app, "GET", "/v1/plugins/catalog/cordis", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reviews"]["count"], 2, "{body}");
}

#[tokio::test]
async fn a_failing_peer_does_not_break_local_reviews() {
    let dir = tempfile::tempdir().expect("tempdir");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buffer = [0u8; 4096];
            let _ = stream.read(&mut buffer);
            let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
    });
    std::fs::write(
        dir.path().join("config.yaml"),
        format!(
            "version: 1\nplugins:\n  review_federation:\n    allow_insecure_sources: true\n    sources:\n      - url: \"http://{address}/feed.json\"\n"
        ),
    )
    .expect("config");
    let app = router(state(dir.path()));
    let (status, _) = call(
        &app,
        "POST",
        "/v1/plugins/review",
        Some(json!({"name": "cordis", "rating": 5, "text": "kept"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = call(&app, "GET", "/v1/plugins/reviews?name=cordis", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["count"], 1);
    assert_eq!(body["federation"][0]["ok"], false);
    assert!(body["federation"][0]["error"].as_str().is_some());
}
