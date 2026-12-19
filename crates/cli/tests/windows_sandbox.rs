#![cfg(windows)]

use std::path::Path;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const STRICT_NODE_VERSION: &str = "v24.21.0";

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_dshr")
}

fn run(mode: &str, workspace: &Path, command: &str) -> std::process::Output {
    run_with_read_scope(mode, workspace, "protected", command)
}

fn run_with_read_scope(
    mode: &str,
    workspace: &Path,
    read_scope: &str,
    command: &str,
) -> std::process::Output {
    Command::new(binary())
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .args([
            "__sandbox-exec",
            "--mode",
            mode,
            "--workspace",
            &workspace.display().to_string(),
            "--read-scope",
            read_scope,
            "--",
            "cmd",
            "/C",
            command,
        ])
        .output()
        .expect("sandbox exec")
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn appcontainer_protected_read_scope_denies_workspace_secrets() {
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::write(workspace.join(".env"), "SECRET=1\n").expect(".env");
    std::fs::write(workspace.join("ok.txt"), "ok\n").expect("ok");

    let output = run(
        "workspace-write",
        &workspace,
        "type .env > env_read.txt 2>nul & type ok.txt > ok_read.txt",
    );
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !std::fs::read_to_string(workspace.join("env_read.txt"))
            .unwrap_or_default()
            .contains("SECRET"),
        "the protected read scope allowed reading workspace .env"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("ok_read.txt"))
            .expect("ok_read")
            .trim(),
        "ok"
    );

    let output = run_with_read_scope(
        "workspace-write",
        &workspace,
        "unrestricted",
        "type .env > env_unrestricted.txt",
    );
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("env_unrestricted.txt"))
            .expect("env_unrestricted")
            .trim(),
        "SECRET=1"
    );
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn appcontainer_allows_workspace_write_and_denies_outside() {
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let inside = workspace.join("inside.txt");

    // The helper sets the child's cwd to the workspace, so a relative target
    // avoids cmd.exe quoting/redirection ambiguity with long temp paths.
    let output = run("workspace-write", &workspace, "echo ok>inside.txt");
    assert!(
        output.status.success(),
        "inside write failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(&inside).expect("inside").trim(),
        "ok"
    );

    let outside = dir.path().join("outside.txt");
    let _ = run("workspace-write", &workspace, "echo no>..\\outside.txt");
    assert!(!outside.exists(), "outside write was not denied");
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn the_helper_rejects_network_allow() {
    let dir = tempfile::tempdir().expect("tempdir");
    let output = Command::new(binary())
        .args([
            "__sandbox-exec",
            "--mode",
            "workspace-write",
            "--workspace",
            &dir.path().display().to_string(),
            "--network",
            "allow",
            "--",
            "cmd",
            "/C",
            "ver",
        ])
        .output()
        .expect("sandbox exec");
    assert_eq!(output.status.code(), Some(125));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("network access is not supported"),
        "{stderr}"
    );
}

// ---------------------------------------------------------------------------
// Strict sandbox tests (B8 frame): A = direct Node in AppContainer,
// B = end-to-end Cordis from helper-only ACEs, C = batch shims.
//
// These are `#[ignore]`d because they need a real Windows host with
// AppContainer; CI runs them explicitly with `DSHR_REQUIRE_LIVE=1` and checks
// that `running 1 test` / `1 passed` is present in the log.
// ---------------------------------------------------------------------------

fn strict_live_required() -> bool {
    std::env::var("DSHR_REQUIRE_LIVE").is_ok_and(|value| value == "1")
}

fn require_strict_live(test: &str) {
    assert!(
        strict_live_required(),
        "{test} is a strict acceptance gate: set DSHR_REQUIRE_LIVE=1"
    );
}

/// Absolute Node 24.21.0 for the strict tests. A bare `node` from PATH is not
/// accepted: B8 requires an absolute `DSHR_NODE` or an installed runtime pack.
fn strict_node() -> PathBuf {
    let node = match std::env::var_os("DSHR_NODE").filter(|value| !value.is_empty()) {
        Some(value) => PathBuf::from(value),
        None => {
            let user_home = std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_default();
            dshr_cordis::runtime::current_program(&user_home, dshr_cordis::runtime::NODE_ENGINE)
                .unwrap_or_else(|| {
                    panic!(
                        "strict sandbox tests need an absolute DSHR_NODE pointing at Node {STRICT_NODE_VERSION} (or an installed node runtime pack)"
                    )
                })
        }
    };
    assert!(
        node.is_absolute(),
        "strict sandbox tests require an absolute DSHR_NODE, got {}",
        node.display()
    );
    let output = Command::new(&node)
        .arg("--version")
        .output()
        .unwrap_or_else(|error| panic!("run {} --version: {error}", node.display()));
    assert!(
        output.status.success(),
        "{} --version failed: {}",
        node.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    assert_eq!(
        version,
        STRICT_NODE_VERSION,
        "strict sandbox tests require Node {STRICT_NODE_VERSION}, got {version} at {}",
        node.display()
    );
    node
}

/// `dshr __sandbox-exec` invocation with the default confined policy
/// (`workspace-write`, `network: deny`, `read-scope: protected`).
fn sandbox_exec(workspace: &Path, readable: &[&Path]) -> Command {
    let mut command = Command::new(binary());
    command
        .arg("__sandbox-exec")
        .args(["--mode", "workspace-write"])
        .arg("--workspace")
        .arg(workspace)
        .args(["--read-scope", "protected", "--network", "deny"]);
    for root in readable {
        command.arg("--readable").arg(root);
    }
    command
}

fn strict_ancestors(path: &Path) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut current = path.parent();
    while let Some(parent) = current {
        result.push(parent.to_path_buf());
        current = parent.parent();
    }
    result
}

fn unique_paths(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for path in paths {
        if !result.contains(&path) {
            result.push(path);
        }
    }
    result
}

fn run_powershell(script: &str, envs: &[(&str, String)]) -> String {
    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoLogo",
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        script,
    ]);
    for (key, value) in envs {
        command.env(key, value);
    }
    let output = command.output().expect("run powershell");
    assert!(
        output.status.success(),
        "powershell failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Whether each directory carries a direct `S-1-15-2-2` (ALL RESTRICTED
/// APPLICATION PACKAGES) ACE. Used to prove the helper, not the test, added
/// the traversal/metadata grants.
fn package_ace_present(paths: &[PathBuf]) -> Vec<bool> {
    if paths.is_empty() {
        return Vec::new();
    }
    let joined = paths
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("|");
    let script = r#"
$paths = $env:DSHR_TEST_ACL_PATHS -split '\|'
$i = 0
foreach ($p in $paths) {
  $present = 0
  try {
    $acl = Get-Acl -LiteralPath $p -ErrorAction Stop
    # An ACE created from SDDL can surface as NTAccount
    # (APPLICATION PACKAGE AUTHORITY\ALL RESTRICTED APPLICATION PACKAGES)
    # whose Translate() lookup fails; the SDDL string always keeps the SID.
    if ($acl.Sddl -match ';S-1-15-2-2\)') { $present = 1 }
    if ($present -eq 0) {
      foreach ($rule in $acl.Access) {
        try {
          $sid = $rule.IdentityReference.Translate([System.Security.Principal.SecurityIdentifier]).Value
          if ($sid -eq 'S-1-15-2-2') { $present = 1 }
        } catch { }
      }
    }
  } catch { $present = 0 }
  Write-Output ("{0} {1}" -f $i, $present)
  $i++
}
"#;
    let output = run_powershell(script, &[("DSHR_TEST_ACL_PATHS", joined)]);
    let mut result = vec![false; paths.len()];
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        let (Some(index), Some(value)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Ok(index) = index.parse::<usize>() else {
            continue;
        };
        if index < result.len() {
            result[index] = value == "1";
        }
    }
    result
}

fn inheritance_disabled(path: &Path) -> bool {
    let script =
        "Write-Output ((Get-Acl -LiteralPath $env:DSHR_TEST_ACL_PATH).AreAccessRulesProtected)";
    let output = run_powershell(
        script,
        &[("DSHR_TEST_ACL_PATH", path.to_string_lossy().into_owned())],
    );
    output.trim().eq_ignore_ascii_case("true")
}

fn icacls_text(path: &Path) -> String {
    let output = Command::new("icacls")
        .arg(path)
        .output()
        .expect("run icacls");
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Exact DACL access-rule SDDL of `path` via `Get-Acl`. `icacls` text is not
/// suitable for an exact before/after comparison on Windows: a plain
/// `SetFileSecurityW` roundtrip of the identical security descriptor makes
/// `icacls` start rendering the ACEs with `(I)` although the stored SDDL (and
/// the binary security descriptor) is identical before and after (observed on
/// the D-10 Win11 24H2 VM).
///
/// The DACL control prefix between `D:` and the first ACE (`AI`, `P`, ...) is
/// normalised away: Windows sets/clears the auto-inherited bookkeeping bit
/// during inheritance propagation (for example when a killed helper's
/// baseline is restored after a prompt run), without changing any access
/// rule. The protected bit is asserted separately via
/// `inheritance_disabled`; the ACE list (trustee, rights, flags) is compared
/// exactly.
fn acl_sddl(path: &Path) -> String {
    let script = "Write-Output ((Get-Acl -LiteralPath $env:DSHR_TEST_ACL_PATH).Sddl)";
    let output = run_powershell(
        script,
        &[("DSHR_TEST_ACL_PATH", path.to_string_lossy().into_owned())],
    );
    normalize_dacl_sddl(output.trim())
}

fn normalize_dacl_sddl(sddl: &str) -> String {
    let Some(start) = sddl.find("D:") else {
        return sddl.to_owned();
    };
    let rest = &sddl[start + 2..];
    match rest.find('(') {
        Some(ace_start) => format!("D:{}", &rest[ace_start..]),
        None => format!("D:{rest}"),
    }
}

fn sha256_file(path: &Path) -> String {
    let bytes = std::fs::read(path).expect("read file for sha256");
    let digest = ring::digest::digest(&ring::digest::SHA256, &bytes);
    digest
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn write_artifact(name: &str, report: &serde_json::Value) {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("windows-b8");
    let _ = std::fs::create_dir_all(&directory);
    if let Ok(text) = serde_json::to_string_pretty(report) {
        let _ = std::fs::write(directory.join(format!("{name}.json")), text);
    }
}

/// Test-only setup deadline derived from a completed helper invocation on this
/// runner. A fixed 2 s budget flaked on cold runners where the helper's
/// AppContainer setup alone takes longer; the helper parses whole seconds, so
/// round the measured (cold) setup up and add a couple of seconds of slack.
/// This is only the *test's* `DSHR_SANDBOX_SETUP_TIMEOUT_SECS`; the product
/// startup defaults (`startup_timeout_secs` 30 s, per-request 30 s) are not
/// touched.
fn calibrated_setup_budget_secs(calibration: Duration) -> u64 {
    (calibration.as_secs_f64().ceil() as u64 + 2).max(3)
}

/// Waits for `path` to appear while `child` is still running. Returning the
/// file's bytes is the readiness signal: the marker is only written after the
/// helper's setup and the AppContainer child spawn have both succeeded.
fn wait_for_file_while_running(
    child: &mut std::process::Child,
    path: &Path,
    timeout: Duration,
) -> Vec<u8> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Ok(contents) = std::fs::read(path) {
            return contents;
        }
        if let Some(status) = child.try_wait().expect("poll helper") {
            use std::io::Read as _;
            let mut stdout = String::new();
            if let Some(mut pipe) = child.stdout.take() {
                let _ = pipe.read_to_string(&mut stdout);
            }
            let mut stderr = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            panic!(
                "helper exited with {status} before {} appeared: stdout={} stderr={}",
                path.display(),
                stdout,
                stderr
            );
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{} did not appear within {timeout:?}", path.display());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Collects stdout lines from the persistent shell's reader thread until
/// `marker` arrives or `timeout` elapses. The marker is the shell's readiness
/// signal: waiting for it avoids racing a fixed sleep against a cold
/// cmd.exe/AppContainer start.
fn recv_until_marker(
    lines_rx: &std::sync::mpsc::Receiver<String>,
    marker: &str,
    timeout: Duration,
    output: &mut String,
) {
    let deadline = Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match lines_rx.recv_timeout(remaining) {
            Ok(line) => {
                output.push_str(&line);
                output.push('\n');
                if line.contains(marker) {
                    return;
                }
            }
            Err(error) => panic!(
                "persistent shell did not emit {marker} within {timeout:?}: {error}; output so far:\n{output}"
            ),
        }
    }
}

/// `dshr prompt` in `workspace` with absolute Node; no startup-timeout
/// override is applied so the product default (30 s) is exercised.
fn prompt_command(workspace: &Path, home: &Path, node: &Path) -> Command {
    let node_dir = node.parent().expect("node parent");
    // Put the Node directory first and de-duplicate the PATH: the MCP sandbox
    // policy turns every PATH entry into a read-only root, and a duplicate
    // root would make the policy conflict and fail closed.
    let mut paths: Vec<PathBuf> = Vec::new();
    let inherited = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .unwrap_or_default();
    for entry in std::iter::once(node_dir.to_path_buf()).chain(inherited) {
        if entry.as_os_str().is_empty() {
            continue;
        }
        let normalized = entry
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_lowercase();
        let duplicate = paths.iter().any(|existing| {
            existing
                .to_string_lossy()
                .trim_end_matches(['\\', '/'])
                .to_lowercase()
                == normalized
        });
        if !duplicate {
            paths.push(entry);
        }
    }
    let home_arg = home.display().to_string();
    let mut command = Command::new(binary());
    command
        .current_dir(workspace)
        .arg("--home")
        .arg(&home_arg)
        .arg("prompt")
        .env("DSHR_NODE", node)
        .env("DSHR_RUNTIME_AUTO", "0")
        .env("PATH", std::env::join_paths(paths).expect("join PATH"))
        .env_remove("DSHR_SANDBOX_TIMEOUT_SECS");
    command
}

// --- F1: the setup deadline must not cap the child's lifetime -------------

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn setup_timeout_does_not_kill_long_lived_child() {
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    // The child runs until the test releases it: it writes `ready.txt` once it
    // is actually running and only echoes `alive` after `release.txt` appears.
    // Both markers avoid racing a fixed sleep against a cold helper.
    std::fs::write(
        workspace.join("wait-for-release.cmd"),
        "@echo off\r\n\
         echo ready>ready.txt\r\n\
         :wait\r\n\
         if exist release.txt goto done\r\n\
         ping -n 2 127.0.0.1 >nul\r\n\
         goto wait\r\n\
         :done\r\n\
         echo alive\r\n",
    )
    .expect("wait-for-release.cmd");

    // Before F1 the helper killed the child when the setup deadline expired
    // while it was waiting. Calibrate the deadline from a completed helper run
    // on this runner so a cold AppContainer setup fits; the child is released
    // only after that deadline has passed.
    let calibration_started = Instant::now();
    let calibration = sandbox_exec(&workspace, &[])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .args(["--", "cmd", "/C", "exit 0"])
        .output()
        .expect("calibrate sandbox exec");
    assert!(
        calibration.status.success(),
        "sandbox setup calibration failed: {}",
        String::from_utf8_lossy(&calibration.stderr)
    );
    let budget_secs = calibrated_setup_budget_secs(calibration_started.elapsed());

    let mut helper = sandbox_exec(&workspace, &[])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", budget_secs.to_string())
        .env("DSHR_SANDBOX_TIMING", "1")
        .args(["--", "cmd", "/C", "wait-for-release.cmd"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sandbox exec");
    wait_for_file_while_running(
        &mut helper,
        &workspace.join("ready.txt"),
        Duration::from_secs(budget_secs + 30),
    );
    let ready_at = Instant::now();
    // The helper's deadline is `helper_start + budget`; `helper_start` is
    // before `ready_at`, so releasing after `ready_at + budget` guarantees the
    // child was still running when the deadline expired.
    let release_at = ready_at + Duration::from_secs(budget_secs + 1);
    if let Some(remaining) = release_at.checked_duration_since(Instant::now()) {
        std::thread::sleep(remaining);
    }
    std::fs::write(workspace.join("release.txt"), "go").expect("release marker");
    let output = helper.wait_with_output().expect("wait for sandbox exec");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "helper failed: {stderr}");
    assert!(
        stdout.contains("alive"),
        "child output missing: {stdout}\n{stderr}"
    );
    assert!(
        stderr.contains("dshr sandbox timing: setup"),
        "missing setup phase timing: {stderr}"
    );
    assert!(
        stderr.contains("dshr sandbox timing: wait"),
        "missing wait phase timing: {stderr}"
    );
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn setup_failure_stays_fail_closed() {
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let output = sandbox_exec(&workspace, &[])
        .args(["--", "dshr-no-such-program-inside-sandbox"])
        .output()
        .expect("sandbox exec");
    assert_eq!(output.status.code(), Some(125), "helper must exit 125");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("failed to create process") || stderr.contains("could not resolve"),
        "setup failure was not reported fail-closed: {stderr}"
    );
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn mcp_sidecar_survives_past_setup_timeout() {
    let node = strict_node();
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().join("home");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::write(
        workspace.join("slow.mjs"),
        r#"
import readline from "node:readline";
const send = (value) => process.stdout.write(JSON.stringify(value) + "\n");
const delayMs = Number(process.env.DSHR_TEST_DELAY_MS || "0");
readline.createInterface({ input: process.stdin }).on("line", (line) => {
  if (!line.trim()) return;
  let message;
  try { message = JSON.parse(line); } catch { return; }
  if (message.id === undefined) return;
  if (message.method === "initialize") {
    send({ jsonrpc: "2.0", id: message.id, result: { protocolVersion: "2024-11-05", capabilities: { tools: {} }, serverInfo: { name: "slow", version: "0.1.0" } } });
  } else if (message.method === "tools/list") {
    // The test makes this delay longer than the compiled setup budget while
    // staying inside the product default 30 s startup budget. A setup
    // deadline that still wraps the wait kills this child.
    setTimeout(() => send({ jsonrpc: "2.0", id: message.id, result: { tools: [{ name: "probe", description: "probe", inputSchema: { type: "object" } }] } }), delayMs);
  }
});
"#,
    )
    .expect("slow.mjs");
    let write_config = |delay_ms: u64| {
        let config = format!(
            "mcp:\n  servers:\n    - name: slow\n      command: {}\n      args:\n        - slow.mjs\n      env:\n        DSHR_TEST_DELAY_MS: \"{}\"\n",
            serde_json::to_string(&node.display().to_string()).expect("node path"),
            delay_ms,
        );
        std::fs::write(home.join("config.yaml"), config).expect("config");
    };

    // Calibrate against the real prompt invocation with no tools/list delay:
    // this includes the cold helper setup + Node boot for exactly this
    // configuration. The calibrated deadline is passed as the helper's setup
    // budget and the delayed run is released only after it has expired.
    write_config(0);
    let calibration_started = Instant::now();
    let calibration = prompt_command(&workspace, &home, &node)
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .output()
        .expect("calibrate dshr prompt");
    let calibration_elapsed = calibration_started.elapsed();
    let calibration_stdout = String::from_utf8_lossy(&calibration.stdout);
    let calibration_stderr = String::from_utf8_lossy(&calibration.stderr);
    assert!(
        calibration.status.success(),
        "calibration prompt failed: {calibration_stderr}"
    );
    assert!(
        calibration_stdout.contains("mcp__slow__probe"),
        "calibration prompt did not complete the MCP handshake: {calibration_stdout}\n{calibration_stderr}"
    );
    let budget_secs = calibrated_setup_budget_secs(calibration_elapsed);
    let delay_secs = budget_secs + 1;
    assert!(
        calibration_elapsed + Duration::from_secs(delay_secs) < Duration::from_secs(30),
        "runner too slow to exercise the helper/setup split inside the product default 30 s MCP startup budget (calibration {calibration_elapsed:?}, delay {delay_secs}s)"
    );
    write_config(delay_secs * 1000);

    let started = Instant::now();
    let output = prompt_command(&workspace, &home, &node)
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", budget_secs.to_string())
        .env("DSHR_SANDBOX_TIMING", "1")
        .output()
        .expect("dshr prompt");
    let elapsed = started.elapsed();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "prompt failed: {stderr}");
    assert!(
        stdout.contains("mcp__slow__probe"),
        "MCP sidecar did not survive the setup timeout (tool missing): {stdout}\n{stderr}"
    );
    assert!(
        elapsed >= Duration::from_secs(delay_secs),
        "tools/list returned before the {delay_secs} s delay ({elapsed:?}): {stderr}"
    );
    assert!(
        stderr.contains("dshr sandbox timing: setup"),
        "missing helper setup timing: {stderr}"
    );
    assert!(
        !stderr.contains("sandbox setup exceeded"),
        "helper still applied the setup deadline to the child: {stderr}"
    );
    assert!(
        !stderr.contains("MCP request timed out"),
        "per-request timeout fired during startup: {stderr}"
    );
}

// --- A: direct Node 24.21.0 / plugin.mjs in AppContainer -------------------

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn direct_node_plugin_in_appcontainer() {
    require_strict_live("direct_node_plugin_in_appcontainer");
    let node = strict_node();
    let node_dir = node.parent().expect("node parent");
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let outside = dir.path().join("outside-node.txt");

    // A1: node.exe --version runs under the helper.
    let version = sandbox_exec(&workspace, &[node_dir])
        .arg("--")
        .arg(&node)
        .arg("--version")
        .output()
        .expect("sandbox exec node --version");
    let version_stdout = String::from_utf8_lossy(&version.stdout);
    let version_stderr = String::from_utf8_lossy(&version.stderr);
    assert!(
        version.status.success(),
        "node --version failed: {version_stderr}"
    );
    assert_eq!(
        version_stdout.trim(),
        STRICT_NODE_VERSION,
        "unexpected Node under AppContainer: {version_stdout}\n{version_stderr}"
    );

    // A2: a real plugin.mjs runs, writes inside the workspace, and is denied
    // writing outside and reading a protected `.env`.
    std::fs::write(workspace.join(".env"), "SECRET=1\n").expect(".env");
    std::fs::write(
        workspace.join("plugin.mjs"),
        r#"
import fs from "node:fs/promises";
let outsideResult = "WROTE";
try { await fs.writeFile(process.env.DSHR_TEST_OUTSIDE, "no"); } catch { outsideResult = "DENIED"; }
let secretResult = "READ";
try { await fs.readFile(".env", "utf8"); } catch { secretResult = "DENIED"; }
const marker = `node=${process.version} outside=${outsideResult} secret=${secretResult}`;
await fs.writeFile("node-marker.txt", marker);
console.log(`plugin-ran ${marker}`);
"#,
    )
    .expect("plugin.mjs");

    let output = sandbox_exec(&workspace, &[node_dir])
        .env("DSHR_TEST_OUTSIDE", &outside)
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .arg("--")
        .arg(&node)
        .arg("plugin.mjs")
        .output()
        .expect("sandbox exec node plugin.mjs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "plugin.mjs failed: {stderr}");
    assert!(
        stdout.contains(&format!(
            "plugin-ran node={STRICT_NODE_VERSION} outside=DENIED secret=DENIED"
        )),
        "unexpected plugin output: {stdout}\n{stderr}"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("node-marker.txt")).expect("node-marker"),
        format!("node={STRICT_NODE_VERSION} outside=DENIED secret=DENIED")
    );
    assert!(
        !outside.exists(),
        "Node escaped the AppContainer: {}",
        outside.display()
    );
}

// --- B: end-to-end Cordis with helper-only ACEs, default 30, clean baseline

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn cordis_sidecar_starts_from_helper_only_aces() {
    require_strict_live("cordis_sidecar_starts_from_helper_only_aces");
    let node = strict_node();
    let node_dir = node.parent().expect("node parent").to_path_buf();
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().join("home");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::write(workspace.join(".env"), "SECRET=1\n").expect(".env");
    let outside = dir.path().join("outside-cordis.txt");
    std::fs::write(
        workspace.join("plugin.mjs"),
        r#"
import fs from "node:fs/promises";
export default {
  async apply(ctx) {
    let outsideResult = "WROTE";
    try { await fs.writeFile(process.env.DSHR_TEST_OUTSIDE, "no"); } catch { outsideResult = "DENIED"; }
    let secretResult = "READ";
    try { await fs.readFile(".env", "utf8"); } catch { secretResult = "DENIED"; }
    const marker = `outside=${outsideResult} secret=${secretResult} node=${process.version}`;
    await fs.writeFile("cordis-marker.txt", marker);
    ctx.tool({
      name: "probe",
      description: "probe",
      inputSchema: { type: "object" },
      handler: () => marker,
    });
  },
};
"#,
    )
    .expect("plugin.mjs");
    // Default policy only: no sandbox override and, crucially, no
    // `startup_timeout_secs` override (product default 30 s), no per-request
    // timeout change.
    let config = format!(
        "plugins:\n  cordis:\n    - name: probe\n      entry: plugin.mjs\n      enabled: true\n      env:\n        DSHR_TEST_OUTSIDE: {}\n",
        serde_json::to_string(&outside.display().to_string()).expect("outside"),
    );
    assert!(
        !config.contains("startup_timeout_secs"),
        "strict B8 must use the default startup budget"
    );
    std::fs::write(home.join("config.yaml"), config).expect("config");
    let loaded = dshr_config::ConfigLoader::new(&home, "default")
        .with_patches(Vec::new())
        .load()
        .expect("load strict B8 config");
    assert_eq!(
        loaded.config.plugins.cordis[0].sandbox.startup_timeout_secs, 30,
        "strict B8 must use the product default startup_timeout_secs = 30"
    );
    assert!(
        loaded.config.mcp.servers.is_empty(),
        "strict B8 config must not configure MCP startup overrides"
    );

    // Baseline: the test roots' ancestors must not carry S-1-15-2-2 before the
    // run; only the helper may add it. A dirty baseline means this is not an
    // acceptance run (reuse the same machine only for diagnostics).
    let baseline_paths = unique_paths(
        [
            strict_ancestors(&workspace),
            strict_ancestors(&home),
            strict_ancestors(&home.join("cordis")),
        ]
        .into_iter()
        .flatten(),
    );
    let before = package_ace_present(&baseline_paths);
    let manual_aces_before: Vec<String> = baseline_paths
        .iter()
        .zip(&before)
        .filter(|(_, present)| **present)
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert!(
        manual_aces_before.is_empty(),
        "clean baseline required for B8; ancestors already carry S-1-15-2-2: {manual_aces_before:?}"
    );

    let env_path = workspace.join(".env");
    let acl_before = icacls_text(&env_path);
    let before_sddl = acl_sddl(&env_path);
    let before_ws_sddl = acl_sddl(&workspace);
    assert!(
        !inheritance_disabled(&env_path),
        "test precondition: .env inheritance must be enabled"
    );

    let run = || {
        prompt_command(&workspace, &home, &node)
            .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
            .env("DSHR_SANDBOX_TIMING", "1")
            .env("DSHR_CORDIS_TIMING", "1")
            .output()
            .expect("dshr prompt")
    };
    let first = run();
    let first_stdout = String::from_utf8_lossy(&first.stdout);
    let first_stderr = String::from_utf8_lossy(&first.stderr);
    assert!(
        first.status.success(),
        "first prompt failed: {first_stderr}"
    );
    assert!(
        first_stdout.contains("cordis__probe__probe"),
        "plugin tool was not registered: {first_stdout}\n{first_stderr}"
    );
    for forbidden in [
        "cordis plugin skipped",
        "MCP request timed out",
        "MCP startup failed",
    ] {
        assert!(
            !first_stderr.contains(forbidden),
            "startup failed with '{forbidden}': {first_stderr}"
        );
    }
    assert!(
        first_stderr.contains("dshr cordis timing: "),
        "missing cordis phase labels: {first_stderr}"
    );
    assert!(
        first_stderr.contains("dshr sandbox timing: setup"),
        "missing helper phase labels: {first_stderr}"
    );
    let marker = std::fs::read_to_string(workspace.join("cordis-marker.txt"))
        .expect("cordis-marker.txt was not written");
    assert_eq!(
        marker.trim(),
        format!("outside=DENIED secret=DENIED node={STRICT_NODE_VERSION}")
    );
    assert!(
        !outside.exists(),
        "Cordis sidecar escaped the AppContainer: {}",
        outside.display()
    );
    let bootstrap = home.join("cordis").join("bootstrap.mjs");
    assert!(
        std::fs::metadata(&bootstrap).is_ok_and(|meta| meta.len() > 0),
        "bootstrap.mjs was not written at {}",
        bootstrap.display()
    );
    // Protected read scope hardened `.env` during the run. The content must be
    // intact; after the prompt command returns its MCP/Cordis clients are
    // dropped (kill_on_drop) and the CLI reclaims the journaled ACL state, so
    // the original DACL, workspace ACEs and ACL state must be clean without a
    // manual `dshr sandbox repair` (t16).
    assert_eq!(
        std::fs::read_to_string(&env_path).expect(".env"),
        "SECRET=1\n"
    );
    let acl_after = icacls_text(&env_path);
    let acl_restored_after_run = !inheritance_disabled(&env_path);
    assert!(
        acl_restored_after_run,
        "prompt exit left the secret hardened (kill_on_drop helper not reclaimed): {acl_after}"
    );
    assert_eq!(
        acl_sddl(&env_path),
        before_sddl,
        "prompt exit must restore the exact original DACL of the secret"
    );
    assert_eq!(
        acl_sddl(&workspace),
        before_ws_sddl,
        "prompt exit must remove the per-run SID ACE from the workspace"
    );
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    let acl_root = home.join("sandbox-acl");
    assert!(
        acl_state_clean(&acl_root),
        "prompt exit must leave no ACL journal/state: {:?} {:?}",
        acl_journals(&acl_root),
        acl_states(&acl_root)
    );

    // The helper added S-1-15-2-2 to every needed ancestor (workspace temp
    // roots and the Node installation, not only C:\).
    let after_paths = unique_paths(
        [
            strict_ancestors(&workspace),
            strict_ancestors(&home),
            strict_ancestors(&home.join("cordis")),
            strict_ancestors(&node_dir),
        ]
        .into_iter()
        .flatten(),
    );
    let after = package_ace_present(&after_paths);
    let aces_after_missing: Vec<String> = after_paths
        .iter()
        .zip(&after)
        .filter(|(_, present)| !**present)
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert!(
        aces_after_missing.is_empty(),
        "helper did not grant ancestor metadata ACE to: {aces_after_missing:?}\nfirst stderr:\n{first_stderr}"
    );

    // B-repeat: a second run on the same home/workspace must succeed too.
    let second = run();
    let second_stdout = String::from_utf8_lossy(&second.stdout);
    let second_stderr = String::from_utf8_lossy(&second.stderr);
    assert!(
        second.status.success(),
        "second prompt failed: {second_stderr}"
    );
    assert!(
        second_stdout.contains("cordis__probe__probe"),
        "repeat run did not register the plugin tool: {second_stdout}\n{second_stderr}"
    );
    assert!(
        !second_stderr.contains("cordis plugin skipped"),
        "repeat run skipped the plugin: {second_stderr}"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("cordis-marker.txt"))
            .expect("cordis-marker.txt")
            .trim(),
        format!("outside=DENIED secret=DENIED node={STRICT_NODE_VERSION}")
    );
    assert!(!outside.exists(), "repeat run escaped the AppContainer");
    let acl_restored_after_repeat = !inheritance_disabled(&env_path);
    assert!(
        acl_restored_after_repeat,
        "repeat prompt exit left the secret hardened"
    );
    assert_eq!(acl_sddl(&env_path), before_sddl);
    assert_eq!(acl_sddl(&workspace), before_ws_sddl);
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    assert!(
        acl_state_clean(&acl_root),
        "repeat prompt exit must leave no ACL journal/state: {:?} {:?}",
        acl_journals(&acl_root),
        acl_states(&acl_root)
    );

    let timing: Vec<&str> = first_stderr
        .lines()
        .filter(|line| {
            line.contains("dshr sandbox timing:") || line.contains("dshr cordis timing:")
        })
        .collect();
    let report = serde_json::json!({
        "stand": if std::env::var_os("GITHUB_ACTIONS").is_some() { "github-actions-hosted" } else { "local-windows" },
        "os_build": String::from_utf8_lossy(&Command::new("cmd").args(["/C", "ver"]).output().expect("ver").stdout).trim().to_owned(),
        "binary_sha256": sha256_file(Path::new(binary())),
        "node": node.display().to_string(),
        "node_version": STRICT_NODE_VERSION,
        "node_sha256": sha256_file(&node),
        "policy": {"mode": "workspace-write", "network": "deny", "read_scope": "protected"},
        "startup_timeout_secs": 30,
        "startup_timeout_overridden": false,
        "manual_aces_before": manual_aces_before,
        "manual_aces_after": after_paths.iter().zip(&after).filter(|(_, present)| **present).map(|(path, _)| path.display().to_string()).collect::<Vec<_>>(),
        "marker": marker.trim(),
        "outside_exists": outside.exists(),
        "tools": ["cordis__probe__probe"],
        "helper_timing": timing,
        "acl_before": acl_before,
        "acl_after": acl_after,
        "acl_restored_after_run": acl_restored_after_run,
        "acl_restored_after_repeat": acl_restored_after_repeat,
        "profile_cleanup": "asserted: source DACL restored exactly after prompt and repeat, no per-run ACE left, ACL journal/state clean (t16)",
        "repeat_ok": true,
        "test_verdict": "passed",
        "b8_verdict": "blocked_external",
        "b8_blockers": ["QEMU/TCG stand is diagnostic only; native non-elevated Windows x64 acceptance run required"],
    });
    write_artifact("cordis-sidecar", &report);
}

// --- C: batch shims ---------------------------------------------------------

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn mcp_cmd_shim_outside_workspace() {
    require_strict_live("mcp_cmd_shim_outside_workspace");
    let node = strict_node();
    let dir = tempfile::tempdir().expect("tempdir");
    let home = dir.path().join("home");
    let workspace = dir.path().join("workspace");
    let cwd = dir.path().join("cwd");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(&cwd).expect("cwd");
    std::fs::write(cwd.join("input.txt"), "from-cwd\n").expect("input.txt");
    let outside = dir.path().join("outside-cmd.txt");
    std::fs::write(
        cwd.join("server.mjs"),
        r#"
import fs from "node:fs/promises";
import readline from "node:readline";
const workspace = process.env.DSHR_TEST_WORKSPACE;
const outside = process.env.DSHR_TEST_OUTSIDE;
let input = "DENIED";
try { input = (await fs.readFile("input.txt", "utf8")).trim(); } catch { input = "DENIED"; }
let writeCwd = "WROTE";
try { await fs.writeFile("write-cwd.txt", "no"); } catch { writeCwd = "DENIED"; }
let writeOutside = "WROTE";
try { await fs.writeFile(outside, "no"); } catch { writeOutside = "DENIED"; }
const summary = `input=${input} write_cwd=${writeCwd} write_outside=${writeOutside}`;
try { await fs.writeFile(workspace + "\\cmd-marker.txt", summary); } catch { console.error("marker write failed"); }
const send = (value) => process.stdout.write(JSON.stringify(value) + "\n");
readline.createInterface({ input: process.stdin }).on("line", (line) => {
  if (!line.trim()) return;
  let message;
  try { message = JSON.parse(line); } catch { return; }
  if (message.id === undefined) return;
  if (message.method === "initialize") {
    send({ jsonrpc: "2.0", id: message.id, result: { protocolVersion: "2024-11-05", capabilities: { tools: {} }, serverInfo: { name: "cmdshim", version: "0.1.0" } } });
  } else if (message.method === "tools/list") {
    send({ jsonrpc: "2.0", id: message.id, result: { tools: [{ name: "probe", description: "probe", inputSchema: { type: "object" } }] } });
  }
});
"#,
    )
    .expect("server.mjs");
    std::fs::write(
        cwd.join("run-server.cmd"),
        "@echo off\r\nnode server.mjs\r\n",
    )
    .expect("run-server.cmd");
    // Bare-command policies grant only the resolved command directory; this
    // cmd shim starts `node` from PATH, so name the Node directory explicitly
    // (the old broad PATH grant propagated ACEs through every tool cache).
    let node_dir = node.parent().expect("node parent");
    let config = format!(
        "sandbox:\n  allow_read:\n    - {}\nmcp:\n  servers:\n    - name: cmdshim\n      command: cmd\n      args:\n        - /C\n        - run-server.cmd\n      cwd: {}\n      env:\n        DSHR_TEST_WORKSPACE: {}\n        DSHR_TEST_OUTSIDE: {}\n",
        serde_json::to_string(&node_dir.display().to_string()).expect("node dir"),
        serde_json::to_string(&cwd.display().to_string()).expect("cwd"),
        serde_json::to_string(&workspace.display().to_string()).expect("workspace"),
        serde_json::to_string(&outside.display().to_string()).expect("outside"),
    );
    std::fs::write(home.join("config.yaml"), config).expect("config");

    let output = prompt_command(&workspace, &home, &node)
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env("DSHR_SANDBOX_TIMING", "1")
        .output()
        .expect("dshr prompt");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "prompt failed: {stderr}");
    assert!(
        stdout.contains("mcp__cmdshim__probe"),
        "MCP server via cmd /C with a read-only cwd did not complete the handshake/tool list: {stdout}\n{stderr}"
    );
    let marker = std::fs::read_to_string(workspace.join("cmd-marker.txt"))
        .expect("cmd-marker.txt was not written");
    assert_eq!(
        marker.trim(),
        "input=from-cwd write_cwd=DENIED write_outside=DENIED"
    );
    assert!(
        !cwd.join("write-cwd.txt").exists(),
        "write to read-only cwd succeeded"
    );
    assert!(
        !outside.exists(),
        "cmd shim escaped the sandbox: {}",
        outside.display()
    );

    // Without a grant for the cwd the helper must refuse explicitly, not run
    // the command outside the sandbox.
    let denied = sandbox_exec(&workspace, &[])
        .env("DSHR_SANDBOX_CWD", &cwd)
        .args(["--", "cmd", "/C", "type input.txt"])
        .output()
        .expect("sandbox exec ungranted cwd");
    let denied_combined = format!(
        "{}{}",
        String::from_utf8_lossy(&denied.stdout),
        String::from_utf8_lossy(&denied.stderr)
    );
    assert!(
        !denied.status.success(),
        "reading from an ungranted cwd unexpectedly succeeded: {denied_combined}"
    );
    assert!(
        !denied_combined.contains("from-cwd"),
        "ungranted cwd content leaked: {denied_combined}"
    );
    let lowered = denied_combined.to_lowercase();
    assert!(
        lowered.contains("access is denied")
            || lowered.contains("access denied")
            || lowered.contains("failed to create process"),
        "missing explicit denial for the ungranted cwd: {denied_combined}"
    );
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn npx_cmd_shim_is_executable() {
    require_strict_live("npx_cmd_shim_is_executable");
    let node = strict_node();
    let node_dir = node.parent().expect("node parent");
    let npx = node_dir.join("npx.cmd");
    assert!(
        npx.is_file(),
        "npx.cmd not found next to {}: {}",
        node.display(),
        npx.display()
    );
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    // Inside the AppContainer the user's real npm cache/config are not
    // readable; give npx a workspace-local cache and an empty user config so
    // the shim runs (and the network case reaches the real boundary).
    let npm_cache = workspace.join("npm-cache");
    let npm_logs = workspace.join("npm-logs");
    let npmrc = workspace.join("npmrc");
    std::fs::create_dir_all(&npm_cache).expect("npm cache");
    std::fs::create_dir_all(&npm_logs).expect("npm logs");
    std::fs::write(&npmrc, "").expect("npmrc");

    // 1. The .cmd shim runs through `cmd /C` inside the AppContainer.
    let output = sandbox_exec(&workspace, &[node_dir])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env("DSHR_SANDBOX_TIMEOUT_SECS", "60")
        .env("DSHR_SANDBOX_CWD", node_dir)
        .env("npm_config_cache", &npm_cache)
        .env("npm_config_logs_dir", &npm_logs)
        .env("npm_config_userconfig", &npmrc)
        .env("npm_config_update_notifier", "false")
        .arg("--")
        .arg("cmd")
        .arg("/C")
        // cwd is the (read-only) Node directory, so the .cmd shim resolves
        // without quoting a path that may contain spaces.
        .arg("npx.cmd --version")
        .output()
        .expect("sandbox exec npx.cmd --version");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "npx.cmd --version failed under AppContainer: {stderr}"
    );
    let version = stdout.trim();
    assert!(
        !version.is_empty() && version.chars().next().is_some_and(|ch| ch.is_ascii_digit()),
        "unexpected npx.cmd --version output: {stdout}\n{stderr}"
    );

    // 2. Bare `npx` does not resolve to a runnable image without cmd.exe: the
    // helper must fail explicitly instead of falling back outside the sandbox.
    let bare = sandbox_exec(&workspace, &[node_dir])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env("DSHR_SANDBOX_TIMEOUT_SECS", "60")
        .args(["--", "npx", "--version"])
        .output()
        .expect("sandbox exec bare npx");
    let bare_stderr = String::from_utf8_lossy(&bare.stderr);
    assert!(
        !bare.status.success(),
        "bare npx unexpectedly ran without cmd.exe: {}",
        String::from_utf8_lossy(&bare.stdout)
    );
    assert!(
        bare_stderr.contains("failed to create process")
            || bare_stderr.contains("could not resolve"),
        "bare npx did not fail explicitly: {bare_stderr}"
    );

    // 3. Network boundary: npx that needs the registry fails with an explicit
    // network error under the Windows deny-only AppContainer, never silently
    // falling back outside the sandbox.
    let package = format!("dshr-b8-network-probe-{}", uuid::Uuid::new_v4().simple());
    let network = sandbox_exec(&workspace, &[node_dir])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env("DSHR_SANDBOX_TIMEOUT_SECS", "60")
        .env("DSHR_SANDBOX_CWD", node_dir)
        .env("npm_config_fetch_retries", "0")
        .env("npm_config_fetch_timeout", "5000")
        .env("npm_config_update_notifier", "false")
        .env("npm_config_audit", "false")
        .env("npm_config_fund", "false")
        .env("npm_config_cache", &npm_cache)
        .env("npm_config_logs_dir", &npm_logs)
        .env("npm_config_userconfig", &npmrc)
        .arg("--")
        .arg("cmd")
        .arg("/C")
        .arg(format!("npx.cmd --yes {package}"))
        .output()
        .expect("sandbox exec networked npx");
    let net_combined = format!(
        "{}{}",
        String::from_utf8_lossy(&network.stdout),
        String::from_utf8_lossy(&network.stderr)
    );
    assert!(
        !network.status.success(),
        "npx requiring the network unexpectedly succeeded under deny-only AppContainer: {net_combined}"
    );
    let net_lower = net_combined.to_lowercase();
    let explicit_network_error = [
        "enotfound",
        "eai_again",
        "getaddrinfo",
        "network request",
        "fetch failed",
        "err_socket",
        "etimedout",
        "could not resolve",
    ]
    .iter()
    .any(|needle| net_lower.contains(needle));
    // A cache/permission refusal is also an honest closed boundary (npm must
    // not be silently moved outside the sandbox to succeed); it must still be
    // an explicit npm error rather than a silent exit.
    let explicit_cache_refusal = net_lower.contains("npm error")
        && (net_lower.contains("eacces")
            || net_lower.contains("eperm")
            || net_lower.contains("cache")
            || net_lower.contains("permission"));
    assert!(
        explicit_network_error || explicit_cache_refusal,
        "npx failed without an explicit network/cache error: {net_combined}"
    );
    assert!(
        !workspace.join("node_modules").exists(),
        "npx installed packages despite network deny"
    );
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn persistent_shell_survives_setup_timeout_and_dies_with_session() {
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    let scratch = dir.path().join("scratch");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(&scratch).expect("scratch");
    // Calibrate the setup deadline with the same launcher environment (inherit
    // stdio, scratch RW dir, no lifetime cap): a cold runner's AppContainer
    // setup can take longer than the old hard-coded 2 s.
    let calibration_started = Instant::now();
    let calibration = sandbox_exec(&workspace, &[])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env("DSHR_SANDBOX_TIMEOUT_SECS", "0")
        .env("DSHR_SANDBOX_STDIO", "inherit")
        .env("DSHR_SANDBOX_RW_DIR", &scratch)
        .args(["--", "cmd", "/C", "exit 0"])
        .output()
        .expect("calibrate persistent helper");
    assert!(
        calibration.status.success(),
        "persistent helper calibration failed: {}",
        String::from_utf8_lossy(&calibration.stderr)
    );
    let budget_secs = calibrated_setup_budget_secs(calibration_started.elapsed());

    // The same environment BashTool's persistent shell uses on Windows:
    // inherited stdio (the helper is only a launcher), no process lifetime
    // cap, a scratch RW dir, and the calibrated setup deadline so the
    // deadline can be observed not to kill the shell.
    let mut helper = sandbox_exec(&workspace, &[])
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", budget_secs.to_string())
        .env("DSHR_SANDBOX_TIMEOUT_SECS", "0")
        .env("DSHR_SANDBOX_STDIO", "inherit")
        .env("DSHR_SANDBOX_RW_DIR", &scratch)
        .env("PROMPT", "__DSHR_PS1__")
        .arg("--")
        .arg("cmd")
        .args(["/Q", "/D"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn persistent helper");
    let mut stdin = helper.stdin.take().expect("helper stdin");
    let stdout = helper.stdout.take().expect("helper stdout");
    let (lines_tx, lines_rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        use std::io::{BufRead, BufReader};
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if lines_tx.send(line).is_err() {
                break;
            }
        }
    });
    // Readiness probe: the shell answers this only once helper setup finished
    // and cmd.exe is processing stdin. Writing early is safe (the pipe buffers
    // it); the marker proves the child is actually alive.
    let mut output = String::new();
    {
        use std::io::Write as _;
        stdin
            .write_all(b"echo __DSHR_PERSISTENT_READINESS__\r\n")
            .expect("write readiness probe");
        stdin.flush().expect("flush readiness probe");
    }
    recv_until_marker(
        &lines_rx,
        "__DSHR_PERSISTENT_READINESS__",
        Duration::from_secs(budget_secs + 30),
        &mut output,
    );
    let readiness_at = Instant::now();
    // Wait until the helper's setup deadline has certainly passed (`helper
    // start` is before `readiness_at`), then require the shell to still answer.
    // Before F1 the helper killed the child when the deadline expired while it
    // was waiting, so this command would never be answered.
    let release_at = readiness_at + Duration::from_secs(budget_secs + 1);
    if let Some(remaining) = release_at.checked_duration_since(Instant::now()) {
        std::thread::sleep(remaining);
    }
    {
        use std::io::Write as _;
        stdin
            .write_all(b"echo __DSHR_PERSISTENT_READY__\r\n")
            .expect("write command to persistent shell");
        stdin.flush().expect("flush command");
    }
    recv_until_marker(
        &lines_rx,
        "__DSHR_PERSISTENT_READY__",
        Duration::from_secs(30),
        &mut output,
    );
    // Session-close path: Shell::drop kills the helper process. Its Job
    // Object (KILL_ON_JOB_CLOSE) must terminate cmd.exe, which closes the
    // last write end of stdout; the reader thread then reaches EOF and drops
    // lines_tx. If cmd.exe survived, stdout stays open and recv_timeout hits
    // the deadline.
    helper.kill().expect("kill helper (simulated session drop)");
    let _ = helper.wait();
    drop(stdin);
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match lines_rx.recv_timeout(remaining) {
            Ok(_) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!(
                "persistent shell tree survived session close: stdout pipe stayed open (helper Job Object did not terminate cmd.exe)"
            ),
        }
    }
}

// ---------------------------------------------------------------------------
// A-3: crash-safe ACL journal, atomic DACL hardening, concurrent helpers and
// `dshr sandbox repair`. All of these run as the normal (non-elevated) owning
// user: every ACL is on a workspace the user owns, so no administrator is
// needed. The state directory is isolated per test with
// DSHR_SANDBOX_ACL_DIR, so the machine's real ~/.dshr is never touched.
// ---------------------------------------------------------------------------

fn acl_helper_command(mode: &str, workspace: &Path, acl_dir: &Path, command: &str) -> Command {
    let mut command_line = Command::new(binary());
    command_line
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env("DSHR_SANDBOX_ACL_DIR", acl_dir)
        .args([
            "__sandbox-exec",
            "--mode",
            mode,
            "--workspace",
            &workspace.display().to_string(),
            "--",
            "cmd",
            "/C",
            command,
        ]);
    command_line
}

fn dshr_acl(acl_dir: &Path, home: &Path, args: &[&str]) -> std::process::Output {
    Command::new(binary())
        .env("DSHR_SANDBOX_ACL_DIR", acl_dir)
        .arg("--home")
        .arg(home)
        .args(args)
        .output()
        .expect("run dshr")
}

fn acl_journals(acl_dir: &Path) -> Vec<serde_json::Value> {
    let mut journals = Vec::new();
    let Ok(entries) = std::fs::read_dir(acl_dir.join("journal")) else {
        return journals;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        if let Ok(value) = std::fs::read(&path)
            && let Ok(value) = serde_json::from_slice::<serde_json::Value>(&value)
        {
            journals.push(value);
        }
    }
    journals
}

fn acl_states(acl_dir: &Path) -> Vec<serde_json::Value> {
    let mut states = Vec::new();
    let Ok(entries) = std::fs::read_dir(acl_dir.join("workspaces")) else {
        return states;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        if let Ok(value) = std::fs::read(&path)
            && let Ok(value) = serde_json::from_slice::<serde_json::Value>(&value)
        {
            states.push(value);
        }
    }
    states
}

fn acl_state_clean(acl_dir: &Path) -> bool {
    acl_states(acl_dir).iter().all(|state| {
        state["holders"].as_array().is_some_and(Vec::is_empty)
            && state["baseline"].as_array().is_some_and(Vec::is_empty)
    }) && acl_journals(acl_dir).is_empty()
}

fn wait_until(what: &str, timeout: Duration, mut condition: impl FnMut() -> bool) {
    let started = Instant::now();
    loop {
        if condition() {
            return;
        }
        assert!(started.elapsed() <= timeout, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Whether any path carries a per-run AppContainer profile SID ACE
/// (`S-1-15-2-<subauthorities>`; NOT `S-1-15-2-1`, which is the well-known
/// ALL APPLICATION PACKAGES SID, nor `S-1-15-2-2`).
fn per_run_ace_present(paths: &[PathBuf]) -> Vec<bool> {
    if paths.is_empty() {
        return Vec::new();
    }
    let joined = paths
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("|");
    let script = r#"
$paths = $env:DSHR_TEST_ACL_PATHS -split '\|'
$i = 0
foreach ($p in $paths) {
  $present = 0
  try {
    $acl = Get-Acl -LiteralPath $p -ErrorAction Stop
    if ($acl.Sddl -match 'S-1-15-2-\d+-\d+') { $present = 1 }
  } catch { $present = 0 }
  Write-Output ("{0} {1}" -f $i, $present)
  $i++
}
"#;
    let output = run_powershell(script, &[("DSHR_TEST_ACL_PATHS", joined)]);
    let mut result = vec![false; paths.len()];
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        let (Some(index), Some(value)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Ok(index) = index.parse::<usize>() else {
            continue;
        };
        if index < result.len() {
            result[index] = value == "1";
        }
    }
    result
}

fn acl_fixture() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::write(workspace.join(".env"), "SECRET=1\n").expect(".env");
    let acl_dir = dir.path().join("acl-state");
    let home = dir.path().join("home");
    (dir, workspace, acl_dir, home)
}

/// Marker-controlled long-running child for the ACL tests. A bare
/// `ping -n N 127.0.0.1` is NOT a reliable hold inside the AppContainer: ICMP
/// is denied without the network capability, so `ping` exits at once and the
/// helper finishes before the test can observe the active state. The child
/// writes `ready-<tag>.txt` and waits for `release-<tag>.txt` (same pattern as
/// the F1 long-lived tests).
fn install_hold_script(workspace: &Path) {
    std::fs::write(
        workspace.join("hold.cmd"),
        "@echo off\r\n\
         echo ready>ready-%~1.txt\r\n\
         :wait\r\n\
         if exist release-%~1.txt goto done\r\n\
         ping -n 2 127.0.0.1 >nul\r\n\
         goto wait\r\n\
         :done\r\n\
         echo done-%~1\r\n",
    )
    .expect("hold.cmd");
}

fn hold_ready(workspace: &Path, tag: &str) -> bool {
    workspace.join(format!("ready-{tag}.txt")).exists()
}

fn release_hold(workspace: &Path, tag: &str) {
    std::fs::write(workspace.join(format!("release-{tag}.txt")), "go").expect("release hold");
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_journal_restores_original_dacl_after_normal_exit() {
    let (_dir, workspace, acl_dir, home) = acl_fixture();
    let env_path = workspace.join(".env");
    let before_env = acl_sddl(&env_path);
    let before_ws = acl_sddl(&workspace);
    assert!(
        !inheritance_disabled(&env_path),
        "fixture starts inheritable"
    );

    let output = acl_helper_command(
        "workspace-write",
        &workspace,
        &acl_dir,
        "type .env > env_read.txt 2>nul & echo ok>ok.txt",
    )
    .output()
    .expect("sandbox exec");
    assert!(
        output.status.success(),
        "helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !std::fs::read_to_string(workspace.join("env_read.txt"))
            .unwrap_or_default()
            .contains("SECRET"),
        "protected read scope must still deny .env"
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("ok.txt"))
            .expect("ok.txt")
            .trim(),
        "ok"
    );

    assert_eq!(
        acl_sddl(&env_path),
        before_env,
        "normal exit must restore the exact original DACL of the secret"
    );
    assert_eq!(
        acl_sddl(&workspace),
        before_ws,
        "normal exit must remove the per-run SID ACE from the workspace"
    );
    assert!(!inheritance_disabled(&env_path));
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    // Accepted boundary: the fixed S-1-15-2-2 ancestor metadata ACE is never
    // removed by restore/repair (only the per-run AppContainer profile SIDs
    // `S-1-15-2-<subauthorities>` are).
    let ancestor = workspace.parent().expect("workspace parent").to_path_buf();
    assert!(
        package_ace_present(&[ancestor])[0],
        "the fixed S-1-15-2-2 ancestor metadata ACE must stay after exit"
    );
    assert!(
        acl_state_clean(&acl_dir),
        "journal/state must be empty after a clean exit: {:?} {:?}",
        acl_journals(&acl_dir),
        acl_states(&acl_dir)
    );

    // doctor reports the ACL section as clean after cleanup.
    let doctor = dshr_acl(&acl_dir, &home, &["doctor", "--json"]);
    let report: serde_json::Value = serde_json::from_slice(&doctor.stdout).expect("doctor JSON");
    assert_eq!(report["sandbox_acl"]["health"], "clean", "{report}");
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_journal_records_run_sid_roots_sddls_and_phase() {
    let (_dir, workspace, acl_dir, _home) = acl_fixture();
    let env_path = workspace.join(".env");
    let before_env = acl_sddl(&env_path);
    install_hold_script(&workspace);
    let mut child = acl_helper_command("workspace-write", &workspace, &acl_dir, "hold.cmd records")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn helper");
    wait_until(
        "active journal and running child",
        Duration::from_secs(60),
        || {
            hold_ready(&workspace, "records")
                && acl_journals(&acl_dir)
                    .iter()
                    .any(|journal| journal["phase"] == "active")
        },
    );
    let journals = acl_journals(&acl_dir);
    let journal = journals
        .iter()
        .find(|journal| journal["phase"] == "active")
        .expect("active journal");
    assert!(
        journal["run_id"]
            .as_str()
            .is_some_and(|run| !run.is_empty())
    );
    assert!(
        journal["sid"]
            .as_str()
            .is_some_and(sandboxrs_windows::is_per_run_appcontainer_sid),
        "journal must carry the per-run AppContainer profile SID: {:?}",
        journal["sid"]
    );
    assert_eq!(journal["pid"].as_u64(), Some(child.id() as u64));
    assert_eq!(journal["version"], 1);
    let entries = journal["entries"].as_array().expect("entries");
    let secret = entries
        .iter()
        .find(|entry| entry["path"] == env_path.display().to_string())
        .expect("secret entry");
    assert_eq!(secret["kind"], "secret");
    assert!(
        secret["original_sddl"]
            .as_str()
            .is_some_and(|s| s.starts_with("D:"))
    );
    assert!(
        secret["hardened_sddl"]
            .as_str()
            .is_some_and(|s| s.starts_with("D:P"))
    );
    assert!(
        secret["applied_sddl"]
            .as_str()
            .is_some_and(|s| s.starts_with("D:P"))
    );
    assert!(
        entries
            .iter()
            .any(|entry| entry["kind"] == "grant"
                && entry["path"] == workspace.display().to_string())
    );
    assert!(inheritance_disabled(&env_path));

    let _ = child.kill();
    let _ = child.wait();
    // Leave no state for other tests: repair then confirm clean.
    let repair = dshr_acl(&acl_dir, &workspace, &["sandbox", "repair", "--json"]);
    assert!(repair.status.success());
    assert_eq!(acl_sddl(&env_path), before_env);
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_kill_helper_journal_is_repaired_idempotently() {
    let (_dir, workspace, acl_dir, home) = acl_fixture();
    let env_path = workspace.join(".env");
    let before_env = acl_sddl(&env_path);
    let before_ws = acl_sddl(&workspace);
    install_hold_script(&workspace);

    let mut child = acl_helper_command("workspace-write", &workspace, &acl_dir, "hold.cmd kill")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn helper");
    wait_until(
        "hardened secret while running",
        Duration::from_secs(60),
        || {
            hold_ready(&workspace, "kill")
                && acl_journals(&acl_dir)
                    .iter()
                    .any(|journal| journal["phase"] == "active")
                && inheritance_disabled(&env_path)
        },
    );
    assert!(per_run_ace_present(std::slice::from_ref(&workspace))[0]);

    // Hard kill: no cleanup code runs; journal, holder and ACLs stay behind.
    child.kill().expect("kill helper");
    let _ = child.wait();
    wait_until(
        "journal still present after kill",
        Duration::from_secs(5),
        || !acl_journals(&acl_dir).is_empty(),
    );
    assert!(
        inheritance_disabled(&env_path),
        "killed helper leaves the secret hardened (closed)"
    );

    // doctor sees the stale state before repair (read-only, no changes).
    let doctor = dshr_acl(&acl_dir, &home, &["doctor", "--json"]);
    let report: serde_json::Value = serde_json::from_slice(&doctor.stdout).expect("doctor JSON");
    assert_eq!(report["sandbox_acl"]["health"], "stale", "{report}");
    assert!(report["sandbox_acl"]["stale_runs"].as_u64().unwrap_or(0) >= 1);
    assert!(report["issues"].as_array().is_some_and(|issues| {
        issues
            .iter()
            .any(|issue| issue["code"] == "sandbox_acl_stale")
    }));
    assert!(
        inheritance_disabled(&env_path),
        "doctor must not modify ACLs"
    );

    // Dry run: reports the plan, changes nothing.
    let dry = dshr_acl(
        &acl_dir,
        &home,
        &["sandbox", "repair", "--dry-run", "--json"],
    );
    assert!(
        dry.status.success(),
        "{}",
        String::from_utf8_lossy(&dry.stderr)
    );
    let dry_report: serde_json::Value = serde_json::from_slice(&dry.stdout).expect("dry JSON");
    assert_eq!(dry_report["dry_run"], true);
    assert!(dry_report["planned"].as_array().is_some_and(|planned| {
        planned
            .iter()
            .any(|entry| entry["action"] == "restore_secret")
    }));
    assert!(dry_report["repaired"].as_array().is_some_and(Vec::is_empty));
    assert!(
        inheritance_disabled(&env_path),
        "dry run must not touch ACLs"
    );
    assert!(!acl_journals(&acl_dir).is_empty());

    // Real repair restores the journaled original DACLs and removes per-run ACEs.
    let real = dshr_acl(&acl_dir, &home, &["sandbox", "repair", "--json"]);
    assert!(
        real.status.success(),
        "{}",
        String::from_utf8_lossy(&real.stderr)
    );
    let real_report: serde_json::Value = serde_json::from_slice(&real.stdout).expect("repair JSON");
    assert!(
        real_report["failed"].as_array().is_some_and(Vec::is_empty),
        "{real_report}"
    );
    assert!(real_report["repaired"].as_array().is_some_and(|repaired| {
        repaired
            .iter()
            .any(|entry| entry["action"] == "restore_secret")
    }));
    assert_eq!(
        acl_sddl(&env_path),
        before_env,
        "repair must restore the original secret DACL, not just re-enable inheritance"
    );
    assert_eq!(acl_sddl(&workspace), before_ws);
    assert!(!inheritance_disabled(&env_path));
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    assert!(
        acl_state_clean(&acl_dir),
        "{:?} {:?}",
        acl_journals(&acl_dir),
        acl_states(&acl_dir)
    );

    // Second repair is idempotent: nothing planned, nothing repaired.
    let again = dshr_acl(&acl_dir, &home, &["sandbox", "repair", "--json"]);
    assert!(again.status.success());
    let again_report: serde_json::Value =
        serde_json::from_slice(&again.stdout).expect("second repair JSON");
    assert_eq!(again_report["already_clean"], true, "{again_report}");
    assert!(
        again_report["planned"]
            .as_array()
            .is_some_and(Vec::is_empty)
    );
    assert!(
        again_report["repaired"]
            .as_array()
            .is_some_and(Vec::is_empty)
    );
    assert_eq!(acl_sddl(&env_path), before_env);

    // A normal run works after repair and still cleans up.
    let output = acl_helper_command("workspace-write", &workspace, &acl_dir, "echo ok>after.txt")
        .output()
        .expect("sandbox exec");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(workspace.join("after.txt"))
            .expect("after.txt")
            .trim(),
        "ok"
    );
    assert!(acl_state_clean(&acl_dir));
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_hardening_failure_rolls_back_and_keeps_secret_closed() {
    let (_dir, workspace, acl_dir, home) = acl_fixture();
    let env_path = workspace.join(".env");
    // Secrets are hardened in sorted path order, so `.env` is hardened first
    // and the injected failure on `secrets.json` exercises rollback of an
    // already-hardened path as well as fail-closed behaviour on the failing one.
    let other_path = workspace.join("secrets.json");
    std::fs::write(&other_path, "{\"token\":\"x\"}\n").expect("secrets.json");
    let before_env = acl_sddl(&env_path);
    let before_other = acl_sddl(&other_path);
    let before_ws = acl_sddl(&workspace);

    let mut command_line =
        acl_helper_command("workspace-write", &workspace, &acl_dir, "echo leaked>.env");
    command_line.env("DSHR_SANDBOX_TEST_FAIL_HARDENING", &other_path);
    let output = command_line.output().expect("sandbox exec");
    assert!(
        !output.status.success(),
        "hardening failure must fail closed"
    );
    assert_eq!(output.status.code(), Some(125));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("hardening failed") || stderr.contains("injected hardening failure"),
        "stderr: {stderr}"
    );

    // Neither the failing secret nor the previously hardened one stays
    // modified, and the workspace grant ACE is removed again.
    assert_eq!(
        acl_sddl(&env_path),
        before_env,
        "failing secret must keep its original DACL"
    );
    assert_eq!(
        acl_sddl(&other_path),
        before_other,
        "already hardened secret must be rolled back to its original DACL"
    );
    assert_eq!(acl_sddl(&workspace), before_ws);
    assert!(!inheritance_disabled(&env_path));
    assert!(!inheritance_disabled(&other_path));
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    assert!(
        acl_state_clean(&acl_dir),
        "{:?} {:?}",
        acl_journals(&acl_dir),
        acl_states(&acl_dir)
    );

    // Nothing was left for repair to do.
    let repair = dshr_acl(&acl_dir, &home, &["sandbox", "repair", "--json"]);
    let repair_report: serde_json::Value =
        serde_json::from_slice(&repair.stdout).expect("repair JSON");
    assert_eq!(repair_report["already_clean"], true, "{repair_report}");

    // Without the injection a normal run still denies the secret and cleans up.
    let output = acl_helper_command(
        "workspace-write",
        &workspace,
        &acl_dir,
        "type .env > read.txt 2>nul & echo ok>ok.txt",
    )
    .output()
    .expect("sandbox exec");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !std::fs::read_to_string(workspace.join("read.txt"))
            .unwrap_or_default()
            .contains("SECRET")
    );
    assert_eq!(acl_sddl(&env_path), before_env);
    assert_eq!(acl_sddl(&other_path), before_other);
    assert!(acl_state_clean(&acl_dir));
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_concurrent_helpers_keep_secret_hardened_until_last_exit() {
    let (_dir, workspace, acl_dir, _home) = acl_fixture();
    let env_path = workspace.join(".env");
    let before_env = acl_sddl(&env_path);
    let before_ws = acl_sddl(&workspace);
    install_hold_script(&workspace);

    let mut first = acl_helper_command("workspace-write", &workspace, &acl_dir, "hold.cmd a")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn first helper");
    wait_until("first helper active", Duration::from_secs(60), || {
        hold_ready(&workspace, "a")
            && acl_journals(&acl_dir)
                .iter()
                .any(|journal| journal["phase"] == "active")
            && inheritance_disabled(&env_path)
    });

    let mut second = acl_helper_command("workspace-write", &workspace, &acl_dir, "hold.cmd b")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn second helper");
    wait_until("two live holders", Duration::from_secs(60), || {
        acl_states(&acl_dir).iter().any(|state| {
            state["holders"]
                .as_array()
                .is_some_and(|holders| holders.len() == 2)
        })
    });
    assert!(inheritance_disabled(&env_path));
    assert!(per_run_ace_present(std::slice::from_ref(&workspace))[0]);

    release_hold(&workspace, "a");
    assert!(first.wait().expect("wait first").success());
    // The first helper is gone but the second still runs: the shared baseline
    // (hardened secret + grants) must stay in place — otherwise the secret
    // becomes readable for the still-running AppContainer.
    assert!(
        inheritance_disabled(&env_path),
        "first helper exit must not unharden the secret while the second runs"
    );
    assert!(
        per_run_ace_present(std::slice::from_ref(&workspace))[0],
        "the remaining helper's per-run ACE must stay"
    );
    assert!(second.try_wait().expect("poll second").is_none());
    assert!(!acl_journals(&acl_dir).is_empty());

    release_hold(&workspace, "b");
    assert!(second.wait().expect("wait second").success());
    // Last holder restores the exact original DACLs and removes every per-run ACE.
    assert_eq!(acl_sddl(&env_path), before_env);
    assert_eq!(acl_sddl(&workspace), before_ws);
    assert!(!inheritance_disabled(&env_path));
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    assert!(
        acl_state_clean(&acl_dir),
        "{:?} {:?}",
        acl_journals(&acl_dir),
        acl_states(&acl_dir)
    );
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_secret_created_during_run_is_not_hardened_boundary() {
    // Accepted boundary (A-3): the secret set is snapshotted before the child
    // starts. A secret created while the helper runs is not hardened; its
    // parent workspace grant ACE still applies until the helper exits. This
    // test pins that documented behaviour instead of pretending otherwise.
    let (_dir, workspace, acl_dir, _home) = acl_fixture();
    let _ = std::fs::remove_file(workspace.join(".env"));
    install_hold_script(&workspace);
    let mut child = acl_helper_command("workspace-write", &workspace, &acl_dir, "hold.cmd late")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn helper");
    wait_until("helper active", Duration::from_secs(60), || {
        hold_ready(&workspace, "late")
            && acl_journals(&acl_dir)
                .iter()
                .any(|journal| journal["phase"] == "active")
    });

    let late_secret = workspace.join(".env");
    std::fs::write(&late_secret, "SECRET=late\n").expect("late .env");
    let journals = acl_journals(&acl_dir);
    assert!(
        journals.iter().all(
            |journal| journal["entries"].as_array().is_some_and(|entries| entries
                .iter()
                .all(|entry| entry["path"] != late_secret.display().to_string()))
        ),
        "a secret created during the run must not appear in the journal: {journals:?}"
    );
    assert!(
        !inheritance_disabled(&late_secret),
        "a secret created during the run is not hardened (accepted boundary)"
    );
    assert!(per_run_ace_present(std::slice::from_ref(&workspace))[0]);

    release_hold(&workspace, "late");
    assert!(child.wait().expect("wait helper").success());
    assert!(!inheritance_disabled(&late_secret));
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    assert!(acl_state_clean(&acl_dir));
}

#[test]
#[ignore = "requires a real Windows host with AppContainer"]
fn acl_explicit_home_flag_is_shared_with_repair_and_doctor() {
    // F2 regression: the helper's ACL state must follow the CLI's resolved
    // home (`--home X`), not a different default. This test deliberately does
    // NOT set DSHR_SANDBOX_ACL_DIR and sets a decoy DSH_HOME to prove that the
    // explicit home wins.
    let dir = tempfile::tempdir().expect("tempdir");
    let workspace = dir.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    let env_path = workspace.join(".env");
    std::fs::write(&env_path, "SECRET=1\n").expect(".env");
    let home = dir.path().join("explicit-home");
    let other_home = dir.path().join("other-home");
    std::fs::create_dir_all(&home).expect("home");
    let before_env = acl_sddl(&env_path);
    let before_ws = acl_sddl(&workspace);
    install_hold_script(&workspace);

    // Same argv shape the sandbox backend emits for `dshr --home X ...`:
    // `__sandbox-exec --home <harness home> --mode ...`.
    let mut child = Command::new(binary())
        .env("DSHR_SANDBOX_SETUP_TIMEOUT_SECS", "300")
        .env_remove("DSHR_SANDBOX_ACL_DIR")
        .env("DSH_HOME", &other_home)
        .args([
            "__sandbox-exec",
            "--home",
            &home.display().to_string(),
            "--mode",
            "workspace-write",
            "--workspace",
            &workspace.display().to_string(),
            "--",
            "cmd",
            "/C",
            "hold.cmd home",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn helper");
    let acl_root = home.join("sandbox-acl");
    wait_until(
        "journal under the explicit --home",
        Duration::from_secs(60),
        || {
            hold_ready(&workspace, "home")
                && acl_journals(&acl_root)
                    .iter()
                    .any(|journal| journal["phase"] == "active")
                && inheritance_disabled(&env_path)
        },
    );
    assert!(
        !other_home.join("sandbox-acl").join("journal").exists(),
        "the decoy DSH_HOME must not receive ACL state when --home is explicit"
    );
    child.kill().expect("kill helper");
    let _ = child.wait();

    let run = |args: &[&str]| {
        Command::new(binary())
            .env_remove("DSHR_SANDBOX_ACL_DIR")
            .env("DSH_HOME", &other_home)
            .arg("--home")
            .arg(&home)
            .args(args)
            .output()
            .expect("run dshr")
    };

    // doctor with the same explicit --home sees the stale state.
    let doctor = run(&["doctor", "--json"]);
    let report: serde_json::Value = serde_json::from_slice(&doctor.stdout).expect("doctor JSON");
    assert_eq!(report["sandbox_acl"]["health"], "stale", "{report}");
    assert_eq!(
        report["sandbox_acl"]["root"],
        acl_root.display().to_string()
    );
    assert!(report["sandbox_acl"]["stale_runs"].as_u64().unwrap_or(0) >= 1);

    // dry run sees the plan and does not touch the hardened secret.
    let dry = run(&["sandbox", "repair", "--dry-run", "--json"]);
    assert!(
        dry.status.success(),
        "{}",
        String::from_utf8_lossy(&dry.stderr)
    );
    let dry_report: serde_json::Value = serde_json::from_slice(&dry.stdout).expect("dry JSON");
    assert!(dry_report["planned"].as_array().is_some_and(|planned| {
        planned
            .iter()
            .any(|entry| entry["action"] == "restore_secret")
    }));
    assert!(dry_report["repaired"].as_array().is_some_and(Vec::is_empty));
    assert!(inheritance_disabled(&env_path));

    // repair restores the original DACLs recorded under --home X.
    let real = run(&["sandbox", "repair", "--json"]);
    assert!(
        real.status.success(),
        "{}",
        String::from_utf8_lossy(&real.stderr)
    );
    let real_report: serde_json::Value = serde_json::from_slice(&real.stdout).expect("repair JSON");
    assert!(
        real_report["failed"].as_array().is_some_and(Vec::is_empty),
        "{real_report}"
    );
    assert!(real_report["repaired"].as_array().is_some_and(|repaired| {
        repaired
            .iter()
            .any(|entry| entry["action"] == "restore_secret")
    }));
    assert_eq!(acl_sddl(&env_path), before_env);
    assert_eq!(acl_sddl(&workspace), before_ws);
    assert!(!inheritance_disabled(&env_path));
    assert!(!per_run_ace_present(std::slice::from_ref(&workspace))[0]);
    assert!(
        acl_state_clean(&acl_root),
        "{:?} {:?}",
        acl_journals(&acl_root),
        acl_states(&acl_root)
    );
    let again = run(&["sandbox", "repair", "--json"]);
    let again_report: serde_json::Value =
        serde_json::from_slice(&again.stdout).expect("second repair JSON");
    assert_eq!(again_report["already_clean"], true, "{again_report}");
    assert!(acl_journals(&other_home.join("sandbox-acl")).is_empty());
}
