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
use dshr_server::{AppState, ServerConfig, UnconfiguredProvider, router};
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

fn unconfigured_state(dir: &std::path::Path, language: &str) -> AppState {
    let provider = Arc::new(UnconfiguredProvider::new(
        "deepseek-account",
        "deepseek-flash",
        "set DSH_DEEPSEEK_TOKEN in the environment or save it in Settings -> Models",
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
            language: language.into(),
            sandbox: dshr_config::SandboxConfig::default(),
        },
        provider,
        Arc::new(ToolRegistry::with_builtin()),
        Arc::new(SessionStore::new(dir.join("sessions"))),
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

fn has_cyrillic(text: &str) -> bool {
    text.chars()
        .any(|character| ('\u{0400}'..='\u{04FF}').contains(&character))
}

#[tokio::test]
async fn setup_and_provider_check_error_messages_are_localized() {
    let mut observed = Vec::new();
    for language in ["ru", "en"] {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            format!("ui:\n  language: {language}\n"),
        )
        .expect("config");
        // A secret stored for another route must never appear in the localized
        // setup/check errors.
        std::fs::write(
            dir.path().join("credentials.json"),
            json!({
                "version": 1,
                "revision": 1,
                "values": {"OTHER_SECRET": "sk-local-secret-1234567890"}
            })
            .to_string(),
        )
        .expect("credentials");
        let app = router(unconfigured_state(dir.path(), language));
        let token = Some("test-token");

        let (status, setup) = call(&app, "GET", "/v1/setup", token, None).await;
        assert_eq!(status, StatusCode::OK, "{setup}");
        assert_eq!(
            setup["last_error"]["code"],
            json!("credential_missing"),
            "{setup}"
        );
        assert_eq!(
            setup["last_error"]["message_key"],
            json!("credential_missing"),
            "{setup}"
        );
        assert!(
            setup["last_error"]["fallback"]
                .as_str()
                .is_some_and(|text| text.contains("DSH_DEEPSEEK_TOKEN")),
            "{setup}"
        );
        assert!(
            !setup.to_string().contains("sk-local-secret-1234567890"),
            "setup must not leak a stored key: {setup}"
        );

        let (status, unknown) = call(
            &app,
            "POST",
            "/v1/config/providers/missing-gw/check",
            token,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{unknown}");
        assert_eq!(
            unknown["error"],
            json!("unknown provider route 'missing-gw'"),
            "{unknown}"
        );
        assert_eq!(unknown["code"], json!("http.not_found"), "{unknown}");
        assert_eq!(unknown["message_key"], json!("http.not_found"), "{unknown}");

        std::fs::write(
            dir.path().join("models.yaml"),
            "version: 1\nrevision: 0\nproviders:\n  missing-gw:\n    protocol: openai-chat\n    base_url: http://127.0.0.1:9/v1\n    api_key_env: TEST_MISSING_KEY\n",
        )
        .expect("models");
        let (status, check) = call(
            &app,
            "POST",
            "/v1/config/providers/missing-gw/check",
            token,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{check}");
        assert_eq!(check["ok"], json!(false), "{check}");
        assert_eq!(
            check["error"]["code"],
            json!("credential_missing"),
            "{check}"
        );
        assert_eq!(
            check["error"]["message_key"],
            json!("credential_missing"),
            "{check}"
        );
        assert!(
            check["error"]["fallback"]
                .as_str()
                .is_some_and(|text| text.contains("TEST_MISSING_KEY")),
            "{check}"
        );
        assert!(
            !check["error"]["message"]
                .as_str()
                .is_some_and(|text| text.contains("credential_missing")),
            "the message must not leak a raw key: {check}"
        );
        assert!(
            !check.to_string().contains("sk-local-secret-1234567890"),
            "check must not leak a stored key: {check}"
        );
        observed.push((
            setup["last_error"].clone(),
            unknown.clone(),
            check["error"].clone(),
        ));
    }
    let ru = &observed[0];
    let en = &observed[1];

    assert_ne!(ru.0["message"], en.0["message"]);
    assert!(has_cyrillic(ru.0["message"].as_str().expect("ru setup")));
    assert_eq!(ru.0["fallback"], en.0["fallback"]);
    assert_eq!(en.0["message"], en.0["fallback"]);
    assert!(!en.0["message"].as_str().expect("en setup").is_empty());

    assert_eq!(ru.1["code"], en.1["code"]);
    assert_eq!(ru.1["error"], en.1["error"]);
    assert_eq!(ru.1["message_key"], en.1["message_key"]);
    assert_ne!(ru.1["message"], en.1["message"]);
    assert!(has_cyrillic(ru.1["message"].as_str().expect("ru unknown")));
    assert_eq!(en.1["message"], en.1["error"]);

    assert_eq!(ru.2["code"], en.2["code"]);
    assert_eq!(ru.2["fallback"], en.2["fallback"]);
    assert_eq!(ru.2["message_key"], en.2["message_key"]);
    assert_ne!(ru.2["message"], en.2["message"]);
    assert!(has_cyrillic(ru.2["message"].as_str().expect("ru check")));
    assert_eq!(en.2["message"], en.2["fallback"]);
}

#[tokio::test]
async fn embedded_settings_and_market_errors_are_localized_with_stable_codes() {
    let mut observed = Vec::new();
    for language in ["ru", "en"] {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("config.yaml"),
            format!(
                "ui:\n  language: {language}\nplugins:\n  review_federation:\n    sources:\n      - url: \"https://127.0.0.1:9/feed\"\n"
            ),
        )
        .expect("config");
        std::fs::write(
            dir.path().join("models.yaml"),
            "version: 1\nrevision: 0\nproviders:\n  openai-gw:\n    protocol: openai-chat\n    base_url: not-a-url\n    api_key_env: TEST_OPENAI_KEY\n",
        )
        .expect("models");
        let app = router(state(dir.path(), language));
        let token = Some("test-token");

        let (status, providers) = call(&app, "GET", "/v1/config/providers", token, None).await;
        assert_eq!(status, StatusCode::OK, "{providers}");
        let row = providers["providers"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|row| row["id"] == json!("openai-gw"))
            .expect("openai-gw row")
            .clone();
        assert_eq!(
            row["error"],
            json!("models document: provider 'openai-gw' has an invalid base URL"),
            "{providers}"
        );
        assert_eq!(row["code"], json!("http.bad_request"), "{providers}");
        assert_eq!(row["message_key"], json!("http.bad_request"), "{providers}");

        let (status, reviews) = call(&app, "GET", "/v1/plugins/reviews", token, None).await;
        assert_eq!(status, StatusCode::OK, "{reviews}");
        let source = reviews["federation"][0].clone();
        assert_eq!(source["ok"], json!(false), "{reviews}");
        assert!(
            source["error"]
                .as_str()
                .is_some_and(|error| error.contains("could not fetch review feed")),
            "{reviews}"
        );
        assert_eq!(source["code"], json!("http.bad_gateway"), "{reviews}");
        assert_eq!(
            source["message_key"],
            json!("http.bad_gateway"),
            "{reviews}"
        );

        let (status, bad) = call(
            &app,
            "PUT",
            "/v1/config/providers/custom-gw",
            token,
            Some(json!({
                "protocol": "openai-chat",
                "base_url": "not-a-url",
                "models": []
            })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(
            bad["error"],
            json!("the base URL must start with http:// or https://"),
            "{bad}"
        );
        assert_eq!(bad["code"], json!("http.bad_request"), "{bad}");
        assert_eq!(bad["message_key"], json!("http.bad_request"), "{bad}");

        let (status, bad_ref) = call(
            &app,
            "POST",
            "/v1/credentials/describe",
            token,
            Some(json!({"references": ["not a reference"]})),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad_ref}");
        assert_eq!(
            bad_ref["error"],
            json!("invalid credential reference"),
            "{bad_ref}"
        );
        assert_eq!(bad_ref["code"], json!("http.bad_request"), "{bad_ref}");
        observed.push((row, source, bad, bad_ref));
    }
    let ru = &observed[0];
    let en = &observed[1];

    assert_eq!(ru.0["code"], en.0["code"]);
    assert_eq!(ru.0["message_key"], en.0["message_key"]);
    assert_eq!(ru.0["error"], en.0["error"]);
    assert_ne!(ru.0["message"], en.0["message"]);
    assert!(has_cyrillic(ru.0["message"].as_str().expect("ru row")));
    assert_eq!(en.0["message"], en.0["error"]);

    assert_eq!(ru.1["code"], en.1["code"]);
    assert_eq!(ru.1["message_key"], en.1["message_key"]);
    assert_eq!(ru.1["error"], en.1["error"]);
    assert_ne!(ru.1["message"], en.1["message"]);
    assert!(has_cyrillic(ru.1["message"].as_str().expect("ru source")));
    assert_eq!(en.1["message"], en.1["error"]);

    assert_eq!(ru.2["code"], en.2["code"]);
    assert_eq!(ru.2["message_key"], en.2["message_key"]);
    assert_eq!(ru.2["error"], en.2["error"]);
    assert_ne!(ru.2["message"], en.2["message"]);
    assert!(has_cyrillic(ru.2["message"].as_str().expect("ru bad")));
    assert_eq!(en.2["message"], en.2["error"]);

    assert_eq!(ru.3["code"], en.3["code"]);
    assert_eq!(ru.3["message_key"], en.3["message_key"]);
    assert_eq!(ru.3["error"], en.3["error"]);
    assert_ne!(ru.3["message"], en.3["message"]);
    assert!(has_cyrillic(ru.3["message"].as_str().expect("ru ref")));
    assert_eq!(en.3["message"], en.3["error"]);
}
