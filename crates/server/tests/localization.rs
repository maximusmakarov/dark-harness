//! t7: server user-facing errors are localized for ru/en by `ui.language`
//! without changing stable diagnostics, codes or `--json` fields.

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
use futures_util::StreamExt;
use serde_json::{Value, json};
use tower::ServiceExt;

fn state_with(
    dir: &std::path::Path,
    language: &str,
    responses: Vec<Vec<StreamChunk>>,
    rate_limit_per_min: u32,
) -> AppState {
    let provider = Arc::new(ScriptedProvider::new("test-model", responses));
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
            rate_limit_per_min,
            auto_title: false,
            home: dir.to_path_buf(),
            profile: "default".into(),
            cordis_plugins: Vec::new(),
            plugins: None,
            allow_plugin_routes_lan: false,
            allow_unsafe_eval: false,
            internal_token: None,
            wasm: None,
            language: language.into(),
            sandbox: dshr_config::SandboxConfig::default(),
        },
        provider,
        Arc::new(ToolRegistry::with_builtin()),
        Arc::new(SessionStore::new(dir.join("sessions"))),
    )
}

fn state(dir: &std::path::Path, language: &str) -> AppState {
    state_with(
        dir,
        language,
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
        0,
    )
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let request = if let Some(body) = body {
        request
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request")
    } else {
        request.body(Body::empty()).expect("request")
    };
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
async fn http_plugin_and_market_errors_are_localized_with_stable_codes() {
    let mut observed = Vec::new();
    for language in ["ru", "en"] {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            format!("ui:\n  language: {language}\n"),
        )
        .expect("config");
        let app = router(state(dir.path(), language));
        let token = Some("test-token");

        // A bare status-only HTTP error (no token) gains a localized JSON body.
        let (status, unauthorized) = call(&app, "GET", "/v1/sessions", None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            unauthorized["code"],
            json!("auth.unauthorized"),
            "{unauthorized}"
        );
        assert_eq!(
            unauthorized["message_key"],
            json!("auth.unauthorized"),
            "{unauthorized}"
        );
        assert_eq!(unauthorized["error"], json!("Unauthorized"));
        assert!(
            !unauthorized.to_string().contains("test-token"),
            "auth error must not leak the server token: {unauthorized}"
        );

        let (status, invalid_plugin) = call(
            &app,
            "POST",
            "/v1/plugins/install",
            token,
            Some(json!({"name": "not a package name"})),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{invalid_plugin}");
        assert_eq!(invalid_plugin["error"], json!("invalid plugin name"));
        assert_eq!(invalid_plugin["code"], json!("plugin.invalid_name"));
        assert_eq!(invalid_plugin["message_key"], json!("plugin.invalid_name"));

        let insecure_index = "http://127.0.0.1:9/index.json";
        std::fs::write(
            dir.path().join("config.yaml"),
            format!(
                "ui:\n  language: {language}\nplugins:\n  market_indexes:\n    - \"{insecure_index}\"\n"
            ),
        )
        .expect("config");
        let (status, indexes) = call(&app, "GET", "/v1/plugins/market/indexes", token, None).await;
        assert_eq!(status, StatusCode::OK, "{indexes}");
        let entry = &indexes["indexes"][0];
        assert!(
            entry["error"]
                .as_str()
                .is_some_and(|error| error.contains("allow_insecure_market_indexes")),
            "{indexes}"
        );
        assert_eq!(
            entry["code"],
            json!("market.insecure_index_disabled"),
            "{indexes}"
        );
        assert_eq!(
            entry["message_key"],
            json!("market.insecure_index_disabled"),
            "{indexes}"
        );

        let (status, rejected) = call(
            &app,
            "PUT",
            "/v1/plugins/market/indexes",
            token,
            Some(json!({"indexes": [insecure_index]})),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{rejected}");
        assert_eq!(rejected["code"], json!("market.insecure_index_disabled"));
        assert_eq!(
            rejected["error"], entry["error"],
            "the stable English diagnostic is unchanged"
        );

        let (status, rpc) = call(
            &app,
            "POST",
            "/v1/rpc",
            token,
            Some(json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "session.unknown",
                "params": {}
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{rpc}");
        assert_eq!(rpc["error"]["code"], json!(-32601), "{rpc}");
        assert_eq!(
            rpc["error"]["data"]["message_key"],
            json!("rpc.method_not_found")
        );

        observed.push((
            language,
            unauthorized,
            invalid_plugin,
            rejected,
            entry.clone(),
            rpc,
        ));
    }
    let ru = &observed[0];
    let en = &observed[1];
    assert_eq!(ru.1["code"], en.1["code"]);
    assert_eq!(ru.1["error"], en.1["error"]);
    assert_ne!(ru.1["message"], en.1["message"], "{:?}", ru.1);
    assert_eq!(ru.2["code"], en.2["code"]);
    assert_eq!(ru.2["error"], en.2["error"]);
    assert_ne!(ru.2["message"], en.2["message"]);
    assert_eq!(ru.3["code"], en.3["code"]);
    assert_eq!(ru.3["error"], en.3["error"]);
    assert_ne!(ru.3["message"], en.3["message"]);
    assert_eq!(ru.4["code"], en.4["code"]);
    assert_eq!(ru.4["error"], en.4["error"]);
    assert_ne!(ru.4["message"], en.4["message"]);
    assert_eq!(ru.5["error"]["code"], en.5["error"]["code"]);
    assert_eq!(
        ru.5["error"]["data"]["fallback"],
        en.5["error"]["data"]["fallback"]
    );
    assert_ne!(ru.5["error"]["message"], en.5["error"]["message"]);
}

#[tokio::test]
async fn rate_limit_error_carries_localized_message() {
    let mut messages = Vec::new();
    for language in ["ru", "en"] {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            format!("ui:\n  language: {language}\n"),
        )
        .expect("config");
        let app = router(state_with(dir.path(), language, Vec::new(), 1));
        let (status, _) = call(&app, "GET", "/v1/sessions", Some("test-token"), None).await;
        assert_ne!(status, StatusCode::TOO_MANY_REQUESTS, "{status}");
        let (status, limited) = call(&app, "GET", "/v1/sessions", Some("test-token"), None).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{limited}");
        assert_eq!(limited["error"], json!("rate limit exceeded"));
        assert_eq!(limited["code"], json!("http.rate_limited"));
        messages.push(limited["message"].as_str().expect("message").to_owned());
    }
    assert_ne!(messages[0], messages[1]);
}

async fn sse_until(
    stream: &mut (impl futures_util::Stream<Item = reqwest::Result<bytes::Bytes>> + Unpin),
    needle: &str,
) -> String {
    let mut buffer = String::new();
    let deadline = tokio::time::sleep(Duration::from_secs(10));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            _ = &mut deadline => panic!("timeout waiting for {needle}: {buffer}"),
            chunk = stream.next() => {
                let Some(chunk) = chunk else { panic!("stream ended before {needle}: {buffer}") };
                let chunk = chunk.expect("chunk");
                buffer.push_str(&String::from_utf8_lossy(&chunk));
                while let Some(index) = buffer.find('\n') {
                    let line = buffer[..index].to_owned();
                    buffer.drain(..=index);
                    if let Some(data) = line.strip_prefix("data: ")
                        && data.contains(needle)
                    {
                        return data.to_owned();
                    }
                }
            }
        }
    }
}

#[tokio::test]
async fn sse_turn_failure_is_localized_with_stable_code() {
    let mut failures = Vec::new();
    for language in ["ru", "en"] {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            format!("ui:\n  language: {language}\n"),
        )
        .expect("config");
        // No scripted response: the provider fails and the turn emits `error`.
        let state = state_with(dir.path(), language, Vec::new(), 0);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let address = listener.local_addr().expect("addr");
        let app = router(state);
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let client = reqwest::Client::new();
        let auth = "Bearer test-token";
        let created: Value = client
            .post(format!("http://{address}/v1/sessions"))
            .header("authorization", auth)
            .json(&json!({}))
            .send()
            .await
            .expect("create")
            .json()
            .await
            .expect("json");
        let session = created["session"]["id"].as_str().expect("id").to_owned();
        let response = client
            .get(format!(
                "http://{address}/v1/sessions/{session}/events?token=test-token"
            ))
            .send()
            .await
            .expect("events");
        let mut stream = response.bytes_stream();
        let accepted = client
            .post(format!("http://{address}/v1/sessions/{session}/turns"))
            .header("authorization", auth)
            .json(&json!({"prompt": "fail"}))
            .send()
            .await
            .expect("turn");
        assert!(accepted.status().is_success(), "{:?}", accepted.status());
        let event = sse_until(&mut stream, "\"type\":\"error\"").await;
        let event: Value = serde_json::from_str(&event).expect("error json");
        assert_eq!(event["code"], json!("turn.llm_failed"), "{event}");
        assert_eq!(event["message_key"], json!("turn.llm_failed"), "{event}");
        assert!(
            event["message"]
                .as_str()
                .is_some_and(|message| message.contains("no scripted response left")),
            "{event}"
        );
        assert!(!event.to_string().contains("test-token"), "{event}");
        failures.push(event);
    }
    assert_ne!(failures[0]["message"], failures[1]["message"]);
    assert_eq!(failures[0]["code"], failures[1]["code"]);
}

#[tokio::test]
async fn error_bodies_do_not_leak_credentials() {
    let dir = tempfile::tempdir().expect("tempdir");
    let secret = "sup3r-secret-password";
    std::fs::write(
        dir.path().join("config.yaml"),
        format!(
            "ui:\n  language: ru\nplugins:\n  market_indexes:\n    - \"https://user:{secret}@example.test/index.json\"\n"
        ),
    )
    .expect("config");
    let app = router(state(dir.path(), "ru"));
    let (status, indexes) = call(
        &app,
        "GET",
        "/v1/plugins/market/indexes",
        Some("test-token"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{indexes}");
    let entry = &indexes["indexes"][0];
    assert!(
        entry["error"]
            .as_str()
            .is_some_and(|error| error.contains("user name or password")),
        "{indexes}"
    );
    assert_eq!(
        entry["message_key"],
        json!("http.bad_request"),
        "a credential rejection has no dedicated key yet: {indexes}"
    );
    assert!(
        !indexes.to_string().contains(secret),
        "a credential-bearing index URL must not be echoed: {indexes}"
    );

    let (status, unauthorized) = call(&app, "GET", "/v1/sessions", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(
        !unauthorized.to_string().contains("test-token"),
        "auth errors must not echo the configured token: {unauthorized}"
    );
}
