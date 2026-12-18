//! Doctor readiness and live-check behaviour (Task 2B).
//!
//! Every run uses a throw-away home and clears the credential variables from
//! its environment, so no real key is read. Live checks point at a local stub
//! HTTP server; the network-failure case points at a closed loopback port.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use assert_cmd::Command;
use serde_json::Value;

const CREDENTIAL_ENV: [&str; 8] = [
    "DSH_DEEPSEEK_TOKEN",
    "DEEPSEEK_API_KEY",
    "OPENAI_API_KEY",
    "ROUTERAI_API_KEY",
    "OPENAI_BASE_URL",
    "DEEPSEEK_BASE_URL",
    "DSH_HOME",
    "DSHR_DESKTOP_SERVER_URL",
];

fn dshr(home: &Path) -> Command {
    let mut command = Command::cargo_bin("dshr").expect("dshr binary");
    // Keep dotenv discovery (main calls `dotenvy::dotenv()`) inside the
    // throw-away home, never the developer's workspace `.env`.
    command.current_dir(home);
    command.arg("--home").arg(home);
    for key in CREDENTIAL_ENV {
        command.env_remove(key);
    }
    command
}

fn run_doctor(home: &Path, extra: &[&str]) -> (Value, i32, String) {
    let output = dshr(home)
        .args(["doctor", "--json"])
        .args(extra)
        .output()
        .expect("run doctor");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let report: Value = serde_json::from_str(&stdout).unwrap_or_else(|error| {
        panic!("invalid doctor JSON: {error}\nstdout: {stdout}\nstderr: {stderr}")
    });
    (report, output.status.code().unwrap_or(-1), stdout)
}

fn check<'a>(report: &'a Value, kind: &str) -> &'a Value {
    report["checks"]
        .as_array()
        .expect("checks array")
        .iter()
        .find(|entry| entry["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} check in {}", report["checks"]))
}

fn issue_codes(report: &Value) -> Vec<String> {
    report["issues"]
        .as_array()
        .expect("issues array")
        .iter()
        .filter_map(|issue| issue["code"].as_str().map(str::to_owned))
        .collect()
}

/// Local HTTP stub: replies to every request with the responder's bytes.
struct Stub {
    url: String,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Stub {
    fn start(responder: impl Fn() -> String + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
        listener.set_nonblocking(true).expect("nonblocking stub");
        let address = listener.local_addr().expect("stub addr");
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            while !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        read_request(&mut stream);
                        let response = responder();
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(error) if error.kind() == ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            url: format!("http://{address}"),
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn read_request(stream: &mut TcpStream) {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                buffer.extend_from_slice(&chunk[..read]);
                let Some(head) = find_subslice(&buffer, b"\r\n\r\n") else {
                    continue;
                };
                let headers = String::from_utf8_lossy(&buffer[..head]).to_ascii_lowercase();
                let length = headers
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length:"))
                    .and_then(|value| value.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                if buffer.len() >= head + 4 + length {
                    break;
                }
            }
        }
    }
}

fn sse_ok() -> String {
    let body = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"model\":\"deepseek-flash\",\"usage\":{\"input_tokens\":1}}}\n\n",
        "event: content_block_delta\n",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"OK\"}}\n\n",
        "event: message_delta\n",
        "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\n",
        "event: message_stop\n",
        "data: {\"type\":\"message_stop\"}\n\n"
    );
    format!(
        "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn http_error(status: u16, reason: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} {reason}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn write_provider_config(home: &Path, base_url: &str) {
    std::fs::write(
        home.join("config.yaml"),
        format!(
            "model:\n  provider: deepseek-account\n  name: deepseek-flash\n  base_url: {base_url}\n"
        ),
    )
    .expect("config.yaml");
    // No retries in the stub tests: a failure must come back immediately.
    std::fs::write(
        home.join("models.yaml"),
        "version: 1\nrevision: 0\nproviders:\n  deepseek-account:\n    retry:\n      max_retries: 0\n",
    )
    .expect("models.yaml");
}

fn write_credentials(home: &Path, reference: &str, value: &str) {
    let document = serde_json::json!({
        "version": 1,
        "revision": 1,
        "values": { reference: value },
    });
    std::fs::write(
        home.join("credentials.json"),
        serde_json::to_string_pretty(&document).expect("credentials json"),
    )
    .expect("credentials.json");
}

#[test]
fn doctor_reports_credentials_from_env_config_and_desktop_env() {
    let home = tempfile::tempdir().expect("home");
    let path = home.path();

    // 1. Process environment (which also carries the desktop login env).
    let env_secret = "sk-env-doctor-secret-123456";
    let output = dshr(path)
        .args(["doctor", "--json"])
        .env("DEEPSEEK_API_KEY", env_secret)
        .output()
        .expect("run doctor");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: Value = serde_json::from_str(&stdout).expect("json");
    assert!(report["credentials"]["deepseek_api_key"].as_bool().unwrap());
    assert_eq!(report["credentials"]["active"]["source"], "env");
    assert_eq!(report["credentials"]["active"]["origin"], "env");
    assert_eq!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["source"],
        "env"
    );
    assert_eq!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["origin"],
        "env"
    );
    assert!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["env"]
            .as_bool()
            .unwrap()
    );
    assert!(
        !stdout.contains(env_secret),
        "secret leaked into doctor output"
    );

    // 2. credentials.json.
    let config_secret = "sk-config-doctor-secret-654321";
    write_credentials(path, "DEEPSEEK_API_KEY", config_secret);
    let (report, code, stdout) = run_doctor(path, &[]);
    assert_eq!(code, 0);
    assert!(report["credentials"]["deepseek_api_key"].as_bool().unwrap());
    assert_eq!(report["credentials"]["active"]["source"], "config");
    assert_eq!(
        report["credentials"]["active"]["origin"],
        "credentials.json"
    );
    assert_eq!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["origin"],
        "credentials.json"
    );
    assert!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["credentials_json"]
            .as_bool()
            .unwrap()
    );
    assert!(
        !stdout.contains(config_secret),
        "secret leaked into doctor output"
    );
    std::fs::remove_file(path.join("credentials.json")).expect("remove credentials");

    // 3. desktop.env, as written by desktop Settings/sign-in.
    let desktop_secret = "sk-desktop-doctor-secret-987654";
    std::fs::write(
        path.join("desktop.env"),
        format!("DEEPSEEK_API_KEY={desktop_secret}\n"),
    )
    .expect("desktop.env");
    let (report, code, stdout) = run_doctor(path, &[]);
    assert_eq!(code, 0);
    assert!(report["credentials"]["deepseek_api_key"].as_bool().unwrap());
    // `source` keeps the API vocabulary (`env`), `origin` names the file.
    assert_eq!(report["credentials"]["active"]["source"], "env");
    assert_eq!(report["credentials"]["active"]["origin"], "desktop.env");
    assert_eq!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["origin"],
        "desktop.env"
    );
    assert!(
        report["credentials"]["sources"]["DEEPSEEK_API_KEY"]["desktop_env"]
            .as_bool()
            .unwrap()
    );
    assert!(
        !stdout.contains(desktop_secret),
        "secret leaked into doctor output"
    );
}

#[test]
fn doctor_ready_is_false_without_key() {
    let home = tempfile::tempdir().expect("home");
    let (report, code, _) = run_doctor(home.path(), &[]);
    // Offline keeps the historical exit code (status is still ok).
    assert_eq!(code, 0);
    assert_eq!(report["status"], "ok");
    assert_eq!(report["configured"], false);
    assert_eq!(report["ready"], false);
    assert_eq!(report["validated"], false);
    assert!(
        !report["credentials"]["active"]["present"]
            .as_bool()
            .unwrap()
    );
    assert!(issue_codes(&report).contains(&"credential_missing".to_owned()));

    // `--check` turns the same state into explicit "needs attention": no live
    // request is attempted without a credential, and the exit code is 2.
    let (report, code, _) = run_doctor(home.path(), &["--check"]);
    assert_eq!(code, 2);
    assert_eq!(report["status"], "ok");
    assert_eq!(report["configured"], false);
    assert_eq!(report["validated"], true);
    assert_eq!(report["ready"], false);
    for kind in ["auth", "network", "model"] {
        assert_eq!(check(&report, kind)["status"], "skipped");
        assert_eq!(check(&report, kind)["code"], "credential_missing");
    }
}

#[test]
fn doctor_ready_offline_means_configured_not_validated() {
    let home = tempfile::tempdir().expect("home");
    std::fs::write(
        home.path().join("desktop.env"),
        "DEEPSEEK_API_KEY=sk-offline-not-checked\n",
    )
    .expect("desktop.env");

    let (report, code, _) = run_doctor(home.path(), &[]);
    assert_eq!(code, 0);
    assert_eq!(report["status"], "ok");
    assert_eq!(report["configured"], true);
    assert_eq!(report["validated"], false);
    assert_eq!(report["checks"].as_array().expect("checks").len(), 0);
    let sandbox_available = report["sandbox_info"]["available"]
        .as_bool()
        .expect("sandbox availability");
    assert_eq!(report["ready"].as_bool().unwrap(), sandbox_available);
    assert!(report["sandbox_info"]["backend"].is_string());
    assert!(report["plugins"]["static"].is_boolean());
    assert!(report["updates"].is_object());

    // Even a live run without --check must not contact the network: the
    // offline report said "configured", not "validated".
    assert_eq!(report["validated"], false);
}

#[test]
fn doctor_reflects_access_mode_and_dangerous_config() {
    let home = tempfile::tempdir().expect("home");
    std::fs::write(
        home.path().join("config.yaml"),
        "version: 1\nsandbox:\n  read_scope: unrestricted\nplugins:\n  allow_insecure_market_indexes: true\n  market_indexes: [\"http://market.example/index.json\"]\n  cordis:\n    - name: demo\n      entry: plugin.mjs\n      allow_native_addons: true\n      sandbox:\n        mode: danger-full-access\n",
    )
    .expect("config");

    let (report, code, _) = run_doctor(home.path(), &[]);
    assert_eq!(code, 0);
    assert_eq!(report["access"]["mode"], "workspace_write", "{report}");
    assert_eq!(report["access"]["full_access"], false, "{report}");
    assert_eq!(report["access"]["unsafe_eval"], false, "{report}");
    assert_eq!(report["access"]["read_scope"], "unrestricted", "{report}");
    assert_eq!(report["access"]["unrestricted_reads"], true, "{report}");
    assert_eq!(
        report["access"]["unconfined_sandbox"][0], "cordis:demo",
        "{report}"
    );
    assert_eq!(
        report["access"]["native_addons"][0], "cordis:demo",
        "{report}"
    );
    assert_eq!(
        report["access"]["insecure_market_indexes"], true,
        "{report}"
    );
    let codes: Vec<&str> = report["access"]["banners"]
        .as_array()
        .expect("banners")
        .iter()
        .filter_map(|banner| banner["code"].as_str())
        .collect();
    for expected in [
        "unrestricted_reads",
        "unconfined_sandbox",
        "native_addons",
        "insecure_market_indexes",
    ] {
        assert!(codes.contains(&expected), "missing {expected}: {codes:?}");
    }
    assert!(!codes.contains(&"full_access"), "{codes:?}");

    // The same flags as serve/run/tui make doctor report the effective mode
    // and the two CLI-only opt-outs.
    let (report, _, _) = run_doctor(home.path(), &["--danger", "--allow-unsafe-eval"]);
    assert_eq!(report["access"]["mode"], "danger_full", "{report}");
    assert_eq!(report["access"]["full_access"], true, "{report}");
    assert_eq!(report["access"]["unsafe_eval"], true, "{report}");
    let codes: Vec<&str> = report["access"]["banners"]
        .as_array()
        .expect("banners")
        .iter()
        .filter_map(|banner| banner["code"].as_str())
        .collect();
    assert!(codes.contains(&"full_access"), "{codes:?}");
    assert!(codes.contains(&"unsafe_eval"), "{codes:?}");
}

#[test]
fn doctor_check_classifies_rejected_key_and_network() {
    let home = tempfile::tempdir().expect("home");
    let stub = Stub::start(|| {
        http_error(
            401,
            "Unauthorized",
            "{\"error\":{\"message\":\"invalid api key\"}}",
        )
    });
    write_provider_config(home.path(), &stub.url);
    let secret = "sk-rejected-key-123456";
    let output = dshr(home.path())
        .args(["doctor", "--json", "--check"])
        .env("DEEPSEEK_API_KEY", secret)
        .output()
        .expect("run doctor --check");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(
        output.status.code(),
        Some(2),
        "rejected key needs attention"
    );
    assert_eq!(report["status"], "ok");
    assert_eq!(report["validated"], true);
    assert_eq!(report["ready"], false);
    assert_eq!(check(&report, "auth")["status"], "failed");
    assert_eq!(check(&report, "auth")["code"], "auth_rejected");
    assert_eq!(check(&report, "network")["status"], "ok");
    assert_eq!(check(&report, "model")["status"], "skipped");
    assert!(issue_codes(&report).contains(&"auth_rejected".to_owned()));
    assert!(!stdout.contains(secret), "secret leaked into doctor output");
    drop(stub);

    // A closed loopback port stands in for an unreachable provider.
    let closed = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = closed.local_addr().expect("addr");
    drop(closed);
    let unreachable = format!("http://{address}");
    write_provider_config(home.path(), &unreachable);
    let output = dshr(home.path())
        .args(["doctor", "--json", "--check"])
        .env("DEEPSEEK_API_KEY", secret)
        .output()
        .expect("run doctor --check");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(
        output.status.code(),
        Some(2),
        "network failure needs attention"
    );
    assert_eq!(report["status"], "ok");
    assert_eq!(report["validated"], true);
    assert_eq!(report["ready"], false);
    assert_eq!(check(&report, "network")["status"], "failed");
    assert_eq!(check(&report, "network")["code"], "network_unreachable");
    assert_eq!(check(&report, "auth")["status"], "skipped");
    assert_eq!(check(&report, "model")["status"], "skipped");
    assert!(issue_codes(&report).contains(&"network_unreachable".to_owned()));
    assert!(!stdout.contains(secret), "secret leaked into doctor output");
}

#[test]
fn doctor_check_classifies_model_failure() {
    let home = tempfile::tempdir().expect("home");
    let stub = Stub::start(|| {
        http_error(
            404,
            "Not Found",
            "{\"error\":{\"message\":\"model not found\"}}",
        )
    });
    write_provider_config(home.path(), &stub.url);
    let output = dshr(home.path())
        .args(["doctor", "--json", "--check"])
        .env("DEEPSEEK_API_KEY", "sk-model-test-123456")
        .output()
        .expect("run doctor --check");
    let report: Value = serde_json::from_slice(&output.stdout).expect("json");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(report["status"], "ok");
    assert_eq!(report["validated"], true);
    assert_eq!(report["ready"], false);
    assert_eq!(check(&report, "auth")["status"], "ok");
    assert_eq!(check(&report, "network")["status"], "ok");
    assert_eq!(check(&report, "model")["status"], "failed");
    assert_eq!(check(&report, "model")["code"], "model_unavailable");
    assert!(issue_codes(&report).contains(&"model_unavailable".to_owned()));
}

#[test]
fn doctor_check_ready_reflects_live_result() {
    let home = tempfile::tempdir().expect("home");
    let ok_stub = Stub::start(sse_ok);
    write_provider_config(home.path(), &ok_stub.url);
    let secret = "sk-live-ok-123456";
    let output = dshr(home.path())
        .args(["doctor", "--json", "--check"])
        .env("DEEPSEEK_API_KEY", secret)
        .output()
        .expect("run doctor --check");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: Value = serde_json::from_str(&stdout).expect("json");
    assert_eq!(output.status.code(), Some(0), "live success is ready");
    assert_eq!(report["status"], "ok");
    assert_eq!(report["configured"], true);
    assert_eq!(report["validated"], true);
    let sandbox_available = report["sandbox_info"]["available"]
        .as_bool()
        .expect("sandbox availability");
    assert_eq!(report["ready"].as_bool().unwrap(), sandbox_available);
    for kind in ["auth", "network", "model"] {
        assert_eq!(check(&report, kind)["status"], "ok", "{kind} check");
    }
    assert!(
        report["issues"]
            .as_array()
            .expect("issues")
            .iter()
            .all(|issue| issue["code"] != "credential_missing")
    );
    assert!(!stdout.contains(secret), "secret leaked into doctor output");
    drop(ok_stub);

    // The same configured home now reaches a stub that rejects the key: the
    // live result, not the local configuration, decides `ready`.
    let bad_stub = Stub::start(|| http_error(403, "Forbidden", "{}"));
    write_provider_config(home.path(), &bad_stub.url);
    let output = dshr(home.path())
        .args(["doctor", "--json", "--check"])
        .env("DEEPSEEK_API_KEY", secret)
        .output()
        .expect("run doctor --check");
    let report: Value = serde_json::from_slice(&output.stdout).expect("json");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(report["configured"], true);
    assert_eq!(report["validated"], true);
    assert_eq!(report["ready"], false);
    assert_eq!(check(&report, "auth")["status"], "failed");
}
