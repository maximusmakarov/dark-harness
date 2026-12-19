//! Setup state (`GET /v1/setup`) and the typed provider check
//! (`POST /v1/config/providers/{id}/check`).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use dshr_agent::PermissionMode;
use dshr_llm::{LlmProvider, StreamChunk};
use dshr_llm_mock::ScriptedProvider;
use dshr_server::{AppState, ServerConfig, UnconfiguredProvider, router};
use dshr_session_jsonl::SessionStore;
use dshr_tools::ToolRegistry;
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "setup-token";

fn state_with(dir: &std::path::Path, provider: Arc<dyn LlmProvider>) -> AppState {
    AppState::new(
        ServerConfig {
            bind: "127.0.0.1:0".parse().expect("addr"),
            token: TOKEN.into(),
            workspace: PathBuf::from(dir),
            mode: PermissionMode::DangerFull,
            system_prompt: "test".into(),
            max_steps: 2,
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
            language: "ru".into(),
            sandbox: dshr_config::SandboxConfig::default(),
        },
        provider,
        Arc::new(ToolRegistry::with_builtin()),
        Arc::new(SessionStore::new(dir.join("sessions"))),
    )
}

fn scripted() -> Arc<dyn LlmProvider> {
    Arc::new(ScriptedProvider::new(
        "deepseek-flash",
        vec![vec![StreamChunk::Done {
            stop_reason: dshr_llm::StopReason::EndTurn,
        }]],
    ))
}

fn unconfigured() -> Arc<dyn LlmProvider> {
    Arc::new(UnconfiguredProvider::new(
        "deepseek-account",
        "deepseek-flash",
        "set DSH_DEEPSEEK_TOKEN in the environment or save it in Settings -> Models",
    ))
}

async fn call_with_auth(
    app: &axum::Router,
    method: &str,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = bearer {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let request = request
        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let text = String::from_utf8_lossy(&bytes).to_string();
    let value = if bytes.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}))
    };
    (status, value, text)
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, value, _) = call_with_auth(app, method, uri, Some(TOKEN), body).await;
    (status, value)
}

async fn setup(app: &axum::Router) -> Value {
    let (status, body) = call(app, "GET", "/v1/setup", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

#[tokio::test]
async fn setup_reports_provider_state_and_switches_live() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\n",
    )
    .expect("config");
    let flag = Arc::new(AtomicBool::new(true));
    let reload_flag = Arc::clone(&flag);
    let mut state = state_with(dir.path(), unconfigured());
    state.set_reloader(Arc::new(move || {
        if reload_flag.load(Ordering::SeqCst) {
            Ok(unconfigured())
        } else {
            Ok(scripted())
        }
    }));
    let app = router(state);

    // Clean home: the placeholder stands in for the missing key.
    let body = setup(&app).await;
    assert_eq!(body["needs_provider"], json!(true), "{body}");
    assert_eq!(body["ready"], json!(false), "{body}");
    assert_eq!(
        body["active"]["provider"],
        json!("deepseek-account"),
        "{body}"
    );
    assert_eq!(body["active"]["model"], json!("deepseek-flash"), "{body}");
    assert_eq!(body["active"]["unconfigured"], json!(true), "{body}");
    assert_eq!(body["active"]["usable"], json!(false), "{body}");
    assert_eq!(body["active"]["account"], json!(true), "{body}");
    assert_eq!(
        body["active"]["key_reference"],
        json!("DSH_DEEPSEEK_TOKEN"),
        "{body}"
    );
    assert_eq!(
        body["active"]["credential_configured"],
        json!(false),
        "{body}"
    );
    assert!(body["active"]["credential_source"].is_null(), "{body}");
    assert!(body["active"]["credential_masked"].is_null(), "{body}");
    assert_eq!(
        body["last_error"]["code"],
        json!("credential_missing"),
        "{body}"
    );
    assert_eq!(
        body["last_error"]["provider"],
        json!("deepseek-account"),
        "{body}"
    );
    assert!(
        body["last_error"]["message"]
            .as_str()
            .is_some_and(|text| text.contains("DSH_DEEPSEEK_TOKEN")),
        "{body}"
    );
    assert!(
        body["credentials_checked_at"]
            .as_str()
            .is_some_and(|value| value.contains('T') && value.ends_with('Z')),
        "{body}"
    );
    let first_checked_at = body["credentials_checked_at"]
        .as_str()
        .expect("timestamp")
        .to_owned();

    // Setup is authenticated like the rest of `/v1`.
    let (status, _, _) = call_with_auth(&app, "GET", "/v1/setup", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Saving a key rebuilds the provider live; apply_settings clears the
    // error and moves the credential timestamp.
    flag.store(false, Ordering::SeqCst);
    let (status, answer) = call(
        &app,
        "PUT",
        "/v1/credentials/DSH_DEEPSEEK_TOKEN",
        Some(json!({"value": "sk-live-setup-1234567890"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["applied"], json!(true), "{answer}");
    let body = setup(&app).await;
    assert_eq!(body["needs_provider"], json!(false), "{body}");
    assert_eq!(body["ready"], json!(true), "{body}");
    assert_eq!(body["active"]["unconfigured"], json!(false), "{body}");
    assert_eq!(body["active"]["usable"], json!(true), "{body}");
    assert_eq!(
        body["active"]["credential_configured"],
        json!(true),
        "{body}"
    );
    assert_eq!(
        body["active"]["credential_source"],
        json!("config"),
        "{body}"
    );
    assert_eq!(
        body["active"]["credential_masked"],
        json!("sk-l…7890"),
        "{body}"
    );
    assert!(body["last_error"].is_null(), "{body}");
    assert!(!body.to_string().contains("sk-live-setup-1234567890"));
    let second_checked_at = body["credentials_checked_at"]
        .as_str()
        .expect("timestamp")
        .to_owned();
    assert!(
        second_checked_at.as_str() >= first_checked_at.as_str(),
        "{first_checked_at} -> {second_checked_at}"
    );

    // Deleting it turns the running server unconfigured again without a
    // restart; the placeholder error is reported again.
    flag.store(true, Ordering::SeqCst);
    let (status, answer) = call(
        &app,
        "DELETE",
        "/v1/credentials/DSH_DEEPSEEK_TOKEN?expected_revision=1",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["applied"], json!(true), "{answer}");
    let body = setup(&app).await;
    assert_eq!(body["needs_provider"], json!(true), "{body}");
    assert_eq!(body["ready"], json!(false), "{body}");
    assert_eq!(
        body["last_error"]["code"],
        json!("credential_missing"),
        "{body}"
    );
}

#[tokio::test]
async fn failed_reload_keeps_the_old_provider_and_reports_last_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut state = state_with(dir.path(), scripted());
    state.set_reloader(Arc::new(|| Err("models.yaml: invalid profile".to_owned())));
    let app = router(state);

    let (status, answer) = call(
        &app,
        "PUT",
        "/v1/credentials/DSH_DEEPSEEK_TOKEN",
        Some(json!({"value": "sk-reload-failure-123456"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["applied"], json!(false), "{answer}");
    assert_eq!(
        answer["apply_error"],
        json!("Не удалось применить настройки: models.yaml: invalid profile"),
        "{answer}"
    );
    assert_eq!(
        answer["apply_error_fallback"],
        json!("models.yaml: invalid profile"),
        "{answer}"
    );
    assert_eq!(
        answer["apply_error_key"],
        json!("settings.apply_failed"),
        "{answer}"
    );

    let body = setup(&app).await;
    // The write is committed, the old provider stays live, and setup says so.
    assert_eq!(body["needs_provider"], json!(false), "{body}");
    assert_eq!(body["ready"], json!(true), "{body}");
    assert_eq!(body["last_error"]["code"], json!("apply_failed"), "{body}");
    assert_eq!(
        body["last_error"]["fallback"],
        json!("models.yaml: invalid profile"),
        "{body}"
    );
    assert_eq!(
        body["last_error"]["message_key"],
        json!("apply_failed"),
        "{body}"
    );
    assert!(
        body["last_error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("models.yaml: invalid profile")),
        "{body}"
    );
    assert!(!body.to_string().contains("sk-reload-failure-123456"));
}

/// One request the stub endpoint received.
#[derive(Debug, Clone)]
struct Captured {
    path: String,
    headers: HashMap<String, String>,
}

impl Captured {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

type Handler = Arc<dyn Fn(&Captured) -> (u16, String) + Send + Sync>;

/// A tiny HTTP stub that records request paths/headers and answers from the
/// handler. Every response closes the connection so reqwest opens a fresh one.
async fn spawn_stub(handler: Handler) -> (std::net::SocketAddr, Arc<Mutex<Vec<Captured>>>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("stub listener");
    let address = listener.local_addr().expect("stub addr");
    let captured = Arc::new(Mutex::new(Vec::<Captured>::new()));
    let log = Arc::clone(&captured);
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let log = Arc::clone(&log);
            let handler = Arc::clone(&handler);
            tokio::spawn(async move {
                let mut buffer = Vec::new();
                let mut chunk = [0_u8; 2048];
                loop {
                    let Ok(read) = socket.read(&mut chunk).await else {
                        return;
                    };
                    if read == 0 {
                        return;
                    }
                    buffer.extend_from_slice(&chunk[..read]);
                    if buffer.windows(4).any(|window| window == b"\r\n\r\n") {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&buffer).to_string();
                let mut lines = text.split("\r\n");
                let request_line = lines.next().unwrap_or_default();
                let path = request_line
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_owned();
                let mut headers = HashMap::new();
                for line in lines {
                    let Some((name, value)) = line.split_once(':') else {
                        continue;
                    };
                    headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
                }
                let request = Captured { path, headers };
                let (status, body) = handler(&request);
                log.lock().expect("log").push(request);
                let response = format!(
                    "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });
    (address, captured)
}

fn write_models(home: &std::path::Path, stub: std::net::SocketAddr, closed: u16) {
    let base = format!("http://{stub}");
    let models = format!(
        "version: 1\nrevision: 0\nproviders:\n  openai-gw:\n    protocol: openai-chat\n    base_url: {base}/v1\n    api_key_env: TEST_OPENAI_KEY\n  unauth-gw:\n    protocol: openai-chat\n    base_url: {base}/unauth/v1\n    api_key_env: TEST_UNAUTH_KEY\n  unsupported-gw:\n    protocol: openai-chat\n    base_url: {base}/unsupported/v1\n    api_key_env: TEST_UNSUPPORTED_KEY\n  broken-gw:\n    protocol: openai-chat\n    base_url: {base}/broken/v1\n    api_key_env: TEST_BROKEN_KEY\n  fail-gw:\n    protocol: openai-chat\n    base_url: {base}/fail/v1\n    api_key_env: TEST_FAIL_KEY\n  missing-gw:\n    protocol: openai-chat\n    base_url: {base}/v1\n    api_key_env: TEST_MISSING_KEY\n  closed-gw:\n    protocol: openai-chat\n    base_url: http://127.0.0.1:{closed}/v1\n    api_key_env: TEST_CLOSED_KEY\n  deepseek-account:\n    base_url: {base}/anthropic\n  deepseek-official:\n    base_url: {base}/anthropic\n"
    );
    std::fs::write(home.join("models.yaml"), models).expect("models");
    std::fs::write(
        home.join("config.yaml"),
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\n",
    )
    .expect("config");
    let credentials = json!({
        "version": 1,
        "revision": 1,
        "values": {
            "TEST_OPENAI_KEY": "sk-openai-secret-1234567890",
            "TEST_UNAUTH_KEY": "sk-unauth-secret-1234567890",
            "TEST_UNSUPPORTED_KEY": "sk-unsupported-secret-1234567890",
            "TEST_BROKEN_KEY": "sk-broken-secret-1234567890",
            "TEST_FAIL_KEY": "sk-fail-secret-1234567890",
            "TEST_CLOSED_KEY": "sk-closed-secret-1234567890",
            "DSH_DEEPSEEK_TOKEN": "account-token-abcdef123456",
            "DEEPSEEK_API_KEY": "sk-deepseek-key-abcdef123456"
        }
    });
    std::fs::write(
        home.join("credentials.json"),
        serde_json::to_string_pretty(&credentials).expect("json"),
    )
    .expect("credentials");
}

#[tokio::test]
async fn providers_extra_fields_and_check_auth() {
    let handler: Handler = Arc::new(|request: &Captured| -> (u16, String) {
        if request.path.starts_with("/unauth/") {
            (
                401,
                r#"{"error":{"message":"Incorrect API key provided: sk-unauth-secret-1234567890"}}"#
                    .to_owned(),
            )
        } else if request.path.starts_with("/unsupported/") {
            (404, String::new())
        } else if request.path.starts_with("/broken/") {
            (200, "this is not json".to_owned())
        } else if request.path.starts_with("/fail/") {
            (500, r#"{"error":"upstream exploded"}"#.to_owned())
        } else {
            (
                200,
                r#"{"data":[{"id":"alpha","name":"Alpha","context_window":128000,"max_tokens":8192,"input":["text"]}]}"#
                    .to_owned(),
            )
        }
    });
    let (stub, captured) = spawn_stub(handler).await;
    // A port nobody listens on: bind, read the address, drop the listener.
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe bind");
        listener.local_addr().expect("probe addr").port()
    };
    let dir = tempfile::tempdir().expect("tempdir");
    write_models(dir.path(), stub, closed);
    let app = router(state_with(dir.path(), scripted()));

    // The active row carries the credential facts the Models page and the
    // setup snapshot share (`usable`, masked preview, source, reference).
    let (status, providers) = call(&app, "GET", "/v1/config/providers", None).await;
    assert_eq!(status, StatusCode::OK, "{providers}");
    assert_eq!(providers["active"]["provider"], json!("deepseek-account"));
    let row = providers["providers"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == "deepseek-account"))
        .expect("active row");
    assert_eq!(row["active"], json!(true), "{row}");
    assert_eq!(row["usable"], json!(true), "{row}");
    assert_eq!(row["credential_configured"], json!(true), "{row}");
    assert_eq!(row["credential_source"], json!("config"), "{row}");
    assert_eq!(row["key_reference"], json!("DSH_DEEPSEEK_TOKEN"), "{row}");
    assert!(!providers.to_string().contains("account-token-abcdef123456"));

    // A configured server reports ready with no error.
    let body = setup(&app).await;
    assert_eq!(body["needs_provider"], json!(false), "{body}");
    assert_eq!(body["ready"], json!(true), "{body}");
    assert!(body["last_error"].is_null(), "{body}");
    assert_eq!(
        body["active"]["provider"],
        json!("deepseek-account"),
        "{body}"
    );
    assert_eq!(body["active"]["usable"], json!(true), "{body}");
    assert_eq!(
        body["active"]["credential_masked"],
        json!("acco…3456"),
        "{body}"
    );

    // --- API key via Bearer on the OpenAI-chat protocol -------------------
    let (status, result, text) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/openai-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(true), "{result}");
    assert_eq!(result["provider"], json!("openai-gw"), "{result}");
    assert_eq!(result["status"], json!("ok"), "{result}");
    assert_eq!(result["http_status"], json!(200), "{result}");
    assert_eq!(result["model_count"], json!(1), "{result}");
    assert_eq!(result["models"][0]["id"], json!("alpha"), "{result}");
    assert_eq!(result["models"][0]["name"], json!("Alpha"), "{result}");
    assert_eq!(
        result["models"][0]["context_window"],
        json!(128_000),
        "{result}"
    );
    assert_eq!(result["credential"]["configured"], json!(true), "{result}");
    assert_eq!(result["credential"]["source"], json!("config"), "{result}");
    assert_eq!(
        result["credential"]["masked"],
        json!("sk-o…7890"),
        "{result}"
    );
    assert_eq!(
        result["credential"]["key_reference"],
        json!("TEST_OPENAI_KEY"),
        "{result}"
    );
    assert_eq!(result["credential"]["account"], json!(false), "{result}");
    assert!(result["error"].is_null(), "{result}");
    assert!(
        result["url"]
            .as_str()
            .is_some_and(|url| url.ends_with("/v1/models")),
        "{result}"
    );
    assert!(!text.contains("sk-openai-secret-1234567890"), "{text}");
    {
        let log = captured.lock().expect("log");
        let request = log.last().expect("request");
        assert_eq!(request.path, "/v1/models");
        assert_eq!(
            request.header("authorization"),
            Some("Bearer sk-openai-secret-1234567890")
        );
        assert!(request.header("x-api-key").is_none());
    }

    // --- Account token: x-dsh-auth-token, listing at the root --------------
    let account_secret = dshr_config::credentials::resolve(dir.path(), "DSH_DEEPSEEK_TOKEN")
        .expect("account token")
        .value()
        .to_owned();
    let (status, result, text) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/deepseek-account/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(true), "{result}");
    assert_eq!(result["status"], json!("ok"), "{result}");
    assert_eq!(result["credential"]["account"], json!(true), "{result}");
    assert_eq!(
        result["credential"]["key_reference"],
        json!("DSH_DEEPSEEK_TOKEN"),
        "{result}"
    );
    assert!(!text.contains(&account_secret), "{text}");
    {
        let log = captured.lock().expect("log");
        let request = log.last().expect("request");
        assert_eq!(request.path, "/models", "{request:?}");
        assert_eq!(
            request.header("x-dsh-auth-token"),
            Some(account_secret.as_str())
        );
        assert!(request.header("x-api-key").is_none());
        assert_eq!(request.header("anthropic-version"), Some("2023-06-01"));
    }

    // --- API key on the Anthropic protocol: x-api-key ----------------------
    let deepseek_key = dshr_config::credentials::resolve(dir.path(), "DEEPSEEK_API_KEY")
        .expect("deepseek key")
        .value()
        .to_owned();
    let (status, result, text) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/deepseek-official/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(true), "{result}");
    assert_eq!(result["credential"]["account"], json!(false), "{result}");
    assert_eq!(
        result["credential"]["key_reference"],
        json!("DEEPSEEK_API_KEY"),
        "{result}"
    );
    assert!(!text.contains(&deepseek_key), "{text}");
    {
        let log = captured.lock().expect("log");
        let request = log.last().expect("request");
        assert_eq!(request.path, "/models");
        assert_eq!(request.header("x-api-key"), Some(deepseek_key.as_str()));
        assert!(request.header("x-dsh-auth-token").is_none());
        assert_eq!(request.header("anthropic-version"), Some("2023-06-01"));
    }

    // --- Missing credential: typed result, no network request ---------------
    let before = captured.lock().expect("log").len();
    let (status, result, _) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/missing-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(false), "{result}");
    assert_eq!(result["status"], json!("credential_missing"), "{result}");
    assert_eq!(result["credential"]["configured"], json!(false), "{result}");
    assert_eq!(result["credential"]["masked"], json!(""), "{result}");
    assert!(result["credential"]["source"].is_null(), "{result}");
    assert_eq!(
        result["error"]["code"],
        json!("credential_missing"),
        "{result}"
    );
    assert_eq!(result["error"]["retryable"], json!(false), "{result}");
    assert_eq!(
        captured.lock().expect("log").len(),
        before,
        "no request without a key"
    );

    // --- 401: auth_rejected, response body is never echoed ------------------
    let (status, result, text) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/unauth-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(false), "{result}");
    assert_eq!(result["status"], json!("auth_rejected"), "{result}");
    assert_eq!(result["http_status"], json!(401), "{result}");
    assert_eq!(result["error"]["code"], json!("auth_rejected"), "{result}");
    assert_eq!(result["error"]["retryable"], json!(false), "{result}");
    assert_eq!(
        result["error"]["fallback"],
        json!("the provider rejected the credential (HTTP 401)"),
        "{result}"
    );
    assert_eq!(
        result["error"]["message_key"],
        json!("auth_rejected"),
        "{result}"
    );
    assert!(
        result["error"]["message"].as_str().is_some_and(|message| {
            message.contains("Провайдер отклонил") && message.contains("HTTP 401")
        }),
        "{result}"
    );
    assert!(!text.contains("sk-unauth-secret-1234567890"), "{text}");
    assert!(!text.contains("Incorrect API key"), "{text}");

    // A failed check of another route is that route's diagnostic: it must not
    // become the active provider's `last_error` in setup.
    let body = setup(&app).await;
    assert!(body["last_error"].is_null(), "{body}");
    assert_eq!(body["needs_provider"], json!(false), "{body}");

    // --- 404: listing_unsupported is not an error ---------------------------
    let (status, result, _) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/unsupported-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(true), "{result}");
    assert_eq!(result["status"], json!("listing_unsupported"), "{result}");
    assert_eq!(result["http_status"], json!(404), "{result}");
    assert!(result["error"].is_null(), "{result}");
    assert_eq!(result["model_count"], json!(0), "{result}");

    // --- 2xx with a non-listing body: protocol_error ------------------------
    let (status, result, _) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/broken-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(false), "{result}");
    assert_eq!(result["status"], json!("protocol_error"), "{result}");
    assert_eq!(result["error"]["code"], json!("protocol_error"), "{result}");

    // --- 500: http_error and retryable --------------------------------------
    let (status, result, text) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/fail-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], json!("http_error"), "{result}");
    assert_eq!(result["http_status"], json!(500), "{result}");
    assert_eq!(result["error"]["retryable"], json!(true), "{result}");
    assert!(!text.contains("upstream exploded"), "{text}");

    // --- Closed port: network_error -----------------------------------------
    let (status, result, text) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/closed-gw/check",
        Some(TOKEN),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["ok"], json!(false), "{result}");
    assert_eq!(result["status"], json!("network_error"), "{result}");
    assert_eq!(result["error"]["retryable"], json!(true), "{result}");
    assert!(!text.contains("sk-closed-secret-1234567890"), "{text}");

    // Still not the active provider: setup stays clean.
    let body = setup(&app).await;
    assert!(body["last_error"].is_null(), "{body}");
    assert_eq!(body["ready"], json!(true), "{body}");

    // --- Unknown route and authentication -----------------------------------
    let (status, result) = call(
        &app,
        "POST",
        "/v1/config/providers/no-such-route/check",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{result}");
    assert!(
        result["error"]
            .as_str()
            .is_some_and(|message| message.contains("unknown provider route 'no-such-route'")),
        "{result}"
    );
    let (status, _, _) = call_with_auth(
        &app,
        "POST",
        "/v1/config/providers/openai-gw/check",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// CR-3: only the active provider's error is reported by setup. A failed check
/// of another route must neither become `last_error` nor replace the active
/// route's error, and an unconfigured active route keeps `credential_missing`.
#[tokio::test]
async fn setup_reports_only_the_active_providers_error() {
    let fail_active = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&fail_active);
    let handler: Handler = Arc::new(move |request: &Captured| -> (u16, String) {
        if request.path.starts_with("/other/") {
            return (401, r#"{"error":"other route rejected"}"#.to_owned());
        }
        if flag.load(Ordering::SeqCst) {
            return (401, r#"{"error":"active route rejected"}"#.to_owned());
        }
        (200, r#"{"data":[{"id":"active-model"}]}"#.to_owned())
    });
    let (stub, _captured) = spawn_stub(handler).await;
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("models.yaml"),
        format!(
            "version: 1\nrevision: 0\nproviders:\n  active-gw:\n    protocol: openai-chat\n    base_url: http://{stub}/v1\n    api_key_env: TEST_ACTIVE_KEY\n  other-gw:\n    protocol: openai-chat\n    base_url: http://{stub}/other/v1\n    api_key_env: TEST_OTHER_KEY\n"
        ),
    )
    .expect("models");
    std::fs::write(
        dir.path().join("config.yaml"),
        "version: 1\nmodel:\n  provider: active-gw\n  name: active-model\n",
    )
    .expect("config");
    let credentials = json!({
        "version": 1,
        "revision": 1,
        "values": {
            "TEST_ACTIVE_KEY": "sk-active-cr3-1234567890",
            "TEST_OTHER_KEY": "sk-other-cr3-1234567890"
        }
    });
    std::fs::write(
        dir.path().join("credentials.json"),
        serde_json::to_string_pretty(&credentials).expect("json"),
    )
    .expect("credentials");
    let app = router(state_with(dir.path(), scripted()));

    // Baseline: active provider healthy, no error.
    let body = setup(&app).await;
    assert_eq!(body["active"]["provider"], json!("active-gw"), "{body}");
    assert_eq!(body["ready"], json!(true), "{body}");
    assert!(body["last_error"].is_null(), "{body}");

    // A failed check of another route does not touch the active status.
    let (status, result) = call(&app, "POST", "/v1/config/providers/other-gw/check", None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], json!("auth_rejected"), "{result}");
    let body = setup(&app).await;
    assert_eq!(body["ready"], json!(true), "{body}");
    assert!(body["last_error"].is_null(), "{body}");

    // The active provider failing is reported.
    fail_active.store(true, Ordering::SeqCst);
    let (status, result) = call(&app, "POST", "/v1/config/providers/active-gw/check", None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], json!("auth_rejected"), "{result}");
    let body = setup(&app).await;
    assert_eq!(body["last_error"]["code"], json!("auth_rejected"), "{body}");
    assert_eq!(body["last_error"]["provider"], json!("active-gw"), "{body}");

    // A later failure of another route does not replace the active error.
    let (status, result) = call(&app, "POST", "/v1/config/providers/other-gw/check", None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], json!("auth_rejected"), "{result}");
    let body = setup(&app).await;
    assert_eq!(body["last_error"]["provider"], json!("active-gw"), "{body}");
    assert_eq!(body["last_error"]["code"], json!("auth_rejected"), "{body}");

    // A successful check of the active provider clears its error.
    fail_active.store(false, Ordering::SeqCst);
    let (status, result) = call(&app, "POST", "/v1/config/providers/active-gw/check", None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], json!("ok"), "{result}");
    let body = setup(&app).await;
    assert!(body["last_error"].is_null(), "{body}");
    assert_eq!(body["ready"], json!(true), "{body}");
}

/// CR-3: when the active provider is unconfigured, an error recorded for
/// another route must not hide the active `credential_missing` reason.
#[tokio::test]
async fn unconfigured_setup_keeps_credential_missing_despite_other_route_errors() {
    let handler: Handler = Arc::new(|_request: &Captured| -> (u16, String) {
        (401, r#"{"error":"other route rejected"}"#.to_owned())
    });
    let (stub, _captured) = spawn_stub(handler).await;
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("models.yaml"),
        format!(
            "version: 1\nrevision: 0\nproviders:\n  other-gw:\n    protocol: openai-chat\n    base_url: http://{stub}/other/v1\n    api_key_env: TEST_OTHER_KEY\n"
        ),
    )
    .expect("models");
    let credentials = json!({
        "version": 1,
        "revision": 1,
        "values": {"TEST_OTHER_KEY": "sk-other-cr3-1234567890"}
    });
    std::fs::write(
        dir.path().join("credentials.json"),
        serde_json::to_string_pretty(&credentials).expect("json"),
    )
    .expect("credentials");
    // No key for the clean-home default route: the live provider is the
    // unconfigured placeholder for deepseek-account.
    let app = router(state_with(dir.path(), unconfigured()));

    let (status, result) = call(&app, "POST", "/v1/config/providers/other-gw/check", None).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["status"], json!("auth_rejected"), "{result}");

    let body = setup(&app).await;
    assert_eq!(body["needs_provider"], json!(true), "{body}");
    assert_eq!(body["ready"], json!(false), "{body}");
    assert_eq!(
        body["last_error"]["code"],
        json!("credential_missing"),
        "{body}"
    );
    assert_eq!(
        body["last_error"]["provider"],
        json!("deepseek-account"),
        "{body}"
    );
}
