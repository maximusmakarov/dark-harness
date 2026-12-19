//! A real `dshr serve` started on a clean home: it must stay up without a
//! provider, report that through `GET /v1/setup`, fail turns with the typed
//! `credential_missing` error, and switch configured <-> unconfigured live
//! when a credential is saved, deleted or edited on disk.

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures_util::StreamExt;
use serde_json::{Value, json};
use tempfile::TempDir;

const TOKEN: &str = "setup-live-e2e";
const SECRET: &str = "sk-live-secret-1234567890";

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind probe");
    listener.local_addr().expect("probe addr").port()
}

struct Server {
    child: Child,
    base: String,
    client: reqwest::Client,
}

impl Server {
    async fn start(home: &TempDir) -> Self {
        Self::start_with(home, &[], &[]).await
    }

    #[allow(clippy::zombie_processes)] // the wrapper's `stop` waits on it
    async fn start_with(home: &TempDir, extra_args: &[&str], env: &[(&str, &str)]) -> Self {
        let port = free_port();
        let log = home.path().join("server.log");
        let stderr = std::fs::File::create(&log).expect("log");
        let mut command = Command::new(env!("CARGO_BIN_EXE_dshr"));
        command
            .args([
                "--home",
                home.path().to_str().expect("utf8"),
                "serve",
                "--bind",
                "127.0.0.1",
                "--port",
                &port.to_string(),
                "--token",
                TOKEN,
            ])
            .args(extra_args)
            .current_dir(home.path())
            .env("DSHR_SETTINGS_POLL_MS", "50")
            .env("DSHR_DESKTOP", "0")
            // A developer machine may export real keys: the clean home has to
            // be clean for every credential reference the router can consult.
            .env_remove("DSH_DEEPSEEK_TOKEN")
            .env_remove("DEEPSEEK_API_KEY")
            .env_remove("OPENAI_API_KEY")
            .env_remove("ROUTERAI_API_KEY")
            .env_remove("DEEPSEEK_BASE_URL")
            .env_remove("OPENAI_BASE_URL")
            .env_remove("DSHR_API_TOKEN")
            .stdout(Stdio::null())
            .stderr(Stdio::from(stderr));
        for (key, value) in env {
            command.env(key, value);
        }
        let mut child = command.spawn().expect("spawn serve");
        let base = format!("http://127.0.0.1:{port}");
        let client = reqwest::Client::new();
        for _ in 0..400 {
            if client
                .get(format!("{base}/v1/health"))
                .send()
                .await
                .is_ok_and(|response| response.status().is_success())
            {
                return Self {
                    child,
                    base,
                    client,
                };
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let _ = child.kill();
        panic!(
            "server did not start:\n{}",
            std::fs::read_to_string(&log).unwrap_or_default()
        );
    }

    async fn get(&self, path: &str) -> (reqwest::StatusCode, Value) {
        let response = self
            .client
            .get(format!("{}{path}", self.base))
            .bearer_auth(TOKEN)
            .send()
            .await
            .expect("GET");
        let status = response.status();
        let value = response.json().await.unwrap_or_else(|_| json!({}));
        (status, value)
    }

    async fn setup(&self) -> Value {
        let (status, body) = self.get("/v1/setup").await;
        assert_eq!(status, reqwest::StatusCode::OK, "{body}");
        body
    }

    fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

async fn sse_until<S, B>(stream: &mut S, needle: &str) -> String
where
    S: futures_util::Stream<Item = Result<B, reqwest::Error>> + Unpin,
    B: AsRef<[u8]>,
{
    let mut buffer = String::new();
    let deadline = tokio::time::sleep(Duration::from_secs(20));
    tokio::pin!(deadline);
    loop {
        tokio::select! {
            _ = &mut deadline => panic!("timeout waiting for {needle}: {buffer}"),
            chunk = stream.next() => {
                let Some(chunk) = chunk else { panic!("stream ended before {needle}: {buffer}") };
                let chunk = chunk.expect("chunk");
                buffer.push_str(&String::from_utf8_lossy(chunk.as_ref()));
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

/// Polls `/v1/setup` until `condition` holds (the settings poller applies
/// external file edits asynchronously).
async fn wait_for_setup(server: &Server, condition: impl Fn(&Value) -> bool) -> Value {
    let mut last = server.setup().await;
    for _ in 0..200 {
        if condition(&last) {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        last = server.setup().await;
    }
    panic!("setup did not reach the expected state: {last}");
}

#[tokio::test]
async fn serve_starts_without_provider_and_applies_credentials_live() {
    let home = tempfile::tempdir().expect("tempdir");
    // Nothing is seeded: this is the clean-home first run.
    let server = Server::start(&home).await;

    // 1. The server is up without a provider and says so.
    let initial = server.setup().await;
    assert_eq!(initial["needs_provider"], json!(true), "{initial}");
    assert_eq!(initial["ready"], json!(false), "{initial}");
    assert_eq!(
        initial["active"]["provider"],
        json!("deepseek-account"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["model"],
        json!("deepseek-flash"),
        "{initial}"
    );
    assert_eq!(initial["active"]["unconfigured"], json!(true), "{initial}");
    assert_eq!(initial["active"]["usable"], json!(false), "{initial}");
    assert_eq!(initial["active"]["account"], json!(true), "{initial}");
    assert_eq!(
        initial["active"]["key_reference"],
        json!("DSH_DEEPSEEK_TOKEN"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["credential_configured"],
        json!(false),
        "{initial}"
    );
    assert!(
        initial["active"]["credential_source"].is_null(),
        "{initial}"
    );
    assert!(
        initial["active"]["credential_masked"].is_null(),
        "{initial}"
    );
    assert_eq!(
        initial["last_error"]["code"],
        json!("credential_missing"),
        "{initial}"
    );
    assert_eq!(
        initial["last_error"]["provider"],
        json!("deepseek-account"),
        "{initial}"
    );
    let first_checked_at = initial["credentials_checked_at"]
        .as_str()
        .expect("credentials_checked_at")
        .to_owned();
    assert!(
        first_checked_at.contains('T') && first_checked_at.ends_with('Z'),
        "{first_checked_at}"
    );

    // 2. Everything the shell and desktop need stays reachable while unconfigured.
    for path in [
        "/",
        "/v1/health",
        "/v1/config/providers",
        "/v1/config/model",
        "/v1/plugins/installed",
        "/v1/plugins/status",
        "/v1/sessions",
        "/v1/desktop/update",
    ] {
        let response = server
            .client
            .get(format!("{}{path}", server.base))
            .bearer_auth(TOKEN)
            .send()
            .await
            .expect("GET");
        assert!(
            response.status().is_success(),
            "{path} must work without a provider, got {}",
            response.status()
        );
    }
    let (status, described) = server
        .client
        .post(format!("{}/v1/credentials/describe", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"references": ["DSH_DEEPSEEK_TOKEN", "DEEPSEEK_API_KEY"]}))
        .send()
        .await
        .map(|response| (response.status(), response))
        .expect("describe");
    assert_eq!(status, reqwest::StatusCode::OK);
    let described: Value = described.json().await.expect("json");
    assert_eq!(
        described["credentials"]["DSH_DEEPSEEK_TOKEN"]["configured"],
        json!(false)
    );
    assert_eq!(
        described["credentials"]["DEEPSEEK_API_KEY"]["configured"],
        json!(false)
    );

    // Providers snapshot carries the catalog/active row on a clean home.
    let (_, snapshot) = server.get("/v1/config/providers").await;
    assert_eq!(
        snapshot["active"]["provider"],
        json!("deepseek-account"),
        "{snapshot}"
    );
    let active = snapshot["providers"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["active"] == json!(true)))
        .expect("active provider row");
    assert_eq!(active["id"], json!("deepseek-account"), "{active}");
    assert_eq!(active["usable"], json!(false), "{active}");

    // 3. A check without a key is a typed result, not a server error.
    let response = server
        .client
        .post(format!(
            "{}/v1/config/providers/deepseek-account/check",
            server.base
        ))
        .bearer_auth(TOKEN)
        .send()
        .await
        .expect("check");
    let status = response.status();
    let check: Value = response.json().await.unwrap_or_else(|_| json!({}));
    assert_eq!(status, reqwest::StatusCode::OK, "{check}");
    assert_eq!(check["ok"], json!(false), "{check}");
    assert_eq!(check["status"], json!("credential_missing"), "{check}");
    assert_eq!(check["credential"]["configured"], json!(false), "{check}");
    assert_eq!(
        check["error"]["code"],
        json!("credential_missing"),
        "{check}"
    );

    // 4. An LLM request without a provider fails with the typed error on SSE.
    let created: Value = server
        .client
        .post(format!("{}/v1/sessions", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({}))
        .send()
        .await
        .expect("create session")
        .json()
        .await
        .expect("json");
    let session = created["session"]["id"]
        .as_str()
        .expect("session id")
        .to_owned();
    let events = server
        .client
        .get(format!("{}/v1/sessions/{session}/events", server.base))
        .bearer_auth(TOKEN)
        .send()
        .await
        .expect("events");
    let mut stream = events.bytes_stream();
    let accepted = server
        .client
        .post(format!("{}/v1/sessions/{session}/turns", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"prompt": "hello"}))
        .send()
        .await
        .expect("turn");
    assert!(accepted.status().is_success(), "{}", accepted.status());
    let event = sse_until(&mut stream, "\"type\":\"error\"").await;
    let event: Value = serde_json::from_str(&event).expect("error event json");
    // Turn errors keep the `turn.*` code convention of the SSE stream; the
    // typed reason is `credential_missing`.
    assert_eq!(event["code"], json!("turn.credential_missing"), "{event}");
    assert_eq!(
        event["message_key"],
        json!("turn.credential_missing"),
        "{event}"
    );
    assert!(
        event["message"]
            .as_str()
            .is_some_and(|message| message.contains("missing credentials")),
        "{event}"
    );
    assert!(!event.to_string().contains(SECRET), "{event}");
    drop(stream);

    // 5. Saving a key through the settings API makes the provider usable
    // without a restart.
    let response = server
        .client
        .put(format!("{}/v1/credentials/DEEPSEEK_API_KEY", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"value": SECRET, "expected_revision": 0}))
        .send()
        .await
        .expect("store credential");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let text = response.text().await.expect("text");
    assert!(!text.contains(SECRET), "{text}");
    let stored: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(stored["ok"], json!(true), "{stored}");
    assert_eq!(stored["applied"], json!(true), "{stored}");
    assert_eq!(stored["masked"], json!("sk-l…7890"), "{stored}");
    assert!(stored["apply_error"].is_null(), "{stored}");

    let configured = server.setup().await;
    assert_eq!(configured["needs_provider"], json!(false), "{configured}");
    assert_eq!(configured["ready"], json!(true), "{configured}");
    assert_eq!(
        configured["active"]["provider"],
        json!("deepseek-account"),
        "{configured}"
    );
    assert_eq!(
        configured["active"]["model"],
        json!("deepseek-flash"),
        "{configured}"
    );
    assert_eq!(
        configured["active"]["unconfigured"],
        json!(false),
        "{configured}"
    );
    assert_eq!(configured["active"]["usable"], json!(true), "{configured}");
    assert_eq!(
        configured["active"]["credential_configured"],
        json!(true),
        "{configured}"
    );
    assert_eq!(
        configured["active"]["credential_source"],
        json!("config"),
        "{configured}"
    );
    assert_eq!(
        configured["active"]["credential_masked"],
        json!("sk-l…7890"),
        "{configured}"
    );
    assert!(configured["last_error"].is_null(), "{configured}");
    assert!(!configured.to_string().contains(SECRET), "{configured}");
    let second_checked_at = configured["credentials_checked_at"]
        .as_str()
        .expect("credentials_checked_at")
        .to_owned();
    assert!(
        second_checked_at.contains('T') && second_checked_at.ends_with('Z'),
        "{first_checked_at} -> {second_checked_at}"
    );

    // 6. An external edit of credentials.json is picked up by the settings
    // poller: removing the key turns the server unconfigured again live.
    std::fs::write(
        home.path().join("credentials.json"),
        r#"{"version":1,"revision":2,"values":{}}"#,
    )
    .expect("external credentials edit");
    let unconfigured =
        wait_for_setup(&server, |setup| setup["needs_provider"] == json!(true)).await;
    assert_eq!(unconfigured["ready"], json!(false), "{unconfigured}");
    assert_eq!(
        unconfigured["active"]["unconfigured"],
        json!(true),
        "{unconfigured}"
    );
    assert_eq!(
        unconfigured["active"]["usable"],
        json!(false),
        "{unconfigured}"
    );
    assert_eq!(
        unconfigured["last_error"]["code"],
        json!("credential_missing"),
        "{unconfigured}"
    );

    // 7. Saving a key again restores the configured provider without a restart.
    let response = server
        .client
        .put(format!("{}/v1/credentials/DSH_DEEPSEEK_TOKEN", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"value": "account-token-abcdef123456", "expected_revision": 2}))
        .send()
        .await
        .expect("store credential");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let stored: Value = response.json().await.expect("json");
    assert_eq!(stored["applied"], json!(true), "{stored}");
    let configured = server.setup().await;
    assert_eq!(configured["needs_provider"], json!(false), "{configured}");
    assert_eq!(
        configured["active"]["credential_source"],
        json!("config"),
        "{configured}"
    );
    assert_eq!(
        configured["active"]["credential_masked"],
        json!("acco…3456"),
        "{configured}"
    );

    server.stop();
}

/// A tiny OpenAI-compatible stub: `GET /v1/models` requires the saved Bearer
/// key and lists one model.
fn spawn_model_stub() -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("stub bind");
    listener.set_nonblocking(true).expect("nonblocking");
    let address = listener.local_addr().expect("stub addr");
    let listener = tokio::net::TcpListener::from_std(listener).expect("tokio listener");
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = Vec::new();
            let mut chunk = [0_u8; 1024];
            while let Ok(read) = socket.read(&mut chunk).await {
                if read == 0 {
                    break;
                }
                buffer.extend_from_slice(&chunk[..read]);
                if buffer.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
            let text = String::from_utf8_lossy(&buffer).to_ascii_lowercase();
            let request_line = text.lines().next().unwrap_or_default().to_owned();
            let authorized = text
                .lines()
                .any(|line| line.trim() == "authorization: bearer sk-e2e-stub-123456");
            let (status, body) = if request_line.starts_with("get /v1/models") && authorized {
                (200, r#"{"data":[{"id":"stub-model","name":"Stub Model"}]}"#)
            } else if request_line.starts_with("get /v1/models") {
                (401, r#"{"error":"invalid api key"}"#)
            } else {
                (404, "")
            };
            let response = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });
    (address, task)
}

#[tokio::test]
async fn serve_onboards_an_openai_compatible_gateway_without_a_restart() {
    let (stub, stub_task) = spawn_model_stub();
    let home = tempfile::tempdir().expect("tempdir");
    // The clean-home fixture: no model section in config.yaml, one gateway
    // profile in models.yaml, no credentials.
    std::fs::write(
        home.path().join("config.yaml"),
        "version: 1\nui:\n  language: en\n",
    )
    .expect("config");
    std::fs::write(
        home.path().join("models.yaml"),
        format!(
            "version: 1\nrevision: 0\nproviders:\n  e2e-stub:\n    protocol: openai-chat\n    base_url: http://{stub}/v1\n    api_key_env: E2E_STUB_API_KEY\n    models:\n      - id: stub-model\n        name: Stub Model\n"
        ),
    )
    .expect("models");

    let server = Server::start(&home).await;
    let initial = server.setup().await;
    assert_eq!(initial["needs_provider"], json!(true), "{initial}");
    assert_eq!(
        initial["active"]["provider"],
        json!("deepseek-account"),
        "{initial}"
    );

    let (status, snapshot) = server.get("/v1/config/providers").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{snapshot}");
    assert_eq!(
        snapshot["catalog"].as_array().map(Vec::len),
        Some(5),
        "{snapshot}"
    );
    let stub_row = snapshot["providers"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == json!("e2e-stub")))
        .expect("e2e-stub row");
    assert_eq!(
        stub_row["key_reference"],
        json!("E2E_STUB_API_KEY"),
        "{stub_row}"
    );
    assert_eq!(
        stub_row["models"][0]["id"],
        json!("stub-model"),
        "{stub_row}"
    );
    assert_eq!(stub_row["models_from_profile"], json!(true), "{stub_row}");
    assert_eq!(stub_row["usable"], json!(false), "{stub_row}");

    // Saving the gateway key alone does not help the active DeepSeek route:
    // the server honestly stays unconfigured.
    let response = server
        .client
        .put(format!("{}/v1/credentials/E2E_STUB_API_KEY", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"value": "sk-e2e-stub-123456"}))
        .send()
        .await
        .expect("store credential");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let stored: Value = response.json().await.expect("json");
    assert_eq!(stored["applied"], json!(true), "{stored}");
    let still = server.setup().await;
    assert_eq!(still["needs_provider"], json!(true), "{still}");
    assert_eq!(
        still["active"]["provider"],
        json!("deepseek-account"),
        "{still}"
    );

    // The check uses the stored key as Bearer auth against the stub.
    let response = server
        .client
        .post(format!(
            "{}/v1/config/providers/e2e-stub/check",
            server.base
        ))
        .bearer_auth(TOKEN)
        .json(&json!({}))
        .send()
        .await
        .expect("check");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let check: Value = response.json().await.expect("json");
    assert_eq!(check["ok"], json!(true), "{check}");
    assert_eq!(check["status"], json!("ok"), "{check}");
    assert_eq!(check["model_count"], json!(1), "{check}");
    assert_eq!(check["models"][0]["id"], json!("stub-model"), "{check}");
    assert!(!check.to_string().contains("sk-e2e-stub-123456"), "{check}");

    // Selecting the gateway model rebuilds the provider live.
    let response = server
        .client
        .post(format!("{}/v1/config/model", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"provider": "e2e-stub", "model": "stub-model"}))
        .send()
        .await
        .expect("set model");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let selected: Value = response.json().await.expect("json");
    assert_eq!(selected["ok"], json!(true), "{selected}");
    assert_eq!(selected["applied"], json!(true), "{selected}");
    assert_eq!(selected["apply_error"], Value::Null, "{selected}");

    let ready = server.setup().await;
    assert_eq!(ready["needs_provider"], json!(false), "{ready}");
    assert_eq!(ready["ready"], json!(true), "{ready}");
    assert_eq!(ready["active"]["provider"], json!("e2e-stub"), "{ready}");
    assert_eq!(ready["active"]["model"], json!("stub-model"), "{ready}");
    assert_eq!(ready["active"]["unconfigured"], json!(false), "{ready}");
    assert_eq!(ready["active"]["usable"], json!(true), "{ready}");
    assert_eq!(
        ready["active"]["credential_source"],
        json!("config"),
        "{ready}"
    );
    assert_eq!(
        ready["active"]["credential_masked"],
        json!("sk-e…3456"),
        "{ready}"
    );
    assert!(ready["last_error"].is_null(), "{ready}");

    let (_, snapshot) = server.get("/v1/config/providers").await;
    assert_eq!(
        snapshot["active"]["provider"],
        json!("e2e-stub"),
        "{snapshot}"
    );
    let active = snapshot["providers"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["active"] == json!(true)))
        .expect("active row");
    assert_eq!(active["id"], json!("e2e-stub"), "{active}");
    assert_eq!(active["usable"], json!(true), "{active}");

    server.stop();
    stub_task.abort();
}

/// CR-1: `serve --provider deepseek-official --model deepseek-reasoner` on a
/// home whose config only carries `version: 1` must report the CLI override,
/// not the merged defaults. Both DeepSeek adapters are named `deepseek`, so
/// the route has to come from the provider router, not from the adapter name.
#[tokio::test]
async fn cli_provider_and_model_overrides_stay_active_in_setup() {
    let home = tempfile::tempdir().expect("tempdir");
    std::fs::write(home.path().join("config.yaml"), "version: 1\n").expect("config");
    let secret = "sk-cr1-dummy-123456";
    let server = Server::start_with(
        &home,
        &[
            "--provider",
            "deepseek-official",
            "--model",
            "deepseek-reasoner",
        ],
        &[("DEEPSEEK_API_KEY", secret)],
    )
    .await;

    let initial = server.setup().await;
    assert_eq!(initial["needs_provider"], json!(false), "{initial}");
    assert_eq!(initial["ready"], json!(true), "{initial}");
    assert_eq!(
        initial["active"]["provider"],
        json!("deepseek-official"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["model"],
        json!("deepseek-reasoner"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["key_reference"],
        json!("DEEPSEEK_API_KEY"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["credential_source"],
        json!("env"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["credential_configured"],
        json!(true),
        "{initial}"
    );
    assert_eq!(initial["active"]["usable"], json!(true), "{initial}");
    assert_eq!(
        initial["active"]["credential_masked"],
        json!("sk-c…3456"),
        "{initial}"
    );
    assert_eq!(initial["active"]["account"], json!(false), "{initial}");
    assert!(!initial.to_string().contains(secret), "{initial}");

    let (status, snapshot) = server.get("/v1/config/providers").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{snapshot}");
    assert_eq!(
        snapshot["active"]["provider"],
        json!("deepseek-official"),
        "{snapshot}"
    );
    let row = snapshot["providers"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["active"] == json!(true)))
        .expect("active provider row");
    assert_eq!(row["id"], json!("deepseek-official"), "{row}");
    assert_eq!(row["key_reference"], json!("DEEPSEEK_API_KEY"), "{row}");
    assert_eq!(row["usable"], json!(true), "{row}");

    // A settings write runs the reloader. The user layer names no provider or
    // model, so the CLI flags stay the fallback and the override survives.
    let response = server
        .client
        .put(format!("{}/v1/credentials/CR1_UNUSED_KEY", server.base))
        .bearer_auth(TOKEN)
        .json(&json!({"value": "sk-unused-cr1-123456"}))
        .send()
        .await
        .expect("store credential");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    let stored: Value = response.json().await.expect("json");
    assert_eq!(stored["applied"], json!(true), "{stored}");
    let after = server.setup().await;
    assert_eq!(
        after["active"]["provider"],
        json!("deepseek-official"),
        "{after}"
    );
    assert_eq!(
        after["active"]["model"],
        json!("deepseek-reasoner"),
        "{after}"
    );
    assert_eq!(
        after["active"]["key_reference"],
        json!("DEEPSEEK_API_KEY"),
        "{after}"
    );
    assert!(!after.to_string().contains(secret), "{after}");

    server.stop();
}

/// CR-1: `--model` alone keeps the clean-home canonical route
/// (`deepseek-account`) while the model override still applies.
#[tokio::test]
async fn serve_model_flag_without_provider_keeps_the_canonical_route() {
    let home = tempfile::tempdir().expect("tempdir");
    std::fs::write(home.path().join("config.yaml"), "version: 1\n").expect("config");
    let server = Server::start_with(
        &home,
        &["--model", "deepseek-reasoner"],
        &[("DEEPSEEK_API_KEY", "sk-cr1-model-only-123456")],
    )
    .await;

    let initial = server.setup().await;
    assert_eq!(initial["needs_provider"], json!(false), "{initial}");
    assert_eq!(
        initial["active"]["provider"],
        json!("deepseek-account"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["model"],
        json!("deepseek-reasoner"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["key_reference"],
        json!("DSH_DEEPSEEK_TOKEN"),
        "{initial}"
    );
    assert_eq!(
        initial["active"]["credential_source"],
        json!("env"),
        "{initial}"
    );
    assert_eq!(initial["active"]["usable"], json!(true), "{initial}");

    let (status, snapshot) = server.get("/v1/config/providers").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{snapshot}");
    assert_eq!(
        snapshot["active"]["provider"],
        json!("deepseek-account"),
        "{snapshot}"
    );
    assert_eq!(
        snapshot["active"]["model"],
        json!("deepseek-reasoner"),
        "{snapshot}"
    );

    server.stop();
}

#[tokio::test]
async fn serve_read_only_starts_with_the_read_only_access_mode() {
    let home = tempfile::tempdir().expect("tempdir");
    let server = Server::start_with(&home, &["--read-only"], &[]).await;

    let (status, health) = server.get("/v1/health").await;
    assert_eq!(status, reqwest::StatusCode::OK, "{health}");
    assert_eq!(health["permission_mode"], json!("read_only"), "{health}");
    assert_eq!(health["access"]["mode"], json!("read_only"), "{health}");
    assert_eq!(health["access"]["full_access"], json!(false), "{health}");

    server.stop();
}
