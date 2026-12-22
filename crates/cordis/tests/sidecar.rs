use dshr_cordis::{CordisPluginSpec, connect, sidecar_http};
use dshr_core::SessionId;
use dshr_tools::ToolCtx;
use serde_json::json;
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn loads_js_plugin_tools() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.tool({
      name: "echo",
      description: "Echo from Cordis",
      inputSchema: { type: "object", properties: { text: { type: "string" } } },
      handler: (args) => `cordis:${args.text}`,
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "demo".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tools = connection.tools;
    let echo = tools
        .iter()
        .find(|tool| tool.name() == "cordis__demo__echo")
        .expect("echo tool");
    assert!(echo.description().contains("Cordis"));

    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let outcome = echo
        .execute(&ctx, json!({"text": "hi"}))
        .await
        .expect("call");
    assert_eq!(outcome.content, "cordis:hi");
}

fn assert_required_arrays(schema: &serde_json::Value) {
    match schema {
        serde_json::Value::Object(object) => {
            if let Some(required) = object.get("required") {
                assert!(
                    required.is_array(),
                    "JSON Schema `required` must be an array: {schema}"
                );
            }
            for value in object.values() {
                assert_required_arrays(value);
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                assert_required_arrays(value);
            }
        }
        _ => {}
    }
}

#[tokio::test]
async fn dsh_define_tool_compiles_nested_required_flags() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
import { defineTool } from "@deepseek-ai/dsh-tools";
export default {
  apply(ctx) {
    ctx.tools.register(defineTool({
      name: "make_plan",
      description: "Nested schema",
      parameters: {
        plan: {
          type: "object",
          additionalProperties: false,
          required: true,
          properties: {
            members: {
              type: "array",
              required: true,
              items: {
                type: "object",
                additionalProperties: false,
                properties: { name: { type: "string", required: true } },
              },
            },
          },
        },
        note: { type: "string" },
      },
      execute: () => ({ text: "ok" }),
    }));
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "schema".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__schema__make_plan")
        .expect("tool");
    let schema = tool.schema();
    assert_required_arrays(&schema);
    assert_eq!(schema["required"], json!(["plan"]));
    assert_eq!(schema["properties"]["plan"]["required"], json!(["members"]));
    assert_eq!(
        schema["properties"]["plan"]["properties"]["members"]["items"]["required"],
        json!(["name"])
    );
}

#[tokio::test]
async fn cordis_service_shim_and_real_host_package_preference() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    // No @deepseek-ai/* package is installed: the compat shims provide the
    // Service base class (registering through ctx.reflect.provide) and the
    // 0.3.0-rc.1 brandNumber helper.
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
import { Service } from "@deepseek-ai/cordis";
import { brandNumber } from "@deepseek-ai/dsh-brand";
class DemoService extends Service {
  constructor(ctx) {
    super(ctx, "demoService");
    this.value = 42;
  }
  read() {
    return this.value;
  }
}
export default {
  apply(ctx) {
    new DemoService(ctx);
    ctx.tool({
      name: "service",
      description: "Service shim probe",
      inputSchema: { type: "object" },
      handler: () => `${ctx.get("demoService")?.read()}:${brandNumber(7)}`,
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "shim".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__shim__service")
        .expect("service tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let outcome = tool.execute(&ctx, json!({})).await.expect("call");
    assert_eq!(outcome.content, "42:7");

    // An installed host package wins over the shim: only the real package
    // exports realMarker.
    let dir = tempfile::tempdir().expect("tempdir");
    let package = dir
        .path()
        .join("node_modules")
        .join("@deepseek-ai")
        .join("dsh-brand");
    std::fs::create_dir_all(&package).expect("package dir");
    std::fs::write(
        package.join("package.json"),
        r#"{"name":"@deepseek-ai/dsh-brand","version":"0.0.0","type":"module","main":"index.js"}"#,
    )
    .expect("package");
    std::fs::write(
        package.join("index.js"),
        "export function realMarker() { return 'real'; }\nexport function brandString(value) { return value; }\n",
    )
    .expect("module");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
import { realMarker } from "@deepseek-ai/dsh-brand";
export default {
  apply(ctx) {
    ctx.tool({
      name: "marker",
      description: "Real host package probe",
      inputSchema: { type: "object" },
      handler: () => realMarker(),
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "real".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__real__marker")
        .expect("marker tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let outcome = tool.execute(&ctx, json!({})).await.expect("call");
    assert_eq!(outcome.content, "real");
}

#[tokio::test]
async fn read_grants_extend_the_workspace() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let outside = tempfile::tempdir().expect("outside");
    let file = outside.path().join("secret.txt");
    std::fs::write(&file, "secret").expect("secret");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.tool({
      name: "read",
      description: "Read via ctx.fs",
      inputSchema: { type: "object", properties: { path: { type: "string" } } },
      handler: async (args) => ctx.fs.readFile(args.path),
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "demo".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants {
                read: vec![outside.path().to_path_buf()],
                write: Vec::new(),
            },
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tools = connection.tools;
    let read = tools
        .iter()
        .find(|tool| tool.name() == "cordis__demo__read")
        .expect("read tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let outcome = read
        .execute(&ctx, json!({"path": file}))
        .await
        .expect("call");
    assert_eq!(outcome.content, "secret");
    assert!(!outcome.is_error);
}

/// The reference ctx surface real DSH plugins call: effects, provided services,
/// events, prompt sections, sandbox confining, tool registration with the host
/// `parameters`/`execute` shape, and schema-resolved plugin config.
#[tokio::test]
async fn exposes_the_reference_plugin_surface() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export const Config = Object.assign((value) => ({ ...value, resolved: true }));

export default {
  apply(ctx, config) {
    ctx.effect(() => () => {}, "demo.effect");
    ctx.on("demo:event", () => {});
    ctx.provide("demoService", { ping: () => "pong" });
    ctx.systemPrompt.section({ title: "demo" });
    const confined = ctx.sandbox.confine("/workspace/x");
    const viaGet = ctx.get("demoService").ping();
    ctx.tools.register({
      name: "host_shape",
      description: `config=${JSON.stringify(config)} confined=${confined} get=${viaGet}`,
      parameters: { type: "object", properties: {} },
      async execute() {
        return "ok";
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "surface".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__surface__host_shape")
        .expect("host-shaped tool registered through ctx.tools.register");
    let description = tool.description();
    assert!(description.contains("\"resolved\":true"), "{description}");
    assert!(
        description.contains("confined=/workspace/x"),
        "{description}"
    );
    assert!(description.contains("get=pong"), "{description}");
}

/// `subagents` is a provider registry in the sidecar (the agent tree lives in
/// the host); config forms are created lazily instead of returning `undefined`,
/// because real plugins read `.writable` without a null check.
#[tokio::test]
async fn exposes_subagent_registry_and_safe_config_forms() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const dispose = ctx.subagents.registerProvider({
      name: "probe",
      start: async () => ({ id: "child" }),
    });
    const providers = ctx.subagents.list().join(",");
    const found = ctx.subagents.getProvider("probe")?.name ?? "none";
    const missing = ctx.get("configForms").get("missing-form");
    ctx.tool({
      name: "probe",
      description: `providers=${providers} found=${found} writable=${missing.writable}`,
      handler: () => {
        dispose();
        return `after=${ctx.subagents.list().length}`;
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "subs".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__subs__probe")
        .expect("probe tool");
    let description = tool.description();
    assert!(description.contains("providers=probe"), "{description}");
    assert!(description.contains("found=probe"), "{description}");
    assert!(
        description.contains("writable=true"),
        "config forms are created lazily: {description}"
    );
}

/// Minimal HTTP stub serving `/v1/internal/agents` for the host bridge.
fn agents_stub(
    payload: serde_json::Value,
    token: &'static str,
) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    let body = payload.to_string();
    let handle = std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { continue };
            let mut buffer = [0u8; 2048];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]);
            let authorized = request
                .lines()
                .any(|line| line.eq_ignore_ascii_case(&format!("x-dshr-internal-token: {token}")));
            let (status, body) = if authorized && request.starts_with("GET /v1/internal/agents") {
                ("200 OK", body.as_str())
            } else {
                ("401 Unauthorized", "{}")
            };
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    (format!("http://{address}"), handle)
}

/// The `agents` service is hydrated from the host bridge: the sidecar polls
/// `/v1/internal/agents` and exposes the tree to plugins.
#[tokio::test]
async fn agents_service_is_bridged_from_the_host() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let (url, stub) = agents_stub(
        json!({
            "revision": 7,
            "agents": [
                {"id": "s1", "session_id": "s1", "root_id": "s1", "depth": 0,
                 "title": "root", "started_at": "2026-01-01T00:00:00Z"},
                {"id": "s1#sub1", "session_id": "s1", "parent_id": "s1", "root_id": "s1",
                 "depth": 1, "started_at": "2026-01-01T00:00:01Z"}
            ]
        }),
        "bridge-token",
    );
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/host.json"),
        json!({"url": url, "token": "bridge-token"}).to_string(),
    )
    .expect("host bridge");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.tool({
      name: "agents",
      description: "agents bridge",
      handler: () => {
        const agents = ctx.get("agents");
        return JSON.stringify({
          count: agents.list().length,
          roots: agents.roots().map((agent) => agent.id),
          rootOf: agents.rootOf("s1#sub1"),
          owned: agents.isOwnedBy("s1#sub1", "s1"),
          parentId: agents.get("s1#sub1")?.parentId,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "bridge".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    // The bridge poll runs every 2 s; give the first one time to land.
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;

    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__bridge__agents")
        .expect("agents tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let outcome = tool.execute(&ctx, json!({})).await.expect("call");
    let content = outcome.content;
    assert!(content.contains("\"count\":2"), "{content}");
    assert!(content.contains("\"roots\":[\"s1\"]"), "{content}");
    assert!(content.contains("\"rootOf\":\"s1\""), "{content}");
    assert!(content.contains("\"owned\":true"), "{content}");
    assert!(content.contains("\"parentId\":\"s1\""), "{content}");
    drop(stub);
}

/// Minimal HTTP stub serving the session snapshot and one delayed live SSE
/// frame, so the projection change feed can be observed deterministically.
fn session_bridge_stub(
    snapshot: serde_json::Value,
    live: serde_json::Value,
    token: &'static str,
) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("addr");
    let snapshot_body = snapshot.to_string();
    let live_body = json!({"type": "session", "session": live}).to_string();
    let handle = std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut stream) = stream else { continue };
            let mut buffer = [0u8; 4096];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]);
            let authorized = request
                .lines()
                .any(|line| line.eq_ignore_ascii_case(&format!("x-dshr-internal-token: {token}")));
            if authorized && request.starts_with("GET /v1/internal/session-events") {
                let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.flush();
                std::thread::sleep(Duration::from_millis(800));
                let _ =
                    stream.write_all(format!("event: session\ndata: {live_body}\n\n").as_bytes());
                let _ = stream.flush();
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
            let (status, body) =
                if authorized && request.starts_with("GET /v1/internal/session-snapshot") {
                    ("200 OK", snapshot_body.as_str())
                } else {
                    ("401 Unauthorized", "{}")
                };
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    (format!("http://{address}"), handle)
}

fn decode_chunked_body(body: &str) -> String {
    let mut output = String::new();
    let mut rest = body;
    while let Some((size, after)) = rest.split_once("\r\n") {
        let Ok(size) = usize::from_str_radix(size.trim(), 16) else {
            break;
        };
        if size == 0 || after.len() < size + 2 {
            break;
        }
        output.push_str(&after[..size]);
        rest = &after[size + 2..];
    }
    output
}

/// C6.x: sessions/sessionProjections serve reference-shaped snapshots with
/// turnOutline, thread lineage, summary keys, and live change listeners.
#[tokio::test]
async fn session_projections_expose_turn_outline_threads_and_change_feeds() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let parent = json!({
        "id": "ses_parent",
        "title": "Parent",
        "created_at": "2026-01-01T00:00:00Z",
        "cwd": "/tmp/project",
        "model": "deepseek-flash",
        "turns": 1,
        "llm_ms": 0,
        "usage_events": [],
        "turn_outline": [{"turn": 1, "seq": 2, "prompt": "old", "response": ""}],
        "events": [
            {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a"},
            {"seq": 2, "type": "user/message", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a", "preview": "old", "source": {"kind": "user"}},
            {"seq": 5, "type": "turn/end", "at": "2026-01-01T00:00:02Z", "turn": 1, "turn_id": "turn_a", "reason": "completed"}
        ],
        "last_seq": 5,
        "parent_session": null,
        "origin": null,
        "delegation_depth": null,
        "root_session": "ses_parent"
    });
    let child = json!({
        "id": "ses_child",
        "title": "Child",
        "created_at": "2026-01-01T00:00:01Z",
        "cwd": "/tmp/project",
        "model": "deepseek-flash",
        "turns": 0,
        "llm_ms": 0,
        "usage_events": [],
        "turn_outline": [],
        "events": [],
        "last_seq": 1,
        "parent_session": "ses_parent",
        "origin": "subagent",
        "delegation_depth": 1,
        "root_session": "ses_parent"
    });
    let mut live_parent = parent.clone();
    live_parent["turns"] = json!(2);
    live_parent["llm_ms"] = json!(5);
    live_parent["usage_events"] = json!([{
        "seq": 6, "at": "2026-01-01T00:00:03Z", "turn": "turn_a",
        "input_tokens": 10, "output_tokens": 2,
        "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0,
        "latency_ms": 5
    }]);
    live_parent["turn_outline"] = json!([
        {"turn": 1, "seq": 2, "prompt": "old", "response": "first answer"},
        {"turn": 2, "seq": 6, "prompt": "new", "response": ""}
    ]);
    live_parent["last_seq"] = json!(9);
    live_parent["events"] = json!([
        {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a"},
        {"seq": 2, "type": "user/message", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a", "preview": "old", "source": {"kind": "user"}},
        {"seq": 5, "type": "turn/end", "at": "2026-01-01T00:00:02Z", "turn": 1, "turn_id": "turn_a", "reason": "completed"},
        {"seq": 6, "type": "turn/start", "at": "2026-01-01T00:00:03Z", "turn": 2, "turn_id": "turn_b"},
        {"seq": 7, "type": "user/message", "at": "2026-01-01T00:00:03Z", "turn": 2, "turn_id": "turn_b", "preview": "new", "source": {"kind": "user"}},
        {"seq": 8, "type": "assistant/message", "at": "2026-01-01T00:00:04Z", "turn": 2, "turn_id": "turn_b", "preview": "new answer", "usage": {"input_tokens": 10, "output_tokens": 2, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}, "latency_ms": 5},
        {"seq": 9, "type": "turn/end", "at": "2026-01-01T00:00:05Z", "turn": 2, "turn_id": "turn_b", "reason": "completed"}
    ]);
    let (url, stub) = session_bridge_stub(
        json!({"sessions": [parent, child]}),
        live_parent,
        "bridge-token",
    );
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/host.json"),
        json!({"url": url, "token": "bridge-token"}).to_string(),
    )
    .expect("host bridge");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const projections = ctx.get("sessionProjections");
    const changes = [];
    const events = [];
    const order = [];
    const dispose = projections.onChanged((session, key, value, seq) => {
      const inside = projections.snapshot(session, [key]);
      order.push({ key, seq, stage: "changed" });
      changes.push({ id: session.id, key, value, seq, inside: inside.values[key] });
    });
    projections.onEventChanged((session, entries, seq) => {
      order.push({ key: entries.map((entry) => entry.key).join(","), seq, stage: "event" });
      events.push({ id: session.id, seq, keys: entries.map((entry) => entry.key) });
    });
    ctx.tool({
      name: "projection_probe",
      description: "session projection forms",
      handler: () => {
        const sessions = ctx.get("sessions");
        const parent = sessions.get("ses_parent");
        const child = sessions.get("ses_child");
        const all = projections.getProjections(parent);
        const outlineOnly = projections.getProjections(parent, ["turnOutline"]);
        const viaId = projections.getProjections("ses_parent");
        const missing = projections.snapshot({ id: "ses_missing" });
        return JSON.stringify({
          ids: sessions.list().map((session) => session.id).sort(),
          asOfSeq: all.asOfSeq,
          outline: all.values.turnOutline,
          stats: all.values.sessionStats,
          usage: all.values.tokenUsage,
          metaKeys: Object.keys(all.meta).sort(),
          summaryKeys: [...projections.summaryKeys()].sort(),
          outlineOnlyKeys: Object.keys(outlineOnly.values),
          viaIdSeq: viaId.asOfSeq,
          missingSeq: missing.asOfSeq,
          parentThread: parent.thread,
          childThread: child.thread,
          childHeader: {
            parentSession: child.header.parentSession,
            origin: child.header.origin,
            delegationDepth: child.header.delegationDepth,
          },
          disposable: typeof dispose,
          changes,
          events,
          order,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "projections".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__projections__projection_probe")
        .expect("projection tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 20_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["ids"], json!(["ses_child", "ses_parent"]), "{value}");
    assert_eq!(value["asOfSeq"], json!(9), "{value}");
    assert_eq!(
        value["outline"].as_array().map(Vec::len),
        Some(2),
        "{value}"
    );
    assert_eq!(value["outline"][1]["prompt"], json!("new"), "{value}");
    assert_eq!(value["stats"]["turns"], json!(2), "{value}");
    assert_eq!(value["usage"]["outputTokens"], json!(2), "{value}");
    assert_eq!(
        value["metaKeys"],
        json!(["sessionStats", "tokenUsage", "turnOutline"]),
        "{value}"
    );
    assert_eq!(
        value["summaryKeys"],
        json!(["sessionStats", "tokenUsage"]),
        "{value}"
    );
    assert_eq!(value["outlineOnlyKeys"], json!(["turnOutline"]), "{value}");
    assert_eq!(value["viaIdSeq"], json!(9), "{value}");
    assert_eq!(value["missingSeq"], json!(-1), "{value}");
    assert_eq!(
        value["parentThread"]["children"],
        json!(["ses_child"]),
        "{value}"
    );
    assert_eq!(
        value["parentThread"]["rootSession"],
        json!("ses_parent"),
        "{value}"
    );
    assert_eq!(
        value["childThread"]["parentSession"],
        json!("ses_parent"),
        "{value}"
    );
    assert_eq!(value["childThread"]["origin"], json!("subagent"), "{value}");
    assert_eq!(value["childThread"]["delegationDepth"], json!(1), "{value}");
    assert_eq!(
        value["childHeader"],
        json!({"parentSession": "ses_parent", "origin": "subagent", "delegationDepth": 1}),
        "{value}"
    );
    assert_eq!(value["disposable"], json!("function"), "{value}");
    let changes = value["changes"].as_array().expect("changes");
    assert!(
        changes.iter().any(|change| {
            change["id"] == "ses_parent" && change["key"] == "turnOutline" && change["seq"] == 9
        }),
        "{value}"
    );
    let synchronous = changes
        .iter()
        .find(|change| {
            change["id"] == "ses_parent" && change["key"] == "turnOutline" && change["seq"] == 9
        })
        .expect("synchronous change");
    assert_eq!(
        synchronous["inside"], synchronous["value"],
        "a snapshot read inside onChanged already sees the new value: {value}"
    );
    let order = value["order"].as_array().expect("order");
    let changed_position = order
        .iter()
        .position(|entry| {
            entry["seq"] == 9 && entry["stage"] == "changed" && entry["key"] == "turnOutline"
        })
        .expect("onChanged order");
    let event_position = order
        .iter()
        .position(|entry| entry["seq"] == 9 && entry["stage"] == "event")
        .expect("onEventChanged order");
    assert!(
        changed_position < event_position,
        "onChanged fires before onEventChanged for the same event: {value}"
    );
    let events = value["events"].as_array().expect("events");
    assert!(
        events.iter().any(|event| {
            event["id"] == "ses_parent"
                && event["seq"] == 9
                && event["keys"]
                    .as_array()
                    .is_some_and(|keys| keys.contains(&json!("turnOutline")))
        }),
        "{value}"
    );
    drop(stub);
}

/// Real conformance fixture `@kt11/dsh-deepseek-balance` keeps consuming
/// `sessionProjections.snapshot(session)` and its `/dsh-usage/sessions` route
/// over the sidecar loopback server.
#[tokio::test]
async fn real_deepseek_balance_usage_route_reads_session_projections() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let snapshot = json!({
        "sessions": [{
            "id": "ses_parent",
            "title": "Parent",
            "created_at": "2026-01-01T00:00:00Z",
            "cwd": "/tmp/project",
            "model": "deepseek-flash",
            "turns": 1,
            "llm_ms": 5,
            "usage_events": [{
                "seq": 6, "at": "2026-01-01T00:00:03Z", "turn": "turn_a",
                "input_tokens": 100, "output_tokens": 20,
                "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0,
                "latency_ms": 5
            }],
            "turn_outline": [{"turn": 1, "seq": 2, "prompt": "hello", "response": "done"}],
            "events": [
                {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a"},
                {"seq": 2, "type": "user/message", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a", "preview": "hello", "source": {"kind": "user"}},
                {"seq": 4, "type": "assistant/message", "at": "2026-01-01T00:00:02Z", "turn": 1, "turn_id": "turn_a", "preview": "done", "usage": {"input_tokens": 100, "output_tokens": 20, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}, "latency_ms": 5},
                {"seq": 5, "type": "turn/end", "at": "2026-01-01T00:00:03Z", "turn": 1, "turn_id": "turn_a", "reason": "completed"},
                {"seq": 6, "type": "plugin:dshr/snapshot", "at": "2026-01-01T00:00:03Z"}
            ],
            "last_seq": 6,
            "parent_session": null,
            "origin": null,
            "delegation_depth": null,
            "root_session": "ses_parent"
        }]
    });
    let live = snapshot["sessions"][0].clone();
    let (url, stub) = session_bridge_stub(snapshot, live, "bridge-token");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/host.json"),
        json!({"url": url, "token": "bridge-token"}).to_string(),
    )
    .expect("host bridge");
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/deepseek-balance");
    let connection = connect(
        CordisPluginSpec {
            name: "balance".into(),
            entry: fixture.join("dsh/index.js"),
            root: fixture,
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
    let http = sidecar_http(&connection).await.expect("sidecar routes");
    assert!(
        http.routes
            .iter()
            .any(|route| route.path == "/dsh-usage/sessions"),
        "{:?}",
        http.routes
    );

    use std::io::{Read, Write};
    let mut stream =
        std::net::TcpStream::connect(("127.0.0.1", http.port)).expect("connect sidecar");
    let request = format!(
        "GET /dsh-usage/sessions?tz=UTC HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nx-dshr-sidecar-token: {}\r\nConnection: close\r\n\r\n",
        http.port, http.token
    );
    stream.write_all(request.as_bytes()).expect("write");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read");
    let (head, body) = response.split_once("\r\n\r\n").expect("http response");
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    let body = if head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        decode_chunked_body(body)
    } else {
        body.to_owned()
    };
    let value: serde_json::Value = serde_json::from_str(&body).expect("json");
    assert_eq!(value["ok"], json!(true), "{value}");
    assert_eq!(
        value["sessions"].as_array().map(Vec::len),
        Some(1),
        "{value}"
    );
    assert_eq!(
        value["sessions"][0]["sessionId"],
        json!("ses_parent"),
        "{value}"
    );
    assert_eq!(value["sessions"][0]["steps"], json!(1), "{value}");
    assert_eq!(value["sessions"][0]["turns"], json!(1), "{value}");
    assert_eq!(value["sessions"][0]["llmMs"], json!(5), "{value}");
    drop(stub);
}

/// The `settings` service resolves schema defaults over a composition base and
/// a persisted user layer, notifies watchers and reports revisions.
#[tokio::test]
async fn settings_service_resolves_and_persists() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const settings = ctx.get("settings");
    const scope = settings.register(
      "probe-settings",
      (value) => ({ mode: "auto", size: 5, ...value }),
      { base: { size: 9 }, applies: "live" },
    );
    ctx.tool({
      name: "settings_probe",
      description: "settings",
      handler: async () => {
        const before = scope.get();
        let seen = null;
        const dispose = scope.watch((next) => { seen = next; });
        await scope.update({ mode: "manual" });
        dispose();
        const after = scope.get();
        const described = settings
          .describe()
          .map((item) => ({ ns: item.ns, revision: item.revision, applies: item.applies }));
        return JSON.stringify({
          before,
          after,
          seen,
          described,
          writable: settings.writable === true,
          configured: typeof settings.configure === "function",
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "settings".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__settings__settings_probe")
        .expect("settings tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["before"]["mode"], json!("auto"));
    assert_eq!(value["before"]["size"], json!(9));
    assert_eq!(value["after"]["mode"], json!("manual"));
    assert_eq!(value["after"]["size"], json!(9));
    assert_eq!(value["seen"]["mode"], json!("manual"));
    assert_eq!(value["described"][0]["ns"], json!("probe-settings"));
    assert_eq!(value["described"][0]["applies"], json!("live"));
    assert_eq!(value["writable"], json!(true));
    assert_eq!(value["configured"], json!(true));

    let stored =
        std::fs::read_to_string(dir.path().join("cordis/settings.json")).expect("settings");
    assert!(stored.contains("probe-settings"), "{stored}");
    assert!(stored.contains("manual"), "{stored}");
}

/// The `__dshr_settings` control tool is the host-side surface of a plugin's
/// settings namespace (C5.6b): `list` returns the descriptor a generated page
/// renders, `update` applies a revision-fenced patch, and a stale revision is
/// reported instead of silently overwriting the newer value.
#[tokio::test]
async fn settings_control_tool_lists_and_updates() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
const Config = Object.assign(
  (value = {}) => ({ mode: "auto", retries: 2, ...value }),
  {
    type: "object",
    dict: { mode: { type: "string" }, retries: { type: "number" } },
    toJSON: () => ({
      type: "object",
      properties: { mode: { type: "string" }, retries: { type: "number" } },
    }),
  },
);

export default {
  apply(ctx) {
    ctx.get("settings").register("probe-settings", Config, {
      base: { retries: 4 },
      applies: "live",
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "settings-tool".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");

    let listed = connection
        .backend
        .call_tool("__dshr_settings", json!({"action": "list"}))
        .await
        .expect("list");
    assert!(!listed.is_error, "{}", listed.content);
    let listed: serde_json::Value = serde_json::from_str(&listed.content).expect("json");
    let namespace = &listed["namespaces"][0];
    assert_eq!(namespace["ns"], json!("probe-settings"));
    assert_eq!(namespace["value"]["mode"], json!("auto"));
    assert_eq!(namespace["value"]["retries"], json!(4));
    assert_eq!(namespace["revision"], json!(0));
    assert_eq!(namespace["applies"], json!("live"));
    assert_eq!(
        namespace["schema"]["properties"]["mode"]["type"],
        json!("string")
    );

    let updated = connection
        .backend
        .call_tool(
            "__dshr_settings",
            json!({
                "action": "update",
                "ns": "probe-settings",
                "patch": {"mode": "manual"},
                "expectedRevision": 0,
            }),
        )
        .await
        .expect("update");
    assert!(!updated.is_error, "{}", updated.content);
    let updated: serde_json::Value = serde_json::from_str(&updated.content).expect("json");
    assert_eq!(updated["namespace"]["value"]["mode"], json!("manual"));
    assert_eq!(updated["namespace"]["revision"], json!(1));

    // A stale page must not clobber a value another surface just wrote.
    let stale = connection
        .backend
        .call_tool(
            "__dshr_settings",
            json!({
                "action": "update",
                "ns": "probe-settings",
                "patch": {"mode": "other"},
                "expectedRevision": 0,
            }),
        )
        .await
        .expect("stale");
    let stale: serde_json::Value = serde_json::from_str(&stale.content).expect("json");
    assert_eq!(stale["code"], json!("revision"));
    assert_eq!(stale["revision"], json!(1));

    let stored =
        std::fs::read_to_string(dir.path().join("cordis/settings.json")).expect("settings");
    assert!(stored.contains("\"mode\": \"manual\""), "{stored}");
}

/// A file plugin that lives in a subdirectory takes its `Config` namespace
/// from its own package name, not from the workspace root that contains it
/// (C5.6c).
#[tokio::test]
async fn subdirectory_plugin_takes_its_package_name() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let package = dir.path().join("nested");
    std::fs::create_dir_all(&package).expect("package dir");
    std::fs::write(package.join("package.json"), r#"{"name":"subdir-demo"}"#).expect("manifest");
    std::fs::write(
        package.join("plugin.mjs"),
        r#"
export const Config = Object.assign(
  (value = {}) => ({ level: "info", ...value }),
  { toJSON: () => ({ type: "object", properties: { level: { type: "string" } } }) },
);

export default { apply(ctx) {} };
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "nested".into(),
            entry: "nested/plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");

    let listed = connection
        .backend
        .call_tool("__dshr_settings", json!({"action": "list"}))
        .await
        .expect("list");
    assert!(!listed.is_error, "{}", listed.content);
    let listed: serde_json::Value = serde_json::from_str(&listed.content).expect("json");
    assert_eq!(listed["namespaces"][0]["ns"], json!("subdir-demo"));
}

/// Plugin commands are exposed to the host as `cmd__<plugin>__<name>` tools and
/// run through the sidecar command registry.
#[tokio::test]
async fn plugin_commands_become_tools() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.commands.register({
      name: "hello",
      description: "Say hello",
      input: { hint: "<name>" },
      handler: (invocation) => `hello:${invocation.args}:${invocation.agent?.sessionId ?? "none"}`,
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "cmds".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cmd__cmds__hello")
        .expect("command tool");
    assert!(tool.description().contains("Say hello"));

    let session = SessionId::new();
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: session.clone(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let outcome = tool
        .execute(&ctx, json!({"args": "world"}))
        .await
        .expect("call");
    assert_eq!(outcome.content, format!("hello:world:{}", session.as_str()));
}

/// Plugins that log with `console.log` must not corrupt the JSON-RPC channel.
#[tokio::test]
async fn plugin_stdout_logging_does_not_break_mcp() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
console.log("[plugin] loading");
export default {
  apply(ctx) {
    console.log("[plugin] applying");
    ctx.tool({ name: "quiet", description: "still works", handler: () => "ok" });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "noisy".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect despite console.log");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__noisy__quiet")
        .expect("tool registered");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    assert_eq!(
        tool.execute(&ctx, json!({})).await.expect("call").content,
        "ok"
    );
}

/// Compatibility services answer honestly instead of leaving plugins with
/// `undefined` (empty lists, fail-closed approval, ready loader).
#[tokio::test]
async fn compatibility_services_answer_honestly() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.tool({
      name: "services",
      description: "compat services",
      handler: async () => {
        const loader = ctx.get("loader");
        await loader.await();
        const approval = await ctx.get("approval").request({ tool: "bash" });
        return JSON.stringify({
          loader: loader.loaded === true,
          profile: ctx.get("profileContext").profile,
          workspaces: ctx.get("workspaceRegistry").list().length,
          presets: ctx.get("agentPresets").list(),
          credentials: await ctx.get("credentials").list(),
          jobs: ctx.get("jobs").list(),
          search: await ctx.get("sessionQuery").search("x"),
          packages: ctx.get("pluginPackages").list(),
          approved: approval.approved,
          decision: approval.decision,
          defaultModel: ctx.get("agentDefaultModel").model,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "compat".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__compat__services")
        .expect("services tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["loader"], json!(true));
    assert_eq!(value["workspaces"], json!(1));
    assert_eq!(value["presets"], json!([]));
    assert_eq!(value["credentials"], json!([]));
    assert_eq!(value["jobs"], json!([]));
    assert_eq!(value["search"], json!([]));
    assert_eq!(value["packages"], json!([]));
    assert_eq!(value["approved"], json!(false));
    assert_eq!(value["decision"], json!("deny"));
    assert_eq!(value["defaultModel"], json!(null));
}

/// Capability contract v1 handshake: the sidecar exposes a read-only
/// `hostCapabilities` service. Without a host bridge it honestly advertises an
/// empty provided set instead of throwing or claiming capabilities.
#[tokio::test]
async fn sidecar_exposes_host_capabilities_service() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    let injectedCount = 0;
    let injectedShape = null;
    ctx.inject(["hostCapabilities"], (injectedCtx) => {
      injectedCount += 1;
      injectedShape = injectedCtx.get("hostCapabilities").snapshot();
    });
    ctx.tool({
      name: "capabilities",
      description: "host capabilities handshake",
      handler: () => {
        const service = ctx.get("hostCapabilities");
        return JSON.stringify({
          viaGet: service.snapshot(),
          injectedCount,
          injectedShape,
          sameProperty: ctx.hostCapabilities === service,
          unsupported: "hostCapabilities" in ctx.dshr.unsupportedServices,
          hasUpdate: "update" in service,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "capabilities".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__capabilities__capabilities")
        .expect("capabilities tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(
        value["viaGet"],
        json!({"schema": 1, "host": "dshr", "provided": []}),
        "{value}"
    );
    assert_eq!(value["injectedCount"], json!(1), "{value}");
    assert_eq!(value["injectedShape"], value["viaGet"], "{value}");
    assert_eq!(value["sameProperty"], json!(true), "{value}");
    assert_eq!(value["unsupported"], json!(false), "{value}");
    assert_eq!(value["hasUpdate"], json!(false), "{value}");
}

/// A plugin registers a skill provider; the host reads candidates through the
/// `__dshr_skills` control tool and loads one body on demand (ADR-050).
#[tokio::test]
async fn plugin_skill_providers_are_exposed() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.skills.registerProvider(() => ({
      name: "demo",
      async list() {
        return [{ id: "repo:docs", name: "repo:docs", description: "Docs from a repo" }];
      },
      async get(candidate) {
        return { body: `# ${candidate.id}\n\nfrom the plugin` };
      },
    }));
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "skills-demo".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");

    let listed = connection
        .backend
        .call_tool("__dshr_skills", json!({"action": "list"}))
        .await
        .expect("list");
    assert!(!listed.is_error, "{}", listed.content);
    let value: serde_json::Value = serde_json::from_str(&listed.content).expect("json");
    let skill = &value["skills"][0];
    assert_eq!(skill["name"], "repo:docs");
    assert_eq!(skill["description"], "Docs from a repo");
    assert_eq!(skill["index"], 0);

    let loaded = connection
        .backend
        .call_tool(
            "__dshr_skills",
            json!({"action": "get", "index": 0, "candidate": skill["candidate"]}),
        )
        .await
        .expect("get");
    assert!(!loaded.is_error, "{}", loaded.content);
    let body: serde_json::Value = serde_json::from_str(&loaded.content).expect("json");
    assert_eq!(body["body"], "# repo:docs\n\nfrom the plugin");

    // An unknown provider index is an error, not a panic.
    let missing = connection
        .backend
        .call_tool("__dshr_skills", json!({"action": "get", "index": 7}))
        .await
        .expect("missing");
    let missing: serde_json::Value = serde_json::from_str(&missing.content).expect("json");
    assert_eq!(missing["error"], "unknown skill provider");
}

/// The plugin's exported `Config` schema becomes a settings namespace: the user
/// layer reaches `apply`, `configure({auto:false})` flips the page policy, and a
/// second `configure` on the same instance is refused (C5.6a).
#[tokio::test]
async fn plugin_config_is_a_settings_namespace() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/settings.json"),
        r#"{"settings-demo": {"level": "debug"}}"#,
    )
    .expect("settings document");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name": "settings-demo"}"#,
    )
    .expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export const Config = Object.assign(
  (value = {}) => ({ level: "info", retries: 2, ...value }),
  { toJSON: () => ({ type: "object", properties: { level: { type: "string" } } }) },
);

export default {
  apply(ctx, config) {
    ctx.settings.configure({ auto: false });
    let second = "";
    try {
      ctx.settings.configure({ auto: true });
    } catch (error) {
      second = String(error && error.message ? error.message : error);
    }
    ctx.tool({
      name: "config_probe",
      description: "config",
      handler: async () =>
        JSON.stringify({
          config,
          second,
          described: ctx.settings.describe().map((item) => ({
            ns: item.ns,
            autoGenerate: item.autoGenerate,
            value: item.value,
          })),
        }),
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "settings-config".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__settings-config__config_probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");

    // The user layer wins over the schema default, and defaults still fill gaps.
    assert_eq!(value["config"]["level"], json!("debug"), "{value}");
    assert_eq!(value["config"]["retries"], json!(2), "{value}");
    // The namespace is the package name and the plugin owns its page.
    assert_eq!(
        value["described"][0]["ns"],
        json!("settings-demo"),
        "{value}"
    );
    assert_eq!(
        value["described"][0]["autoGenerate"],
        json!(false),
        "{value}"
    );
    assert_eq!(
        value["described"][0]["value"]["level"],
        json!("debug"),
        "{value}"
    );
    // One policy per plugin instance, like the reference.
    assert!(
        value["second"]
            .as_str()
            .unwrap_or_default()
            .contains("already configured"),
        "{value}"
    );
}

/// Config-form mutations adopt an external writer's document and honor its
/// revision; a held `<file>.lock` (the server relay uses the same sentinel)
/// makes the sidecar fail instead of racing it (C5.6b fix).
#[tokio::test]
async fn config_forms_adopt_external_writes_and_share_the_lock() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let forms = dir.path().join("cordis/config-forms");
    std::fs::create_dir_all(&forms).expect("forms dir");
    let document = forms.join("%40scope%2Fforms.json");
    std::fs::write(&document, r#"{"value":{"external":"kept"},"revision":7}"#)
        .expect("external document");
    std::fs::write(dir.path().join("package.json"), r#"{"name": "forms-demo"}"#).expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    ctx.tool({
      name: "form_mutate",
      description: "mutate a config form",
      inputSchema: { type: "object" },
      handler: async (args) => {
        const form = ctx.get("configForms").get(args.entry);
        const ok = await form.mutate(args.ops, args.expected);
        return JSON.stringify({ ok, snapshot: form.getSnapshot() });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let mut env = std::collections::BTreeMap::new();
    env.insert("DSHR_CONFIG_FORM_LOCK_MS".to_owned(), "50".to_owned());
    let connection = connect(
        CordisPluginSpec {
            name: "forms".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env,
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__forms__form_mutate")
        .expect("mutate tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let ops = json!([{"op": "set", "path": ["level"], "value": "debug"}]);

    // The on-disk revision (7) wins over the caller's stale expectation (3).
    let stale = tool
        .execute(
            &ctx,
            json!({"entry": "@scope/forms", "ops": ops, "expected": 3}),
        )
        .await
        .expect("stale")
        .content;
    let stale: serde_json::Value = serde_json::from_str(&stale).expect("json");
    assert_eq!(stale["ok"], json!(false), "{stale}");

    // A fresh expectation keeps the external value and bumps the revision.
    let applied = tool
        .execute(
            &ctx,
            json!({"entry": "@scope/forms", "ops": ops, "expected": 7}),
        )
        .await
        .expect("applied")
        .content;
    let applied: serde_json::Value = serde_json::from_str(&applied).expect("json");
    assert_eq!(applied["ok"], json!(true), "{applied}");
    assert_eq!(applied["snapshot"]["revision"], json!(8));
    assert_eq!(applied["snapshot"]["value"]["external"], json!("kept"));
    assert_eq!(applied["snapshot"]["value"]["level"], json!("debug"));
    let stored = std::fs::read_to_string(&document).expect("stored");
    assert!(stored.contains("\"revision\": 8"), "{stored}");

    // The server relay holds the same `<file>.lock`; a held sentinel wins.
    let lock = document.with_extension("json.lock");
    std::fs::write(&lock, "server").expect("lock");
    // Generous test deadline (the plugin's own lock wait is 50 ms): a cold
    // sidecar round trip must not be mistaken for a hung lock path.
    let busy = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        tool.execute(
            &ctx,
            json!({"entry": "@scope/forms", "ops": ops, "expected": 8}),
        ),
    )
    .await
    .expect("lock timeout is bounded")
    .expect("busy")
    .content;
    let busy: serde_json::Value = serde_json::from_str(&busy).expect("json");
    assert_eq!(busy["ok"], json!(false), "{busy}");
    std::fs::remove_file(&lock).expect("release");
}

/// A legacy `settings.yaml` is imported before the sidecar boots: the plugin's
/// `Config` sees the YAML user layer, and the source is moved aside so the JSON
/// document becomes authoritative (C5.6d).
#[tokio::test]
async fn legacy_settings_yaml_reaches_the_plugin() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/settings.yaml"),
        "legacy-settings-demo:\n  level: debug\n",
    )
    .expect("settings.yaml");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name": "legacy-settings-demo"}"#,
    )
    .expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export const Config = Object.assign(
  (value = {}) => ({ level: "info", ...value }),
  { toJSON: () => ({ type: "object", properties: { level: { type: "string" } } }) },
);

export default {
  apply(ctx, config) {
    ctx.tool({
      name: "config_probe",
      description: "config",
      handler: async () => JSON.stringify({ config }),
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "legacy".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__legacy__config_probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["config"]["level"], json!("debug"), "{value}");

    let stored =
        std::fs::read_to_string(dir.path().join("cordis/settings.json")).expect("settings.json");
    assert!(stored.contains("\"level\": \"debug\""), "{stored}");
    assert!(dir.path().join("cordis/settings.yaml.imported").exists());
    assert!(!dir.path().join("cordis/settings.yaml").exists());
}

/// `role('secret')` fields are stripped from a descriptor and reported as
/// positions with their set/unset state (C5.6b, port of the reference redact).
#[tokio::test]
async fn settings_descriptors_redact_secret_fields() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
// A schemastery-shaped node: callable with defaults, with `type`/`dict`/`meta`
// on the function, exactly like a real `Config` schema.
const Config = Object.assign(
  (value = {}) => ({ api_key: "", region: "eu", ...value }),
  {
    type: "object",
    dict: {
      api_key: { meta: { role: "secret" } },
      region: { type: "string" },
    },
    toJSON: () => ({ type: "object", properties: { region: { type: "string" } } }),
  },
);

export { Config };

export default {
  apply(ctx) {
    ctx.tool({
      name: "describe",
      description: "settings",
      inputSchema: { type: "object" },
      handler: async () =>
        JSON.stringify(
          ctx.settings.describe().map((item) => ({
            ns: item.ns,
            value: item.value,
            secrets: item.secrets,
            user: item.user,
          })),
        ),
    });
  },
};
"#,
    )
    .expect("plugin");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/settings.json"),
        r#"{"redact-demo": {"api_key": "sk-live-should-not-leak", "region": "us"}}"#,
    )
    .expect("settings document");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name": "redact-demo"}"#,
    )
    .expect("manifest");

    let connection = connect(
        CordisPluginSpec {
            name: "redact".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__redact__describe")
        .expect("describe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    assert!(
        !content.contains("sk-live-should-not-leak"),
        "the secret must not reach the descriptor: {content}"
    );
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    let descriptor = &value[0];
    assert_eq!(descriptor["ns"], json!("redact-demo"));
    assert_eq!(descriptor["value"]["region"], json!("us"));
    assert!(descriptor["value"].get("api_key").is_none(), "{descriptor}");
    assert_eq!(descriptor["secrets"][0]["path"], json!(["api_key"]));
    assert_eq!(descriptor["secrets"][0]["set"], json!(true));
    // The raw user section is redacted as well.
    assert!(descriptor["user"].get("api_key").is_none(), "{descriptor}");
}

/// HS-1/HS-2 conformance probe: sandboxPolicy, spillStore, configEditor and the
/// explicit unsupported client-service table are visible without TypeErrors.
#[tokio::test]
async fn host_services_probe_matches_reference_contracts() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
import { BUNDLED_SKILL_RANK, isSkillName, renderSkillContent } from "@deepseek-ai/dsh-skill";
export default {
  apply(ctx) {
    const sandbox = ctx.get("sandboxPolicy");
    const spill = ctx.get("spillStore");
    const editor = ctx.get("configEditor");
    const unsupported = ctx.dshr.unsupportedServices;
    ctx.tool({
      name: "probe",
      description: "host services",
      inputSchema: {
        type: "object",
        properties: { sessionId: { type: "string" }, content: { type: "string" } },
      },
      handler: async (args) => {
        const session = { id: args.sessionId ?? "probe-session", header: { cwd: "/tmp/example" } };
        const before = sandbox.resolve({ session });
        const dispose = sandbox.registerWritableRoot(session, "/tmp/extra");
        const withGrant = sandbox.resolve({ session });
        dispose();
        const afterDispose = sandbox.resolve({ session });
        const ref = await spill.saveText({
          owner: { sessionId: session.id },
          source: { kind: "tool", toolName: "probe", callId: "call-1", label: "result" },
          suggestedName: "../weird name.txt",
          content: args.content ?? "hello spill",
        });
        let editorError = "";
        try {
          await editor.edit({}, () => ({}));
        } catch (error) {
          editorError = String(error && error.message ? error.message : error);
        }
        const entry = editor.entries()[0];
        let editedProbe = null;
        if (entry) {
          await editor.edit(entry, (current) => ({ ...current, probe: true }));
          editedProbe = editor.entries()[0]?.config?.probe ?? null;
        }
        let injected = false;
        ctx.inject(["connection"], () => {
          injected = true;
        });
        return JSON.stringify({
          defaultMode: sandbox.defaultMode,
          workspaceRoot: sandbox.workspaceRoot,
          before,
          withGrant,
          afterDispose,
          override: sandbox.overrideOf(session) ?? null,
          spill: ref,
          editor: {
            supported: editor.supported,
            documentPath: editor.documentPath,
            entries: editor.entries().length,
            configuration: editor.configuration().length,
            error: editorError,
            probe: editedProbe,
          },
          unsupported: {
            connectionMissing: ctx.get("connection") === undefined,
            reason: unsupported.connection,
            injected,
          },
          skillShim: {
            rank: BUNDLED_SKILL_RANK,
            valid: isSkillName("dsh-badge"),
            invalid: isSkillName("Bad Name"),
            rendered: renderSkillContent({ name: "dsh-badge", content: "body" }).includes("<skill_instructions>"),
          },
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "services".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__services__probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool
        .execute(
            &ctx,
            json!({"sessionId": "probe-session", "content": "hello spill"}),
        )
        .await
        .expect("call")
        .content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["defaultMode"], json!("read-only"));
    assert_eq!(
        value["workspaceRoot"],
        json!(dir.path().display().to_string())
    );
    assert_eq!(value["before"]["mode"], json!("read-only"));
    assert_eq!(value["before"]["workspaceRoot"], json!("/tmp/example"));
    assert_eq!(value["before"]["sessionId"], json!("probe-session"));
    assert!(
        value["withGrant"]["additionalWritableRoots"]
            .as_array()
            .is_some_and(|roots| roots.iter().any(|root| root == "/tmp/extra")),
        "{value}"
    );
    assert!(
        value["afterDispose"]
            .get("additionalWritableRoots")
            .is_none(),
        "the grant must be removed by its disposer: {value}"
    );
    assert!(value["override"].is_null(), "{value}");

    let locator = value["spill"]["locator"].as_str().expect("locator");
    assert!(
        std::path::Path::new(locator).starts_with(dir.path().join(".dshr").join("spills")),
        "{locator}"
    );
    assert!(locator.ends_with("weird_name.txt"), "{locator}");
    assert_eq!(
        std::fs::read_to_string(locator).expect("spill file"),
        "hello spill"
    );
    assert_eq!(value["spill"]["bytes"], json!(11));
    assert!(
        value["spill"]["retrievalHint"]
            .as_str()
            .is_some_and(|hint| hint.contains("read")),
        "{value}"
    );

    assert_eq!(value["editor"]["supported"], json!(true));
    assert!(
        value["editor"]["documentPath"]
            .as_str()
            .is_some_and(|path| path.ends_with("profile.json")),
        "{value}"
    );
    assert_eq!(value["editor"]["entries"], json!(1));
    assert_eq!(value["editor"]["configuration"], json!(1));
    assert_eq!(value["editor"]["probe"], json!(true), "{value}");
    assert!(
        value["editor"]["error"]
            .as_str()
            .is_some_and(|error| error.contains("entry")),
        "{value}"
    );
    let profile =
        std::fs::read_to_string(dir.path().join("cordis/profile.json")).expect("profile document");
    assert!(profile.contains("\"probe\": true"), "{profile}");
    assert_eq!(value["unsupported"]["connectionMissing"], json!(true));
    assert!(
        value["unsupported"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("connection")),
        "{value}"
    );
    assert_eq!(value["unsupported"]["injected"], json!(false));
    assert_eq!(value["skillShim"]["rank"], json!(600));
    assert_eq!(value["skillShim"]["valid"], json!(true));
    assert_eq!(value["skillShim"]["invalid"], json!(false));
    assert_eq!(value["skillShim"]["rendered"], json!(true));
}

/// HS-2: the skills provider control passes an AbortSignal and a real
/// `invalidate()` that drops the cached provider for the next host lookup.
#[tokio::test]
async fn skills_control_passes_signal_and_invalidate_rebuilds_provider() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
let calls = 0;
export default {
  apply(ctx) {
    let invalidate = null;
    let seen = { signal: false, invalidate: false };
    ctx.skills.registerProvider((control) => {
      calls += 1;
      invalidate = control.invalidate;
      seen = {
        signal: control.signal instanceof AbortSignal,
        invalidate: typeof control.invalidate === "function",
      };
      const call = calls;
      return {
        name: "probe",
        async list() {
          return [{ name: `skill-${call}`, description: `run ${call}` }];
        },
        async get(candidate) {
          return { body: `body ${candidate.name}` };
        },
      };
    });
    ctx.tool({
      name: "invalidate_skills",
      description: "invalidate the skill provider",
      inputSchema: { type: "object" },
      handler: async () => {
        if (invalidate) invalidate();
        return JSON.stringify({ calls, seen });
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "skillsprobe".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");

    let list = connection
        .backend
        .call_tool("__dshr_skills", json!({"action": "list"}))
        .await
        .expect("list");
    let listed: serde_json::Value = serde_json::from_str(&list.content).expect("json");
    assert_eq!(listed["skills"][0]["name"], json!("skill-1"), "{listed}");

    let invalidate = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__skillsprobe__invalidate_skills")
        .expect("invalidate tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = invalidate
        .execute(&ctx, json!({}))
        .await
        .expect("call")
        .content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["calls"], json!(1));
    assert_eq!(value["seen"]["signal"], json!(true));
    assert_eq!(value["seen"]["invalidate"], json!(true));

    let list = connection
        .backend
        .call_tool("__dshr_skills", json!({"action": "list"}))
        .await
        .expect("list");
    let listed: serde_json::Value = serde_json::from_str(&list.content).expect("json");
    assert_eq!(listed["skills"][0]["name"], json!("skill-2"), "{listed}");

    let body = connection
        .backend
        .call_tool(
            "__dshr_skills",
            json!({"action": "get", "index": 0, "candidate": {"name": "skill-2"}}),
        )
        .await
        .expect("get");
    let body: serde_json::Value = serde_json::from_str(&body.content).expect("json");
    assert_eq!(body["body"], json!("body skill-2"), "{body}");
}

/// CE-1: schema-invalid settings writes are rejected before persistence and
/// scope.replace / service.mutate keep the numeric revision and layers.
#[tokio::test]
async fn settings_reject_invalid_schema_writes_and_support_replace_mutate() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const settings = ctx.get("settings");
    const schema = (value = {}) => {
      const merged = { mode: "auto", nested: { a: 1 }, ...value };
      if (merged.mode !== "auto" && merged.mode !== "manual") {
        throw new Error("mode must be auto or manual");
      }
      return merged;
    };
    const scope = settings.register("ops-settings", schema, { applies: "live" });
    ctx.tool({
      name: "ops",
      description: "settings ops",
      inputSchema: { type: "object" },
      handler: async () => {
        let invalid = "";
        try {
          await scope.update({ mode: "broken" });
        } catch (error) {
          invalid = String(error && error.message ? error.message : error);
        }
        const afterInvalid = scope.get();
        await scope.replace({ mode: "manual", nested: { a: 2 } });
        const afterReplace = scope.get();
        await settings.mutate("ops-settings", [
          { op: "set", path: ["nested", "b"], value: 3 },
          { op: "unset", path: ["nested", "a"] },
        ]);
        const afterMutate = scope.get();
        const descriptor = settings.describe().find((item) => item.ns === "ops-settings");
        return JSON.stringify({
          invalid,
          afterInvalid,
          afterReplace,
          afterMutate,
          revision: descriptor?.revision,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "settingsops".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__settingsops__ops")
        .expect("ops tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert!(
        value["invalid"]
            .as_str()
            .is_some_and(|error| error.contains("rejected the value")),
        "{value}"
    );
    assert_eq!(value["afterInvalid"]["mode"], json!("auto"), "{value}");
    assert_eq!(value["afterReplace"]["mode"], json!("manual"), "{value}");
    assert_eq!(value["afterReplace"]["nested"]["a"], json!(2), "{value}");
    assert!(value["afterMutate"]["nested"].get("a").is_none(), "{value}");
    assert_eq!(value["afterMutate"]["nested"]["b"], json!(3), "{value}");
    assert_eq!(value["revision"], json!(2), "{value}");
}

/// PK-4: native `.node`/N-API addons are blocked by default and need an
/// explicit opt-in; both sides are checked through real Node's dlopen codes.
#[tokio::test]
async fn native_addons_are_blocked_by_default_and_require_opt_in() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("fake.node"), b"not a native addon").expect("fake addon");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
export default {
  apply(ctx) {
    ctx.tool({
      name: "probe",
      description: "native addon probe",
      handler: () => {
        try {
          require("./fake.node");
          return JSON.stringify({ loaded: true });
        } catch (error) {
          return JSON.stringify({
            loaded: false,
            code: String(error?.code ?? ""),
            message: String(error?.message ?? error),
          });
        }
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    async fn probe(
        dir: &std::path::Path,
        name: &str,
        env: std::collections::BTreeMap<String, String>,
    ) -> serde_json::Value {
        let connection = connect(
            CordisPluginSpec {
                name: name.into(),
                entry: "plugin.mjs".into(),
                root: dir.to_path_buf(),
                env,
                grants: dshr_config::CordisGrants::default(),
                sandbox: dshr_cordis::CordisSandbox::Unconfined,
                startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
            },
            dir,
        )
        .await
        .expect("connect");
        let tool = connection
            .tools
            .iter()
            .find(|tool| tool.name() == format!("cordis__{name}__probe"))
            .expect("probe tool");
        let ctx = ToolCtx {
            cwd: dir.to_path_buf(),
            session_id: SessionId::new(),
            output_limit: 10_000,
            spill_dir: dir.join("spills"),
            cancel: CancellationToken::new(),
            prompt: None,
        };
        let content = tool.execute(&ctx, json!({})).await.expect("call").content;
        serde_json::from_str(&content).expect("json")
    }
    let blocked = probe(dir.path(), "nativeblocked", Default::default()).await;
    assert_eq!(blocked["loaded"], json!(false), "{blocked}");
    assert_eq!(blocked["code"], json!("ERR_DLOPEN_DISABLED"), "{blocked}");
    let allowed = probe(
        dir.path(),
        "nativeallowed",
        std::collections::BTreeMap::from([("DSHR_ALLOW_NATIVE_ADDONS".to_owned(), "1".to_owned())]),
    )
    .await;
    assert_eq!(allowed["loaded"], json!(false), "{allowed}");
    assert_ne!(
        allowed["code"],
        json!("ERR_DLOPEN_DISABLED"),
        "opt-in must let Node attempt the addon load: {allowed}"
    );
}

/// t5: `configEditor` mutating operations run through the reference contract
/// with layered values (schema defaults → base → profile patch → user
/// settings), schema validation, revision fences and watch notifications.
#[tokio::test]
async fn config_editor_mutations_layers_and_revisions() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name": "config-demo"}"#,
    )
    .expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const settings = ctx.get("settings");
    const editor = ctx.get("configEditor");
    const schema = (value = {}) => {
      const merged = { mode: "auto", retries: 2, ...value };
      if (merged.mode !== "auto" && merged.mode !== "manual") {
        throw new Error("mode must be auto or manual");
      }
      return merged;
    };
    const scope = settings.register("config-demo", schema, {
      base: { retries: 4 },
      applies: "live",
    });
    const watched = [];
    editor.watch((snapshot) => {
      watched.push({ revision: snapshot.revision, entries: snapshot.entries.length });
    });
    ctx.tool({
      name: "scenario",
      description: "configEditor scenario",
      inputSchema: { type: "object" },
      handler: async () => {
        const state = () => ({
          entries: editor.entries(),
          configuration: editor.configuration(),
          settings: scope.get(),
        });
        const initial = state();
        await editor.edit(editor.entries()[0], (current) => ({ ...current, mode: "manual" }));
        const afterEdit = state();
        const revisionAfterEdit = editor.revision;
        let invalid = "";
        try {
          await editor.edit(editor.entries()[0], (current) => ({ ...current, mode: "broken" }));
        } catch (error) {
          invalid = String(error && error.message ? error.message : error);
        }
        const afterInvalid = state();
        const staleEntry = editor.entries()[0];
        await editor.edit(staleEntry, (current) => ({ ...current, retries: 5 }));
        let stale = "";
        try {
          await editor.edit(staleEntry, (current) => ({ ...current, retries: 6 }));
        } catch (error) {
          stale = String(error && error.message ? error.message : error);
        }
        const afterStale = state();
        await settings.update("config-demo", { retries: 7 });
        const afterUser = state();
        let shadowed = "";
        try {
          await editor.edit(editor.entries()[0], (current) => ({ ...current, mode: "auto" }));
        } catch (error) {
          shadowed = String(error && error.message ? error.message : error);
        }
        const revisionAfterShadowed = editor.revision;
        await editor.edit(editor.entries()[0], () => ({ mode: "auto" }));
        const afterShadowFree = state();
        return JSON.stringify({
          initial,
          afterEdit,
          revisionAfterEdit,
          invalid,
          afterInvalid,
          stale,
          afterStale,
          afterUser,
          shadowed,
          revisionAfterShadowed,
          afterShadowFree,
          watched,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "config-demo".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__config-demo__scenario")
        .expect("scenario tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");

    assert_eq!(value["initial"]["entries"][0]["id"], json!("config-demo"));
    assert_eq!(value["initial"]["entries"][0]["name"], json!("config-demo"));
    assert_eq!(
        value["initial"]["entries"][0]["config"]["mode"],
        json!("auto")
    );
    assert_eq!(
        value["initial"]["entries"][0]["config"]["retries"],
        json!(4)
    );
    assert_eq!(value["initial"]["entries"][0]["revision"], json!(0));
    assert_eq!(
        value["initial"]["configuration"][0]["inherited"]["retries"],
        json!(4)
    );
    assert_eq!(value["initial"]["configuration"][0]["override"], json!({}));
    assert_eq!(value["initial"]["settings"]["retries"], json!(4));

    // edit() persists the complete raw config in the profile layer and
    // reconciles the running plugin's settings value.
    assert_eq!(
        value["afterEdit"]["entries"][0]["config"]["mode"],
        json!("manual")
    );
    assert_eq!(
        value["afterEdit"]["entries"][0]["config"]["retries"],
        json!(4)
    );
    assert_eq!(value["afterEdit"]["settings"]["mode"], json!("manual"));
    assert_eq!(value["afterEdit"]["entries"][0]["revision"], json!(1));
    assert_eq!(value["revisionAfterEdit"], json!(1));
    assert_eq!(
        value["afterEdit"]["configuration"][0]["override"]["mode"],
        json!("manual")
    );

    // A schema rejection is fail-closed: no value, no revision, no file write.
    assert!(
        value["invalid"]
            .as_str()
            .is_some_and(|error| error.contains("rejected by schema")),
        "{value}"
    );
    assert_eq!(
        value["afterInvalid"]["entries"][0]["config"]["mode"],
        json!("manual")
    );
    assert_eq!(value["afterInvalid"]["entries"][0]["revision"], json!(1));

    // A stale entry snapshot cannot overwrite a newer write.
    assert!(
        value["stale"]
            .as_str()
            .is_some_and(|error| error.contains("stale revision")),
        "{value}"
    );
    assert_eq!(
        value["afterStale"]["entries"][0]["config"]["retries"],
        json!(5)
    );
    assert_eq!(value["afterStale"]["entries"][0]["revision"], json!(2));

    // The user settings layer wins over the profile layer, and an edit that
    // the higher layer would shadow is refused.
    assert_eq!(
        value["afterUser"]["entries"][0]["config"]["retries"],
        json!(7)
    );
    assert_eq!(value["afterUser"]["settings"]["retries"], json!(7));
    assert!(
        value["shadowed"]
            .as_str()
            .is_some_and(|error| error.contains("higher layer")),
        "{value}"
    );
    assert_eq!(value["revisionAfterShadowed"], json!(2));
    assert_eq!(
        value["afterShadowFree"]["entries"][0]["config"]["mode"],
        json!("auto")
    );
    assert_eq!(
        value["afterShadowFree"]["entries"][0]["config"]["retries"],
        json!(7)
    );
    assert_eq!(value["afterShadowFree"]["entries"][0]["revision"], json!(3));
    assert_eq!(
        value["watched"],
        json!([
            {"revision": 1, "entries": 1},
            {"revision": 2, "entries": 1},
            {"revision": 3, "entries": 1}
        ])
    );

    let profile: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.path().join("cordis/profile.json")).expect("profile"),
    )
    .expect("profile json");
    assert_eq!(profile["version"], json!(2));
    assert_eq!(profile["revision"], json!(3));
    let override_item = profile["items"]
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .find(|item| item["id"] == "config-demo")
                .cloned()
        })
        .expect("override item");
    assert_eq!(override_item["config"]["mode"], json!("auto"));
    let settings_doc: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.path().join("cordis/settings.json")).expect("settings"),
    )
    .expect("settings json");
    assert_eq!(settings_doc["config-demo"]["retries"], json!(7));
}

/// t5: profile rows (`insert`, `editRow`, `remove`), switched-off rows that
/// store a config as given, and boot migration of a version-1 document.
#[tokio::test]
async fn config_editor_rows_migration_and_switched_off_rows() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/profile.json"),
        r#"{
  "version": 1,
  "revision": 3,
  "entries": [
    { "id": "legacy-row", "name": "config-rows", "config": { "mode": "manual" } }
  ]
}"#,
    )
    .expect("legacy profile");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name": "config-rows"}"#,
    )
    .expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export const Config = Object.assign(
  (value = {}) => {
    const merged = { mode: "auto", retries: 2, ...value };
    if (merged.mode !== "auto" && merged.mode !== "manual") {
      throw new Error("mode must be auto or manual");
    }
    return merged;
  },
  {
    toJSON: () => ({
      type: "object",
      properties: { mode: { type: "string" }, retries: { type: "number" } },
    }),
  },
);

export default {
  apply(ctx) {
    const editor = ctx.get("configEditor");
    ctx.tool({
      name: "op",
      description: "configEditor rows",
      inputSchema: { type: "object" },
      handler: async (args) => {
        const state = () => ({
          entries: editor.entries(),
          configuration: editor.configuration(),
          revision: editor.revision,
        });
        try {
          if (!args.action || args.action === "state") return JSON.stringify(state());
          if (args.action === "insert") await editor.insert(args.row, args.options);
          else if (args.action === "remove") await editor.remove(args.entry, args.options);
          else if (args.action === "editRow") {
            await editor.editRow(args.entry, () => args.config, args.options);
          } else throw new Error(`unknown action ${args.action}`);
          return JSON.stringify({ ok: true, ...state() });
        } catch (error) {
          return JSON.stringify({
            ok: false,
            error: String(error && error.message ? error.message : error),
            ...state(),
          });
        }
      },
    });
  },
};
"#,
    )
    .expect("plugin");

    let connection = connect(
        CordisPluginSpec {
            name: "config-rows".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__config-rows__op")
        .expect("op tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };

    // Boot migration rewrote the legacy document in the version-2 envelope.
    let migrated: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.path().join("cordis/profile.json")).expect("profile"),
    )
    .expect("profile json");
    assert_eq!(migrated["version"], json!(2), "{migrated}");
    assert_eq!(migrated["revision"], json!(3), "{migrated}");
    assert_eq!(
        migrated["items"][0]["insert"][0]["id"],
        json!("legacy-row"),
        "{migrated}"
    );

    async fn call(
        tool: &std::sync::Arc<dyn dshr_tools::Tool>,
        ctx: &ToolCtx,
        args: serde_json::Value,
    ) -> serde_json::Value {
        let content = tool.execute(ctx, args).await.expect("call").content;
        serde_json::from_str(&content).expect("json")
    }

    let initial = call(tool, &ctx, json!({"action": "state"})).await;
    assert_eq!(
        initial["entries"].as_array().map(Vec::len),
        Some(2),
        "{initial}"
    );
    assert_eq!(initial["entries"][0]["id"], json!("config-rows"));
    assert_eq!(initial["entries"][1]["id"], json!("legacy-row"));
    assert_eq!(initial["entries"][1]["inserted"], json!(true));
    assert_eq!(initial["entries"][1]["config"]["mode"], json!("manual"));
    assert_eq!(initial["entries"][1]["config"]["retries"], json!(2));
    assert_eq!(
        initial["configuration"][1]["inherited"],
        json!({"mode": "auto", "retries": 2})
    );
    assert_eq!(
        initial["configuration"][1]["override"],
        json!({"mode": "manual"})
    );
    assert_eq!(initial["revision"], json!(3));

    let invalid = call(
        tool,
        &ctx,
        json!({
            "action": "insert",
            "row": {"id": "bad-row", "name": "config-rows", "config": {"mode": "broken"}}
        }),
    )
    .await;
    assert_eq!(invalid["ok"], json!(false), "{invalid}");
    assert!(
        invalid["error"]
            .as_str()
            .is_some_and(|error| error.contains("rejected by schema")),
        "{invalid}"
    );
    assert_eq!(invalid["revision"], json!(3), "{invalid}");

    let duplicate = call(
        tool,
        &ctx,
        json!({
            "action": "insert",
            "row": {"id": "legacy-row", "name": "config-rows", "config": {}}
        }),
    )
    .await;
    assert!(
        duplicate["error"]
            .as_str()
            .is_some_and(|error| error.contains("already used")),
        "{duplicate}"
    );

    let foreign = call(
        tool,
        &ctx,
        json!({
            "action": "insert",
            "row": {"id": "foreign-row", "name": "another-module", "config": {}}
        }),
    )
    .await;
    assert!(
        foreign["error"]
            .as_str()
            .is_some_and(|error| error.contains("not loaded")),
        "{foreign}"
    );
    assert_eq!(foreign["revision"], json!(3), "{foreign}");

    let inserted = call(
        tool,
        &ctx,
        json!({
            "action": "insert",
            "row": {"id": "extra-row", "name": "config-rows", "config": {"mode": "auto", "retries": 9}}
        }),
    )
    .await;
    assert_eq!(inserted["ok"], json!(true), "{inserted}");
    assert_eq!(inserted["revision"], json!(4));
    assert_eq!(inserted["entries"].as_array().map(Vec::len), Some(3));
    let extra = inserted["configuration"]
        .as_array()
        .and_then(|items| items.iter().find(|item| item["entry"]["id"] == "extra-row"))
        .expect("extra row");
    assert_eq!(extra["inserted"], json!(true));
    assert_eq!(extra["override"]["retries"], json!(9));

    // A switched-off row stores a config as given; an active row validates.
    let off = call(
        tool,
        &ctx,
        json!({
            "action": "insert",
            "row": {
                "id": "off-row",
                "name": "config-rows",
                "config": {"mode": "auto"},
                "disabled": true
            }
        }),
    )
    .await;
    assert_eq!(off["ok"], json!(true), "{off}");
    assert_eq!(off["revision"], json!(5));
    assert!(
        off["entries"]
            .as_array()
            .is_some_and(|entries| entries.iter().all(|entry| entry["id"] != "off-row")),
        "{off}"
    );
    let stored_off = call(
        tool,
        &ctx,
        json!({
            "action": "editRow",
            "entry": {"id": "off-row"},
            "config": {"mode": "broken"}
        }),
    )
    .await;
    assert_eq!(stored_off["ok"], json!(true), "{stored_off}");
    assert_eq!(stored_off["revision"], json!(6));
    let profile: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.path().join("cordis/profile.json")).expect("profile"),
    )
    .expect("profile json");
    let off_row = profile["items"]
        .as_array()
        .and_then(|items| {
            items.iter().find_map(|item| {
                item["insert"]
                    .as_array()
                    .and_then(|rows| rows.iter().find(|row| row["id"] == "off-row").cloned())
            })
        })
        .expect("off row");
    assert_eq!(off_row["config"]["mode"], json!("broken"));

    let active_invalid = call(
        tool,
        &ctx,
        json!({
            "action": "editRow",
            "entry": {"id": "extra-row"},
            "config": {"mode": "broken"}
        }),
    )
    .await;
    assert_eq!(active_invalid["ok"], json!(false), "{active_invalid}");
    assert!(
        active_invalid["error"]
            .as_str()
            .is_some_and(|error| error.contains("rejected by schema")),
        "{active_invalid}"
    );
    assert_eq!(active_invalid["revision"], json!(6));

    let active_valid = call(
        tool,
        &ctx,
        json!({
            "action": "editRow",
            "entry": {"id": "extra-row"},
            "config": {"mode": "manual", "retries": 3}
        }),
    )
    .await;
    assert_eq!(active_valid["ok"], json!(true), "{active_valid}");
    assert_eq!(active_valid["revision"], json!(7));

    let remove_running = call(
        tool,
        &ctx,
        json!({"action": "remove", "entry": {"id": "config-rows"}}),
    )
    .await;
    assert_eq!(remove_running["ok"], json!(false), "{remove_running}");
    assert!(
        remove_running["error"]
            .as_str()
            .is_some_and(|error| error.contains("not added by the profile patch")),
        "{remove_running}"
    );
    assert_eq!(remove_running["revision"], json!(7));

    let removed = call(
        tool,
        &ctx,
        json!({"action": "remove", "entry": {"id": "off-row"}}),
    )
    .await;
    assert_eq!(removed["ok"], json!(true), "{removed}");
    assert_eq!(removed["revision"], json!(8));
    assert!(
        removed["entries"]
            .as_array()
            .is_some_and(|entries| entries.iter().all(|entry| entry["id"] != "off-row")),
        "{removed}"
    );

    let removed_extra = call(
        tool,
        &ctx,
        json!({"action": "remove", "entry": {"id": "extra-row"}}),
    )
    .await;
    assert_eq!(removed_extra["ok"], json!(true), "{removed_extra}");
    assert_eq!(removed_extra["revision"], json!(9));
    assert_eq!(removed_extra["entries"].as_array().map(Vec::len), Some(2));
}

/// t5: an invalid Config schema fails closed — entries are not trusted and no
/// mutation reaches the profile document.
#[tokio::test]
async fn config_editor_invalid_schema_fails_closed() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("package.json"), r#"{"name": "bad-schema"}"#).expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export const Config = 42;

export default {
  apply(ctx) {
    const editor = ctx.get("configEditor");
    ctx.tool({
      name: "probe",
      description: "invalid schema",
      inputSchema: { type: "object" },
      handler: async () => {
        const entries = editor.entries();
        let insertError = "";
        try {
          await editor.insert({ id: "bad-row", name: "bad-schema", config: {} });
        } catch (error) {
          insertError = String(error && error.message ? error.message : error);
        }
        let editError = "";
        try {
          await editor.edit({ id: "bad-schema" }, () => ({}));
        } catch (error) {
          editError = String(error && error.message ? error.message : error);
        }
        return JSON.stringify({
          entries: entries.length,
          insertError,
          editError,
          revision: editor.revision,
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "bad-schema".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__bad-schema__probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["entries"], json!(0), "{value}");
    assert!(
        value["insertError"]
            .as_str()
            .is_some_and(|error| error.contains("invalid Config schema")),
        "{value}"
    );
    assert!(
        value["editError"]
            .as_str()
            .is_some_and(|error| error.contains("invalid Config schema")),
        "{value}"
    );
    assert_eq!(value["revision"], json!(0), "{value}");
    assert!(
        !dir.path().join("cordis/profile.json").exists(),
        "a rejected mutation must not create the profile document"
    );
}

/// t5: a document from a newer dshr is refused instead of overwritten.
#[tokio::test]
async fn config_editor_refuses_newer_profile_documents() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    let newer = r#"{"version": 9, "revision": 1, "items": []}"#;
    std::fs::write(dir.path().join("cordis/profile.json"), newer).expect("newer profile");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const editor = ctx.get("configEditor");
    ctx.tool({
      name: "probe",
      description: "newer document",
      inputSchema: { type: "object" },
      handler: async () => {
        let readError = "";
        let writeError = "";
        try {
          editor.entries();
        } catch (error) {
          readError = String(error && error.message ? error.message : error);
        }
        try {
          await editor.insert({ id: "row", name: "future", config: {} });
        } catch (error) {
          writeError = String(error && error.message ? error.message : error);
        }
        return JSON.stringify({ readError, writeError });
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "future".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__future__probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert!(
        value["readError"]
            .as_str()
            .is_some_and(|error| error.contains("newer than supported")),
        "{value}"
    );
    assert!(
        value["writeError"]
            .as_str()
            .is_some_and(|error| error.contains("newer than supported")),
        "{value}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("cordis/profile.json")).expect("profile"),
        newer
    );
}

/// t5: two sidecars writing the shared profile document concurrently keep both
/// rows — the cross-process lock serialises read-modify-write and each writer
/// re-reads the document under the lock.
#[tokio::test]
async fn config_editor_concurrent_writers_preserve_both_rows() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let mut connections = Vec::new();
    for (spec, module, row) in [
        ("writer-a", "plugin-a", "row-a"),
        ("writer-b", "plugin-b", "row-b"),
    ] {
        let package = dir.path().join(spec);
        std::fs::create_dir_all(&package).expect("package dir");
        std::fs::write(
            package.join("package.json"),
            format!(r#"{{"name": "{module}"}}"#),
        )
        .expect("manifest");
        std::fs::write(
            package.join("plugin.mjs"),
            format!(
                r#"
export const Config = (value = {{}}) => ({{ ready: true, ...value }});

export default {{
  apply(ctx) {{
    const editor = ctx.get("configEditor");
    ctx.tool({{
      name: "write_row",
      description: "insert a profile row",
      inputSchema: {{ type: "object" }},
      handler: async () => {{
        try {{
          await editor.insert({{ id: "{row}", name: "{module}", config: {{ ready: true }} }});
          return JSON.stringify({{ ok: true, revision: editor.revision }});
        }} catch (error) {{
          return JSON.stringify({{
            ok: false,
            error: String(error && error.message ? error.message : error),
          }});
        }}
      }},
    }});
  }},
}};
"#
            ),
        )
        .expect("plugin");
        let connection = connect(
            CordisPluginSpec {
                name: spec.into(),
                entry: "plugin.mjs".into(),
                root: package,
                env: Default::default(),
                grants: dshr_config::CordisGrants::default(),
                sandbox: dshr_cordis::CordisSandbox::Unconfined,
                startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
            },
            dir.path(),
        )
        .await
        .expect("connect");
        let tool = connection
            .tools
            .iter()
            .find(|tool| tool.name() == format!("cordis__{spec}__write_row"))
            .expect("write tool")
            .clone();
        connections.push((spec.to_owned(), tool));
    }
    let ctx_a = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let ctx_b = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let (a, b) = tokio::join!(
        connections[0].1.execute(&ctx_a, json!({})),
        connections[1].1.execute(&ctx_b, json!({}))
    );
    let a: serde_json::Value = serde_json::from_str(&a.expect("a call").content).expect("a json");
    let b: serde_json::Value = serde_json::from_str(&b.expect("b call").content).expect("b json");
    assert_eq!(a["ok"], json!(true), "{a}");
    assert_eq!(b["ok"], json!(true), "{b}");

    let profile: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.path().join("cordis/profile.json")).expect("profile"),
    )
    .expect("profile json");
    assert_eq!(profile["version"], json!(2));
    assert_eq!(profile["revision"], json!(2), "{profile}");
    let ids: Vec<String> = profile["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|item| item["insert"][0]["id"].as_str().map(ToOwned::to_owned))
        .collect();
    assert!(ids.contains(&"row-a".to_owned()), "{ids:?}");
    assert!(ids.contains(&"row-b".to_owned()), "{ids:?}");
    assert!(
        !dir.path().join("cordis/profile.json.lock").exists(),
        "the writer lock must be released"
    );
}

/// t5: settings clones isolate plain data without destroying live config
/// references. A schemastery `volatile()` default is a frozen object carrying
/// a symbol protocol and `get()`; flattening it into `{}` makes a plugin's own
/// Config schema reject its defaults (seen with `dsh-mnemon`).
#[tokio::test]
async fn settings_clone_preserves_live_config_references() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name": "volatile-demo"}"#,
    )
    .expect("manifest");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
const write = Symbol("write");
export const Config = (value = {}) => ({
  level: "info",
  scope: Object.freeze({
    get: () => ({ kind: "global" }),
    [write]: () => {},
  }),
  ...value,
});

export default {
  apply(ctx, config) {
    ctx.tool({
      name: "probe",
      description: "live config reference",
      inputSchema: { type: "object" },
      handler: () =>
        JSON.stringify({
          hasGet: typeof config.scope?.get === "function",
          resolved: config.scope?.get?.() ?? null,
          kept: ctx.settings.get("volatile-demo")?.scope?.get?.() ?? null,
        }),
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "volatile-demo".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__volatile-demo__probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 10_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["hasGet"], json!(true), "{value}");
    assert_eq!(value["resolved"]["kind"], json!("global"), "{value}");
    assert_eq!(value["kept"]["kind"], json!("global"), "{value}");
}

/// t6: arbitrary projection units register through the reference contract,
/// drive synchronously on committed events, share/dispose by key and use the
/// persisted projection cache on a cold start.
#[tokio::test]
async fn projection_registry_drives_units_and_persists_cache() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let initial = json!({
        "id": "ses_parent",
        "title": "Parent",
        "created_at": "2026-01-01T00:00:00Z",
        "cwd": "/tmp/project",
        "model": "deepseek-flash",
        "last_seq": 5,
        "usage_events": [],
        "turn_outline": [{"turn": 1, "seq": 2, "prompt": "old", "response": ""}],
        "events": [
            {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a"},
            {"seq": 2, "type": "user/message", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a", "preview": "old", "source": {"kind": "user"}},
            {"seq": 5, "type": "turn/end", "at": "2026-01-01T00:00:02Z", "turn": 1, "turn_id": "turn_a", "reason": "completed"}
        ],
        "parent_session": null,
        "origin": null,
        "delegation_depth": null,
        "root_session": "ses_parent"
    });
    let mut live = initial.clone();
    live["last_seq"] = json!(9);
    live["events"] = json!([
        {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a"},
        {"seq": 2, "type": "user/message", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_a", "preview": "old", "source": {"kind": "user"}},
        {"seq": 5, "type": "turn/end", "at": "2026-01-01T00:00:02Z", "turn": 1, "turn_id": "turn_a", "reason": "completed"},
        {"seq": 6, "type": "turn/start", "at": "2026-01-01T00:00:03Z", "turn": 2, "turn_id": "turn_b"},
        {"seq": 7, "type": "user/message", "at": "2026-01-01T00:00:03Z", "turn": 2, "turn_id": "turn_b", "preview": "new", "source": {"kind": "user"}},
        {"seq": 8, "type": "assistant/message", "at": "2026-01-01T00:00:04Z", "turn": 2, "turn_id": "turn_b", "preview": "answer", "usage": {"input_tokens": 10, "output_tokens": 2, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}, "latency_ms": 5},
        {"seq": 9, "type": "turn/end", "at": "2026-01-01T00:00:05Z", "turn": 2, "turn_id": "turn_b", "reason": "completed"}
    ]);
    let plugin = r#"
let applyCalls = 0;
let handles = [];
let conflict = "";

export default {
  async apply(ctx) {
    const projections = ctx.get("sessionProjections");
    const definition = {
      key: "t6Counter",
      stateVersion: 1,
      stateSchema: { parse: (value) => value },
      init: () => ({ starts: 0, lastTurnId: null }),
      apply: (state, event) => {
        applyCalls += 1;
        if (event.type === "turn/start") {
          return {
            starts: (state.starts || 0) + 1,
            lastTurnId: event.data?.turnId ?? null,
          };
        }
        return state;
      },
      wire: {
        viewSchema: { parse: (value) => value },
        view: (state) => state,
        summary: false,
      },
    };
    const first = projections.register(definition);
    const second = projections.register(definition);
    handles = [await first, await second];
    try {
      await projections.register({ ...definition, stateVersion: 2 });
    } catch (error) {
      conflict = String(error && error.message ? error.message : error);
    }
    ctx.tool({
      name: "probe",
      description: "projection registry",
      inputSchema: { type: "object" },
      handler: async (args) => {
        const sessions = ctx.get("sessions");
        const cache = ctx.get("sessionProjectionCache");
        const session = sessions.get("ses_parent");
        const snapshot = projections.snapshot(session);
        const checkpoint = projections.checkpoint(session);
        const cached = cache.cachedSnapshot(session);
        const viewCheckpoint = projections.viewCheckpoint(checkpoint);
        let disposed = null;
        if (args && args.action === "dispose-one" && handles[0]) {
          await handles[0].dispose();
          disposed = "one";
        } else if (args && args.action === "dispose-both" && handles[1]) {
          await handles[1].dispose();
          disposed = "both";
        }
        const after = projections.snapshot(session);
        return JSON.stringify({
          applyCalls,
          conflict,
          snapshot,
          checkpoint,
          cached,
          viewCheckpoint,
          summaryKeys: [...projections.summaryKeys()].sort(),
          disposed,
          afterKeys: Object.keys(after.values).sort(),
          checkpointKeys: Object.keys(checkpoint).sort(),
        });
      },
    });
  },
};
"#;
    std::fs::write(dir.path().join("plugin.mjs"), plugin).expect("plugin");
    let (url, stub) =
        session_bridge_stub(json!({"sessions": [initial]}), live.clone(), "bridge-token");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/host.json"),
        json!({"url": url, "token": "bridge-token"}).to_string(),
    )
    .expect("host bridge");
    let connection = connect(
        CordisPluginSpec {
            name: "registry".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__registry__probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 20_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["applyCalls"], json!(7), "{value}");
    assert!(
        value["conflict"]
            .as_str()
            .is_some_and(|error| error.contains("already registered at stateVersion 1")),
        "{value}"
    );
    assert_eq!(
        value["snapshot"]["values"]["t6Counter"],
        json!({"starts": 2, "lastTurnId": "turn_b"}),
        "{value}"
    );
    assert_eq!(
        value["snapshot"]["values"]["sessionStats"]["turns"],
        json!(2)
    );
    assert_eq!(
        value["snapshot"]["values"]["sessionStats"]["llmMs"],
        json!(5)
    );
    assert_eq!(
        value["snapshot"]["values"]["tokenUsage"]["outputTokens"],
        json!(2)
    );
    assert_eq!(value["checkpoint"]["t6Counter"]["ver"], json!(1), "{value}");
    assert_eq!(value["checkpoint"]["t6Counter"]["seq"], json!(9));
    assert_eq!(
        value["viewCheckpoint"]["t6Counter"]["starts"],
        json!(2),
        "{value}"
    );
    assert_eq!(
        value["cached"]["values"]["t6Counter"]["starts"],
        json!(2),
        "{value}"
    );
    assert!(
        value["summaryKeys"].as_array().is_some_and(
            |keys| keys.contains(&json!("sessionStats")) && !keys.contains(&json!("t6Counter"))
        ),
        "{value}"
    );
    assert!(
        value["afterKeys"]
            .as_array()
            .is_some_and(|keys| keys.contains(&json!("t6Counter"))),
        "{value}"
    );

    let one = tool
        .execute(&ctx, json!({"action": "dispose-one"}))
        .await
        .expect("dispose one")
        .content;
    let one: serde_json::Value = serde_json::from_str(&one).expect("json");
    assert_eq!(one["disposed"], json!("one"), "{one}");
    assert!(
        one["afterKeys"]
            .as_array()
            .is_some_and(|keys| keys.contains(&json!("t6Counter"))),
        "one remaining registrant keeps the shared unit live: {one}"
    );
    let both = tool
        .execute(&ctx, json!({"action": "dispose-both"}))
        .await
        .expect("dispose both")
        .content;
    let both: serde_json::Value = serde_json::from_str(&both).expect("json");
    assert_eq!(both["disposed"], json!("both"), "{both}");
    assert!(
        both["afterKeys"]
            .as_array()
            .is_some_and(|keys| !keys.contains(&json!("t6Counter"))),
        "the last release removes the key from snapshots: {both}"
    );
    assert!(
        dir.path().join("cordis/projection-cache.json").exists(),
        "the projection cache is persisted"
    );
    drop(connection);
    drop(stub);

    // Cold start: same home, final snapshot already at seq 9. The custom unit
    // restores its state from the persisted checkpoint and applies no event.
    let (url, stub) =
        session_bridge_stub(json!({"sessions": [live.clone()]}), live, "bridge-token");
    std::fs::write(
        dir.path().join("cordis/host.json"),
        json!({"url": url, "token": "bridge-token"}).to_string(),
    )
    .expect("host bridge");
    let connection = connect(
        CordisPluginSpec {
            name: "registry".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("reconnect");
    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__registry__probe")
        .expect("probe tool");
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(
        value["applyCalls"],
        json!(0),
        "cached state must be restored without replaying old events: {value}"
    );
    assert_eq!(
        value["snapshot"]["values"]["t6Counter"]["starts"],
        json!(2),
        "{value}"
    );
    assert_eq!(
        value["cached"]["values"]["t6Counter"]["starts"],
        json!(2),
        "{value}"
    );
    drop(stub);
}

/// t6: the sidecar exposes the full redacted event log and thread view:
/// `readEvents`/`eventLog`/`thread`, stable TurnId on events, and side/rewind
/// origins from the journal lineage.
#[tokio::test]
async fn session_thread_and_event_log_surface() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping Cordis sidecar test");
        return;
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let root = json!({
        "id": "ses_root",
        "title": "Root",
        "created_at": "2026-01-01T00:00:00Z",
        "cwd": "/tmp/project",
        "model": "deepseek-flash",
        "last_seq": 4,
        "events": [
            {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_root_1"},
            {"seq": 2, "type": "user/message", "at": "2026-01-01T00:00:00Z", "turn": 1, "turn_id": "turn_root_1", "preview": "root prompt", "source": {"kind": "user"}},
            {"seq": 3, "type": "assistant/message", "at": "2026-01-01T00:00:01Z", "turn": 1, "turn_id": "turn_root_1", "preview": "root answer", "usage": {"input_tokens": 1, "output_tokens": 1, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0}, "latency_ms": 5},
            {"seq": 4, "type": "turn/end", "at": "2026-01-01T00:00:02Z", "turn": 1, "turn_id": "turn_root_1", "reason": "completed"}
        ],
        "parent_session": null,
        "origin": null,
        "delegation_depth": null,
        "root_session": "ses_root"
    });
    let side = json!({
        "id": "ses_side",
        "title": "Side",
        "created_at": "2026-01-01T00:00:01Z",
        "cwd": "/tmp/project",
        "model": "deepseek-flash",
        "last_seq": 1,
        "events": [
            {"seq": 1, "type": "turn/start", "at": "2026-01-01T00:00:01Z", "turn": 1, "turn_id": "turn_side_1"}
        ],
        "parent_session": "ses_root",
        "origin": "side",
        "delegation_depth": 1,
        "root_session": "ses_root"
    });
    let rewind = json!({
        "id": "ses_rewind",
        "title": "Rewind",
        "created_at": "2026-01-01T00:00:02Z",
        "cwd": "/tmp/project",
        "model": "deepseek-flash",
        "last_seq": 0,
        "events": [],
        "parent_session": "ses_root",
        "origin": "rewind",
        "delegation_depth": 1,
        "root_session": "ses_root"
    });
    let snapshot = json!({"sessions": [root, side, rewind]});
    let live = root.clone();
    let (url, stub) = session_bridge_stub(snapshot, live, "bridge-token");
    std::fs::create_dir_all(dir.path().join("cordis")).expect("cordis dir");
    std::fs::write(
        dir.path().join("cordis/host.json"),
        json!({"url": url, "token": "bridge-token"}).to_string(),
    )
    .expect("host bridge");
    std::fs::write(
        dir.path().join("plugin.mjs"),
        r#"
export default {
  apply(ctx) {
    const sessions = ctx.get("sessions");
    ctx.tool({
      name: "probe",
      description: "session event log and thread",
      inputSchema: { type: "object" },
      handler: async () => {
        const parent = sessions.get("ses_root");
        const log = sessions.eventLog("ses_root");
        const events = await parent.readEvents(1, 4);
        const at = parent.eventAt(3);
        const slice = parent.snapshotEvents(2, 4);
        return JSON.stringify({
          log,
          read: events,
          at,
          slice,
          seq: parent.seq,
          inherited: parent.inheritedEventCount,
          thread: sessions.thread("ses_root"),
          side: sessions.thread("ses_side"),
          rewind: sessions.thread("ses_rewind"),
        });
      },
    });
  },
};
"#,
    )
    .expect("plugin");
    let connection = connect(
        CordisPluginSpec {
            name: "threads".into(),
            entry: "plugin.mjs".into(),
            root: dir.path().to_path_buf(),
            env: Default::default(),
            grants: dshr_config::CordisGrants::default(),
            sandbox: dshr_cordis::CordisSandbox::Unconfined,
            startup_timeout_secs: dshr_cordis::DEFAULT_STARTUP_TIMEOUT_SECS,
        },
        dir.path(),
    )
    .await
    .expect("connect");
    tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
    let tool = connection
        .tools
        .iter()
        .find(|tool| tool.name() == "cordis__threads__probe")
        .expect("probe tool");
    let ctx = ToolCtx {
        cwd: dir.path().to_path_buf(),
        session_id: SessionId::new(),
        output_limit: 20_000,
        spill_dir: dir.path().join("spills"),
        cancel: CancellationToken::new(),
        prompt: None,
    };
    let content = tool.execute(&ctx, json!({})).await.expect("call").content;
    let value: serde_json::Value = serde_json::from_str(&content).expect("json");
    assert_eq!(value["log"]["asOfSeq"], json!(4), "{value}");
    assert_eq!(value["log"]["events"].as_array().map(Vec::len), Some(4));
    assert_eq!(value["log"]["events"][0]["type"], json!("turn/start"));
    assert_eq!(value["log"]["events"][0]["seq"], json!(1));
    assert_eq!(
        value["log"]["events"][0]["data"]["turnId"],
        json!("turn_root_1")
    );
    assert_eq!(value["log"]["events"][0]["data"]["turn"], json!(1));
    assert_eq!(
        value["log"]["events"][1]["data"]["content"][0]["text"],
        json!("root prompt")
    );
    assert_eq!(value["read"].as_array().map(Vec::len), Some(3), "{value}");
    assert_eq!(value["at"]["type"], json!("assistant/message"), "{value}");
    assert_eq!(value["at"]["seq"], json!(3), "{value}");
    assert_eq!(value["slice"].as_array().map(Vec::len), Some(2), "{value}");
    assert_eq!(value["seq"], json!(5), "cursor is lastSeq + 1: {value}");
    assert_eq!(value["inherited"], json!(0), "{value}");

    let thread = &value["thread"];
    assert_eq!(thread["rootSession"], json!("ses_root"), "{thread}");
    let children = thread["children"].as_array().expect("children");
    assert_eq!(children.len(), 2, "{thread}");
    assert!(
        children
            .iter()
            .any(|child| child["id"] == "ses_side" && child["origin"] == "side"),
        "{thread}"
    );
    assert!(
        children
            .iter()
            .any(|child| child["id"] == "ses_rewind" && child["origin"] == "rewind"),
        "{thread}"
    );
    let lineage = thread["lineage"].as_array().expect("lineage");
    assert_eq!(lineage.len(), 3, "{thread}");
    let root_lineage = lineage
        .iter()
        .find(|entry| entry["session"]["id"] == "ses_root")
        .expect("root lineage");
    assert_eq!(
        root_lineage["events"][0]["data"]["turnId"],
        json!("turn_root_1")
    );
    assert_eq!(value["side"]["origin"], json!("side"), "{value}");
    assert_eq!(value["side"]["parentSession"], json!("ses_root"), "{value}");
    assert_eq!(value["rewind"]["origin"], json!("rewind"), "{value}");
    assert_eq!(value["rewind"]["rootSession"], json!("ses_root"), "{value}");
    drop(stub);
}
