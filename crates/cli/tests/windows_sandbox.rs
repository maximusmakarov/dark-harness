#![cfg(windows)]

use std::path::Path;
use std::process::Command;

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
