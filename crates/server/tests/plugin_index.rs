//! DSH format-1 plugin market indexes: source management, index listing,
//! search and install validation against a local HTTP index server.
//!
//! TLA model: `formal/MarketInstall.tla` — `ErrorNotSticky` (bounded negative
//! TTL / refresh bypass), `OriginTruthful`, `PreviewFromSelected`,
//! `InstallTargetExact`, `InstallRequiresConfirm`,
//! `CapabilityBlockRequiresForce` (a capability block requires explicit
//! force; advisory/unknown install without force), `ScriptsOnlyWithOptIn`,
//! `NoFalseInstalled`; liveness
//! `RetryEventuallySucceeds`, `InstallEventuallyDecided`
//! (`MarketInstall.cfg`, `MarketInstallLive.cfg`).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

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

const TOKEN: &str = "market-token";

fn sample_index() -> String {
    json!({
        "format": 1,
        "title": {"en": "Test market"},
        "metadata": {
            "categories": {"tools": {"title": "Tools"}},
            "labels": {"new": {"title": "New"}}
        },
        "plugins": [
            {
                "name": "dsh-plugin-foo",
                "title": "Foo",
                "description": "Adds the foo tool",
                "author": "Jane",
                "metadata": {"category": "tools", "labels": ["new"], "keywords": ["foo"]},
                "versions": [
                    {"version": "1.0.0", "publishTimestamp": 1788000000, "source": {"type": "npm"}},
                    {"version": "1.1.0", "publishTimestamp": 1790476800, "source": {"type": "npm"}}
                ]
            },
            {
                "name": "@team/dsh-bar",
                "description": "Bar",
                "versions": [
                    {"version": "0.3.0", "publishTimestamp": 1789000000,
                     "source": {"type": "git", "url": "https://github.com/team/bar",
                                "commit": "0123456789abcdef0123456789abcdef01234567"}}
                ]
            }
        ]
    })
    .to_string()
}

/// Serves the index once on loopback; the server caches it after the first read.
fn serve_index(body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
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
    format!("http://{address}/index.json")
}

/// Local test indexes are plain http, so the explicit opt-in is required.
fn allow_insecure_indexes(dir: &std::path::Path) {
    std::fs::write(
        dir.join("config.yaml"),
        "plugins:\n  allow_insecure_market_indexes: true\n",
    )
    .expect("config");
}

fn market_uri(params: &[(&str, &str)]) -> String {
    let mut url =
        reqwest::Url::parse("http://localhost/v1/plugins/market/index").expect("market url");
    {
        let mut query = url.query_pairs_mut();
        for (key, value) in params {
            query.append_pair(key, value);
        }
    }
    format!("{}?{}", url.path(), url.query().unwrap_or_default())
}

async fn search(
    app: &axum::Router,
    index_url: &str,
    extra: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut params = vec![("url", index_url)];
    params.extend_from_slice(extra);
    let uri = market_uri(&params);
    call(app, "GET", &uri, None).await
}

fn plugin_names(body: &Value) -> Vec<&str> {
    body["plugins"]
        .as_array()
        .expect("plugins")
        .iter()
        .filter_map(|plugin| plugin["name"].as_str())
        .collect()
}

fn plugin_named<'a>(body: &'a Value, name: &str) -> &'a Value {
    body["plugins"]
        .as_array()
        .expect("plugins")
        .iter()
        .find(|plugin| plugin["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("plugin {name} is listed in {body}"))
}

fn version_named<'a>(plugin: &'a Value, version: &str) -> &'a Value {
    plugin["versions"]
        .as_array()
        .expect("versions")
        .iter()
        .find(|entry| entry["version"].as_str() == Some(version))
        .unwrap_or_else(|| panic!("version {version} is listed in {plugin}"))
}

fn sorting_index() -> String {
    json!({
        "format": 1,
        "title": {"en": "Sorting market"},
        "metadata": {
            "categories": {
                "tools": {"title": "Tools"},
                "utils": {"title": "Utilities"}
            },
            "labels": {
                "new": {"title": "New"},
                "featured": {"title": "Featured"}
            },
            "sortKeys": {
                "stars": {"title": "Stars", "order": "desc"},
                "rank": {"title": "Rank", "order": "asc"}
            }
        },
        "plugins": [
            {
                "name": "alpha",
                "title": "Alpha",
                "metadata": {"category": "tools", "labels": ["new"], "keywords": ["alpha"], "sortKeys": {"stars": 10, "rank": 2}},
                "versions": [
                    {"version": "1.0.0", "publishTimestamp": 100, "source": {"type": "npm"}}
                ]
            },
            {
                "name": "beta",
                "title": "Beta",
                "metadata": {"category": "tools", "labels": ["new", "featured"], "keywords": ["beta"], "sortKeys": {"stars": 50, "rank": 1}},
                "versions": [
                    {"version": "1.0.0", "publishTimestamp": 300, "source": {"type": "npm"}}
                ]
            },
            {
                "name": "gamma",
                "title": "Gamma",
                "metadata": {"category": "utils", "labels": [], "keywords": ["gamma"], "sortKeys": {}},
                "versions": [
                    {"version": "1.0.0", "publishTimestamp": 200, "source": {"type": "npm"}}
                ]
            },
            {
                "name": "incompatible",
                "title": "Incompatible",
                "metadata": {"category": "utils", "labels": [], "keywords": ["incompatible"]},
                "versions": [
                    {"version": "2.0.0", "publishTimestamp": 50, "source": {"type": "npm"}, "engines": {"dsh": ">=9.0.0"}}
                ]
            }
        ]
    })
    .to_string()
}

fn capability_index() -> String {
    json!({
        "format": 1,
        "title": {"en": "Capability market"},
        "plugins": [
            {
                "name": "@nanmicoder/dsh-agent-teams",
                "title": "AgentTeams",
                "versions": [
                    {"version": "0.1.34", "publishTimestamp": 100, "source": {"type": "npm"},
                     "engines": {"dsh": ">=0.1.2-alpha.2"}}
                ]
            },
            {
                "name": "no-engines",
                "title": "No engines",
                "versions": [
                    {"version": "1.0.0", "publishTimestamp": 100, "source": {"type": "npm"}}
                ]
            },
            {
                "name": "@deepseek-ai/dsh-cua-bundle",
                "title": "CUA",
                "versions": [
                    {"version": "1.0.0", "publishTimestamp": 100, "source": {"type": "npm"},
                     "engines": {"dsh": ">=0.3.0-rc.1"}}
                ]
            }
        ]
    })
    .to_string()
}

fn declared_capabilities_index() -> String {
    let satisfied = json!({
        "schema": 1,
        "requires": [{"id": "host.http-routes", "range": ">=1.0.0"}]
    });
    json!({
        "format": 1,
        "title": {"en": "Declared capability market"},
        "plugins": [
            {
                "name": "declared-blocked",
                "title": "Declared blocked",
                "versions": [
                    {
                        "version": "1.0.0",
                        "publishTimestamp": 100,
                        "source": {"type": "npm"},
                        "engines": {"dsh": ">=0.3.0-rc.1"},
                        "capabilities": {
                            "schema": 1,
                            "requires": [{"id": "connection", "range": ">=1.0.0"}]
                        }
                    }
                ]
            },
            {
                "name": "declared-mismatch",
                "title": "Declared version mismatch",
                "versions": [
                    {
                        "version": "1.0.0",
                        "publishTimestamp": 100,
                        "source": {"type": "npm"},
                        "engines": {"dsh": ">=0.3.0-rc.1"},
                        "capabilities": {
                            "schema": 1,
                            "requires": [{"id": "host.http-routes", "range": ">=2.0.0"}]
                        }
                    }
                ]
            },
            {
                "name": "declared-satisfied",
                "title": "Declared satisfied",
                "versions": [
                    {
                        "version": "1.1.0",
                        "publishTimestamp": 110,
                        "source": {"type": "npm"},
                        "engines": {"dsh": ">=0.3.0-rc.1"},
                        "capabilities": satisfied
                    },
                    {
                        "version": "1.0.0",
                        "publishTimestamp": 100,
                        "source": {"type": "npm"},
                        "engines": {"dsh": ">=0.3.0-rc.1"},
                        "capabilities": satisfied
                    }
                ]
            },
            {
                "name": "declared-advisory",
                "title": "Declared advisory",
                "versions": [
                    {
                        "version": "1.0.0",
                        "publishTimestamp": 100,
                        "source": {"type": "npm"},
                        "engines": {"dsh": ">=9.0.0"},
                        "capabilities": satisfied
                    }
                ]
            },
            {
                "name": "declared-satisfied-unknown",
                "title": "Declared satisfied but unknown engines",
                "versions": [
                    {
                        "version": "1.0.0",
                        "publishTimestamp": 100,
                        "source": {"type": "npm"},
                        "capabilities": satisfied
                    }
                ]
            }
        ]
    })
    .to_string()
}

fn malformed_capabilities_index() -> String {
    json!({
        "format": 1,
        "title": {"en": "Malformed capability market"},
        "plugins": [
            {
                "name": "malformed-capabilities",
                "title": "Malformed capabilities",
                "versions": [
                    {
                        "version": "2.0.0",
                        "publishTimestamp": 200,
                        "source": {"type": "npm"},
                        "capabilities": {
                            "schema": 2,
                            "requires": [{"id": "connection", "range": ">=1.0.0"}]
                        }
                    },
                    {
                        "version": "1.0.0",
                        "publishTimestamp": 100,
                        "source": {"type": "npm"},
                        "capabilities": {"schema": 1, "requires": "not-an-array"}
                    }
                ]
            }
        ]
    })
    .to_string()
}

fn git_index_document(title: &str, with_second_version: bool) -> String {
    let mut versions = vec![json!({
        "version": "1.0.0",
        "publishTimestamp": 1788000000,
        "source": {"type": "npm"}
    })];
    if with_second_version {
        versions.push(json!({
            "version": "1.1.0",
            "publishTimestamp": 1790476800,
            "source": {"type": "npm"}
        }));
    }
    json!({
        "format": 1,
        "title": {"en": title},
        "metadata": {
            "categories": {"tools": {"title": "Tools"}},
            "labels": {"new": {"title": "New"}}
        },
        "plugins": [{
            "name": "dsh-plugin-foo",
            "title": "Foo",
            "metadata": {"category": "tools", "labels": ["new"], "keywords": ["foo"]},
            "versions": versions
        }]
    })
    .to_string()
}

fn run_git(repo: &std::path::Path, args: &[&str]) {
    let output = std::process::Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .expect("git");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn create_git_index_repo() -> Option<(tempfile::TempDir, String, String)> {
    let available = std::process::Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !available {
        return None;
    }
    let dir = tempfile::tempdir().ok()?;
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join("market")).expect("repo dir");
    run_git(&repo, &["init", "--quiet"]);
    run_git(&repo, &["config", "user.email", "market@example.test"]);
    run_git(&repo, &["config", "user.name", "Market Test"]);
    std::fs::write(
        repo.join("market/index.json"),
        git_index_document("Release market", false),
    )
    .expect("initial index");
    run_git(&repo, &["add", "market/index.json"]);
    run_git(&repo, &["commit", "--quiet", "-m", "release"]);
    run_git(&repo, &["branch", "release"]);
    std::fs::write(
        repo.join("market/index.json"),
        git_index_document("Main market", true),
    )
    .expect("updated index");
    run_git(&repo, &["add", "market/index.json"]);
    run_git(&repo, &["commit", "--quiet", "-m", "main"]);
    let file_url = reqwest::Url::from_file_path(&repo)
        .expect("file URL")
        .to_string();
    let head = format!("git+{file_url}?path=market/index.json");
    let release = format!("{head}&ref=release");
    Some((dir, release, head))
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
async fn manages_sources_and_searches_a_format_one_index() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(sample_index());
    let app = router(state(dir.path()));

    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["indexes"][0], index_url);
    let stored: Value = serde_saphyr::from_str(
        &std::fs::read_to_string(dir.path().join("config.yaml")).expect("config"),
    )
    .expect("yaml");
    assert_eq!(stored["plugins"]["market_indexes"][0], index_url.as_str());

    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["indexes"][0]["title"], "Test market");
    assert_eq!(body["indexes"][0]["plugin_count"], 2);
    assert!(body["indexes"][0]["error"].is_null(), "{body}");

    let uri = format!("/v1/plugins/market/index?url={index_url}&q=foo");
    let (status, body) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["total"], 1);
    assert_eq!(body["plugins"][0]["name"], "dsh-plugin-foo");
    assert_eq!(body["plugins"][0]["defaultVersion"], "1.1.0");
    assert_eq!(
        body["plugins"][0]["versions"][0]["spec"],
        "dsh-plugin-foo@1.1.0"
    );

    let uri = format!("/v1/plugins/market/index?url={index_url}&category=tools&label=new");
    let (status, body) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["total"], 1);

    // Preview describes the exact target and warns about lifecycle scripts.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": index_url, "name": "dsh-plugin-foo", "version": "1.1.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["name"], "dsh-plugin-foo");
    assert_eq!(body["version"], "1.1.0");
    assert_eq!(body["source"]["type"], "npm");
    assert_eq!(body["spec"], "dsh-plugin-foo@1.1.0");
    assert!(body["registry"].is_null(), "{body}");
    assert!(body["commit"].is_null(), "{body}");
    assert_eq!(body["requires_confirmation"], true);
    assert_eq!(body["lifecycle_scripts"]["blocked_by_default"], true);
    assert!(
        body["warning"]
            .as_str()
            .expect("warning")
            .contains("lifecycle scripts"),
        "{body}"
    );

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": index_url, "name": "@team/dsh-bar", "version": "0.3.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["source"]["type"], "git");
    assert_eq!(body["commit"], "0123456789abcdef0123456789abcdef01234567");
    assert!(body["registry"].is_null(), "{body}");

    // Install is refused until the user confirms the previewed target.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({"url": index_url, "name": "dsh-plugin-foo", "version": "1.1.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["error"].as_str().expect("error").contains("confirm"),
        "{body}"
    );

    let (status, _) = call(
        &app,
        "GET",
        "/v1/plugins/market/index?url=https://unknown.example/index.json",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({"url": index_url, "name": "missing", "version": "1.0.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url, index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": ["ftp://example/index.json"]})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn http_market_indexes_require_explicit_config_opt_in() {
    let dir = tempfile::tempdir().expect("tempdir");
    let index_url = serve_index(sample_index());
    let app = router(state(dir.path()));

    // Plain http is rejected by default, both for API writes and for use.
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["error"]
            .as_str()
            .expect("error")
            .contains("allow_insecure_market_indexes"),
        "{body}"
    );

    // A hand-written plain-http source is reported as disabled, never fetched.
    std::fs::write(
        dir.path().join("config.yaml"),
        format!("plugins:\n  market_indexes:\n    - \"{index_url}\"\n"),
    )
    .expect("config");
    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["allow_insecure_market_indexes"], false);
    assert_eq!(body["indexes"][0]["insecure"], true);
    assert!(
        body["indexes"][0]["error"]
            .as_str()
            .expect("error")
            .contains("allow_insecure_market_indexes"),
        "{body}"
    );

    let uri = format!("/v1/plugins/market/index?url={index_url}");
    let (status, body) = call(&app, "GET", &uri, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": index_url, "name": "dsh-plugin-foo", "version": "1.1.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "dsh-plugin-foo",
            "version": "1.1.0",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    // The explicit config opt-in makes the same http source usable.
    allow_insecure_indexes(dir.path());
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["allow_insecure_market_indexes"], true);
    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["indexes"][0]["title"], "Test market");
    assert!(body["indexes"][0]["error"].is_null(), "{body}");
    assert_eq!(body["indexes"][0]["insecure"], false);
}

#[tokio::test]
async fn sorts_filters_pages_and_reports_engines_advisory() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(sorting_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["indexes"][0]["title"], "Sorting market");
    assert_eq!(body["indexes"][0]["plugin_count"], 4);
    assert!(body["indexes"][0]["error"].is_null(), "{body}");

    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["total"], 4);
    assert_eq!(
        plugin_names(&body),
        vec!["alpha", "beta", "gamma", "incompatible"]
    );
    assert_eq!(body["metadata"]["categories"]["tools"]["title"], "Tools");
    assert_eq!(body["metadata"]["labels"]["new"]["title"], "New");
    assert_eq!(body["metadata"]["sortKeys"]["stars"]["order"], "desc");
    assert_eq!(body["dshrVersion"], env!("CARGO_PKG_VERSION"), "{body}");
    assert_eq!(body["plugins"][0]["defaultVersion"], "1.0.0");
    assert_eq!(body["plugins"][0]["metadata"]["sortKeys"]["stars"], 10);
    // No engines.dsh is unknown/unverified, never a confirmed compatible.
    let no_engines = &body["plugins"][0]["versions"][0]["compatibility"];
    assert_eq!(no_engines["status"], "unknown", "{body}");
    assert!(no_engines["compatible"].is_null(), "{body}");
    assert_eq!(no_engines["blocking"], false, "{body}");
    assert_eq!(no_engines["advisory"], true, "{body}");
    assert_eq!(no_engines["runtimeVersion"], "0.3.0-rc.4", "{body}");
    assert_eq!(no_engines["apiProfiles"], json!(["0.3.0-rc.4"]), "{body}");
    assert!(no_engines.get("requirements").is_none(), "{body}");

    let mismatch = &body["plugins"][3]["versions"][0]["compatibility"];
    assert_eq!(mismatch["status"], "advisory-mismatch", "{body}");
    assert_eq!(mismatch["compatible"], false, "{body}");
    assert_eq!(mismatch["blocking"], false, "{body}");
    assert_eq!(mismatch["advisory"], true, "{body}");
    assert_eq!(mismatch["runtimeVersion"], "0.3.0-rc.4", "{body}");
    assert_eq!(mismatch["apiProfiles"], json!(["0.3.0-rc.4"]), "{body}");
    assert_eq!(mismatch["requirements"]["engines.dsh"], ">=9.0.0", "{body}");
    assert_eq!(mismatch["exempted"], false, "{body}");
    assert!(mismatch.get("reason").is_none(), "{body}");
    // An advisory engines.dsh mismatch is not blocking: it stays the default.
    assert_eq!(body["plugins"][3]["defaultVersion"], "2.0.0", "{body}");

    // Published time: latest version timestamp, descending by default.
    let (_, body) = search(&app, &index_url, &[("sort", "published")]).await;
    assert_eq!(
        plugin_names(&body),
        vec!["beta", "gamma", "alpha", "incompatible"]
    );
    let (_, body) = search(
        &app,
        &index_url,
        &[("sort", "published"), ("direction", "asc")],
    )
    .await;
    assert_eq!(
        plugin_names(&body),
        vec!["incompatible", "alpha", "gamma", "beta"]
    );

    // Declared sort keys use their declaration order unless overridden; plugins
    // without a value always follow the others in both directions.
    let (_, body) = search(&app, &index_url, &[("sort", "stars")]).await;
    assert_eq!(
        plugin_names(&body),
        vec!["beta", "alpha", "gamma", "incompatible"]
    );
    let (_, body) = search(&app, &index_url, &[("sort", "stars"), ("direction", "asc")]).await;
    assert_eq!(
        plugin_names(&body),
        vec!["alpha", "beta", "gamma", "incompatible"]
    );
    let (_, body) = search(&app, &index_url, &[("sort", "key:rank")]).await;
    assert_eq!(
        plugin_names(&body),
        vec!["beta", "alpha", "gamma", "incompatible"]
    );

    // Filters and text search combine; an undeclared id matches nothing.
    let (_, body) = search(&app, &index_url, &[("category", "tools")]).await;
    assert_eq!(plugin_names(&body), vec!["alpha", "beta"]);
    let (_, body) = search(&app, &index_url, &[("labels", "new,featured")]).await;
    assert_eq!(plugin_names(&body), vec!["beta"]);
    let (_, body) = search(&app, &index_url, &[("label", "new")]).await;
    assert_eq!(plugin_names(&body), vec!["alpha", "beta"]);
    let (_, body) = search(&app, &index_url, &[("category", "unknown")]).await;
    assert_eq!(body["total"], 0);
    let (_, body) = search(&app, &index_url, &[("text", "beta")]).await;
    assert_eq!(plugin_names(&body), vec!["beta"]);
    let (_, body) = search(&app, &index_url, &[("q", "gamma")]).await;
    assert_eq!(plugin_names(&body), vec!["gamma"]);

    // Pagination returns the next offset and rejects an out-of-range page.
    let (_, body) = search(
        &app,
        &index_url,
        &[("sort", "published"), ("limit", "2"), ("offset", "1")],
    )
    .await;
    assert_eq!(plugin_names(&body), vec!["gamma", "alpha"]);
    assert_eq!(body["total"], 4);
    assert_eq!(body["offset"], 1);
    assert_eq!(body["limit"], 2);
    assert_eq!(body["nextOffset"], 3);
    let (status, body) = search(&app, &index_url, &[("limit", "0")]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = search(&app, &index_url, &[("limit", "101")]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = search(&app, &index_url, &[("direction", "sideways")]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    // An advisory engines.dsh mismatch stays visible, previews with 200 and
    // install without force reaches the installer (no 400 about engines).
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": index_url, "name": "incompatible", "version": "2.0.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["compatibility"]["status"], "advisory-mismatch",
        "{body}"
    );
    assert_eq!(body["compatibility"]["compatible"], false);
    assert_eq!(body["compatibility"]["blocking"], false, "{body}");
    assert_eq!(
        body["compatibility"]["requirements"]["engines.dsh"], ">=9.0.0",
        "{body}"
    );
    assert_eq!(body["dshrVersion"], env!("CARGO_PKG_VERSION"), "{body}");
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "incompatible",
            "version": "2.0.0",
            "confirm": true
        })),
    )
    .await;
    // In this integration test the server's `current_exe()` is the test
    // harness, not the dshr CLI, so the spawned installer exits nonzero.
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
    let error = body["error"].as_str().expect("error");
    assert!(!error.contains("requires DSH"), "{body}");
    assert!(!error.contains("not compatible"), "{body}");
}

#[tokio::test]
async fn capability_blocked_preview_install_and_force_bypass() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(capability_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["dshrVersion"], env!("CARGO_PKG_VERSION"), "{body}");
    let plugin = plugin_named(&body, "@nanmicoder/dsh-agent-teams");
    let compatibility = &plugin["versions"][0]["compatibility"];
    assert_eq!(compatibility["status"], "capability-blocked", "{body}");
    assert_eq!(compatibility["blocking"], true, "{body}");
    assert_eq!(compatibility["compatible"], false, "{body}");
    assert_eq!(compatibility["advisory"], false, "{body}");
    assert!(
        compatibility["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("C-full boundary")),
        "{body}"
    );
    assert_eq!(
        compatibility["missing"],
        json!(["connection", "subagents"]),
        "{body}"
    );
    assert_eq!(compatibility["owner"], "dshr-host", "{body}");
    assert!(compatibility.get("requirements").is_none(), "{body}");
    assert!(compatibility.get("matchedProfile").is_none(), "{body}");
    assert!(plugin["defaultVersion"].is_null(), "{body}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({
            "url": index_url,
            "name": "@nanmicoder/dsh-agent-teams",
            "version": "0.1.34"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["compatibility"]["status"], "capability-blocked",
        "{body}"
    );
    assert_eq!(body["compatibility"]["blocking"], true, "{body}");
    assert!(
        body["compatibility"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("C-full boundary")),
        "{body}"
    );
    assert_eq!(
        body["compatibility"]["missing"],
        json!(["connection", "subagents"]),
        "{body}"
    );
    assert_eq!(body["compatibility"]["owner"], "dshr-host", "{body}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "@nanmicoder/dsh-agent-teams",
            "version": "0.1.34",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["error"]
            .as_str()
            .expect("error")
            .contains("is not compatible with dshr"),
        "{body}"
    );
    assert!(
        body["error"]
            .as_str()
            .expect("error")
            .contains("C-full boundary"),
        "{body}"
    );

    // Explicit force bypasses the capability block and reaches the installer.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "@nanmicoder/dsh-agent-teams",
            "version": "0.1.34",
            "confirm": true,
            "force": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
}

#[tokio::test]
async fn market_exposes_host_capabilities_advertisement() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(capability_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["dshrVersion"], env!("CARGO_PKG_VERSION"), "{body}");
    let advertised = &body["hostCapabilities"];
    assert_eq!(advertised["schema"], 1, "{body}");
    assert_eq!(advertised["host"], "dshr", "{body}");
    assert!(advertised.get("dshrVersion").is_none(), "{body}");
    let provided = advertised["provided"].as_array().expect("provided");
    assert!(
        provided.contains(&json!({
            "id": "host.http-routes",
            "version": "1.0.0",
            "owner": "dshr-host"
        })),
        "{body}"
    );
    assert!(
        provided
            .iter()
            .all(|capability| capability["id"] != "connection" && capability["id"] != "subagents"),
        "{body}"
    );

    let (status, preview) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({
            "url": index_url,
            "name": "no-engines",
            "version": "1.0.0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(
        preview["hostCapabilities"], body["hostCapabilities"],
        "{preview}"
    );
    assert_eq!(
        preview["dshrVersion"],
        env!("CARGO_PKG_VERSION"),
        "{preview}"
    );
}

#[tokio::test]
async fn declared_capability_block_preview_install_and_force_bypass() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(declared_capabilities_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let blocked_plugin = plugin_named(&body, "declared-blocked");
    let blocked_version = version_named(blocked_plugin, "1.0.0");
    let blocked = &blocked_version["compatibility"];
    assert_eq!(blocked["status"], "capability-blocked", "{body}");
    assert_eq!(blocked["blocking"], true, "{body}");
    assert_eq!(blocked["compatible"], false, "{body}");
    assert_eq!(blocked["advisory"], false, "{body}");
    assert_eq!(blocked["runtimeVersion"], "0.3.0-rc.4", "{body}");
    assert_eq!(blocked["apiProfiles"], json!(["0.3.0-rc.4"]), "{body}");
    assert_eq!(blocked["missing"], json!(["connection"]), "{body}");
    assert_eq!(blocked["owner"], "dshr-host", "{body}");
    assert!(
        blocked["reason"].as_str().is_some_and(
            |reason| reason.contains("connection") && reason.contains("does not advertise it")
        ),
        "{body}"
    );
    for absent in ["requirements", "matchedProfile", "exempted"] {
        assert!(blocked.get(absent).is_none(), "{absent}: {body}");
    }
    assert!(blocked_plugin["defaultVersion"].is_null(), "{body}");

    let mismatch_plugin = plugin_named(&body, "declared-mismatch");
    let mismatch = &version_named(mismatch_plugin, "1.0.0")["compatibility"];
    assert_eq!(mismatch["status"], "capability-blocked", "{body}");
    assert_eq!(mismatch["blocking"], true, "{body}");
    assert_eq!(mismatch["missing"], json!(["host.http-routes"]), "{body}");
    assert_eq!(mismatch["owner"], "dshr-host", "{body}");
    assert!(
        mismatch["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains(">=2.0.0") && reason.contains("1.0.0")),
        "{body}"
    );
    assert!(mismatch_plugin["defaultVersion"].is_null(), "{body}");

    let satisfied_plugin = plugin_named(&body, "declared-satisfied");
    for version in ["1.0.0", "1.1.0"] {
        let compatibility = &version_named(satisfied_plugin, version)["compatibility"];
        assert_eq!(
            compatibility["status"], "declared-compatible",
            "{version}: {body}"
        );
        assert_eq!(compatibility["blocking"], false, "{version}: {body}");
        assert_eq!(compatibility["compatible"], true, "{version}: {body}");
        assert!(compatibility.get("missing").is_none(), "{version}: {body}");
    }
    assert_eq!(satisfied_plugin["defaultVersion"], "1.1.0", "{body}");

    let advisory_plugin = plugin_named(&body, "declared-advisory");
    let advisory = &version_named(advisory_plugin, "1.0.0")["compatibility"];
    assert_eq!(advisory["status"], "advisory-mismatch", "{body}");
    assert_eq!(advisory["blocking"], false, "{body}");
    assert_eq!(advisory["advisory"], true, "{body}");
    assert_eq!(advisory_plugin["defaultVersion"], "1.0.0", "{body}");

    let unknown_plugin = plugin_named(&body, "declared-satisfied-unknown");
    let unknown = &version_named(unknown_plugin, "1.0.0")["compatibility"];
    assert_eq!(unknown["status"], "unknown", "{body}");
    assert!(unknown["compatible"].is_null(), "{body}");
    assert_eq!(unknown["blocking"], false, "{body}");
    assert_eq!(unknown["advisory"], true, "{body}");
    assert_eq!(unknown_plugin["defaultVersion"], "1.0.0", "{body}");

    // Preview stays 200 and carries the same computed compatibility verdict.
    let (status, preview) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({
            "url": index_url,
            "name": "declared-blocked",
            "version": "1.0.0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["compatibility"], *blocked, "{preview}");
    assert_eq!(preview["hostCapabilities"]["schema"], 1, "{preview}");

    // Without force the declared capability block refuses the install with
    // the existing 400 error shape and the generated reason.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "declared-blocked",
            "version": "1.0.0",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let error = body["error"].as_str().expect("error");
    assert!(error.contains("declared-blocked@1.0.0"), "{body}");
    assert!(error.contains("is not compatible with dshr"), "{body}");
    assert!(error.contains("connection"), "{body}");

    // force:true bypasses the capability block and reaches the installer. In
    // this integration test the installer child exits nonzero (as in the
    // existing force test), which proves the gate did not return 400.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "declared-blocked",
            "version": "1.0.0",
            "confirm": true,
            "force": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");

    // Advisory engines.dsh is not a capability block: an install without
    // force reaches the installer instead of returning 400.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "declared-advisory",
            "version": "1.0.0",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
}

#[tokio::test]
async fn malformed_capability_declaration_is_not_a_market_block() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(malformed_capabilities_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The format-1 index accepts the unknown `capabilities` field and does not
    // reject malformed/future declarations; they are simply not requirements.
    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let plugin = plugin_named(&body, "malformed-capabilities");
    assert_eq!(plugin["defaultVersion"], "2.0.0", "{body}");
    for version in ["1.0.0", "2.0.0"] {
        let compatibility = &version_named(plugin, version)["compatibility"];
        assert_eq!(compatibility["status"], "unknown", "{version}: {body}");
        assert!(compatibility["compatible"].is_null(), "{version}: {body}");
        assert_eq!(compatibility["blocking"], false, "{version}: {body}");
        assert_eq!(compatibility["advisory"], true, "{version}: {body}");
        assert!(compatibility.get("missing").is_none(), "{version}: {body}");
    }

    let (status, preview) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({
            "url": index_url,
            "name": "malformed-capabilities",
            "version": "2.0.0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["compatibility"]["status"], "unknown", "{preview}");
    assert!(
        preview["compatibility"]["compatible"].is_null(),
        "{preview}"
    );

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "malformed-capabilities",
            "version": "2.0.0",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
}

#[tokio::test]
async fn unknown_without_engines_is_not_compatible() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(capability_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let plugin = plugin_named(&body, "no-engines");
    let compatibility = &plugin["versions"][0]["compatibility"];
    assert_eq!(compatibility["status"], "unknown", "{body}");
    assert!(compatibility["compatible"].is_null(), "{body}");
    assert_eq!(compatibility["advisory"], true, "{body}");
    assert_eq!(compatibility["blocking"], false, "{body}");
    assert_eq!(compatibility["runtimeVersion"], "0.3.0-rc.4", "{body}");
    assert_eq!(plugin["defaultVersion"], "1.0.0", "{body}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": index_url, "name": "no-engines", "version": "1.0.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["compatibility"]["status"], "unknown", "{body}");
    assert!(body["compatibility"]["compatible"].is_null(), "{body}");
    assert_eq!(body["dshrVersion"], env!("CARGO_PKG_VERSION"), "{body}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "no-engines",
            "version": "1.0.0",
            "confirm": true
        })),
    )
    .await;
    assert_ne!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
}

#[tokio::test]
async fn official_block_is_capability_blocked_in_market() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let index_url = serve_index(capability_index());
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let plugin = plugin_named(&body, "@deepseek-ai/dsh-cua-bundle");
    let compatibility = &plugin["versions"][0]["compatibility"];
    assert_eq!(compatibility["status"], "capability-blocked", "{body}");
    assert_eq!(compatibility["blocking"], true, "{body}");
    assert_eq!(compatibility["compatible"], false, "{body}");
    assert_eq!(compatibility["advisory"], false, "{body}");
    assert!(
        compatibility["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("computer-use")),
        "{body}"
    );
    assert!(
        compatibility["missing"]
            .as_array()
            .is_some_and(|missing| missing.iter().any(|item| item == "native-computer-use")),
        "{body}"
    );
    assert_eq!(compatibility["owner"], "dshr-runtime", "{body}");
    assert!(plugin["defaultVersion"].is_null(), "{body}");

    // Preview is 200 (it used to be refused early with 400 for official blocks).
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({
            "url": index_url,
            "name": "@deepseek-ai/dsh-cua-bundle",
            "version": "1.0.0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["compatibility"]["status"], "capability-blocked",
        "{body}"
    );
    assert_eq!(body["compatibility"]["blocking"], true, "{body}");
    assert!(
        body["compatibility"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("computer-use")),
        "{body}"
    );
    assert!(
        body["compatibility"]["missing"]
            .as_array()
            .is_some_and(|missing| missing.iter().any(|item| item == "native-computer-use")),
        "{body}"
    );
    assert_eq!(body["compatibility"]["owner"], "dshr-runtime", "{body}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "@deepseek-ai/dsh-cua-bundle",
            "version": "1.0.0",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["error"]
            .as_str()
            .is_some_and(|error| error.contains("computer-use")),
        "{body}"
    );

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "@deepseek-ai/dsh-cua-bundle",
            "version": "1.0.0",
            "confirm": true,
            "force": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
}

#[tokio::test]
async fn serves_local_git_index_with_ref_and_path() {
    let Some((_repo_guard, release_url, head_url)) = create_git_index_repo() else {
        eprintln!("skipping local git index test: git is unavailable");
        return;
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [release_url, head_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let stored = body["indexes"].as_array().expect("indexes");
    assert_eq!(stored.len(), 2, "{body}");
    let release = stored[0].as_str().expect("release url").to_owned();
    let head = stored[1].as_str().expect("head url").to_owned();
    assert!(release.starts_with("git+file://"), "{release}");
    assert!(release.contains("ref=release"), "{release}");
    assert!(release.contains("path=market%2Findex.json"), "{release}");

    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["indexes"][0]["title"], "Release market");
    assert_eq!(body["indexes"][0]["plugin_count"], 1);
    assert!(body["indexes"][0]["error"].is_null(), "{body}");
    assert_eq!(body["indexes"][1]["title"], "Main market");
    assert_eq!(body["indexes"][1]["plugin_count"], 1);
    assert!(body["indexes"][1]["error"].is_null(), "{body}");

    let (status, body) = search(&app, &release, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["title"], "Release market");
    assert_eq!(body["plugins"][0]["defaultVersion"], "1.0.0");
    let (status, body) = search(&app, &head, &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["title"], "Main market");
    assert_eq!(body["plugins"][0]["defaultVersion"], "1.1.0");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": release, "name": "dsh-plugin-foo", "version": "1.0.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["version"], "1.0.0");
}

/// Serves a scripted sequence of HTTP responses on loopback and counts hits.
/// After the script is exhausted the last response repeats.
fn serve_scripted_index(responses: Vec<(u16, String)>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_thread = Arc::clone(&hits);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buffer = [0u8; 4096];
            let _ = stream.read(&mut buffer);
            let attempt = hits_thread.fetch_add(1, Ordering::SeqCst);
            let (status, body) = responses
                .get(attempt)
                .or_else(|| responses.last())
                .cloned()
                .unwrap_or((502, String::new()));
            let reason = match status {
                200 => "OK",
                502 => "Bad Gateway",
                _ => "Error",
            };
            let response = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    (format!("http://{address}/index.json"), hits)
}

#[tokio::test]
async fn transient_index_failure_is_not_sticky_and_retry_forces_a_fetch() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let (index_url, hits) =
        serve_scripted_index(vec![(502, "Bad Gateway".to_owned()), (200, sample_index())]);
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The first search hits the upstream and fails.
    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    // A duplicate inside the bounded negative window reuses the failure
    // without another upstream request (the log reports cache=hit).
    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    // The upstream is healthy again: Retry (refresh=true) bypasses the cached
    // failure immediately and returns the plugin list.
    let (status, body) = search(&app, &index_url, &[("refresh", "true")]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert_eq!(plugin_names(&body), vec!["dsh-plugin-foo", "@team/dsh-bar"]);
    assert_eq!(body["total"], 2);
    // The refreshed success is cached for the normal TTL.
    let (status, _) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hits.load(Ordering::SeqCst), 2);

    // Preview never acts on a cached failure: a search stores the short-lived
    // error, then preview fetches the now-healthy upstream again.
    let (hot_url, hot_hits) =
        serve_scripted_index(vec![(502, "Bad Gateway".to_owned()), (200, sample_index())]);
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [hot_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = search(&app, &hot_url, &[]).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(hot_hits.load(Ordering::SeqCst), 1);
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": hot_url, "name": "dsh-plugin-foo", "version": "1.1.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(hot_hits.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn index_listing_reports_the_error_and_refresh_recovers() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let (index_url, hits) =
        serve_scripted_index(vec![(502, "Bad Gateway".to_owned()), (200, sample_index())]);
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indexes"][0]["error"].is_string(), "{body}");
    assert!(body["indexes"][0]["message"].is_string(), "{body}");
    assert_eq!(body["indexes"][0]["plugin_count"], 0);
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // The UI Retry calls /indexes?refresh=true and bypasses the negative cache.
    let (status, body) = call(&app, "GET", "/v1/plugins/market/indexes?refresh=true", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indexes"][0]["error"].is_null(), "{body}");
    assert_eq!(body["indexes"][0]["title"], "Test market");
    assert_eq!(body["indexes"][0]["plugin_count"], 2);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn market_fetch_errors_are_localized() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "ui:\n  language: ru\nplugins:\n  allow_insecure_market_indexes: true\n",
    )
    .expect("config");
    let (index_url, _hits) = serve_scripted_index(vec![(502, "Bad Gateway".to_owned())]);
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = search(&app, &index_url, &[]).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert_eq!(
        body["error"],
        json!(format!("{index_url} answered HTTP 502"))
    );
    let message = body["message"].as_str().expect("localized message");
    assert!(message.contains("ответил HTTP 502"), "{message}");
    assert!(body["message_key"].is_string(), "{body}");
}

#[tokio::test]
async fn failed_install_returns_an_honest_error_with_output() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let (index_url, _hits) = serve_scripted_index(vec![(200, sample_index())]);
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/preview",
        Some(json!({"url": index_url, "name": "dsh-plugin-foo", "version": "1.1.0"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // In this integration test the server's `current_exe()` is the test
    // harness, not the dshr CLI, so the spawned installer exits nonzero.
    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "dsh-plugin-foo",
            "version": "1.1.0",
            "confirm": true
        })),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["ok"], false, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
    assert!(
        body["error"]
            .as_str()
            .expect("error")
            .contains("plugin install command failed"),
        "{body}"
    );
    assert!(
        body["message"]
            .as_str()
            .expect("message")
            .contains("dsh-plugin-foo 1.1.0"),
        "{body}"
    );
    assert!(
        body["message"].as_str().expect("message").contains("101"),
        "{body}"
    );
    assert!(body["output"].is_string(), "{body}");
}

/// I4 MarketInstall: an install without explicit confirmation is refused
/// before any installer runs (`InstallRequiresConfirm`). An advisory
/// engines.dsh mismatch is not refused: with confirmation it reaches the
/// installer (only a capability block refuses without `force`).
#[tokio::test]
async fn install_requires_confirmation_and_treats_incompatible_versions_as_advisory() {
    let dir = tempfile::tempdir().expect("tempdir");
    allow_insecure_indexes(dir.path());
    let (index_url, _hits) = serve_scripted_index(vec![(200, sorting_index())]);
    let app = router(state(dir.path()));
    let (status, body) = call(
        &app,
        "PUT",
        "/v1/plugins/market/indexes",
        Some(json!({"indexes": [index_url]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "alpha",
            "version": "1.0.0"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        body["error"]
            .as_str()
            .is_some_and(|error| error.contains("explicit confirmation")),
        "{body}"
    );

    let (status, body) = call(
        &app,
        "POST",
        "/v1/plugins/market/install",
        Some(json!({
            "url": index_url,
            "name": "incompatible",
            "version": "2.0.0",
            "confirm": true
        })),
    )
    .await;
    assert_ne!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body["code"], "market.install_failed", "{body}");
    assert!(
        !body["error"]
            .as_str()
            .is_some_and(|error| error.contains("requires DSH")),
        "{body}"
    );
}
