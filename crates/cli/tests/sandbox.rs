use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use assert_cmd::Command;
use predicates::prelude::*;

fn dshr(home: &Path) -> Command {
    let mut command = Command::cargo_bin("dshr").expect("dshr binary");
    command.arg("--home").arg(home);
    command
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent");
    }
    std::fs::write(path, text).expect("write");
}

fn git_available() -> bool {
    ProcessCommand::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn init_repo(source: &Path) {
    ProcessCommand::new("git")
        .arg("-C")
        .arg(source)
        .args(["init", "-q"])
        .status()
        .expect("git init");
    write(&source.join("README.md"), "hello\n");
    ProcessCommand::new("git")
        .arg("-C")
        .arg(source)
        .args(["add", "."])
        .status()
        .expect("git add");
    ProcessCommand::new("git")
        .arg("-C")
        .arg(source)
        .args([
            "-c",
            "user.name=dshr",
            "-c",
            "user.email=dshr@example.invalid",
            "commit",
            "-q",
            "-m",
            "init",
        ])
        .status()
        .expect("git commit");
}

#[test]
fn create_copies_a_plain_directory_without_heavy_entries() {
    let home = tempfile::tempdir().expect("home");
    let source = tempfile::tempdir().expect("source");
    write(&source.path().join("src/main.rs"), "fn main() {}\n");
    write(&source.path().join("target/debug/junk"), "junk");
    write(&source.path().join("node_modules/pkg/index.js"), "x");

    let output = dshr(home.path())
        .args(["sandbox", "create"])
        .arg(source.path())
        .args(["--name", "demo", "--json"])
        .output()
        .expect("create");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let created: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json output");
    assert_eq!(created["name"], "demo");
    assert_eq!(created["kind"], "copy");

    let dest = home.path().join("sandboxes/demo");
    assert_eq!(
        std::fs::read_to_string(dest.join("src/main.rs")).expect("copy"),
        "fn main() {}\n"
    );
    assert!(!dest.join("target").exists());
    assert!(!dest.join("node_modules").exists());

    let list = dshr(home.path())
        .args(["sandbox", "list", "--json"])
        .output()
        .expect("list");
    let listed: serde_json::Value = serde_json::from_slice(&list.stdout).expect("list json");
    assert_eq!(listed["sandboxes"][0]["name"], "demo");
    assert_eq!(listed["sandboxes"][0]["kind"], "copy");

    let path = dshr(home.path())
        .args(["sandbox", "path", "demo"])
        .output()
        .expect("path");
    assert_eq!(
        std::fs::canonicalize(PathBuf::from(String::from_utf8_lossy(&path.stdout).trim()))
            .expect("sandbox path exists"),
        std::fs::canonicalize(&dest).expect("dest exists")
    );

    dshr(home.path())
        .args(["sandbox", "remove", "demo"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--force"));
    assert!(dest.exists());

    dshr(home.path())
        .args(["sandbox", "remove", "demo", "--force"])
        .assert()
        .success();
    assert!(!dest.exists());
}

#[test]
fn create_clones_a_git_repository_and_drops_origin() {
    if !git_available() {
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let source = tempfile::tempdir().expect("source");
    init_repo(source.path());

    let output = dshr(home.path())
        .args(["sandbox", "create"])
        .arg(source.path())
        .args(["--name", "repo"])
        .output()
        .expect("create");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let dest = home.path().join("sandboxes/repo");
    assert!(dest.join(".git").is_dir());
    assert_eq!(
        std::fs::read_to_string(dest.join("README.md")).expect("clone"),
        "hello\n"
    );
    let status = ProcessCommand::new("git")
        .arg("-C")
        .arg(&dest)
        .args(["status", "--porcelain"])
        .output()
        .expect("status");
    assert!(status.status.success());
    assert!(status.stdout.is_empty(), "clone is dirty");
    let remotes = ProcessCommand::new("git")
        .arg("-C")
        .arg(&dest)
        .arg("remote")
        .output()
        .expect("remotes");
    assert!(
        remotes.stdout.is_empty(),
        "origin must not point at the source"
    );

    let list = dshr(home.path())
        .args(["sandbox", "list", "--json"])
        .output()
        .expect("list");
    let listed: serde_json::Value = serde_json::from_slice(&list.stdout).expect("list json");
    assert_eq!(listed["sandboxes"][0]["kind"], "git");
}

#[test]
fn create_warns_about_uncommitted_changes_and_copy_skips_vcs() {
    if !git_available() {
        return;
    }
    let home = tempfile::tempdir().expect("home");
    let source = tempfile::tempdir().expect("source");
    init_repo(source.path());
    write(&source.path().join("draft.txt"), "not committed\n");

    let output = dshr(home.path())
        .args(["sandbox", "create"])
        .arg(source.path())
        .args(["--name", "dirty"])
        .output()
        .expect("create");
    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("uncommitted changes"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!home.path().join("sandboxes/dirty/draft.txt").exists());

    let copied = dshr(home.path())
        .args(["sandbox", "create"])
        .arg(source.path())
        .args(["--name", "copy", "--copy", "--json"])
        .output()
        .expect("copy create");
    assert!(copied.status.success());
    let created: serde_json::Value = serde_json::from_slice(&copied.stdout).expect("json output");
    assert_eq!(created["kind"], "copy");
    let dest = home.path().join("sandboxes/copy");
    assert!(!dest.join(".git").exists());
    assert!(dest.join("README.md").exists());
    assert!(dest.join("draft.txt").exists());
}

#[test]
fn create_rejects_existing_names_and_path_traversal() {
    let home = tempfile::tempdir().expect("home");
    let source = tempfile::tempdir().expect("source");
    write(&source.path().join("file.txt"), "x");

    dshr(home.path())
        .args(["sandbox", "create"])
        .arg(source.path())
        .args(["--name", "twice"])
        .assert()
        .success();
    dshr(home.path())
        .args(["sandbox", "create"])
        .arg(source.path())
        .args(["--name", "twice"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("already exists"));

    dshr(home.path())
        .args(["sandbox", "path", "../escape"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid workspace name"));

    dshr(home.path())
        .args(["sandbox", "path", "missing"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("does not exist"));

    let dest: PathBuf = home.path().join("sandboxes/twice");
    assert!(dest.is_dir());
}
