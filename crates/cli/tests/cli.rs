use assert_cmd::Command;
use predicates::prelude::*;

fn dshr() -> Command {
    Command::cargo_bin("dshr").expect("dshr binary")
}

fn assert_sandbox_backend(report: &serde_json::Value) {
    let sandbox = report["sandbox"].as_str().expect("sandbox string");
    assert!(
        ["seatbelt", "landlock", "appcontainer", "unsupported"]
            .iter()
            .any(|backend| sandbox.starts_with(backend)),
        "unexpected sandbox backend: {sandbox}"
    );
    assert!(
        sandbox.contains("network:"),
        "doctor omits the sandbox network policy: {sandbox}"
    );
    #[cfg(target_os = "windows")]
    assert!(
        sandbox.contains("deny-only"),
        "Windows AppContainer must report --network allow as denied: {sandbox}"
    );
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    assert!(
        sandbox.contains("network: allow|deny"),
        "Unix sandbox backends support --network allow: {sandbox}"
    );
}

#[test]
fn version_is_reported() {
    dshr()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn doctor_json_works_without_config() {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "doctor",
            "--json",
        ])
        .output()
        .expect("run doctor");

    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");
    assert_eq!(report["status"], "ok");
    assert_eq!(report["config_found"], false);
    assert_sandbox_backend(&report);
    assert_eq!(report["provider"], "deepseek-account");
}

#[test]
fn danger_prints_a_warning_and_records_the_security_audit() {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = dshr()
        .current_dir(dir.path())
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--danger",
            "--no-tools",
            "hi",
        ])
        .env_remove("DSH_DEEPSEEK_TOKEN")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("OPENAI_API_KEY")
        .env_remove("ROUTERAI_API_KEY")
        .output()
        .expect("run --danger");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("warning: --danger") && stderr.contains("full access"),
        "missing --danger warning: {stderr}"
    );
    let audit = std::fs::read_to_string(dir.path().join("security-audit.jsonl"))
        .expect("security audit file");
    let entry: serde_json::Value =
        serde_json::from_str(audit.lines().next().expect("audit line")).expect("json");
    assert_eq!(entry["event"], "cli_full_access", "{entry}");
    assert_eq!(entry["surface"], "run", "{entry}");
    assert_eq!(entry["mode"], "danger_full", "{entry}");
    assert_eq!(entry["acknowledge"], "--danger", "{entry}");
}

#[test]
fn config_show_applies_user_layer() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "model:\n  provider: openai-compatible\n  name: deepseek-v4-pro\n",
    )
    .expect("write config");

    let output = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "config",
            "show",
            "--json",
        ])
        .output()
        .expect("run config show");

    assert!(output.status.success());
    let config: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");
    assert_eq!(config["model"]["provider"], "openai-compatible");
    assert_eq!(config["model"]["name"], "deepseek-v4-pro");
}

#[test]
fn schema_is_valid_json() {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "config",
            "show",
            "--schema",
        ])
        .output()
        .expect("run schema");

    assert!(output.status.success());
    let schema: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");
    assert!(schema["properties"]["model"].is_object(), "{schema}");
}

#[test]
fn missing_patch_fails_with_exit_code_2() {
    let dir = tempfile::tempdir().expect("tempdir");
    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "--patch",
            dir.path().join("absent.yaml").to_str().expect("utf8"),
            "config",
            "show",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("patch file does not exist"));
}

#[test]
fn invalid_config_fails_loudly() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("config.yaml"), "tools:\n  max_paralel: 4\n")
        .expect("write config");

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "config",
            "show",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("max_paralel"));
}

#[test]
fn doctor_reports_invalid_config() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("config.yaml"), "version: 2\n").expect("write config");

    dshr()
        .args(["--home", dir.path().to_str().expect("utf8"), "doctor"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("status: error"))
        .stdout(predicate::str::contains("unsupported config version"));
}

#[test]
fn config_show_yaml_by_default() {
    let dir = tempfile::tempdir().expect("tempdir");
    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "config",
            "show",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("version: 1"))
        .stdout(predicate::str::contains("provider: deepseek-account"));
}

fn write_cassette(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("cassette.json");
    std::fs::write(
        &path,
        r#"{"model":"deepseek-flash","chunks":[
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"pong"},
            {"type":"usage","usage":{"input_tokens":5,"output_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}},
            {"type":"done","stop_reason":"end_turn"}]}"#,
    )
    .expect("write cassette");
    path
}

#[test]
fn run_replays_cassette_and_persists_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hi",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("pong"));

    let output = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list sessions");
    let sessions: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");
    assert_eq!(sessions.as_array().expect("array").len(), 1);
    assert_eq!(sessions[0]["turns"], 1);
    assert_eq!(sessions[0]["model"], "deepseek-flash");
}

#[test]
fn run_json_mode_returns_structured_result() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());

    let output = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--json",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hi",
        ])
        .output()
        .expect("run");

    assert!(output.status.success());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).expect("valid json");
    assert_eq!(result["text"], "pong");
    assert_eq!(result["usage"]["input_tokens"], 5);
    assert!(
        result["session_id"]
            .as_str()
            .expect("id")
            .starts_with("ses_")
    );
}

#[test]
fn sessions_export_markdown_contains_turn() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hi",
        ])
        .assert()
        .success();

    let listed = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    let id = sessions[0]["id"].as_str().expect("id");

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "export",
            id,
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("## User"))
        .stdout(predicate::str::contains("pong"));
}

#[test]
fn run_records_a_replayable_cassette() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());
    let recorded = dir.path().join("recorded.json");

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--record",
            recorded.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hi",
        ])
        .assert()
        .success();

    let text = std::fs::read_to_string(&recorded).expect("recorded cassette");
    let value: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(value["model"], "deepseek-flash");
    let calls = value["calls"].as_array().expect("calls");
    assert_eq!(calls.len(), 1);
    assert!(calls[0].as_array().expect("chunks").len() >= 2);

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            recorded.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "again",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("pong"));
}

#[test]
fn run_resumes_existing_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args([
            "--home",
            home,
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "first",
        ])
        .assert()
        .success();

    let listed = dshr()
        .args(["--home", home, "sessions", "list", "--json"])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    let id = sessions[0]["id"].as_str().expect("id");

    dshr()
        .args([
            "--home",
            home,
            "run",
            "--session",
            id,
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "second",
        ])
        .assert()
        .success();

    let shown = dshr()
        .args(["--home", home, "sessions", "show", id])
        .output()
        .expect("show");
    let text = String::from_utf8_lossy(&shown.stdout);
    assert_eq!(text.matches("## User").count(), 2, "{text}");
    assert_eq!(text.matches("## Assistant").count(), 2, "{text}");
}

#[test]
fn run_executes_tool_loop_from_cassette() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = dir.path().join("tools.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"read"},
            {"type":"tool_input_delta","index":0,"json":"{\"path\":\"Cargo.toml\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("write cassette");

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "read",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    let listed = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(sessions[0]["turns"], 1);
}

#[test]
fn sessions_support_title_search_fork_and_rewind() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());
    let home = dir.path().to_str().expect("utf8");

    for prompt in ["first", "second"] {
        dshr()
            .args([
                "--home",
                home,
                "run",
                "--cassette",
                cassette.to_str().expect("utf8"),
                "--model",
                "deepseek-flash",
                prompt,
            ])
            .assert()
            .success();
    }

    let listed = dshr()
        .args(["--home", home, "sessions", "list", "--json"])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    let id = sessions[0]["id"].as_str().expect("id");

    dshr()
        .args(["--home", home, "sessions", "title", id, "demo"])
        .assert()
        .success()
        .stdout(predicate::str::contains("demo"));

    let searched = dshr()
        .args(["--home", home, "sessions", "search", "pong", "--json"])
        .output()
        .expect("search");
    let hits: serde_json::Value = serde_json::from_slice(&searched.stdout).expect("json");
    assert!(hits.as_array().expect("hits").len() >= 2);

    let forked = dshr()
        .args(["--home", home, "sessions", "fork", id, "--at", "5"])
        .output()
        .expect("fork");
    let fork_id = String::from_utf8_lossy(&forked.stdout).trim().to_owned();
    assert!(fork_id.starts_with("ses_"));

    dshr()
        .args(["--home", home, "sessions", "rewind", id, "--turn", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 turn(s)"));

    let shown = dshr()
        .args(["--home", home, "sessions", "show", id])
        .output()
        .expect("show");
    let text = String::from_utf8_lossy(&shown.stdout);
    assert_eq!(text.matches("## User").count(), 1, "{text}");
}

#[test]
fn prompt_includes_agents_md_and_skills() {
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().join("home");
    let project = dir.path().join("project");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::create_dir_all(&project).expect("project");
    std::fs::write(project.join("AGENTS.md"), "PROJECT RULES").expect("agents");
    let skill = home.join("skills/rust");
    std::fs::create_dir_all(&skill).expect("skill dir");
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: rust\ndescription: Rust guidelines\n---\nUse cargo fmt.\n",
    )
    .expect("skill");

    let output = dshr()
        .current_dir(&project)
        .args(["--home", home.to_str().expect("utf8"), "prompt"])
        .output()
        .expect("prompt");
    assert!(output.status.success());
    let prompt = String::from_utf8_lossy(&output.stdout);
    assert!(prompt.contains("PROJECT RULES"), "{prompt}");
    assert!(prompt.contains("rust: Rust guidelines"), "{prompt}");
    assert!(prompt.contains("- read"), "{prompt}");
    assert!(prompt.contains("- skill"), "{prompt}");
}

#[test]
fn mcp_failure_does_not_block_prompt() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "mcp:\n  servers:\n    - name: broken\n      command: dshr-no-such-command\n",
    )
    .expect("config");

    dshr()
        .args(["--home", dir.path().to_str().expect("utf8"), "prompt"])
        .assert()
        .success()
        .stdout(predicate::str::contains("## Tools"));
}

#[test]
fn run_delegates_to_subagent_from_cassette() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = dir.path().join("subagent.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"subagent"},
            {"type":"tool_input_delta","index":0,"json":"{\"prompt\":\"child task\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"child result"},
            {"type":"done","stop_reason":"end_turn"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("cassette");

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--danger",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "delegate",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    let listed = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(sessions.as_array().expect("sessions").len(), 2);

    let searched = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "search",
            "child result",
            "--json",
        ])
        .output()
        .expect("search");
    let hits: serde_json::Value = serde_json::from_slice(&searched.stdout).expect("json");
    assert!(!hits.as_array().expect("hits").is_empty());
}

#[test]
fn plugin_manager_adds_lists_and_removes_mcp_servers() {
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args([
            "--home",
            home,
            "plugin",
            "add",
            "fs",
            "--command",
            "npx",
            "--arg",
            "-y",
            "--arg",
            "@modelcontextprotocol/server-filesystem",
            "--arg",
            ".",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("platform sandbox"));

    let listed = dshr()
        .args(["--home", home, "plugin", "list", "--json"])
        .output()
        .expect("list");
    let servers: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(servers[0]["name"], "fs");
    assert_eq!(servers[0]["command"], "npx");

    dshr()
        .args(["--home", home, "plugin", "remove", "fs"])
        .assert()
        .success();

    dshr()
        .args(["--home", home, "plugin", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("(no plugins)"));
}

/// Whether the current test environment can actually run the platform sandbox.
fn sandbox_live_usable() -> bool {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("/usr/bin/sandbox-exec")
            .args(["-p", "(version 1)(allow default)", "/usr/bin/true"])
            .status()
            .is_ok_and(|status| status.success())
    }
    #[cfg(target_os = "linux")]
    {
        dshr_sandbox::landlock_v3_available()
    }
    #[cfg(target_os = "windows")]
    {
        dshr_sandbox::Sandbox::platform_backend().available()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        false
    }
}

fn user_home_dir() -> std::path::PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(std::path::PathBuf::from)
        .expect("user home")
}

/// A stdio MCP server is spawned behind the platform sandbox: a write outside
/// the workspace is denied while the process still runs.
#[test]
fn mcp_server_runs_in_the_platform_sandbox() {
    if !sandbox_live_usable() {
        eprintln!("skip: platform sandbox is unavailable in this environment");
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    let outside = user_home_dir().join(format!(
        "dshr-mcp-escape-{}.txt",
        uuid::Uuid::new_v4().simple()
    ));
    let marker = project.join("mcp-ran.txt");
    let (command, arg, script) = if cfg!(windows) {
        (
            "cmd",
            "/C",
            format!(
                "echo ran>mcp-ran.txt & echo no>\"{}\" & exit /b 1",
                outside.display()
            ),
        )
    } else {
        (
            "sh",
            "-c",
            format!(
                "echo ran > mcp-ran.txt; echo no > '{}'; exit 1",
                outside.display()
            ),
        )
    };
    let config = format!(
        "mcp:\n  servers:\n    - name: probe\n      command: {}\n      args:\n        - {}\n        - {}\n",
        serde_json::to_string(command).expect("command"),
        serde_json::to_string(arg).expect("arg"),
        serde_json::to_string(&script).expect("script"),
    );
    std::fs::write(home.path().join("config.yaml"), config).expect("config");

    dshr()
        .current_dir(&project)
        .args(["--home", home.path().to_str().expect("utf8"), "prompt"])
        .assert()
        .success();

    assert_eq!(
        std::fs::read_to_string(&marker).unwrap_or_default().trim(),
        "ran",
        "the MCP server command did not run under the sandbox"
    );
    assert!(
        !outside.exists(),
        "MCP server escaped the sandbox: {}",
        outside.display()
    );
    let _ = std::fs::remove_file(&outside);
}

fn live_required() -> bool {
    std::env::var("DSHR_REQUIRE_LIVE").is_ok_and(|value| value == "1")
}

fn node_for_live_test() -> std::ffi::OsString {
    std::env::var_os("DSHR_NODE")
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "node".into())
}

/// The Cordis Node sidecar is spawned behind the platform sandbox: a plugin
/// write outside the workspace is denied while the sidecar still registers.
#[test]
fn cordis_sidecar_runs_in_the_platform_sandbox() {
    if !sandbox_live_usable() {
        if live_required() {
            panic!(
                "DSHR_REQUIRE_LIVE=1 but the platform sandbox is unavailable in this environment"
            );
        }
        eprintln!("skip: platform sandbox is unavailable in this environment");
        return;
    }
    let node_ready = std::process::Command::new(node_for_live_test())
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !node_ready {
        if live_required() {
            panic!("DSHR_REQUIRE_LIVE=1 but node is not installed (set DSHR_NODE)");
        }
        eprintln!("skip: node is not installed");
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    let outside = user_home_dir().join(format!(
        "dshr-cordis-escape-{}.txt",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::write(
        project.join("plugin.mjs"),
        r#"
import fs from "node:fs/promises";
export default {
  async apply(ctx) {
    let result = "WROTE";
    try {
      await fs.writeFile(process.env.DSHR_TEST_OUTSIDE, "no");
    } catch {
      result = "DENIED";
    }
    await fs.writeFile("cordis-marker.txt", result);
    ctx.tool({
      name: "probe",
      description: "probe",
      inputSchema: { type: "object" },
      handler: () => result,
    });
  },
};
"#,
    )
    .expect("plugin");
    let config = format!(
        "plugins:\n  cordis:\n    - name: probe\n      entry: plugin.mjs\n      enabled: true\n      env:\n        DSHR_TEST_OUTSIDE: {}\n",
        serde_json::to_string(&outside.display().to_string()).expect("outside"),
    );
    std::fs::write(home.path().join("config.yaml"), config).expect("config");

    let output = dshr()
        .current_dir(&project)
        .args(["--home", home.path().to_str().expect("utf8"), "prompt"])
        .output()
        .expect("prompt");
    assert!(
        output.status.success(),
        "prompt failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let marker = std::fs::read_to_string(project.join("cordis-marker.txt"));
    if marker.is_err() {
        // A real escape (the outside file exists) is always a failure.
        assert!(
            !outside.exists(),
            "Cordis sidecar escaped the sandbox: {}",
            outside.display()
        );
        // `DSHR_REQUIRE_LIVE=1` is the acceptance mode: a missing marker means
        // the sidecar did not start, which must fail rather than softly skip.
        if live_required() {
            panic!(
                "DSHR_REQUIRE_LIVE=1 but the Cordis sidecar did not start under the platform sandbox (marker {} is missing); stderr:\n{}",
                project.join("cordis-marker.txt").display(),
                String::from_utf8_lossy(&output.stderr)
            );
        }
        // Outside a required-live run, Node may be unable to start under a
        // nested sandbox in some environments; report the skip explicitly.
        eprintln!("skip: the Cordis sidecar did not start under the platform sandbox");
        return;
    }
    assert_eq!(marker.expect("marker").trim(), "DENIED");
    assert!(
        !outside.exists(),
        "Cordis sidecar escaped the sandbox: {}",
        outside.display()
    );
    let _ = std::fs::remove_file(&outside);
}

/// `danger-full-access` is the explicit opt-out and must be announced.
#[test]
fn mcp_danger_full_access_prints_an_explicit_warning() {
    let home = tempfile::tempdir().expect("home");
    std::fs::write(
        home.path().join("config.yaml"),
        "mcp:\n  servers:\n    - name: broken\n      command: dshr-no-such-command\n      sandbox:\n        mode: danger-full-access\n",
    )
    .expect("config");
    dshr()
        .args(["--home", home.path().to_str().expect("utf8"), "prompt"])
        .assert()
        .success()
        .stderr(predicate::str::contains("outside the platform sandbox"))
        .stderr(predicate::str::contains("danger-full-access"));
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn sandbox_blocks_writes_outside_workspace() {
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    let outside = format!("dshr-outside-{}.txt", uuid::Uuid::new_v4().simple());
    let command = if cfg!(windows) {
        format!("cd /d \"%USERPROFILE%\" && echo no > {outside}")
    } else {
        format!("cd \"$HOME\" && echo no > {outside}")
    };
    let cassette = home.path().join("sandbox.json");
    let cassette_json = serde_json::json!({
        "model": "deepseek-flash",
        "calls": [
            [
                {"type": "start", "model": "deepseek-flash"},
                {"type": "tool_use_start", "index": 0, "id": "call_1", "name": "bash"},
                {"type": "tool_input_delta", "index": 0, "json": serde_json::json!({"command": command}).to_string()},
                {"type": "done", "stop_reason": "tool_use"}
            ],
            [
                {"type": "start", "model": "deepseek-flash"},
                {"type": "text_delta", "text": "done"},
                {"type": "done", "stop_reason": "end_turn"}
            ]
        ]
    });
    std::fs::write(&cassette, serde_json::to_vec(&cassette_json).expect("json")).expect("cassette");

    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--yes",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "try escape",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    let user_home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(std::path::PathBuf::from)
        .expect("user home");
    assert!(!user_home.join(&outside).exists());
}

/// Landlock ABI v3 (TRUNCATE) landed in Linux 6.2. The sandbox fails closed on
/// kernels that cannot enforce it, so the test only means something on a kernel
/// with the full ABI available.
#[cfg(target_os = "linux")]
fn landlock_v3_available() -> bool {
    dshr_sandbox::landlock_v3_available()
}

#[cfg(target_os = "linux")]
fn landlock_v5_available() -> bool {
    dshr_sandbox::landlock_v5_available()
}

#[cfg(target_os = "linux")]
#[test]
fn sandbox_denies_truncate_outside_workspace() {
    if !landlock_v3_available() {
        eprintln!("skip: Landlock ABI v3 (Linux 6.2+ with Landlock) is unavailable");
        return;
    }
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("skip: python3 is unavailable");
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    // workspace-write also allows the child's temp directory. Point TMPDIR at
    // a dedicated directory inside home so the file below stays outside both
    // the workspace and the temp tree; otherwise the test would only prove
    // that /tmp is writable.
    let sandbox_tmp = home.path().join("tmp");
    std::fs::create_dir_all(&sandbox_tmp).expect("tmp");
    // The file lives outside the workspace and is writable by the user; only
    // the Landlock TRUNCATE right can stop truncate(2)/ftruncate(2).
    let outside = home.path().join("outside.txt");
    std::fs::write(&outside, "keep").expect("outside");
    let script = project.join("truncate.py");
    std::fs::write(
        &script,
        format!(
            "import os\ntry:\n    os.truncate({:?}, 0)\n    open('result.txt', 'w').write('ALLOWED')\nexcept PermissionError:\n    open('result.txt', 'w').write('DENIED')\n",
            outside.display().to_string()
        ),
    )
    .expect("script");

    let cassette = home.path().join("truncate.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"bash"},
            {"type":"tool_input_delta","index":0,"json":"{\"command\":\"python3 truncate.py\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("cassette");

    dshr()
        .current_dir(&project)
        .env("TMPDIR", &sandbox_tmp)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--yes",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "try truncate",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    assert_eq!(
        std::fs::read_to_string(&outside).expect("outside"),
        "keep",
        "truncate(2) escaped the sandbox"
    );
    // The script must actually have run under the sandbox: if the helper failed
    // closed before exec (exit 125) the file would be missing and the unchanged
    // outside file alone would not prove anything.
    assert_eq!(
        std::fs::read_to_string(project.join("result.txt")).expect("result"),
        "DENIED",
        "truncate denial was not observed by the sandboxed command"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn landlock_denies_symlink_escape() {
    if !landlock_v3_available() {
        eprintln!("skip: Landlock ABI v3 (Linux 6.2+ with Landlock) is unavailable");
        return;
    }
    let base = tempfile::tempdir().expect("base");
    let workspace = base.path().join("ws");
    let outside = base.path().join("outside");
    let tmp = base.path().join("tmp");
    std::fs::create_dir_all(&workspace).expect("ws");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::create_dir_all(&tmp).expect("tmp");
    std::os::unix::fs::symlink(&outside, workspace.join("escape")).expect("symlink");

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_dshr"))
        .env("TMPDIR", &tmp)
        .current_dir(&workspace)
        .args([
            "__sandbox-exec",
            "--mode",
            "workspace-write",
            "--workspace",
            workspace.to_str().expect("workspace path is UTF-8"),
            "--network",
            "deny",
            "--",
            "sh",
            "-c",
            "if printf no > escape/pwned.txt; then echo ALLOWED > result.txt; else echo DENIED > result.txt; fi",
        ])
        .output()
        .expect("sandbox exec");
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("result.txt"))
            .expect("result")
            .trim(),
        "DENIED",
        "symlink escape write was not denied"
    );
    assert!(
        !outside.join("pwned.txt").exists(),
        "symlink escape wrote outside the workspace"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn landlock_protected_read_scope_denies_secrets_and_allows_workspace() {
    if !landlock_v3_available() {
        eprintln!("skip: Landlock ABI v3 (Linux 6.2+ with Landlock) is unavailable");
        return;
    }
    let base = tempfile::tempdir().expect("base");
    let workspace = base.path().join("ws");
    let outside = base.path().join("outside");
    let tmp = base.path().join("tmp");
    std::fs::create_dir_all(&workspace).expect("ws");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::create_dir_all(&tmp).expect("tmp");
    std::fs::write(workspace.join(".env"), "WORKSPACE_SECRET=1\n").expect("workspace env");
    std::fs::write(workspace.join("main.rs"), "fn main() {}\n").expect("main");
    std::fs::write(outside.join(".env"), "OUTSIDE_SECRET=1\n").expect("outside env");
    std::fs::write(outside.join("plain.txt"), "plain\n").expect("plain");

    let script = format!(
        "if cat '.env' >/dev/null 2>&1; then echo READ > ws_env.txt; else echo DENIED > ws_env.txt; fi; \
         if cat '{}' >/dev/null 2>&1; then echo READ > out_env.txt; else echo DENIED > out_env.txt; fi; \
         if cat '{}' >/dev/null 2>&1; then echo READ > out_plain.txt; else echo DENIED > out_plain.txt; fi; \
         cat main.rs > seen.txt",
        outside.join(".env").display(),
        outside.join("plain.txt").display()
    );

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_dshr"))
        .env("TMPDIR", &tmp)
        .current_dir(&workspace)
        .args([
            "__sandbox-exec",
            "--mode",
            "workspace-write",
            "--workspace",
            workspace.to_str().expect("workspace path is UTF-8"),
            "--network",
            "deny",
            "--read-scope",
            "protected",
            "--readable",
            outside.to_str().expect("outside path is UTF-8"),
            "--",
            "sh",
            "-c",
        ])
        .arg(&script)
        .output()
        .expect("sandbox exec");
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("seen.txt")).expect("seen"),
        "fn main() {}\n"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("ws_env.txt")).expect("marker"),
        "DENIED\n"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("out_env.txt")).expect("marker"),
        "DENIED\n"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("out_plain.txt")).expect("marker"),
        "READ\n"
    );

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_dshr"))
        .env("TMPDIR", &tmp)
        .current_dir(&workspace)
        .args([
            "__sandbox-exec",
            "--mode",
            "workspace-write",
            "--workspace",
            workspace.to_str().expect("workspace path is UTF-8"),
            "--network",
            "deny",
            "--read-scope",
            "unrestricted",
            "--",
            "sh",
            "-c",
            &script,
        ])
        .output()
        .expect("sandbox exec");
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("ws_env.txt")).expect("marker"),
        "READ\n"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("out_env.txt")).expect("marker"),
        "READ\n"
    );
}

#[test]
fn run_executes_workflow_from_cassette() {
    let home = tempfile::tempdir().expect("home");
    let project = tempfile::tempdir().expect("project");
    let workflow_dir = project.path().join(".dshr/workflows");
    std::fs::create_dir_all(&workflow_dir).expect("workflow dir");
    std::fs::write(
        workflow_dir.join("demo.yaml"),
        "name: demo\nsteps:\n  - id: a\n    prompt: do the work\n",
    )
    .expect("workflow");

    let cassette = home.path().join("workflow.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"workflow"},
            {"type":"tool_input_delta","index":0,"json":"{\"name\":\"demo\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"child result"},
            {"type":"done","stop_reason":"end_turn"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("cassette");

    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--danger",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "use workflow demo",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    let listed = dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(sessions.as_array().expect("sessions").len(), 2);
}

#[test]
fn run_executes_agent_team_from_cassette() {
    let home = tempfile::tempdir().expect("home");
    let project = tempfile::tempdir().expect("project");
    let team_dir = project.path().join(".dshr/teams");
    std::fs::create_dir_all(&team_dir).expect("team dir");
    std::fs::write(
        team_dir.join("demo.yaml"),
        "name: demo\nworkers: 1\ntasks:\n  - id: a\n    title: A\n    prompt: do a\n",
    )
    .expect("team");

    let cassette = home.path().join("team.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"team"},
            {"type":"tool_input_delta","index":0,"json":"{\"name\":\"demo\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"task a result"},
            {"type":"done","stop_reason":"end_turn"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("cassette");

    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--danger",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "use team demo",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    let listed = dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(sessions.as_array().expect("sessions").len(), 2);
}

#[test]
fn schedule_add_list_disable_and_remove() {
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args([
            "--home",
            home,
            "schedule",
            "add",
            "--name",
            "sch_demo",
            "--cron",
            "0 */5 * * * *",
            "--prompt",
            "hello",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("added sch_demo"));

    dshr()
        .args(["--home", home, "schedule", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("sch_demo").and(predicate::str::contains("enabled")));

    dshr()
        .args(["--home", home, "schedule", "disable", "sch_demo"])
        .assert()
        .success();

    dshr()
        .args(["--home", home, "schedule", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("disabled"));

    dshr()
        .args(["--home", home, "schedule", "remove", "sch_demo"])
        .assert()
        .success();

    dshr()
        .args(["--home", home, "schedule", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("(no schedules)"));
}

#[test]
fn schedule_run_due_executes_and_advances() {
    let home = tempfile::tempdir().expect("home");
    std::fs::write(home.path().join("schedules.yaml"), "[]").expect("schedules");

    let cassette = home.path().join("schedule.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[[
          {"type":"start","model":"deepseek-flash"},
          {"type":"text_delta","text":"scheduled ok"},
          {"type":"done","stop_reason":"end_turn"}
        ]]}"#,
    )
    .expect("cassette");

    std::fs::write(home.path().join("schedules.yaml"), "[]").expect("schedules");
    // Insert a due entry after the store has a valid file.
    std::fs::write(
        home.path().join("schedules.yaml"),
        r#"- id: sch_test
  cron: "0 */5 * * * *"
  prompt: hello
  enabled: true
  next_run: "2020-01-01T00:00:00Z"
"#,
    )
    .expect("due schedule");

    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "schedule",
            "run-due",
            "--now",
            "2030-01-01T00:00:00Z",
            "--cassette",
            cassette.to_str().expect("utf8"),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("ran sch_test: scheduled ok"));

    let stored = std::fs::read_to_string(home.path().join("schedules.yaml")).expect("read");
    assert!(stored.contains("2030-01-01T00:05:00Z"), "{stored}");

    let listed = dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(sessions.as_array().expect("sessions").len(), 1);
    assert_eq!(sessions[0]["title"], "schedule: sch_test");
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn sandbox_allows_workspace_write() {
    // A nested macOS agent sandbox cannot apply another seatbelt profile
    // (`sandbox_apply: Operation not permitted`); the scenario runs in CI and
    // in a normal terminal, but skipping it here is better than a false red.
    #[cfg(target_os = "macos")]
    {
        let usable = std::process::Command::new("/usr/bin/sandbox-exec")
            .args(["-p", "(version 1)(allow default)", "/usr/bin/true"])
            .status()
            .is_ok_and(|status| status.success());
        if !usable {
            eprintln!("skip: nested sandbox-exec is unavailable in this environment");
            return;
        }
    }
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    let cassette = home.path().join("sandbox-inside.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"bash"},
            {"type":"tool_input_delta","index":0,"json":"{\"command\":\"echo ok > inside-sandbox.txt\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("cassette");

    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--yes",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "write inside",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    assert!(project.join("inside-sandbox.txt").exists());
}

/// The `sandbox.read_scope` config reaches the bash-tool sandbox: the default
/// protected policy denies `.env`, while an explicit `unrestricted` opt-out
/// allows it.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn config_read_scope_denies_and_allows_secrets() {
    if !sandbox_live_usable() {
        eprintln!("skip: platform sandbox is unavailable in this environment");
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    std::fs::write(project.join(".env"), "SECRET=1\n").expect(".env");
    std::fs::write(project.join("ok.txt"), "ok\n").expect("ok");
    let command = "if cat .env >/dev/null 2>&1; then echo READ > result.txt; else echo DENIED > result.txt; fi; cat ok.txt > ok-seen.txt";
    let cassette = home.path().join("read-scope.json");
    let calls = serde_json::json!({
        "model": "deepseek-flash",
        "calls": [
            [
                {"type": "start", "model": "deepseek-flash"},
                {"type": "tool_use_start", "index": 0, "id": "call_1", "name": "bash"},
                {"type": "tool_input_delta", "index": 0, "json": serde_json::json!({"command": command}).to_string()},
                {"type": "done", "stop_reason": "tool_use"}
            ],
            [
                {"type": "start", "model": "deepseek-flash"},
                {"type": "text_delta", "text": "done"},
                {"type": "done", "stop_reason": "end_turn"}
            ]
        ]
    });
    std::fs::write(&cassette, serde_json::to_vec(&calls).expect("json")).expect("cassette");

    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--yes",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "read check",
        ])
        .assert()
        .success();
    assert_eq!(
        std::fs::read_to_string(project.join("result.txt")).expect("result"),
        "DENIED\n"
    );
    assert_eq!(
        std::fs::read_to_string(project.join("ok-seen.txt")).expect("ok seen"),
        "ok\n"
    );

    std::fs::write(
        home.path().join("config.yaml"),
        "sandbox:\n  read_scope: unrestricted\n",
    )
    .expect("config");
    std::fs::remove_file(project.join("result.txt")).expect("remove result");
    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--yes",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "read check",
        ])
        .assert()
        .success();
    assert_eq!(
        std::fs::read_to_string(project.join("result.txt")).expect("result"),
        "READ\n"
    );
}

#[test]
fn prompt_respects_tool_allowlist() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("config.yaml"),
        "tools:\n  allowed: [read]\n",
    )
    .expect("config");

    dshr()
        .args(["--home", dir.path().to_str().expect("utf8"), "prompt"])
        .assert()
        .success()
        .stdout(predicate::str::contains("- read"))
        .stdout(predicate::str::contains("- bash").not());
}

#[test]
fn run_sets_title_from_first_prompt() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = dir.path().join("title.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[[
          {"type":"start","model":"deepseek-flash"},
          {"type":"text_delta","text":"ok"},
          {"type":"done","stop_reason":"end_turn"}
        ]]}"#,
    )
    .expect("cassette");

    dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "title me",
        ])
        .assert()
        .success();

    let listed = dshr()
        .args([
            "--home",
            dir.path().to_str().expect("utf8"),
            "sessions",
            "list",
            "--json",
        ])
        .output()
        .expect("list");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(sessions[0]["title"], "title me");
}

#[cfg(target_os = "linux")]
#[test]
fn landlock_v5_denies_ioctl_on_device_outside_workspace() {
    if !landlock_v5_available() {
        eprintln!("skip: Landlock ABI v5 (Linux 6.10+ with Landlock) is unavailable");
        return;
    }
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("skip: python3 is unavailable");
        return;
    }
    let base = tempfile::tempdir().expect("base");
    let workspace = base.path().join("ws");
    let tmp = base.path().join("tmp");
    std::fs::create_dir_all(&workspace).expect("ws");
    std::fs::create_dir_all(&tmp).expect("tmp");
    let script = workspace.join("ioctl_probe.py");
    std::fs::write(
        &script,
        "import fcntl, os\nfd = os.open('/dev/zero', os.O_RDONLY)\ntry:\n    fcntl.ioctl(fd, 0x5413, b'\\0' * 8)\n    open('result.txt', 'w').write('ALLOWED')\nexcept PermissionError:\n    open('result.txt', 'w').write('DENIED')\nexcept OSError as error:\n    open('result.txt', 'w').write(f'ERROR {error.errno}')\n",
    )
    .expect("script");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_dshr"))
        .env("TMPDIR", &tmp)
        .current_dir(&workspace)
        .args([
            "__sandbox-exec",
            "--mode",
            "workspace-write",
            "--workspace",
            workspace.to_str().expect("workspace path is UTF-8"),
            "--network",
            "deny",
            "--",
            "python3",
            "ioctl_probe.py",
        ])
        .output()
        .expect("sandbox exec");
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("result.txt")).expect("result"),
        "DENIED",
        "ioctl on /dev/zero outside the allowed paths was not denied"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn sandbox_blocks_network_syscalls() {
    let home = tempfile::tempdir().expect("home");
    let project = home.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    let cassette = home.path().join("network.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"tool_use_start","index":0,"id":"call_1","name":"bash"},
            {"type":"tool_input_delta","index":0,"json":"{\"command\":\"python3 -c 'import socket; socket.socket()'\"}"},
            {"type":"done","stop_reason":"tool_use"}
          ],
          [
            {"type":"start","model":"deepseek-flash"},
            {"type":"text_delta","text":"done"},
            {"type":"done","stop_reason":"end_turn"}
          ]
        ]}"#,
    )
    .expect("cassette");

    dshr()
        .current_dir(&project)
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "run",
            "--yes",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "network check",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("done"));

    assert!(contains_text(
        &home.path().join("sessions"),
        "Operation not permitted"
    ));
}

#[cfg(target_os = "linux")]
fn contains_text(dir: &std::path::Path, needle: &str) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if contains_text(&path, needle) {
                return true;
            }
        } else if std::fs::read_to_string(&path).is_ok_and(|text| text.contains(needle)) {
            return true;
        }
    }
    false
}

#[test]
fn plugin_manager_supports_http_servers() {
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args([
            "--home",
            home,
            "plugin",
            "add",
            "remote",
            "--url",
            "https://mcp.example.com/mcp",
        ])
        .assert()
        .success();

    let listed = dshr()
        .args(["--home", home, "plugin", "list", "--json"])
        .output()
        .expect("list");
    let servers: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    assert_eq!(servers[0]["url"], "https://mcp.example.com/mcp");
}

#[test]
fn sessions_reindex_and_fts_search() {
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().to_str().expect("utf8");
    let cassette = dir.path().join("fts.json");
    std::fs::write(
        &cassette,
        r#"{"model":"deepseek-flash","calls":[[
          {"type":"start","model":"deepseek-flash"},
          {"type":"text_delta","text":"fts unique needle"},
          {"type":"done","stop_reason":"end_turn"}
        ]]}"#,
    )
    .expect("cassette");

    dshr()
        .args([
            "--home",
            home,
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hello",
        ])
        .assert()
        .success();

    dshr()
        .args(["--home", home, "sessions", "reindex"])
        .assert()
        .success()
        .stdout(predicate::str::contains("indexed"));

    dshr()
        .args([
            "--home",
            home,
            "sessions",
            "search",
            "unique needle",
            "--fts",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("unique needle"));
}

#[test]
fn cli_help_and_outputs_follow_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args(["--home", home, "--lang", "ru", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Плагины MCP и подпись WASM"));

    dshr()
        .args(["--home", home, "--lang", "ru", "sessions", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("СОЗДАНА"));

    dshr()
        .args([
            "--home", home, "--lang", "ru", "sessions", "search", "missing",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("совпадений"));

    dshr()
        .args(["--home", home, "sessions", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("CREATED"));

    dshr()
        .args(["--lang", "ru", "serve", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Порт (0 — свободный)"));

    dshr()
        .args(["--lang", "ru", "schedule", "add", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Cron-выражение"));
}

#[test]
fn release_keygen_sign_and_verify() {
    let dir = tempfile::tempdir().expect("tempdir");
    let key = dir.path().join("release.key");
    dshr()
        .args(["release", "keygen", "--out"])
        .arg(&key)
        .assert()
        .success();
    let secret = std::fs::read_to_string(&key).expect("key");
    let public = dshr()
        .args(["release", "public-key", "--key", secret.trim()])
        .output()
        .expect("public key");
    assert!(public.status.success());
    let public = String::from_utf8(public.stdout).expect("utf8");
    let public = public.trim();
    assert_eq!(public.len(), 64, "{public}");

    let artifact = dir.path().join("SHA256SUMS");
    std::fs::write(&artifact, b"artifact contents\n").expect("artifact");
    dshr()
        .env("DSHR_RELEASE_KEY", secret.trim())
        .args(["release", "sign"])
        .arg(&artifact)
        .assert()
        .success();
    let signature = dir.path().join("SHA256SUMS.sig");
    dshr()
        .args(["release", "verify"])
        .arg(&artifact)
        .args(["--signature"])
        .arg(&signature)
        .args(["--key", public])
        .assert()
        .success();

    std::fs::write(&artifact, b"tampered\n").expect("tamper");
    dshr()
        .args(["release", "verify"])
        .arg(&artifact)
        .args(["--signature"])
        .arg(&signature)
        .args(["--key", public])
        .assert()
        .failure();
}

#[test]
fn safe_mode_skips_external_plugins() {
    let dir = tempfile::tempdir().expect("tempdir");
    let cassette = write_cassette(dir.path());
    dshr()
        .env("RUST_LOG", "warn")
        .args([
            "--safe-mode",
            "--home",
            dir.path().to_str().expect("utf8"),
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "hello",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("safe mode: skipping WASM plugins"))
        .stderr(predicate::str::contains("safe mode: skipping MCP plugins"));
}

fn run_cassette_session(home: &str, dir: &std::path::Path, prompt: &str) -> String {
    let cassette = write_cassette(dir);
    dshr()
        .args([
            "--home",
            home,
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            prompt,
        ])
        .assert()
        .success();
    let listed = dshr()
        .args(["--home", home, "sessions", "list", "--json"])
        .output()
        .expect("list sessions");
    let sessions: serde_json::Value = serde_json::from_slice(&listed.stdout).expect("json");
    sessions[0]["id"].as_str().expect("id").to_owned()
}

#[test]
fn sessions_list_empty_state_follows_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args(["--home", home, "--lang", "ru", "sessions", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("СОЗДАНА"))
        .stdout(predicate::str::contains("(сессий нет)"))
        .stdout(predicate::str::contains("CREATED").not());

    dshr()
        .args(["--home", home, "--lang", "en", "sessions", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("CREATED"))
        .stdout(predicate::str::contains("(no sessions)"))
        .stdout(predicate::str::contains("СОЗДАНА").not());
}

#[test]
fn sessions_show_and_export_follow_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");
    let id = run_cassette_session(home, dir.path(), "hi");

    dshr()
        .args(["--home", home, "--lang", "ru", "sessions", "show"])
        .arg(&id)
        .assert()
        .success()
        .stdout(predicate::str::contains("создана:"))
        .stdout(predicate::str::contains("провайдер:"))
        .stdout(predicate::str::contains("## Пользователь"))
        .stdout(predicate::str::contains("## Ассистент"));

    dshr()
        .args(["--home", home, "--lang", "en", "sessions", "show"])
        .arg(&id)
        .assert()
        .success()
        .stdout(predicate::str::contains("created:"))
        .stdout(predicate::str::contains("provider:"))
        .stdout(predicate::str::contains("## User"))
        .stdout(predicate::str::contains("## Assistant"));

    dshr()
        .args(["--home", home, "--lang", "ru", "sessions", "export"])
        .arg(&id)
        .assert()
        .success()
        .stdout(predicate::str::contains("# Сессия"))
        .stdout(predicate::str::contains("- создана:"))
        .stdout(predicate::str::contains("## Пользователь"));

    dshr()
        .args(["--home", home, "--lang", "en", "sessions", "export"])
        .arg(&id)
        .assert()
        .success()
        .stdout(predicate::str::contains("# Session"))
        .stdout(predicate::str::contains("## User"))
        .stdout(predicate::str::contains("## Пользователь").not());
}

#[test]
fn plugin_list_all_json_is_empty_on_fresh_home() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");
    dshr()
        .args([
            "--home", home, "--lang", "en", "plugin", "list", "--all", "--json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("[]"));
}

#[test]
fn plugin_list_and_keygen_messages_follow_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args(["--home", home, "--lang", "ru", "plugin", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("(плагинов нет)"));

    dshr()
        .args(["--home", home, "--lang", "en", "plugin", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("(no plugins)"));

    let key = dir.path().join("plugin.key");
    dshr()
        .args(["--home", home, "--lang", "ru", "plugin", "keygen", "--out"])
        .arg(&key)
        .assert()
        .success()
        .stdout(predicate::str::contains("секретный ключ записан"))
        .stdout(predicate::str::contains("публичный ключ:"));

    let key_en = dir.path().join("plugin-en.key");
    dshr()
        .args(["--home", home, "--lang", "en", "plugin", "keygen", "--out"])
        .arg(&key_en)
        .assert()
        .success()
        .stdout(predicate::str::contains("wrote secret key"))
        .stdout(predicate::str::contains("public key:"));
}

#[test]
fn plugin_npm_state_message_follows_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");
    std::fs::write(
        dir.path().join("config.yaml"),
        "plugins:\n  cordis:\n    - name: demo\n      entry: /tmp/demo\n      enabled: true\n",
    )
    .expect("config");

    dshr()
        .args([
            "--home",
            home,
            "--profile",
            "default",
            "--lang",
            "ru",
            "plugin",
            "npm",
            "disable",
            "demo",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("demo: выключено"));

    dshr()
        .args([
            "--home",
            home,
            "--profile",
            "default",
            "--lang",
            "ru",
            "plugin",
            "npm",
            "enable",
            "demo",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("demo: включено"));

    dshr()
        .args([
            "--home",
            home,
            "--profile",
            "default",
            "--lang",
            "en",
            "plugin",
            "npm",
            "disable",
            "demo",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("demo: disabled"));
}

#[test]
fn release_messages_follow_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");
    let key = dir.path().join("release.key");
    dshr()
        .args(["--home", home, "--lang", "ru", "release", "keygen", "--out"])
        .arg(&key)
        .assert()
        .success()
        .stdout(predicate::str::contains("секретный ключ записан"))
        .stdout(predicate::str::contains("публичный ключ:"));

    let key_en = dir.path().join("release-en.key");
    dshr()
        .args(["--home", home, "--lang", "en", "release", "keygen", "--out"])
        .arg(&key_en)
        .assert()
        .success()
        .stdout(predicate::str::contains("wrote secret key"))
        .stdout(predicate::str::contains("public key:"));
}

#[test]
fn doctor_human_output_follows_lang_and_json_is_unchanged() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args(["--home", home, "--lang", "ru", "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("версия"))
        .stdout(predicate::str::contains("платформа"))
        .stdout(predicate::str::contains("песочница"))
        .stdout(predicate::str::contains("статус"));

    dshr()
        .args(["--home", home, "--lang", "en", "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("version"))
        .stdout(predicate::str::contains("platform"))
        .stdout(predicate::str::contains("sandbox"))
        .stdout(predicate::str::contains("status"));

    let output = dshr()
        .args(["--home", home, "--lang", "ru", "doctor", "--json"])
        .output()
        .expect("doctor json");
    let text = String::from_utf8_lossy(&output.stdout);
    let report: serde_json::Value = serde_json::from_str(&text).expect("valid json");
    assert_eq!(report["status"], "ok");
    assert_sandbox_backend(&report);
    assert!(!text.contains("версия"), "{text}");
}

#[test]
fn cli_error_prefix_follows_lang_but_error_text_stays_english() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");

    dshr()
        .args([
            "--home",
            home,
            "--lang",
            "ru",
            "sessions",
            "show",
            "ses_missing",
        ])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("ошибка[not_found]"))
        .stderr(predicate::str::contains("session 'ses_missing' not found"));

    dshr()
        .args([
            "--home",
            home,
            "--lang",
            "en",
            "sessions",
            "show",
            "ses_missing",
        ])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("error[not_found]"));
}

#[test]
fn run_summary_follows_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");
    let cassette = write_cassette(dir.path());

    dshr()
        .args([
            "--home",
            home,
            "--lang",
            "ru",
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hi",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("сессия ses_"))
        .stderr(predicate::str::contains("вход /"))
        .stderr(predicate::str::contains("выход"));

    dshr()
        .args([
            "--home",
            home,
            "--lang",
            "en",
            "run",
            "--cassette",
            cassette.to_str().expect("utf8"),
            "--model",
            "deepseek-flash",
            "hi",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("session ses_"))
        .stderr(predicate::str::contains("in /"))
        .stderr(predicate::str::contains("out"));
}

#[test]
fn plugin_npm_and_sessions_import_help_follow_lang() {
    dshr()
        .args(["--lang", "ru", "plugin", "npm", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Установка и управление npm/Cordis-плагинами",
        ));

    dshr()
        .args(["--lang", "ru", "plugin", "npm", "add", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("npm-спецификация"))
        .stdout(predicate::str::contains(
            "Имя конфига и пакета, если не выводится из спецификации",
        ));

    dshr()
        .args(["--lang", "ru", "sessions", "import", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Импортировать сессию DSH v4"))
        .stdout(predicate::str::contains("Каталог или файл сессии"));

    dshr()
        .args(["--lang", "en", "plugin", "npm", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Install and manage npm/Cordis plugins",
        ));

    dshr()
        .args(["--lang", "en", "sessions", "import", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Import a DSH v4 session"));
}

#[test]
fn json_outputs_do_not_depend_on_lang() {
    let dir = tempfile::tempdir().expect("home");
    let home = dir.path().to_str().expect("utf8");
    let id = run_cassette_session(home, dir.path(), "hi");

    let export = |lang: &str| {
        let output = dshr()
            .args(["--home", home, "--lang", lang, "sessions", "export"])
            .arg(&id)
            .args(["--format", "json"])
            .output()
            .expect("export json");
        assert!(output.status.success());
        output.stdout
    };
    assert_eq!(export("ru"), export("en"));

    let list = |lang: &str| {
        let output = dshr()
            .args(["--home", home, "--lang", lang, "sessions", "list", "--json"])
            .output()
            .expect("list json");
        assert!(output.status.success());
        output.stdout
    };
    assert_eq!(list("ru"), list("en"));
}

/// Builds a tiny `.tar.gz` runtime pack whose executable prints its version.
fn runtime_pack(dir: &std::path::Path, version: &str) -> (std::path::PathBuf, String) {
    use std::io::Write;

    let archive = dir.join(format!("node-v{version}.tar.gz"));
    let file = std::fs::File::create(&archive).expect("create archive");
    let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
    let mut builder = tar::Builder::new(encoder);
    let body = format!("#!/bin/sh\necho {version}\n");
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o755);
    header.set_size(body.len() as u64);
    header.set_cksum();
    builder
        .append_data(
            &mut header,
            format!("node-v{version}/bin/node"),
            body.as_bytes(),
        )
        .expect("append binary");
    let encoder = builder.into_inner().expect("finish tar");
    let mut encoder = encoder;
    encoder.flush().expect("flush");
    encoder.finish().expect("finish gzip");

    let bytes = std::fs::read(&archive).expect("read archive");
    let digest = ring_sha256(&bytes);
    (archive, digest)
}

/// `dshr-sign` only exposes hex helpers, so the test hashes with the same ring
/// primitive the pack installer uses.
fn ring_sha256(bytes: &[u8]) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
    digest
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn runtime_install_list_and_remove_round_trip() {
    let home = tempfile::tempdir().expect("home");
    let work = tempfile::tempdir().expect("work");
    let home_arg = home.path().to_str().expect("utf8");

    dshr()
        .args(["--home", home_arg, "runtime", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("no runtime packs installed"));

    let (archive, sha) = runtime_pack(work.path(), "22.11.0");
    dshr()
        .args([
            "--home",
            home_arg,
            "runtime",
            "install",
            "node@22.11.0",
            "--from",
            archive.to_str().expect("utf8"),
            "--sha256",
            &sha,
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("installed node@22.11.0"))
        .stdout(predicate::str::contains("active"));

    let output = dshr()
        .args(["--home", home_arg, "runtime", "list", "--json"])
        .output()
        .expect("list");
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    assert_eq!(report["packs"][0]["engine"], "node");
    assert_eq!(report["packs"][0]["version"], "22.11.0");
    assert_eq!(report["packs"][0]["current"], true);
    let program = report["packs"][0]["program"].as_str().expect("program");
    assert!(
        std::path::Path::new(program).is_file(),
        "pack executable exists"
    );

    dshr()
        .args(["--home", home_arg, "runtime", "remove", "node@22.11.0"])
        .assert()
        .success()
        .stdout(predicate::str::contains("removed node@22.11.0"));
    dshr()
        .args(["--home", home_arg, "runtime", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("no runtime packs installed"));
}

/// Builds a tiny `.zip` runtime pack laid out like the Windows Node archive.
fn runtime_zip_pack(dir: &std::path::Path, version: &str) -> (std::path::PathBuf, String) {
    use std::io::Write;

    let archive = dir.join(format!("node-v{version}-win-x64.zip"));
    let file = std::fs::File::create(&archive).expect("create archive");
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default().unix_permissions(0o755);
    writer
        .start_file(format!("node-v{version}-win-x64/node.exe"), options)
        .expect("start exe");
    writer
        .write_all(format!("MZ {version}").as_bytes())
        .expect("write exe");
    writer.finish().expect("finish zip");

    let bytes = std::fs::read(&archive).expect("read archive");
    let digest = ring_sha256(&bytes);
    (archive, digest)
}

#[test]
fn runtime_install_accepts_a_zip_pack() {
    let home = tempfile::tempdir().expect("home");
    let work = tempfile::tempdir().expect("work");
    let (archive, sha) = runtime_zip_pack(work.path(), "24.21.0");

    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "runtime",
            "install",
            "node@24.21.0",
            "--from",
            archive.to_str().expect("utf8"),
            "--sha256",
            &sha,
            "--bin",
            "node.exe",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("installed node@24.21.0"));

    let program = home.path().join("runtimes/node/24.21.0/node.exe");
    assert!(program.is_file(), "the zip pack's executable is unpacked");
    assert_eq!(
        std::fs::read(&program).expect("read program"),
        b"MZ 24.21.0"
    );
}

#[test]
fn runtime_install_rejects_a_wrong_sha256() {
    let home = tempfile::tempdir().expect("home");
    let work = tempfile::tempdir().expect("work");
    let (archive, _) = runtime_pack(work.path(), "22.11.0");

    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "runtime",
            "install",
            "node@22.11.0",
            "--from",
            archive.to_str().expect("utf8"),
            "--sha256",
            &"0".repeat(64),
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("sha256 mismatch"));
    assert!(
        !home.path().join("runtimes/node/22.11.0").exists(),
        "a rejected archive installs nothing"
    );
}

/// Every directory under `root` (missing roots yield nothing).
fn walk_dirs(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                out.push(entry.path());
                stack.push(entry.path());
            }
        }
    }
    out
}

#[test]
fn plugin_npm_add_resolves_without_the_npm_binary() {
    let home = tempfile::tempdir().expect("home");
    // The registry is unreachable and the npm binary does not exist: reaching
    // the registry error proves the built-in resolver handles the spec.
    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "plugin",
            "npm",
            "add",
            "lodash",
        ])
        .env("DSHR_NPM_REGISTRY", "http://127.0.0.1:1")
        .env("DSHR_NPM", "/nonexistent/npm")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("npm: cannot reach"));
    let packages = home.path().join("cordis/packages");
    let installed: Vec<_> = walk_dirs(&packages);
    assert!(
        installed.iter().all(|path| !path.ends_with("node_modules")),
        "a failed resolve installs no tree: {installed:?}"
    );
}

fn write_local_plugin(dir: &std::path::Path, manifest: &str, files: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).expect("plugin dir");
    std::fs::write(dir.join("package.json"), manifest).expect("manifest");
    for (path, body) in files {
        std::fs::write(dir.join(path), body).expect("plugin file");
    }
}

/// Finds `<home>/cordis/packages/[<profile>/]<name>` regardless of profile.
fn installed_plugin_dir(home: &std::path::Path, name: &str) -> std::path::PathBuf {
    let packages = home.join("cordis/packages");
    walk_dirs(&packages)
        .into_iter()
        .find(|dir| dir.file_name().is_some_and(|part| part == name))
        .unwrap_or_else(|| {
            panic!(
                "no installed plugin directory named {name} under {}",
                packages.display()
            )
        })
}

/// Absolute file URL for a local git repository (`file:///C:/...` on Windows,
/// `file:///path` on Unix).
fn git_file_url(path: &std::path::Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    if raw.starts_with('/') {
        format!("file://{raw}")
    } else {
        format!("file:///{raw}")
    }
}

/// Scans user/profile config candidates for an entry fragment.
fn plugin_config_mentions(home: &std::path::Path, needle: &str) -> bool {
    let mut candidates = vec![home.join("config.yaml")];
    if let Ok(entries) = std::fs::read_dir(home.join("profiles")) {
        for entry in entries.flatten() {
            candidates.push(entry.path().join("profile.yaml"));
        }
    }
    // YAML may carry native Windows separators (or JSON-escaped backslashes);
    // compare path fragments separator-insensitively.
    let needle = needle.replace("\\\\", "/").replace('\\', "/");
    candidates.into_iter().any(|path| {
        std::fs::read_to_string(path)
            .map(|text| {
                text.replace("\\\\", "/")
                    .replace('\\', "/")
                    .contains(&needle)
            })
            .unwrap_or(false)
    })
}

#[test]
fn plugin_npm_add_installs_a_local_file_package_without_npm() {
    let home = tempfile::tempdir().expect("home");
    let work = tempfile::tempdir().expect("work");
    let source = work.path().join("local-plugin");
    write_local_plugin(
        &source,
        r#"{"name":"local-demo","version":"1.2.3","main":"index.js"}"#,
        &[("index.js", "module.exports = 1;\n")],
    );
    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "plugin",
            "npm",
            "add",
            &format!("file:{}", source.display()),
        ])
        .env("DSHR_NPM", "/nonexistent/npm")
        .assert()
        .success()
        .stdout(predicate::str::contains("resolved local-demo@1.2.3"));
    let dir = installed_plugin_dir(home.path(), "local-demo");
    assert!(dir.join("node_modules/local-demo/index.js").is_file());
    let lock: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("dshr-npm-lock.json")).expect("lock"),
    )
    .expect("json");
    assert_eq!(
        lock["packages"]["local-demo@1.2.3"]["source"]["kind"],
        "local"
    );
    assert!(
        plugin_config_mentions(home.path(), "local-demo"),
        "the plugin config names the installed plugin"
    );
    assert!(
        plugin_config_mentions(home.path(), "node_modules/local-demo"),
        "the plugin config points at the installed package"
    );
}

#[test]
fn plugin_npm_add_runs_local_lifecycle_scripts_only_with_approval() {
    if std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("node is not installed; skipping lifecycle approval test");
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let work = tempfile::tempdir().expect("work");
    let source = work.path().join("lifecycle-plugin");
    write_local_plugin(
        &source,
        r#"{"name":"lifecycle-demo","version":"1.0.0","main":"index.js","scripts":{"postinstall":"node -e \"require('fs').writeFileSync('marker.txt','ran')\""}}"#,
        &[("index.js", "module.exports = 1;\n")],
    );
    let spec = format!("file:{}", source.display());

    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "plugin",
            "npm",
            "add",
            &spec,
        ])
        .env("DSHR_NPM", "/nonexistent/npm")
        .assert()
        .success();
    let package =
        installed_plugin_dir(home.path(), "lifecycle-demo").join("node_modules/lifecycle-demo");
    assert!(
        !package.join("marker.txt").exists(),
        "postinstall must stay blocked without approval"
    );
    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "plugin",
            "npm",
            "pending-builds",
            "--json",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("lifecycle-demo"));

    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "plugin",
            "npm",
            "add",
            "--approved-build",
            "lifecycle-demo",
            &spec,
        ])
        .env("DSHR_NPM", "/nonexistent/npm")
        .assert()
        .success();
    let package =
        installed_plugin_dir(home.path(), "lifecycle-demo").join("node_modules/lifecycle-demo");
    assert_eq!(
        std::fs::read_to_string(package.join("marker.txt")).expect("marker"),
        "ran"
    );
}

#[test]
fn plugin_npm_add_installs_a_git_spec_without_npm() {
    let git_ok = std::process::Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !git_ok {
        eprintln!("git is not installed; skipping git spec test");
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let work = tempfile::tempdir().expect("work");
    let repo = work.path().join("git-plugin");
    write_local_plugin(
        &repo,
        r#"{"name":"git-demo","version":"0.1.0","main":"index.js"}"#,
        &[("index.js", "module.exports = 1;\n")],
    );
    for args in [
        vec!["init", "-q", "-b", "main"],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "user.name=dshr-test",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "init",
        ],
    ] {
        let output = std::process::Command::new("git")
            .current_dir(&repo)
            .args(&args)
            .output()
            .expect("git");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let commit = String::from_utf8_lossy(
        &std::process::Command::new("git")
            .current_dir(&repo)
            .args(["rev-parse", "HEAD"])
            .output()
            .expect("git rev-parse")
            .stdout,
    )
    .trim()
    .to_owned();
    dshr()
        .args([
            "--home",
            home.path().to_str().expect("utf8"),
            "plugin",
            "npm",
            "add",
            &format!("git+{}#main", git_file_url(&repo)),
        ])
        .env("DSHR_NPM", "/nonexistent/npm")
        .assert()
        .success()
        .stdout(predicate::str::contains("resolved git-demo@0.1.0"));
    let dir = installed_plugin_dir(home.path(), "git-demo");
    assert!(dir.join("node_modules/git-demo/index.js").is_file());
    let lock: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("dshr-npm-lock.json")).expect("lock"),
    )
    .expect("json");
    assert_eq!(lock["packages"]["git-demo@0.1.0"]["source"]["kind"], "git");
    assert_eq!(
        lock["packages"]["git-demo@0.1.0"]["source"]["commit"],
        commit.as_str()
    );
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("package.json")).expect("package.json"),
    )
    .expect("json");
    let requested = format!("git+{}#main", git_file_url(&repo));
    assert_eq!(
        manifest["dependencies"]["git-demo"].as_str(),
        Some(requested.as_str()),
        "package.json keeps the requested ref; the lock pins the commit: {manifest}"
    );
}

/// A route whose key variable exists only in this test, so the assertions
/// never depend on a real credential being present in the environment.
const TEST_ROUTE: &str = "test-gateway";
const TEST_KEY: &str = "DSHR_TEST_ROUTE_KEY";

fn write_test_gateway_home(dir: &std::path::Path) {
    std::fs::write(
        dir.join("config.yaml"),
        "model:\n  provider: test-gateway\n  name: test-model\n",
    )
    .expect("write config");
    std::fs::write(
        dir.join("models.yaml"),
        format!(
            "version: 1\nrevision: 0\nproviders:\n  {TEST_ROUTE}:\n    protocol: openai-chat\n    base_url: http://127.0.0.1:9/v1\n    api_key_env: {TEST_KEY}\n    retry:\n      max_retries: 0\n"
        ),
    )
    .expect("write models");
}

#[test]
fn run_names_the_missing_key_reference() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_test_gateway_home(dir.path());

    // The fallbacks in the adapter chain are environment variables, so the
    // child gets a clean environment to make the assertion deterministic.
    dshr()
        .args(["--home", dir.path().to_str().expect("utf8"), "run", "hi"])
        .env_remove("OPENAI_API_KEY")
        .env_remove("ROUTERAI_API_KEY")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("DSH_DEEPSEEK_TOKEN")
        // `dshr` runs `dotenvy::dotenv()`, so the child must not start in the
        // repository, whose `.env` would supply a real key.
        .current_dir(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains(format!(
            "set {TEST_KEY} in the environment or save it in Settings -> Models"
        )));
}

#[test]
fn run_reads_the_key_saved_in_the_home() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_test_gateway_home(dir.path());
    std::fs::write(
        dir.path().join("credentials.json"),
        format!("{{\"version\":1,\"revision\":0,\"values\":{{\"{TEST_KEY}\":\"test-secret\"}}}}"),
    )
    .expect("write credentials");

    // No key in the environment: the document is the only source.
    let output = dshr()
        .args(["--home", dir.path().to_str().expect("utf8"), "run", "hi"])
        .env_remove("OPENAI_API_KEY")
        .env_remove("ROUTERAI_API_KEY")
        .env_remove("DEEPSEEK_API_KEY")
        .env_remove("DSH_DEEPSEEK_TOKEN")
        .current_dir(dir.path())
        .output()
        .expect("run assistant");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "the profile endpoint is unreachable, so the run must fail"
    );
    assert!(
        !stderr.contains("MissingCredentials"),
        "the saved key must be used: {stderr}"
    );
    assert!(
        !stderr.contains(TEST_KEY),
        "the missing-key error must be gone: {stderr}"
    );
    assert!(
        stderr.contains("llm:"),
        "expected the request to fail past the key check: {stderr}"
    );
}

#[test]
fn sandbox_repair_reports_clean_state_without_touching_any_acl() {
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().join("home");
    let acl = dir.path().join("acl-state");
    let output = dshr()
        .env("DSHR_SANDBOX_ACL_DIR", &acl)
        .arg("--home")
        .arg(&home)
        .args(["sandbox", "repair", "--dry-run", "--json"])
        .output()
        .expect("run repair");
    assert!(
        output.status.success(),
        "repair failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("repair JSON");
    assert_eq!(report["platform_supported"], cfg!(target_os = "windows"));
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["already_clean"], true);
    assert_eq!(report["root"], acl.display().to_string());
    assert!(report["planned"].as_array().is_some_and(Vec::is_empty));
    assert!(report["repaired"].as_array().is_some_and(Vec::is_empty));
    assert!(report["failed"].as_array().is_some_and(Vec::is_empty));
    // A dry run never creates state.
    assert!(!acl.exists(), "dry-run repair must not create ACL state");
}
