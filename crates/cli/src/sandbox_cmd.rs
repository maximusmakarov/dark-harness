//! `dshr sandbox`: dedicated workspaces for the OS sandbox.
//!
//! The Windows AppContainer backend grants an inheritable ACL on the workspace
//! root, and Windows propagates it to every existing entry. On a real repository
//! (`target/`, `node_modules/`) that costs minutes per command. A dedicated
//! workspace — a git clone or a filtered copy — keeps the original tree
//! untouched and the ACL scope small.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::{Args, Subcommand};
use dshr_config::ConfigLoader;
use dshr_core::{DshrError, Result};

/// Directory names that are build output, dependency caches, or VCS metadata.
/// A plain copy skips them: the agent regenerates or owns them, and copying
/// `target/` would defeat the point of a dedicated workspace.
const SKIP_NAMES: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "target",
    "node_modules",
    ".venv",
    "venv",
    ".next",
    "dist",
    "build",
    "__pycache__",
    ".cache",
];

#[derive(Debug, Args)]
pub struct SandboxArgs {
    #[command(subcommand)]
    pub action: SandboxAction,
}

#[derive(Debug, Subcommand)]
pub enum SandboxAction {
    /// Create a dedicated workspace from a repository or directory
    Create {
        /// Source directory (defaults to the current directory)
        source: Option<PathBuf>,
        /// Workspace name (defaults to <dir>-<hash>)
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
        /// Copy files instead of cloning a git repository
        #[arg(long)]
        copy: bool,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// List dedicated workspaces
    List {
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Print the absolute path of a workspace
    Path {
        /// Workspace name
        name: String,
    },
    /// Repair ACL state left by a crashed or killed Windows sandbox helper
    Repair {
        /// Report what would be restored without changing any ACL
        #[arg(long)]
        dry_run: bool,
        /// Machine-readable output
        #[arg(long)]
        json: bool,
    },
    /// Delete a workspace and everything in it
    Remove {
        /// Workspace name
        name: String,
        /// Required: uncommitted work in the workspace is lost
        #[arg(long)]
        force: bool,
    },
}

pub fn execute(loader: &ConfigLoader, args: &SandboxArgs) -> Result<u8> {
    let root = loader.home().join("sandboxes");
    match &args.action {
        SandboxAction::Create {
            source,
            name,
            copy,
            json,
        } => create(&root, source.as_deref(), name.as_deref(), *copy, *json),
        SandboxAction::List { json } => list(&root, *json),
        SandboxAction::Path { name } => print_path(&root, name),
        SandboxAction::Repair { dry_run, json } => {
            let acl_root = crate::sandbox_acl::resolve_root(Some(loader.home()));
            repair_acl(&acl_root, *dry_run, *json)
        }
        SandboxAction::Remove { name, force } => remove(&root, name, *force),
    }
}

/// Restore the DACLs journaled by the Windows AppContainer helper (A-3).
/// Idempotent; on non-Windows hosts there is nothing to repair and the report
/// says so instead of pretending a cleanup happened.
fn repair_acl(acl_root: &Path, dry_run: bool, json: bool) -> Result<u8> {
    let report = if dry_run {
        crate::sandbox_acl::repair_dry_run(acl_root)
    } else {
        crate::sandbox_acl::repair(acl_root)
    };
    if json {
        let text = serde_json::to_string_pretty(&report)
            .map_err(|error| DshrError::config(format!("serialize repair report: {error}")))?;
        println!("{text}");
    } else {
        let mode = if dry_run { " (dry run)" } else { "" };
        println!("sandbox ACL repair{mode}: {}", report.root);
        if !report.platform_supported {
            println!("  ACL journal repair applies to the Windows AppContainer sandbox only");
        }
        println!(
            "  active runs: {}, stale runs: {}",
            report.active_runs.len(),
            report.stale_runs.len()
        );
        for entry in &report.planned {
            let verb = if dry_run { "would " } else { "" };
            println!(
                "  {verb}{}: [{}] {} ({})",
                entry.action, entry.kind, entry.path, entry.workspace
            );
        }
        for entry in &report.repaired {
            println!(
                "  repaired {}: [{}] {}",
                entry.action, entry.kind, entry.path
            );
        }
        for entry in &report.failed {
            println!("  error: {}: {}", entry.path, entry.error);
        }
        if report.already_clean {
            println!("  ACL state is clean; nothing to repair");
        }
    }
    Ok(if report.failed.is_empty() { 0 } else { 1 })
}

fn create(
    root: &Path,
    source: Option<&Path>,
    name: Option<&str>,
    force_copy: bool,
    json: bool,
) -> Result<u8> {
    let source = source.unwrap_or_else(|| Path::new("."));
    let source = source.canonicalize().map_err(|error| {
        DshrError::invalid_input(format!("source {}: {error}", source.display()))
    })?;
    if !source.is_dir() {
        return Err(DshrError::invalid_input(format!(
            "source {} is not a directory",
            source.display()
        )));
    }
    let name = match name {
        Some(name) => validate_name(name)?,
        None => default_name(&source),
    };
    let dest = root.join(&name);
    if dest.starts_with(&source) {
        return Err(DshrError::invalid_input(format!(
            "workspace {} would be created inside the source {}",
            dest.display(),
            source.display()
        )));
    }
    std::fs::create_dir_all(root)
        .map_err(|error| DshrError::config(format!("create {}: {error}", root.display())))?;
    if dest.exists() {
        return Err(DshrError::invalid_input(format!(
            "workspace '{name}' already exists at {}",
            dest.display()
        )));
    }

    let mut mode = "copy";
    let mut skipped = 0usize;
    let mut symlinks = 0usize;
    if !force_copy && source.join(".git").exists() && git_available() {
        clone_repository(&source, &dest)?;
        mode = "git";
        warn_about_uncommitted(&source);
        // The clone must not reach back into the original repository: the
        // sandbox has no ACL on it, and a push would write into the real tree.
        let _ = Command::new("git")
            .arg("-C")
            .arg(&dest)
            .args(["remote", "remove", "origin"])
            .output();
    } else {
        std::fs::create_dir(&dest)
            .map_err(|error| DshrError::config(format!("create {}: {error}", dest.display())))?;
        if let Err(error) = copy_tree(&source, &dest, &mut skipped, &mut symlinks) {
            let _ = std::fs::remove_dir_all(&dest);
            return Err(error);
        }
        if source.join(".git").exists() && !force_copy {
            eprintln!("warning: git is not available; copied files without repository history");
        }
    }

    if json {
        println!(
            "{}",
            serde_json::json!({
                "name": name,
                "path": dest.display().to_string(),
                "kind": mode,
                "skipped": skipped,
                "symlinks": symlinks,
            })
        );
    } else {
        println!(
            "created sandbox workspace '{name}' ({mode}) at {}",
            dest.display()
        );
        if skipped > 0 {
            println!("skipped {skipped} heavy or VCS entries");
        }
        if symlinks > 0 {
            println!("skipped {symlinks} symlinks");
        }
        println!("next: cd {} && dshr serve", dest.display());
    }
    Ok(0)
}

fn list(root: &Path, json: bool) -> Result<u8> {
    let mut rows = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_dir = entry.file_type().map(|fs| fs.is_dir()).unwrap_or(false);
            if !is_dir {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = if path.join(".git").exists() {
                "git"
            } else {
                "copy"
            };
            rows.push(serde_json::json!({
                "name": name,
                "kind": kind,
                "path": path.display().to_string(),
            }));
        }
    }
    rows.sort_by(|left, right| {
        left["name"]
            .as_str()
            .unwrap_or_default()
            .cmp(right["name"].as_str().unwrap_or_default())
    });
    if json {
        println!("{}", serde_json::json!({ "sandboxes": rows }));
    } else if rows.is_empty() {
        println!("no sandbox workspaces under {}", root.display());
    } else {
        println!("{:<32} {:<6} PATH", "NAME", "KIND");
        for row in &rows {
            println!(
                "{:<32} {:<6} {}",
                row["name"].as_str().unwrap_or_default(),
                row["kind"].as_str().unwrap_or_default(),
                row["path"].as_str().unwrap_or_default()
            );
        }
    }
    Ok(0)
}

fn print_path(root: &Path, name: &str) -> Result<u8> {
    let name = validate_name(name)?;
    let path = root.join(&name);
    if !path.is_dir() {
        return Err(DshrError::not_found(format!(
            "sandbox workspace '{name}' does not exist"
        )));
    }
    println!("{}", path.display());
    Ok(0)
}

fn remove(root: &Path, name: &str, force: bool) -> Result<u8> {
    let name = validate_name(name)?;
    let path = root.join(&name);
    let metadata = std::fs::symlink_metadata(&path)
        .map_err(|_| DshrError::not_found(format!("sandbox workspace '{name}' does not exist")))?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(DshrError::invalid_input(format!(
            "{} is not a sandbox workspace directory",
            path.display()
        )));
    }
    if !force {
        return Err(DshrError::invalid_input(format!(
            "refusing to delete '{}' without --force: uncommitted work is lost",
            path.display()
        )));
    }
    std::fs::remove_dir_all(&path)
        .map_err(|error| DshrError::config(format!("remove {}: {error}", path.display())))?;
    println!("removed sandbox workspace '{name}'");
    Ok(0)
}

/// Git parses a bare `C:\...` path as an scp-like URL with host `C` on
/// Windows; a file URL is unambiguous on both Windows and Unix.
fn local_git_url(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    // Windows canonicalize returns the extended-length prefix `\\?\C:\...`
    // (as `//?/C:/...` after slash conversion); Git's file URL parser needs the
    // ordinary drive path.
    let text = if let Some(rest) = raw.strip_prefix("//?/UNC/") {
        format!("//{rest}")
    } else if let Some(rest) = raw.strip_prefix("//?/") {
        rest.to_owned()
    } else {
        raw
    };
    let text = text
        .replace('%', "%25")
        .replace(' ', "%20")
        .replace('#', "%23")
        .replace('?', "%3F");
    if text.starts_with("//") {
        format!("file:{text}")
    } else if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
}

fn clone_repository(source: &Path, dest: &Path) -> Result<()> {
    let output = Command::new("git")
        .arg("-c")
        .arg("core.autocrlf=false")
        .arg("clone")
        .arg("--no-hardlinks")
        .arg("--quiet")
        .arg("--template=")
        .arg("--")
        .arg(local_git_url(source))
        .arg(dest)
        .output()
        .map_err(|error| DshrError::config(format!("run git: {error}")))?;
    if !output.status.success() {
        let _ = std::fs::remove_dir_all(dest);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stderr = stderr.trim();
        let detail = if stderr.is_empty() {
            format!("exit {}", output.status)
        } else {
            stderr.to_owned()
        };
        return Err(DshrError::config(format!("git clone failed: {detail}")));
    }
    Ok(())
}

fn warn_about_uncommitted(source: &Path) {
    let Ok(output) = Command::new("git")
        .arg("-C")
        .arg(source)
        .args(["status", "--porcelain"])
        .output()
    else {
        return;
    };
    if !output.stdout.is_empty() {
        eprintln!(
            "warning: {} has uncommitted changes; the clone contains only committed files",
            source.display()
        );
    }
}

fn copy_tree(source: &Path, dest: &Path, skipped: &mut usize, symlinks: &mut usize) -> Result<()> {
    let entries = std::fs::read_dir(source)
        .map_err(|error| DshrError::config(format!("read {}: {error}", source.display())))?;
    for entry in entries {
        let entry = entry
            .map_err(|error| DshrError::config(format!("read {}: {error}", source.display())))?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if SKIP_NAMES.contains(&name_str.as_ref()) {
            *skipped += 1;
            continue;
        }
        let file_type = entry.file_type().map_err(|error| {
            DshrError::config(format!("stat {}: {error}", entry.path().display()))
        })?;
        if file_type.is_symlink() {
            *symlinks += 1;
            continue;
        }
        let target = dest.join(&name);
        if file_type.is_dir() {
            std::fs::create_dir(&target).map_err(|error| {
                DshrError::config(format!("create {}: {error}", target.display()))
            })?;
            copy_tree(&entry.path(), &target, skipped, symlinks)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), &target).map_err(|error| {
                DshrError::config(format!(
                    "copy {} to {}: {error}",
                    entry.path().display(),
                    target.display()
                ))
            })?;
        }
    }
    Ok(())
}

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

fn validate_name(name: &str) -> Result<String> {
    let valid = !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('.')
        && !name.contains("..")
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
    if !valid {
        return Err(DshrError::invalid_input(format!(
            "invalid workspace name '{name}': use 1-64 ASCII letters, digits, '.', '-' or '_'"
        )));
    }
    Ok(name.to_owned())
}

fn default_name(source: &Path) -> String {
    let base = source
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("workspace");
    let slug: String = base
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
                ch
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug
        .trim_start_matches(['.', '-'])
        .trim_end_matches(['.', '-']);
    let slug: String = slug.chars().take(40).collect();
    let slug = if slug.is_empty() {
        "workspace".to_owned()
    } else {
        slug
    };
    format!("{slug}-{:08x}", fnv1a(source.to_string_lossy().as_bytes()))
}

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in bytes {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
