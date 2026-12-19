//! Crash-safe ACL journal for the Windows AppContainer helper (A-3).
//!
//! The helper rewrites DACLs on workspace roots (per-run AppContainer SID
//! grants) and on secret paths (hardening). A crash, a kill or two helpers on
//! the same workspace used to leave those ACEs behind or let one helper undo
//! the other's hardening. This module keeps:
//!
//! * a per-run journal (`<root>/journal/<run_id>.json`) written **before** any
//!   ACL change, with run id, SID, workspace, phase and every touched path's
//!   original DACL (SDDL for diagnosis, the exact self-relative descriptor for
//!   restore) and the hardened SDDL;
//! * a per-workspace state file (`<root>/workspaces/<key>.json`) with the
//!   live holders (refcount) and the baseline snapshot the first holder took;
//! * an exclusive advisory lock file per workspace, so concurrent helpers
//!   serialize snapshot/apply/cleanup and only the last holder restores the
//!   baseline.
//!
//! `dshr sandbox repair` and `dshr doctor` read the same files. The state
//! machine is host-compiled and unit-tested everywhere; only the `AclBackend`
//! implementation that reads/writes DACLs is Windows-specific.

#![cfg_attr(not(windows), allow(dead_code))]

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

pub const ACL_STATE_VERSION: u32 = 1;
pub const PHASE_PREPARED: &str = "prepared";
pub const PHASE_GRANTED: &str = "granted";
pub const PHASE_ACTIVE: &str = "active";
pub const PHASE_RESTORING: &str = "restoring";
pub const PHASE_DONE: &str = "done";
pub const PHASE_FAILED: &str = "failed";

/// `DSHR_SANDBOX_ACL_DIR` overrides the state directory (tests, isolated
/// homes). Otherwise `<dsh home>/sandbox-acl`.
pub const ACL_DIR_ENV: &str = "DSHR_SANDBOX_ACL_DIR";

/// Paths whose DACL the run must put back. `original_descriptor` is the exact
/// hex-encoded self-relative security descriptor from `GetNamedSecurityInfoW`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AclEntry {
    pub path: String,
    /// `"grant"` (workspace/writable/readable root) or `"secret"`.
    pub kind: String,
    pub original_sddl: String,
    #[serde(default)]
    pub original_descriptor: String,
    #[serde(default)]
    pub protected: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardened_sddl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_sddl: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunJournal {
    pub version: u32,
    pub run_id: String,
    pub pid: u32,
    pub sid: String,
    pub workspace: String,
    pub phase: String,
    #[serde(default)]
    pub created_unix_ms: u64,
    #[serde(default)]
    pub updated_unix_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub entries: Vec<AclEntry>,
}

impl RunJournal {
    pub fn new(run_id: &str, pid: u32, sid: &str, workspace: &Path) -> Self {
        let now = now_unix_ms();
        Self {
            version: ACL_STATE_VERSION,
            run_id: run_id.to_owned(),
            pid,
            sid: sid.to_owned(),
            workspace: workspace.display().to_string(),
            phase: PHASE_PREPARED.to_owned(),
            created_unix_ms: now,
            updated_unix_ms: now,
            error: None,
            entries: Vec::new(),
        }
    }
}

/// One original DACL that must be restored when the last holder leaves.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BaselineEntry {
    pub path: String,
    pub kind: String,
    pub original_sddl: String,
    pub original_descriptor: String,
    #[serde(default)]
    pub protected: bool,
}

impl From<&AclEntry> for BaselineEntry {
    fn from(entry: &AclEntry) -> Self {
        Self {
            path: entry.path.clone(),
            kind: entry.kind.clone(),
            original_sddl: entry.original_sddl.clone(),
            original_descriptor: entry.original_descriptor.clone(),
            protected: entry.protected,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Holder {
    pub run_id: String,
    pub pid: u32,
    #[serde(default)]
    pub sid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceState {
    pub version: u32,
    pub workspace: String,
    #[serde(default)]
    pub holders: Vec<Holder>,
    #[serde(default)]
    pub baseline: Vec<BaselineEntry>,
    #[serde(default)]
    pub updated_unix_ms: u64,
}

impl WorkspaceState {
    pub fn new(workspace: &Path) -> Self {
        Self {
            version: ACL_STATE_VERSION,
            workspace: workspace.display().to_string(),
            holders: Vec::new(),
            baseline: Vec::new(),
            updated_unix_ms: now_unix_ms(),
        }
    }
}

pub fn now_unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Root of the ACL state (`<home>/sandbox-acl`, unless `DSHR_SANDBOX_ACL_DIR`
/// overrides it for tests/isolated homes).
///
/// `dshr doctor`, `dshr sandbox repair` and the helper all pass the harness
/// home the CLI resolved (`--home X` / `$DSH_HOME` / `~/.dshr`). The Windows
/// sandbox backend forwards that home to the helper explicitly as
/// `--home <dir>`, and the helper passes it here. `None` remains only for a
/// direct helper invocation without `--home`, which falls back to
/// `$DSH_HOME` / `~/.dshr`.
pub fn resolve_root(loader_home: Option<&Path>) -> PathBuf {
    resolve_root_with(loader_home, std::env::var_os(ACL_DIR_ENV).as_deref())
}

fn resolve_root_with(
    loader_home: Option<&Path>,
    override_dir: Option<&std::ffi::OsStr>,
) -> PathBuf {
    if let Some(dir) = override_dir.filter(|value| !value.is_empty()) {
        return PathBuf::from(dir);
    }
    match loader_home {
        Some(home) => home.join("sandbox-acl"),
        None => dshr_config::ConfigLoader::resolve_home(None)
            .map(|home| home.join("sandbox-acl"))
            .unwrap_or_else(|_| std::env::temp_dir().join("dshr-sandbox-acl")),
    }
}

pub fn journal_dir(root: &Path) -> PathBuf {
    root.join("journal")
}

pub fn workspaces_dir(root: &Path) -> PathBuf {
    root.join("workspaces")
}

fn sanitize_component(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

pub fn journal_path(root: &Path, run_id: &str) -> PathBuf {
    journal_dir(root).join(format!("{}.json", sanitize_component(run_id)))
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Stable per-workspace key. Windows paths are case-insensitive and may use
/// either separator, so normalize before hashing.
pub fn workspace_key(workspace: &Path) -> String {
    let text = workspace.display().to_string();
    let normalized = text.replace('/', "\\").to_lowercase();
    let trimmed = normalized.trim_end_matches('\\');
    let base = trimmed
        .rsplit('\\')
        .next()
        .unwrap_or("")
        .rsplit(':')
        .next()
        .unwrap_or("")
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    let base = if base.is_empty() || base.len() > 32 {
        "workspace".to_owned()
    } else {
        base
    };
    format!("{base}-{:016x}", fnv1a(trimmed.as_bytes()))
}

pub fn workspace_state_path(root: &Path, key: &str) -> PathBuf {
    workspaces_dir(root).join(format!("{}.json", sanitize_component(key)))
}

pub fn workspace_lock_path(root: &Path, key: &str) -> PathBuf {
    workspaces_dir(root).join(format!("{}.lock", sanitize_component(key)))
}

/// Exclusive advisory lock on one workspace. Released on drop. Blocking: the
/// critical sections only snapshot/write JSON and apply a handful of ACLs.
pub struct WorkspaceLock {
    file: File,
    #[allow(dead_code)]
    path: PathBuf,
}

impl Drop for WorkspaceLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

pub fn lock_workspace(root: &Path, key: &str) -> Result<WorkspaceLock, String> {
    let dir = workspaces_dir(root);
    std::fs::create_dir_all(&dir).map_err(|error| format!("create {}: {error}", dir.display()))?;
    let path = workspace_lock_path(root, key);
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&path)
        .map_err(|error| format!("open lock {}: {error}", path.display()))?;
    file.lock()
        .map_err(|error| format!("lock {}: {error}", path.display()))?;
    Ok(WorkspaceLock { file, path })
}

/// Write JSON through a sibling temp file and an atomic rename. A crash never
/// leaves a half-written journal/state file.
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("serialize {}: {error}", path.display()))?;
    let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_extension(format!("tmp-{}-{sequence}", std::process::id()));
    let result = (|| -> Result<(), String> {
        let mut file =
            File::create(&temp).map_err(|error| format!("create {}: {error}", temp.display()))?;
        file.write_all(&bytes)
            .map_err(|error| format!("write {}: {error}", temp.display()))?;
        file.sync_all()
            .map_err(|error| format!("sync {}: {error}", temp.display()))?;
        drop(file);
        std::fs::rename(&temp, path).map_err(|error| format!("rename {}: {error}", path.display()))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

pub fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("parse {}: {error}", path.display()))
}

pub fn load_state(root: &Path, key: &str) -> Result<WorkspaceState, String> {
    let path = workspace_state_path(root, key);
    if !path.exists() {
        return Err(format!("missing {}", path.display()));
    }
    read_json(&path)
}

pub fn save_state(root: &Path, key: &str, state: &mut WorkspaceState) -> Result<(), String> {
    state.updated_unix_ms = now_unix_ms();
    write_json_atomic(&workspace_state_path(root, key), state)
}

pub fn save_journal(journal: &mut RunJournal, path: &Path) -> Result<(), String> {
    journal.updated_unix_ms = now_unix_ms();
    write_json_atomic(path, journal)
}

/// Remove holders whose process is gone. Returns the removed holders. Active
/// holders keep the shared baseline; when the last one is pruned the caller
/// restores the baseline.
pub fn prune_dead_holders(state: &mut WorkspaceState, alive: &dyn Fn(u32) -> bool) -> Vec<Holder> {
    let mut removed = Vec::new();
    state.holders.retain(|holder| {
        if alive(holder.pid) {
            true
        } else {
            removed.push(holder.clone());
            false
        }
    });
    removed
}

pub fn has_live_holders(state: &WorkspaceState, alive: &dyn Fn(u32) -> bool) -> bool {
    state.holders.iter().any(|holder| alive(holder.pid))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepairEntry {
    pub workspace: String,
    pub path: String,
    pub kind: String,
    /// `restore_secret`, `restore_grant` or `remove_orphan_ace`.
    pub action: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RepairFailure {
    pub workspace: String,
    pub path: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct RepairReport {
    pub root: String,
    pub platform_supported: bool,
    pub dry_run: bool,
    pub active_runs: Vec<String>,
    pub stale_runs: Vec<String>,
    /// Paths/ACEs the repair found (same in dry-run and real mode).
    pub planned: Vec<RepairEntry>,
    /// Actions actually applied.
    pub repaired: Vec<RepairEntry>,
    /// Hardened or ACE-bearing paths found while inspecting.
    pub orphan_paths: Vec<String>,
    pub removed_journals: Vec<String>,
    pub failed: Vec<RepairFailure>,
    pub already_clean: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct AclStatus {
    pub root: String,
    pub supported: bool,
    pub active_runs: usize,
    pub stale_runs: usize,
    /// Paths recorded as hardened/baseline leftovers (stale or active).
    pub hardened_paths: Vec<String>,
    /// Paths whose DACL still carries a per-run AppContainer SID ACE.
    pub orphan_ace_paths: Vec<String>,
    /// Journals/states that could not be read or parsed (corrupt JSON,
    /// unreadable directory, ...). Non-empty forces `health = "stale"` so
    /// doctor never reports clean when the ACL state cannot be inspected.
    #[serde(default)]
    pub errors: Vec<String>,
    /// `ok`, `stale`, `clean` or `unsupported`.
    pub health: String,
}

/// Everything the state machine needs from the OS. The Windows implementation
/// uses the Win32 security APIs; tests use an in-memory fake.
pub trait AclBackend {
    fn supported(&self) -> bool;
    fn alive(&self, pid: u32) -> bool;
    /// Put back the original DACL (exact descriptor; icacls fallback).
    fn restore(&mut self, entry: &BaselineEntry) -> Result<(), String>;
    /// Per-run AppContainer profile SIDs (`S-1-15-2-<7 subauthorities>`)
    /// present in the DACL.
    fn per_run_sids(&self, path: &Path) -> Result<Vec<String>, String>;
    /// Remove an orphaned per-run ACE from one path.
    fn remove_ace(&mut self, path: &Path, sid: &str) -> Result<(), String>;
}

fn load_journals(root: &Path) -> (Vec<(PathBuf, RunJournal)>, Vec<RepairFailure>) {
    let mut journals = Vec::new();
    let mut failures = Vec::new();
    let entries = match std::fs::read_dir(journal_dir(root)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (journals, failures);
        }
        Err(error) => {
            failures.push(RepairFailure {
                workspace: String::new(),
                path: journal_dir(root).display().to_string(),
                error: format!("read {}: {error}", journal_dir(root).display()),
            });
            return (journals, failures);
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        match read_json::<RunJournal>(&path) {
            Ok(journal) => journals.push((path, journal)),
            Err(error) => failures.push(RepairFailure {
                workspace: String::new(),
                path: path.display().to_string(),
                error,
            }),
        }
    }
    journals.sort_by(|left, right| left.1.run_id.cmp(&right.1.run_id));
    (journals, failures)
}

fn load_states(root: &Path) -> (Vec<WorkspaceState>, Vec<RepairFailure>) {
    let mut states = Vec::new();
    let mut failures = Vec::new();
    let entries = match std::fs::read_dir(workspaces_dir(root)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (states, failures);
        }
        Err(error) => {
            failures.push(RepairFailure {
                workspace: String::new(),
                path: workspaces_dir(root).display().to_string(),
                error: format!("read {}: {error}", workspaces_dir(root).display()),
            });
            return (states, failures);
        }
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }
        match read_json::<WorkspaceState>(&path) {
            Ok(state) => states.push(state),
            Err(error) => failures.push(RepairFailure {
                workspace: String::new(),
                path: path.display().to_string(),
                error,
            }),
        }
    }
    states.sort_by(|left, right| left.workspace.cmp(&right.workspace));
    (states, failures)
}

/// Inspect (read-only) the ACL state for `dshr doctor`.
pub fn status_with(root: &Path, backend: &dyn AclBackend) -> AclStatus {
    let mut status = AclStatus {
        root: root.display().to_string(),
        supported: backend.supported(),
        health: if backend.supported() {
            "clean".to_owned()
        } else {
            "unsupported".to_owned()
        },
        ..AclStatus::default()
    };
    let (journals, journal_failures) = load_journals(root);
    let (states, state_failures) = load_states(root);
    // F4: unreadable/corrupt journals or states must not look like a clean
    // ACL state. Record them and force health=stale below.
    let mut load_errors: Vec<String> = journal_failures
        .into_iter()
        .chain(state_failures)
        .map(|failure| format!("{}: {}", failure.path, failure.error))
        .collect();
    load_errors.sort();
    load_errors.dedup();
    let mut stale_workspaces: BTreeSet<String> = BTreeSet::new();
    let mut active_ids: BTreeSet<String> = BTreeSet::new();
    let mut stale_ids: BTreeSet<String> = BTreeSet::new();
    let mut live_sids: BTreeSet<String> = BTreeSet::new();
    // A workspace with a live holder owns the shared baseline: per-run ACEs
    // of helpers that already exited (their holder entry is gone) are expected
    // and are removed when the last holder restores the baseline. They are not
    // orphaned state and must not make doctor/repair disagree.
    let mut live_workspaces: BTreeSet<String> = BTreeSet::new();
    let mut workspace_paths: BTreeSet<PathBuf> = BTreeSet::new();

    for (_, journal) in &journals {
        if journal.phase == PHASE_DONE {
            continue;
        }
        workspace_paths.insert(PathBuf::from(&journal.workspace));
        if backend.alive(journal.pid) {
            active_ids.insert(journal.run_id.clone());
            live_sids.insert(journal.sid.clone());
            live_workspaces.insert(journal.workspace.clone());
        } else {
            stale_ids.insert(journal.run_id.clone());
            stale_workspaces.insert(journal.workspace.clone());
            for entry in &journal.entries {
                if entry.kind == "secret" && entry.hardened_sddl.is_some() {
                    status.hardened_paths.push(entry.path.clone());
                }
            }
        }
    }
    for state in &states {
        workspace_paths.insert(PathBuf::from(&state.workspace));
        let live = has_live_holders(state, &|pid| backend.alive(pid));
        if live {
            live_workspaces.insert(state.workspace.clone());
        }
        for holder in &state.holders {
            if backend.alive(holder.pid) {
                active_ids.insert(holder.run_id.clone());
                if !holder.sid.is_empty() {
                    live_sids.insert(holder.sid.clone());
                }
            } else {
                stale_ids.insert(holder.run_id.clone());
            }
        }
        if !live {
            for entry in &state.baseline {
                if entry.kind == "secret" {
                    status.hardened_paths.push(entry.path.clone());
                }
            }
            if !state.baseline.is_empty() {
                stale_workspaces.insert(state.workspace.clone());
            }
        }
    }
    status.active_runs = active_ids.len();
    status.stale_runs = stale_ids.len();
    if backend.supported() {
        for workspace in &workspace_paths {
            if !workspace.exists() {
                continue;
            }
            let workspace_text = workspace.display().to_string();
            if live_workspaces.contains(&workspace_text) {
                continue;
            }
            if let Ok(sids) = backend.per_run_sids(workspace)
                && sids.iter().any(|sid| !live_sids.contains(sid))
            {
                status.orphan_ace_paths.push(workspace_text);
            }
        }
    }
    status.hardened_paths.sort();
    status.hardened_paths.dedup();
    status.orphan_ace_paths.sort();
    status.orphan_ace_paths.dedup();
    status.errors = load_errors;
    if !backend.supported() {
        status.health = "unsupported".to_owned();
    } else if status.stale_runs > 0
        || !status.orphan_ace_paths.is_empty()
        || !status.errors.is_empty()
    {
        status.health = "stale".to_owned();
    }
    status
}

/// Repair orphaned ACL state. Idempotent: a second run finds nothing to do
/// (`already_clean: true`). In dry-run mode it reports the plan and only
/// reads ACLs.
pub fn repair_with(root: &Path, dry_run: bool, backend: &mut dyn AclBackend) -> RepairReport {
    let mut report = RepairReport {
        root: root.display().to_string(),
        platform_supported: backend.supported(),
        dry_run,
        ..RepairReport::default()
    };
    let (journals, mut failures) = load_journals(root);
    let (states, state_failures) = load_states(root);
    failures.extend(state_failures);
    if !backend.supported() {
        report.failed = failures;
        report.already_clean = report.failed.is_empty();
        return report;
    }

    // Initial classification for the report and the list of dead journals.
    // Every decision that can change ACLs is re-checked under the workspace
    // lock below: helper B may begin() after this initial read (F3).
    let mut dead_journals: Vec<(PathBuf, RunJournal)> = Vec::new();
    for (path, journal) in journals {
        if journal.phase == PHASE_DONE {
            // finish() writes DONE and then removes the journal. A leftover
            // DONE journal is a crash between those two steps and is removed
            // once its helper is gone.
            if !backend.alive(journal.pid) && (dry_run || std::fs::remove_file(&path).is_ok()) {
                report.removed_journals.push(journal.run_id.clone());
            }
            continue;
        }
        if backend.alive(journal.pid) {
            report.active_runs.push(journal.run_id.clone());
            continue;
        }
        report.stale_runs.push(journal.run_id.clone());
        dead_journals.push((path, journal));
    }

    let mut live_workspaces: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut handled: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for preloaded in states {
        let workspace = preloaded.workspace;
        let key = workspace_key(Path::new(&workspace));
        let _lock = match lock_workspace(root, &key) {
            Ok(lock) => lock,
            Err(error) => {
                failures.push(RepairFailure {
                    workspace,
                    path: String::new(),
                    error,
                });
                continue;
            }
        };
        // Re-read the state under the lock: a helper that began between the
        // initial load and now has a holder here and must not be clobbered.
        let mut state = match load_state(root, &key) {
            Ok(state) => state,
            Err(error) => {
                failures.push(RepairFailure {
                    workspace,
                    path: workspace_state_path(root, &key).display().to_string(),
                    error,
                });
                continue;
            }
        };
        if !state.workspace.eq_ignore_ascii_case(&workspace) {
            // State file replaced by another workspace state: re-key below.
            failures.push(RepairFailure {
                workspace,
                path: workspace_state_path(root, &key).display().to_string(),
                error: "workspace state changed under lock".to_owned(),
            });
            continue;
        }
        // Refresh journals under the same lock: a live journal for this
        // workspace means the shared baseline is owned by that holder.
        let (fresh_journals, _) = load_journals(root);
        let mut fresh_live = false;
        let mut fresh_dead_entries: Vec<AclEntry> = Vec::new();
        for (_, journal) in &fresh_journals {
            if !journal.workspace.eq_ignore_ascii_case(&state.workspace)
                || journal.phase == PHASE_DONE
            {
                continue;
            }
            if backend.alive(journal.pid) {
                fresh_live = true;
                live_workspaces
                    .entry(state.workspace.clone())
                    .or_default()
                    .insert(journal.sid.clone());
            } else {
                fresh_dead_entries.extend(journal.entries.iter().cloned());
            }
        }
        let removed = prune_dead_holders(&mut state, &|pid| backend.alive(pid));
        let live = fresh_live || has_live_holders(&state, &|pid| backend.alive(pid));
        for holder in &state.holders {
            if !holder.sid.is_empty() {
                live_workspaces
                    .entry(state.workspace.clone())
                    .or_default()
                    .insert(holder.sid.clone());
            }
        }
        let mut changed = !removed.is_empty();

        if live {
            // Another helper is still alive in this workspace: never restore
            // the shared baseline now.
            if changed
                && !dry_run
                && let Err(error) = save_state(root, &key, &mut state)
            {
                failures.push(RepairFailure {
                    workspace: state.workspace.clone(),
                    path: String::new(),
                    error,
                });
            }
            continue;
        }

        // Merge entries from dead journals that the state file does not know
        // (state lost/corrupt): the journal is the second source of truth.
        for entry in &fresh_dead_entries {
            if !state.baseline.iter().any(|base| base.path == entry.path) {
                state.baseline.push(BaselineEntry::from(entry));
                changed = true;
            }
        }

        let baseline = state.baseline.clone();
        for entry in &baseline {
            let path = Path::new(&entry.path);
            if !path.exists() {
                // The object is gone; nothing can leak through its DACL.
                if !dry_run {
                    state.baseline.retain(|base| base.path != entry.path);
                    changed = true;
                }
                continue;
            }
            let action = if entry.kind == "secret" {
                "restore_secret"
            } else {
                "restore_grant"
            };
            report.planned.push(RepairEntry {
                workspace: state.workspace.clone(),
                path: entry.path.clone(),
                kind: entry.kind.clone(),
                action: action.to_owned(),
            });
            if entry.kind == "secret" {
                report.orphan_paths.push(entry.path.clone());
            }
            handled
                .entry(state.workspace.clone())
                .or_default()
                .insert(entry.path.to_lowercase());
            if dry_run {
                continue;
            }
            match backend.restore(entry) {
                Ok(()) => {
                    report.repaired.push(RepairEntry {
                        workspace: state.workspace.clone(),
                        path: entry.path.clone(),
                        kind: entry.kind.clone(),
                        action: action.to_owned(),
                    });
                    state.baseline.retain(|base| base.path != entry.path);
                    changed = true;
                }
                Err(error) => failures.push(RepairFailure {
                    workspace: state.workspace.clone(),
                    path: entry.path.clone(),
                    error,
                }),
            }
        }

        // Orphan per-run SID ACEs not covered by the baseline (for example a
        // workspace state that was deleted after a crash). No live holder is
        // known here: the `live` branch above returned early.
        if state.baseline.is_empty() {
            let workspace_path = Path::new(&state.workspace);
            let live_sids = live_workspaces
                .get(&state.workspace)
                .cloned()
                .unwrap_or_default();
            // F5: only SIDs recorded by journals of this workspace are ours to
            // remove. A per-run AppContainer profile SID belonging to some
            // other app/profile (never recorded in our journals) must not be
            // stripped from the workspace DACL.
            let known_sids: BTreeSet<String> = fresh_journals
                .iter()
                .filter(|(_, journal)| {
                    journal.workspace.eq_ignore_ascii_case(&state.workspace)
                        && journal.phase != PHASE_DONE
                })
                .map(|(_, journal)| journal.sid.clone())
                .collect();
            if workspace_path.exists() {
                match backend.per_run_sids(workspace_path) {
                    Ok(sids) => {
                        for sid in sids {
                            if live_sids.contains(&sid) || !known_sids.contains(&sid) {
                                continue;
                            }
                            let action = "remove_orphan_ace".to_owned();
                            report.planned.push(RepairEntry {
                                workspace: state.workspace.clone(),
                                path: state.workspace.clone(),
                                kind: "grant".to_owned(),
                                action: action.clone(),
                            });
                            report.orphan_paths.push(state.workspace.clone());
                            if dry_run {
                                continue;
                            }
                            match backend.remove_ace(workspace_path, &sid) {
                                Ok(()) => report.repaired.push(RepairEntry {
                                    workspace: state.workspace.clone(),
                                    path: state.workspace.clone(),
                                    kind: "grant".to_owned(),
                                    action,
                                }),
                                Err(error) => failures.push(RepairFailure {
                                    workspace: state.workspace.clone(),
                                    path: state.workspace.clone(),
                                    error,
                                }),
                            }
                        }
                    }
                    Err(error) => failures.push(RepairFailure {
                        workspace: state.workspace.clone(),
                        path: state.workspace.clone(),
                        error,
                    }),
                }
            }
        }

        if changed
            && !dry_run
            && let Err(error) = save_state(root, &key, &mut state)
        {
            failures.push(RepairFailure {
                workspace: state.workspace.clone(),
                path: String::new(),
                error,
            });
        }
    }

    // Dead journals whose entries are not covered by a state baseline (the
    // state file is missing/empty: crash between journal write and state save)
    // are restored from the journal itself. Re-check everything under the
    // workspace lock so a helper that began meanwhile is never undone.
    for (path, journal) in dead_journals {
        let key = workspace_key(Path::new(&journal.workspace));
        let lock = match lock_workspace(root, &key) {
            Ok(lock) => lock,
            Err(error) => {
                failures.push(RepairFailure {
                    workspace: journal.workspace.clone(),
                    path: String::new(),
                    error,
                });
                continue;
            }
        };
        let state = match load_state(root, &key) {
            Ok(state) if state.workspace.eq_ignore_ascii_case(&journal.workspace) => Some(state),
            _ => None,
        };
        let state_live = state
            .as_ref()
            .is_some_and(|state| has_live_holders(state, &|pid| backend.alive(pid)));
        let (fresh_journals, _) = load_journals(root);
        let journal_live = fresh_journals.iter().any(|(_, other)| {
            other.workspace.eq_ignore_ascii_case(&journal.workspace)
                && other.phase != PHASE_DONE
                && other.run_id != journal.run_id
                && backend.alive(other.pid)
        });
        if state_live || journal_live {
            continue;
        }
        let baseline_paths: BTreeSet<String> = state
            .as_ref()
            .map(|state| {
                state
                    .baseline
                    .iter()
                    .map(|entry| entry.path.to_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        let mut restored_all = true;
        let processed = handled.get(&journal.workspace);
        for entry in &journal.entries {
            let entry_key = entry.path.to_lowercase();
            if baseline_paths.contains(&entry_key)
                || processed.is_some_and(|paths| paths.contains(&entry_key))
            {
                continue;
            }
            let target = Path::new(&entry.path);
            if !target.exists() {
                continue;
            }
            let action = if entry.kind == "secret" {
                "restore_secret"
            } else {
                "restore_grant"
            };
            report.planned.push(RepairEntry {
                workspace: journal.workspace.clone(),
                path: entry.path.clone(),
                kind: entry.kind.clone(),
                action: action.to_owned(),
            });
            if entry.kind == "secret" {
                report.orphan_paths.push(entry.path.clone());
            }
            if dry_run {
                restored_all = false;
                continue;
            }
            let base = BaselineEntry::from(entry);
            match backend.restore(&base) {
                Ok(()) => report.repaired.push(RepairEntry {
                    workspace: journal.workspace.clone(),
                    path: entry.path.clone(),
                    kind: entry.kind.clone(),
                    action: action.to_owned(),
                }),
                Err(error) => {
                    restored_all = false;
                    failures.push(RepairFailure {
                        workspace: journal.workspace.clone(),
                        path: entry.path.clone(),
                        error,
                    });
                }
            }
        }
        if restored_all {
            let removed = dry_run || std::fs::remove_file(&path).is_ok();
            if removed {
                report.removed_journals.push(journal.run_id.clone());
            }
        }
        drop(lock);
    }

    report.orphan_paths.sort();
    report.orphan_paths.dedup();
    report.planned.sort();
    report.planned.dedup();
    report.repaired.sort();
    report.repaired.dedup();
    report.removed_journals.sort();
    report.removed_journals.dedup();
    report.failed = failures;
    report.already_clean = report.planned.is_empty()
        && report.repaired.is_empty()
        && report.stale_runs.is_empty()
        && report.failed.is_empty();
    report
}

// ---------------------------------------------------------------------------
// Host-compiled run-guard state machine (unit-tested on every OS) and the
// Windows ACL backend.
// ---------------------------------------------------------------------------

/// DACL snapshot as the run guard needs it (SDDL + exact descriptor bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaclState {
    pub sddl: String,
    pub descriptor_hex: String,
    pub protected: bool,
}

/// Extra capabilities the run guard needs on top of [`AclBackend`].
pub trait RunBackend: AclBackend {
    fn snapshot(&self, path: &Path) -> Result<DaclState, String>;
    fn is_dir(&self, path: &Path) -> bool;
    /// Apply a secret's hardened DACL. `Ok(true)` means the icacls fallback
    /// was used.
    fn apply_hardened(
        &mut self,
        path: &Path,
        sddl: &str,
        user_sid: &str,
        is_dir: bool,
    ) -> Result<bool, String>;
}

/// Hardened DACL for a secret: inheritance disabled, only the owning user,
/// Administrators and SYSTEM have full control. Applied in one
/// `SetFileSecurityW` call on Windows.
pub fn hardened_sddl_for(is_dir: bool, user_sid: &str) -> String {
    let suffix = if is_dir { "OICI;FA" } else { ";FA" };
    format!("D:P(A;{suffix};;;{user_sid})(A;{suffix};;;S-1-5-32-544)(A;{suffix};;;S-1-5-18)")
}

/// In-process guard for one helper run. Written before any ACL change. The
/// state machine is host-compiled so refcount/finish/recovery behaviour is
/// unit-tested with a fake backend; on Windows `RunGuard` is
/// `AclRun<WindowsAcl>`.
pub struct AclRun<B: RunBackend> {
    root: PathBuf,
    key: String,
    pub run_id: String,
    journal_path: PathBuf,
    pub journal: RunJournal,
    user_sid: String,
    backend: B,
    finished: bool,
}

#[cfg(windows)]
pub type RunGuard = AclRun<WindowsAcl>;

impl<B: RunBackend> AclRun<B> {
    /// Snapshot every path the run will touch, write the journal (phase
    /// `prepared`), register the holder and return. No ACL is modified here;
    /// the caller then builds the sandbox (which grants the per-run SID) and
    /// calls [`Self::after_grant`].
    #[allow(clippy::too_many_arguments)]
    pub fn begin(
        root: &Path,
        backend: B,
        run_id: &str,
        sid: &str,
        workspace: &Path,
        grants: &[PathBuf],
        secrets: &[PathBuf],
        user_sid: &str,
    ) -> Result<Self, String> {
        Self::begin_with_pid(
            root,
            backend,
            run_id,
            std::process::id(),
            sid,
            workspace,
            grants,
            secrets,
            user_sid,
        )
    }

    /// [`Self::begin`] with an explicit holder pid (host tests use fake pids).
    #[allow(clippy::too_many_arguments)]
    pub fn begin_with_pid(
        root: &Path,
        mut backend: B,
        run_id: &str,
        pid: u32,
        sid: &str,
        workspace: &Path,
        grants: &[PathBuf],
        secrets: &[PathBuf],
        user_sid: &str,
    ) -> Result<Self, String> {
        std::fs::create_dir_all(journal_dir(root))
            .map_err(|error| format!("create {}: {error}", journal_dir(root).display()))?;
        let key = workspace_key(workspace);
        let lock = lock_workspace(root, &key)?;
        let state_path = workspace_state_path(root, &key);
        let mut state = if state_path.exists() {
            load_state(root, &key)?
        } else {
            WorkspaceState::new(workspace)
        };
        prune_dead_holders(&mut state, &|holder_pid| backend.alive(holder_pid));
        let (journals, _) = load_journals(root);
        let workspace_text = workspace.display().to_string();
        let mut live_journal = false;
        let mut dead_entries: Vec<AclEntry> = Vec::new();
        for (_, journal) in &journals {
            if !journal.workspace.eq_ignore_ascii_case(&workspace_text)
                || journal.phase == PHASE_DONE
            {
                continue;
            }
            if backend.alive(journal.pid) {
                live_journal = true;
                // Reconstruct the holder/baseline records from a live journal
                // when the state file is missing or incomplete: losing the
                // state file must neither drop that holder nor open its
                // hardened secrets.
                if !state
                    .holders
                    .iter()
                    .any(|holder| holder.run_id == journal.run_id)
                {
                    state.holders.push(Holder {
                        run_id: journal.run_id.clone(),
                        pid: journal.pid,
                        sid: journal.sid.clone(),
                    });
                }
                for entry in &journal.entries {
                    if !state
                        .baseline
                        .iter()
                        .any(|base| base.path.eq_ignore_ascii_case(&entry.path))
                    {
                        state.baseline.push(BaselineEntry::from(entry));
                    }
                }
            } else {
                // A dead journal is the second source of truth for the
                // original DACLs when the state file was lost.
                dead_entries.extend(journal.entries.iter().cloned());
            }
        }
        let live =
            live_journal || has_live_holders(&state, &|holder_pid| backend.alive(holder_pid));
        if !live {
            // No helper owns the workspace: restore every original recorded by
            // the state baseline AND by dead journals before taking the fresh
            // snapshot. Otherwise a missing/empty state file would make the
            // polluted DACL (hardened secret, per-run ACE) the new "original"
            // and the next cleanup would preserve the leak.
            let mut recovery = state.baseline.clone();
            for entry in &dead_entries {
                if !recovery
                    .iter()
                    .any(|base| base.path.eq_ignore_ascii_case(&entry.path))
                {
                    recovery.push(BaselineEntry::from(entry));
                }
            }
            if !recovery.is_empty() {
                let mut remaining = Vec::new();
                for entry in recovery {
                    if !Path::new(&entry.path).exists() {
                        continue;
                    }
                    match backend.restore(&entry) {
                        Ok(()) => {}
                        Err(error) => {
                            remaining.push(entry);
                            eprintln!("dshr sandbox: stale ACL cleanup failed: {error}");
                        }
                    }
                }
                if !remaining.is_empty() {
                    state.baseline = remaining;
                    let _ = save_state(root, &key, &mut state);
                    return Err(
                        "cannot recover ACL baseline left by a crashed helper; run `dshr sandbox repair`"
                            .to_owned(),
                    );
                }
                state.baseline.clear();
            }
            // Every dead journal for this workspace is resolved now (its
            // entries were restored, or there was nothing left to restore):
            // remove it instead of leaving stale entries for doctor/repair.
            for (journal_file, stale) in &journals {
                if stale.workspace.eq_ignore_ascii_case(&workspace_text)
                    && stale.phase != PHASE_DONE
                    && !backend.alive(stale.pid)
                {
                    let _ = std::fs::remove_file(journal_file);
                }
            }
        }
        if live && state.baseline.is_empty() {
            return Err(format!(
                "workspace ACL state is inconsistent for {} (live holders without baseline); run `dshr sandbox repair`",
                workspace.display()
            ));
        }

        let mut journal = RunJournal::new(run_id, pid, sid, workspace);
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for path in grants {
            let text = path.display().to_string();
            if !seen.insert(text.to_lowercase()) {
                continue;
            }
            let snapshot = backend.snapshot(path)?;
            let baseline = state
                .baseline
                .iter()
                .find(|base| base.path.eq_ignore_ascii_case(&text))
                .cloned();
            let entry = AclEntry {
                path: text,
                kind: "grant".to_owned(),
                original_sddl: baseline
                    .as_ref()
                    .map_or(snapshot.sddl, |base| base.original_sddl.clone()),
                original_descriptor: baseline.as_ref().map_or(snapshot.descriptor_hex, |base| {
                    base.original_descriptor.clone()
                }),
                protected: baseline.as_ref().is_some_and(|base| base.protected),
                hardened_sddl: None,
                applied_sddl: None,
            };
            if !state
                .baseline
                .iter()
                .any(|base| base.path.eq_ignore_ascii_case(&entry.path))
            {
                state.baseline.push(BaselineEntry::from(&entry));
            }
            journal.entries.push(entry);
        }
        for path in secrets {
            let text = path.display().to_string();
            if !seen.insert(text.to_lowercase()) {
                continue;
            }
            let snapshot = backend.snapshot(path)?;
            let hardened = hardened_sddl_for(backend.is_dir(path), user_sid);
            let baseline = state
                .baseline
                .iter()
                .find(|base| base.path.eq_ignore_ascii_case(&text))
                .cloned();
            let entry = AclEntry {
                path: text,
                kind: "secret".to_owned(),
                original_sddl: baseline
                    .as_ref()
                    .map_or(snapshot.sddl, |base| base.original_sddl.clone()),
                original_descriptor: baseline.as_ref().map_or(snapshot.descriptor_hex, |base| {
                    base.original_descriptor.clone()
                }),
                protected: baseline.as_ref().is_some_and(|base| base.protected),
                hardened_sddl: Some(hardened),
                applied_sddl: None,
            };
            if !state
                .baseline
                .iter()
                .any(|base| base.path.eq_ignore_ascii_case(&entry.path))
            {
                state.baseline.push(BaselineEntry::from(&entry));
            }
            journal.entries.push(entry);
        }

        let journal_file = journal_path(root, run_id);
        // Journal first, then the holder registration: if the process dies in
        // between, repair finds the dead journal and restores it.
        save_journal(&mut journal, &journal_file)?;
        state.holders.push(Holder {
            run_id: run_id.to_owned(),
            pid,
            sid: sid.to_owned(),
        });
        if let Err(error) = save_state(root, &key, &mut state) {
            let _ = std::fs::remove_file(&journal_file);
            return Err(error);
        }
        drop(lock);
        Ok(Self {
            root: root.to_path_buf(),
            key,
            run_id: run_id.to_owned(),
            journal_path: journal_file,
            journal,
            user_sid: user_sid.to_owned(),
            backend,
            finished: false,
        })
    }

    fn update_journal(&mut self, phase: &str) -> Result<(), String> {
        self.journal.phase = phase.to_owned();
        save_journal(&mut self.journal, &self.journal_path)
    }

    /// Called right after `Sandbox::build()` applied the per-run grants:
    /// record the applied SDDL that is actually on disk.
    pub fn after_grant(&mut self) -> Result<(), String> {
        for entry in &mut self.journal.entries {
            if entry.kind != "grant" {
                continue;
            }
            let path = Path::new(&entry.path);
            if let Ok(snapshot) = self.backend.snapshot(path) {
                entry.applied_sddl = Some(snapshot.sddl);
            }
        }
        self.update_journal(PHASE_GRANTED)
    }

    /// Harden every secret with an atomic DACL replacement. On any error the
    /// run is aborted through the shared baseline: if it was the last holder,
    /// every secret (including the failing one, which the icacls fallback may
    /// have partly changed) is restored to its original DACL and the grants
    /// are removed; if another helper is still alive, the hardened state stays
    /// (fail-closed) until that last holder exits.
    pub fn harden_secrets(&mut self) -> Result<(), String> {
        let secrets: Vec<(usize, PathBuf, String, bool)> = self
            .journal
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.kind == "secret")
            .filter_map(|(index, entry)| {
                let sddl = entry.hardened_sddl.clone()?;
                let is_dir = self.backend.is_dir(Path::new(&entry.path));
                Some((index, PathBuf::from(&entry.path), sddl, is_dir))
            })
            .collect();
        let mut failure: Option<String> = None;
        for (index, path, sddl, is_dir) in &secrets {
            let result = self
                .backend
                .apply_hardened(path, sddl, &self.user_sid, *is_dir);
            match result {
                Ok(used_fallback) => {
                    if used_fallback {
                        eprintln!(
                            "dshr sandbox: DACL hardening fallback (icacls) used for {}",
                            path.display()
                        );
                    }
                    if let Some(entry) = self.journal.entries.get_mut(*index) {
                        entry.applied_sddl = Some(sddl.clone());
                    }
                }
                Err(error) => {
                    failure = Some(error);
                    break;
                }
            }
        }
        if let Some(error) = failure {
            // Restore through the shared baseline. If this was the last
            // holder, every secret (including the failing one, which the
            // icacls fallback may have partly changed) goes back to its
            // original DACL and grants are removed. If another helper is still
            // alive, its hardened state stays: restoring here would open the
            // secret for that helper. A restore failure keeps the
            // journal/baseline for `dshr sandbox repair`.
            let cleanup = self.finish();
            let mut message = format!("secret hardening failed: {error}");
            if let Err(cleanup_error) = cleanup {
                message.push_str(&format!("; {cleanup_error}"));
            }
            return Err(message);
        }
        if let Err(error) = self.update_journal(PHASE_ACTIVE) {
            // The journal could not be updated after hardening: do not leave
            // the hardened/granted DACLs behind for a later repair. Rolling
            // back uses the shared baseline (fail-closed: secrets stay closed
            // while another holder is alive).
            let mut message = format!("secret hardening journal update failed: {error}");
            if let Err(cleanup) = self.finish() {
                message.push_str(&format!("; {cleanup}"));
            }
            return Err(message);
        }
        Ok(())
    }

    pub fn mark_active(&mut self) -> Result<(), String> {
        self.update_journal(PHASE_ACTIVE)
    }

    /// Cleanup after the child exited (or after a failure). Removes this
    /// holder; the last holder restores the shared baseline (secrets and
    /// grant roots, including every per-run ACE). Idempotent: a retry after a
    /// failed lock or a failed restore does the work again.
    pub fn finish(&mut self) -> Result<(), String> {
        if self.finished {
            return Ok(());
        }
        let lock = lock_workspace(&self.root, &self.key)?;
        let mut state = match load_state(&self.root, &self.key) {
            Ok(state) => state,
            Err(_) => {
                // State file lost: fall back to the journal's own entries
                // (their originals are the true pre-run baseline) and
                // reconstruct still-live holders from other journals so a
                // concurrent helper's hardening is never undone here.
                let mut state = WorkspaceState::new(Path::new(&self.journal.workspace));
                state.baseline = self
                    .journal
                    .entries
                    .iter()
                    .map(BaselineEntry::from)
                    .collect();
                let (journals, _) = load_journals(&self.root);
                for (_, journal) in journals {
                    // F2: the lost state file is not the only source of the
                    // baseline. Merge every non-DONE journal of this workspace
                    // (case-insensitive comparison) so grant roots / secrets
                    // owned by another concurrently live helper are restored
                    // by the last holder too — otherwise its per-run ACE
                    // would survive.
                    if !journal
                        .workspace
                        .eq_ignore_ascii_case(&self.journal.workspace)
                        || journal.phase == PHASE_DONE
                    {
                        continue;
                    }
                    for entry in &journal.entries {
                        if !state
                            .baseline
                            .iter()
                            .any(|base| base.path.eq_ignore_ascii_case(&entry.path))
                        {
                            state.baseline.push(BaselineEntry::from(entry));
                        }
                    }
                    if journal.run_id != self.run_id && self.backend.alive(journal.pid) {
                        state.holders.push(Holder {
                            run_id: journal.run_id.clone(),
                            pid: journal.pid,
                            sid: journal.sid.clone(),
                        });
                    }
                }
                state
            }
        };
        state.holders.retain(|holder| holder.run_id != self.run_id);
        prune_dead_holders(&mut state, &|holder_pid| self.backend.alive(holder_pid));
        let live = has_live_holders(&state, &|holder_pid| self.backend.alive(holder_pid));
        if live {
            // Another helper still runs in this workspace. Keep the shared
            // baseline (secrets stay hardened); the last holder restores.
            let _ = self.update_journal(PHASE_DONE);
            let _ = save_state(&self.root, &self.key, &mut state);
            let _ = std::fs::remove_file(&self.journal_path);
            drop(lock);
            self.finished = true;
            return Ok(());
        }

        let _ = self.update_journal(PHASE_RESTORING);
        // Secrets first: they must never stay readable while grants are still
        // present.
        let mut ordered = state.baseline.clone();
        ordered.sort_by_key(|entry| if entry.kind == "secret" { 0 } else { 1 });
        let mut errors = Vec::new();
        for entry in &ordered {
            if !Path::new(&entry.path).exists() {
                continue;
            }
            if let Err(error) = self.backend.restore(entry) {
                errors.push(format!("{}: {error}", entry.path));
                continue;
            }
            state.baseline.retain(|base| base.path != entry.path);
        }
        if errors.is_empty() {
            state.baseline.clear();
            let _ = save_state(&self.root, &self.key, &mut state);
            let _ = self.update_journal(PHASE_DONE);
            let _ = std::fs::remove_file(&self.journal_path);
            drop(lock);
            self.finished = true;
            Ok(())
        } else {
            self.journal.phase = PHASE_FAILED.to_owned();
            self.journal.error = Some(errors.join("; "));
            let _ = save_journal(&mut self.journal, &self.journal_path);
            let _ = save_state(&self.root, &self.key, &mut state);
            drop(lock);
            Err(format!(
                "ACL cleanup incomplete (run `dshr sandbox repair`): {}",
                errors.join("; ")
            ))
        }
    }

    /// Roll back after a failure before the child was spawned. Uses the same
    /// baseline rule as [`Self::finish`]: secrets are restored to their
    /// original DACL only when no other helper still holds the workspace, so
    /// a failed helper never opens a secret that a concurrent helper still
    /// relies on being hardened.
    pub fn abort(&mut self, reason: &str) -> Result<(), String> {
        match self.finish() {
            Ok(()) => Err(reason.to_owned()),
            Err(error) => Err(format!("{reason}; {error}")),
        }
    }
}

#[cfg(windows)]
#[path = "sandbox_acl_windows.rs"]
mod windows_impl;

#[cfg(windows)]
pub use windows_impl::WindowsAcl;

#[cfg(not(windows))]
pub struct UnsupportedAcl;

#[cfg(not(windows))]
impl AclBackend for UnsupportedAcl {
    fn supported(&self) -> bool {
        false
    }

    fn alive(&self, _pid: u32) -> bool {
        false
    }

    fn restore(&mut self, _entry: &BaselineEntry) -> Result<(), String> {
        Err("ACL repair is only available on Windows".to_owned())
    }

    fn per_run_sids(&self, _path: &Path) -> Result<Vec<String>, String> {
        Err("ACL inspection is only available on Windows".to_owned())
    }

    fn remove_ace(&mut self, _path: &Path, _sid: &str) -> Result<(), String> {
        Err("ACL repair is only available on Windows".to_owned())
    }
}

/// Repair ACL state for `dshr sandbox repair`.
pub fn repair(root: &Path) -> RepairReport {
    #[cfg(windows)]
    {
        repair_with(root, false, &mut WindowsAcl)
    }
    #[cfg(not(windows))]
    {
        repair_with(root, false, &mut UnsupportedAcl)
    }
}

pub fn repair_dry_run(root: &Path) -> RepairReport {
    #[cfg(windows)]
    {
        repair_with(root, true, &mut WindowsAcl)
    }
    #[cfg(not(windows))]
    {
        repair_with(root, true, &mut UnsupportedAcl)
    }
}

/// Whether any ACL journal or workspace state still needs cleanup.
///
/// After a clean exit every journal is gone and workspace states have empty
/// `holders`/`baseline`; the state files themselves stay (cheap, bounded).
pub fn state_has_pending(root: &Path) -> bool {
    let (journals, journal_failures) = load_journals(root);
    if !journals.is_empty() || !journal_failures.is_empty() {
        return true;
    }
    let (states, state_failures) = load_states(root);
    if !state_failures.is_empty() {
        return true;
    }
    states
        .iter()
        .any(|state| !state.holders.is_empty() || !state.baseline.is_empty())
}

/// Bounded retry loop around [`repair_with`] used after a command that owned
/// long-lived sandboxed helpers returns.
///
/// Helpers killed by `kill_on_drop` (MCP/Cordis clients) may need a moment to
/// be observed dead. `repair_with` re-checks liveness under the workspace lock,
/// so a helper that is genuinely still alive (another process, concurrent
/// helper) is never torn down: only the last holder restores the shared
/// baseline. `attempts` bounds the wait; `delay` is zero in host tests.
pub fn reclaim_with(
    root: &Path,
    backend: &mut dyn AclBackend,
    attempts: u32,
    delay: std::time::Duration,
) -> RepairReport {
    if !backend.supported() {
        return repair_with(root, false, backend);
    }
    let attempts = attempts.max(1);
    let mut last = RepairReport {
        root: root.display().to_string(),
        platform_supported: true,
        ..RepairReport::default()
    };
    for attempt in 0..attempts {
        last = repair_with(root, false, backend);
        if !state_has_pending(root) {
            break;
        }
        // F3: if the only thing left is an active helper (another process /
        // PID reuse), waiting out the retry budget cannot recover anything.
        // No stale runs/failures => nothing this command owns is pending;
        // exit early instead of sleeping ~4 s on every command exit.
        if last.failed.is_empty() && last.stale_runs.is_empty() && !last.active_runs.is_empty() {
            break;
        }
        if attempt + 1 < attempts && !delay.is_zero() {
            std::thread::sleep(delay);
        }
    }
    last
}

/// Message printed by [`reclaim_after_command`] when ACL state is still pending
/// after the bounded reclaim (foreign live helper / PID reuse / restore
/// failure). `None` when nothing is left to recover.
fn reclaim_pending_message(root: &Path, report: &RepairReport) -> Option<String> {
    if report.failed.is_empty() && !state_has_pending(root) {
        return None;
    }
    Some(format!(
        "dshr sandbox: ACL state is still pending ({} active run(s), {} stale run(s), {} failure(s)); if it persists run `dshr sandbox repair`",
        report.active_runs.len(),
        report.stale_runs.len(),
        report.failed.len()
    ))
}

/// Cleanup hook called by the CLI after commands that can own long-lived
/// sandboxed helpers return (`prompt`, `run`, `tui`, `serve`, `acp`,
/// `schedule`, `plugin`).
///
/// `dshr prompt` starts MCP/Cordis helpers in the AppContainer and then drops
/// its tool registry: `kill_on_drop` terminates the helpers before their own
/// `RunGuard::finish` can run, so their journal/baseline is left on disk. This
/// reclaims that state (the same path as `dshr sandbox repair`) without a
/// manual command. It only acts on Windows, only when ACL state exists, and
/// never touches helpers that are still alive.
#[cfg_attr(not(windows), allow(dead_code))]
fn reclaim_after_command_using(
    loader_home: &Path,
    backend: &mut dyn AclBackend,
) -> Option<RepairReport> {
    let root = resolve_root(Some(loader_home));
    if !state_has_pending(&root) {
        return None;
    }
    let report = reclaim_with(&root, backend, 20, std::time::Duration::from_millis(200));
    if let Some(message) = reclaim_pending_message(&root, &report) {
        eprintln!("{message}");
    }
    Some(report)
}

#[cfg_attr(not(windows), allow(clippy::needless_return))]
pub fn reclaim_after_command(loader_home: &Path) -> Option<RepairReport> {
    #[cfg(windows)]
    {
        let mut backend = WindowsAcl;
        reclaim_after_command_using(loader_home, &mut backend)
    }
    #[cfg(not(windows))]
    {
        let _ = loader_home;
        None
    }
}

/// Read-only ACL state for `dshr doctor` (`sandbox.acl`).
pub fn status(root: &Path) -> AclStatus {
    #[cfg(windows)]
    {
        status_with(root, &WindowsAcl)
    }
    #[cfg(not(windows))]
    {
        status_with(root, &UnsupportedAcl)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type AliveHook = Box<dyn FnMut(u32)>;

    struct FakeAcl {
        alive_pids: BTreeSet<u32>,
        sids: BTreeMap<String, Vec<String>>,
        restored: Vec<String>,
        removed: Vec<(String, String)>,
        fail_restore: BTreeSet<String>,
        supported: bool,
        /// Test seam: runs on every `alive` query. Used to simulate a helper
        /// that begins between repair's initial read and the workspace lock
        /// (F3).
        on_alive: std::cell::RefCell<Option<AliveHook>>,
    }

    impl FakeAcl {
        fn new() -> Self {
            Self {
                alive_pids: BTreeSet::new(),
                sids: BTreeMap::new(),
                restored: Vec::new(),
                removed: Vec::new(),
                fail_restore: BTreeSet::new(),
                supported: true,
                on_alive: std::cell::RefCell::new(None),
            }
        }
    }

    impl AclBackend for FakeAcl {
        fn supported(&self) -> bool {
            self.supported
        }
        fn alive(&self, pid: u32) -> bool {
            if let Some(hook) = self.on_alive.borrow_mut().as_mut() {
                hook(pid);
            }
            self.alive_pids.contains(&pid)
        }
        fn restore(&mut self, entry: &BaselineEntry) -> Result<(), String> {
            if self.fail_restore.contains(&entry.path) {
                return Err("denied".to_owned());
            }
            self.restored.push(entry.path.clone());
            Ok(())
        }
        fn per_run_sids(&self, path: &Path) -> Result<Vec<String>, String> {
            Ok(self
                .sids
                .get(&path.display().to_string())
                .cloned()
                .unwrap_or_default())
        }
        fn remove_ace(&mut self, path: &Path, sid: &str) -> Result<(), String> {
            self.removed
                .push((path.display().to_string(), sid.to_owned()));
            Ok(())
        }
    }

    fn entry(path: &str, kind: &str) -> BaselineEntry {
        BaselineEntry {
            path: path.to_owned(),
            kind: kind.to_owned(),
            original_sddl: "D:PAI(A;;FA;;;S-1-5-21-1)".to_owned(),
            original_descriptor: "0100".to_owned(),
            protected: false,
        }
    }

    fn state(root: &Path, workspace: &str, holders: Vec<Holder>, baseline: Vec<BaselineEntry>) {
        let key = workspace_key(Path::new(workspace));
        let mut value = WorkspaceState::new(Path::new(workspace));
        value.holders = holders;
        value.baseline = baseline;
        std::fs::create_dir_all(workspaces_dir(root)).unwrap();
        write_json_atomic(&workspace_state_path(root, &key), &value).unwrap();
    }

    #[test]
    fn journal_roundtrip_carries_run_sid_phase_and_sddls() {
        let mut journal = RunJournal::new("run-1", 42, "S-1-15-2-1-9-1-0-0", Path::new("C:\\ws"));
        journal.entries.push(AclEntry {
            path: "C:\\ws\\.env".to_owned(),
            kind: "secret".to_owned(),
            original_sddl: "D:AI(A;;FA;;;S-1-5-21-1)".to_owned(),
            original_descriptor: "deadbeef".to_owned(),
            protected: false,
            hardened_sddl: Some("D:P(A;;FA;;;S-1-5-21-1)".to_owned()),
            applied_sddl: None,
        });
        let text = serde_json::to_string(&journal).unwrap();
        let parsed: RunJournal = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed, journal);
        assert_eq!(parsed.version, ACL_STATE_VERSION);
        assert!(text.contains("S-1-15-2-1-9-1-0-0"));
        assert!(text.contains("prepared"));
        assert!(text.contains("hardened_sddl"));
    }

    #[test]
    fn explicit_home_and_helper_home_select_the_same_acl_root() {
        // F2: `dshr --home X`, the helper (`--home X`) and `dshr sandbox repair
        // --home X` / `dshr doctor --home X` all resolve to X/sandbox-acl.
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("explicit-home");
        assert_eq!(
            resolve_root_with(Some(&home), None),
            home.join("sandbox-acl")
        );
        // The helper passes its `--home X` value through the same function.
        let helper_acl_home = Some(home.as_path());
        assert_eq!(
            resolve_root_with(helper_acl_home, None),
            resolve_root_with(Some(&home), None)
        );
        // DSHR_SANDBOX_ACL_DIR stays an explicit override for isolated tests.
        assert_eq!(
            resolve_root_with(Some(&home), Some(std::ffi::OsStr::new("/tmp/acl-test"))),
            PathBuf::from("/tmp/acl-test")
        );
    }

    #[test]
    fn workspace_key_is_stable_and_case_insensitive() {
        let a = workspace_key(Path::new(r"C:\Users\Me\Work\Repo"));
        let b = workspace_key(Path::new(r"c:\users\me\work\repo\"));
        assert_eq!(a, b);
        assert!(a.starts_with("repo-"));
        assert_ne!(a, workspace_key(Path::new(r"C:\Users\Me\Work\Other")));
    }

    #[test]
    fn prune_dead_holders_keeps_live_holders_and_baseline() {
        let mut state = WorkspaceState::new(Path::new(r"C:\ws"));
        state.holders = vec![
            Holder {
                run_id: "alive".into(),
                pid: 10,
                sid: String::new(),
            },
            Holder {
                run_id: "dead".into(),
                pid: 11,
                sid: String::new(),
            },
        ];
        state.baseline.push(entry(r"C:\ws\.env", "secret"));
        let removed = prune_dead_holders(&mut state, &|pid| pid == 10);
        assert_eq!(removed.len(), 1);
        assert_eq!(removed[0].run_id, "dead");
        assert!(has_live_holders(&state, &|pid| pid == 10));
        assert_eq!(state.baseline.len(), 1);
    }

    #[test]
    fn repair_dry_run_reports_without_changes_then_repair_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();

        // A crashed helper: dead holder + baseline with a hardened secret.
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "run-dead".into(),
                pid: 4242,
                sid: String::new(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut journal = RunJournal::new("run-dead", 4242, "S-1-15-2-1-1-1-0-0", &workspace);
        journal.phase = PHASE_ACTIVE.to_owned();
        journal.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".to_owned(),
            original_sddl: "D:AI".to_owned(),
            original_descriptor: "0100".to_owned(),
            protected: false,
            hardened_sddl: Some("D:P".to_owned()),
            applied_sddl: Some("D:P".to_owned()),
        });
        save_journal(&mut journal, &journal_path(root, "run-dead")).unwrap();

        let mut acl = FakeAcl::new();
        acl.sids
            .insert(ws_text.clone(), vec!["S-1-15-2-1-1-1-0-0".to_owned()]);
        // Dry run: plan reported, nothing restored, state/journal untouched.
        let dry = repair_with(root, true, &mut acl);
        assert!(dry.platform_supported);
        assert!(dry.dry_run);
        assert_eq!(dry.stale_runs, vec!["run-dead".to_owned()]);
        assert!(dry.planned.iter().any(|p| p.action == "restore_secret"));
        assert!(acl.restored.is_empty());
        assert!(journal_path(root, "run-dead").exists());

        // Real run restores the baseline secret and removes the orphan ACE.
        let real = repair_with(root, false, &mut acl);
        assert!(real.failed.is_empty(), "{:?}", real.failed);
        assert_eq!(acl.restored, vec![secret_text.clone()]);
        assert_eq!(acl.removed.len(), 1);
        assert_eq!(acl.removed[0].1, "S-1-15-2-1-1-1-0-0");

        // Second run: nothing to do.
        let mut acl2 = FakeAcl::new();
        let again = repair_with(root, false, &mut acl2);
        assert!(again.already_clean, "{again:?}");
        assert!(again.planned.is_empty());
        assert!(acl2.restored.is_empty());
        // The holder is pruned and the baseline cleared.
        let key = workspace_key(&workspace);
        let after = load_state(root, &key).unwrap();
        assert!(after.holders.is_empty());
        assert!(after.baseline.is_empty());
    }

    #[test]
    fn repair_leaves_active_holder_baseline_alone() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "alive".into(),
                pid: 10,
                sid: "S-1-15-2-1-9-9-0-0".into(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut acl = FakeAcl::new();
        acl.alive_pids.insert(10);
        let report = repair_with(root, false, &mut acl);
        assert!(acl.restored.is_empty());
        assert!(report.already_clean);
        let key = workspace_key(&workspace);
        let after = load_state(root, &key).unwrap();
        assert_eq!(after.holders.len(), 1);
        assert_eq!(after.baseline.len(), 1);
    }

    #[test]
    fn repair_reports_failure_and_keeps_baseline_for_retry() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "dead".into(),
                pid: 99,
                sid: String::new(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut acl = FakeAcl::new();
        acl.fail_restore.insert(secret_text.clone());
        let failed = repair_with(root, false, &mut acl);
        assert_eq!(failed.failed.len(), 1);
        assert!(!failed.already_clean);
        let key = workspace_key(&workspace);
        let after = load_state(root, &key).unwrap();
        assert_eq!(after.baseline.len(), 1);
        // Retry after the permission problem is fixed succeeds.
        let mut acl = FakeAcl::new();
        let retry = repair_with(root, false, &mut acl);
        assert!(retry.failed.is_empty());
        assert_eq!(acl.restored, vec![secret_text]);
    }

    #[test]
    fn dead_journal_without_state_is_repaired_from_the_journal() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let mut journal = RunJournal::new("orphan-run", 777, "S-1-15-2-1-2-2-0-0", &workspace);
        journal.phase = PHASE_ACTIVE.to_owned();
        journal.entries.push(AclEntry {
            path: secret.display().to_string(),
            kind: "secret".to_owned(),
            original_sddl: "D:AI".to_owned(),
            original_descriptor: "0100".to_owned(),
            protected: false,
            hardened_sddl: Some("D:P".to_owned()),
            applied_sddl: Some("D:P".to_owned()),
        });
        save_journal(&mut journal, &journal_path(root, "orphan-run")).unwrap();
        let mut acl = FakeAcl::new();
        let report = repair_with(root, false, &mut acl);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(acl.restored, vec![secret.display().to_string()]);
        assert!(!journal_path(root, "orphan-run").exists());
        let again = repair_with(root, false, &mut FakeAcl::new());
        assert!(again.already_clean);
    }

    #[test]
    fn status_reports_stale_and_orphan_paths() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "dead".into(),
                pid: 5,
                sid: "S-1-15-2-1-1-1-0-0".into(),
            }],
            vec![entry(&secret.display().to_string(), "secret")],
        );
        let mut acl = FakeAcl::new();
        acl.sids
            .insert(ws_text.clone(), vec!["S-1-15-2-1-1-1-0-0".to_owned()]);
        let status = status_with(root, &acl);
        assert_eq!(status.health, "stale");
        assert_eq!(status.stale_runs, 1);
        assert!(!status.hardened_paths.is_empty());
        assert!(status.orphan_ace_paths.contains(&ws_text));
        // Live holder: not stale.
        acl.alive_pids.insert(5);
        let status = status_with(root, &acl);
        assert_eq!(status.health, "clean");
        assert_eq!(status.active_runs, 1);
    }

    #[test]
    fn unsupported_platform_is_a_clean_noop() {
        let dir = tempfile::tempdir().unwrap();
        let mut acl = FakeAcl::new();
        acl.supported = false;
        let report = repair_with(dir.path(), false, &mut acl);
        assert!(!report.platform_supported);
        assert!(report.already_clean);
        let mut acl = FakeAcl::new();
        acl.supported = false;
        let status = status_with(dir.path(), &acl);
        assert_eq!(status.health, "unsupported");
    }

    // -----------------------------------------------------------------------
    // Host coverage for the RunGuard state machine (refcount, finish/recovery)
    // -----------------------------------------------------------------------

    #[derive(Default)]
    struct FakeRunState {
        alive: BTreeSet<u32>,
        snapshots: BTreeMap<String, DaclState>,
        fail_restore: BTreeSet<String>,
        restored: Vec<String>,
        hardened: Vec<String>,
        fail_harden: Option<String>,
        dirs: BTreeSet<String>,
    }

    #[derive(Clone, Default)]
    struct FakeRunAcl(std::rc::Rc<std::cell::RefCell<FakeRunState>>);

    impl FakeRunAcl {
        fn with_paths(paths: &[&Path]) -> Self {
            let acl = Self::default();
            {
                let mut state = acl.0.borrow_mut();
                for path in paths {
                    let text = path.display().to_string();
                    state.snapshots.insert(
                        text.clone(),
                        DaclState {
                            sddl: format!("D:ORIGINAL-{text}"),
                            descriptor_hex: "00".to_owned(),
                            protected: false,
                        },
                    );
                }
            }
            acl
        }

        fn set_alive(&self, pids: &[u32]) {
            self.0.borrow_mut().alive = pids.iter().copied().collect();
        }

        fn snapshot_for(&self, path: &Path, sddl: &str) {
            self.0.borrow_mut().snapshots.insert(
                path.display().to_string(),
                DaclState {
                    sddl: sddl.to_owned(),
                    descriptor_hex: "00".to_owned(),
                    protected: false,
                },
            );
        }

        fn restored(&self) -> Vec<String> {
            self.0.borrow().restored.clone()
        }

        fn hardened(&self) -> Vec<String> {
            self.0.borrow().hardened.clone()
        }
    }

    impl AclBackend for FakeRunAcl {
        fn supported(&self) -> bool {
            true
        }
        fn alive(&self, pid: u32) -> bool {
            self.0.borrow().alive.contains(&pid)
        }
        fn restore(&mut self, entry: &BaselineEntry) -> Result<(), String> {
            let mut state = self.0.borrow_mut();
            if state.fail_restore.contains(&entry.path) {
                return Err("exact DACL restore failed (fake)".to_owned());
            }
            state.restored.push(entry.path.clone());
            // The restored DACL is what a later snapshot observes.
            state.snapshots.insert(
                entry.path.clone(),
                DaclState {
                    sddl: format!("D:RESTORED-{}", entry.path),
                    descriptor_hex: "00".to_owned(),
                    protected: false,
                },
            );
            Ok(())
        }
        fn per_run_sids(&self, _path: &Path) -> Result<Vec<String>, String> {
            Ok(Vec::new())
        }
        fn remove_ace(&mut self, _path: &Path, _sid: &str) -> Result<(), String> {
            Ok(())
        }
    }

    impl RunBackend for FakeRunAcl {
        fn snapshot(&self, path: &Path) -> Result<DaclState, String> {
            self.0
                .borrow()
                .snapshots
                .get(&path.display().to_string())
                .cloned()
                .ok_or_else(|| format!("no snapshot for {}", path.display()))
        }
        fn is_dir(&self, path: &Path) -> bool {
            self.0.borrow().dirs.contains(&path.display().to_string())
        }
        fn apply_hardened(
            &mut self,
            path: &Path,
            sddl: &str,
            _user_sid: &str,
            _is_dir: bool,
        ) -> Result<bool, String> {
            let mut state = self.0.borrow_mut();
            if state.fail_harden.as_deref() == Some(path.display().to_string().as_str()) {
                return Err("injected hardening failure (fake)".to_owned());
            }
            state.hardened.push(path.display().to_string());
            state.snapshots.insert(
                path.display().to_string(),
                DaclState {
                    sddl: sddl.to_owned(),
                    descriptor_hex: "00".to_owned(),
                    protected: true,
                },
            );
            Ok(false)
        }
    }

    struct RunFixture {
        _dir: tempfile::TempDir,
        root: PathBuf,
        workspace: PathBuf,
        secret: PathBuf,
    }

    fn run_fixture() -> RunFixture {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("acl");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        RunFixture {
            _dir: dir,
            root,
            workspace,
            secret,
        }
    }

    #[test]
    fn run_guard_refcount_keeps_secret_hardened_until_last_holder_exits() {
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        acl.set_alive(&[100, 200]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut first = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-a",
            100,
            "S-1-15-2-1-10-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .expect("begin a");
        assert_eq!(first.journal.phase, PHASE_PREPARED);
        assert!(journal_path(&fixture.root, "run-a").exists());
        assert_eq!(first.journal.entries.len(), 2);
        assert!(
            first
                .journal
                .entries
                .iter()
                .all(|entry| entry.original_sddl.starts_with("D:ORIGINAL-"))
        );
        first.after_grant().expect("after grant a");
        assert_eq!(first.journal.phase, PHASE_GRANTED);
        assert!(
            first
                .journal
                .entries
                .iter()
                .any(|entry| entry.applied_sddl.is_some())
        );
        first.harden_secrets().expect("harden a");
        assert_eq!(first.journal.phase, PHASE_ACTIVE);
        assert_eq!(acl.hardened(), vec![secret.display().to_string()]);
        let key = workspace_key(&ws);
        let after_first_begin = load_state(&fixture.root, &key).unwrap();
        assert_eq!(after_first_begin.holders.len(), 1);
        assert_eq!(after_first_begin.baseline.len(), 2);

        // Second helper joins: refcount 2, baseline stays the true original
        // (not the intermediate hardened SDDL observed on disk).
        let mut second = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-b",
            200,
            "S-1-15-2-1-20-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .expect("begin b");
        let both = load_state(&fixture.root, &key).unwrap();
        assert_eq!(both.holders.len(), 2);
        assert_eq!(both.baseline.len(), 2);
        assert!(
            second
                .journal
                .entries
                .iter()
                .all(|entry| entry.original_sddl.starts_with("D:ORIGINAL-"))
        );
        second.after_grant().unwrap();
        second.harden_secrets().unwrap();

        // First exits while the second is alive: no restore, baseline stays.
        first.finish().expect("finish a");
        assert!(
            acl.restored().is_empty(),
            "first finish must not restore while B is alive: {:?}",
            acl.restored()
        );
        let after_first_finish = load_state(&fixture.root, &key).unwrap();
        assert_eq!(after_first_finish.holders.len(), 1);
        assert_eq!(after_first_finish.holders[0].run_id, "run-b");
        assert_eq!(after_first_finish.baseline.len(), 2);
        assert!(!journal_path(&fixture.root, "run-a").exists());
        assert!(journal_path(&fixture.root, "run-b").exists());
        assert!(acl.hardened().len() >= 2, "secret stays hardened");
        // Idempotent repeat: no restore, no error.
        first.finish().expect("finish a again");
        assert!(acl.restored().is_empty());

        // Last holder restores secrets first, then the grant root.
        second.finish().expect("finish b");
        assert_eq!(
            acl.restored(),
            vec![secret.display().to_string(), ws.display().to_string()]
        );
        let clean = load_state(&fixture.root, &key).unwrap();
        assert!(clean.holders.is_empty());
        assert!(clean.baseline.is_empty());
        assert!(!journal_path(&fixture.root, "run-b").exists());
        second.finish().expect("finish b again");
        assert_eq!(
            acl.restored().len(),
            2,
            "idempotent finish must not restore twice"
        );
    }

    #[test]
    fn run_guard_finish_retries_after_lock_failure() {
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        acl.set_alive(&[100]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-a",
            100,
            "S-1-15-2-1-10-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .unwrap();
        guard.after_grant().unwrap();
        guard.harden_secrets().unwrap();
        let key = workspace_key(&ws);
        let lock = workspace_lock_path(&fixture.root, &key);
        std::fs::remove_file(&lock).unwrap();
        std::fs::create_dir(&lock).unwrap();
        let error = guard.finish().expect_err("lock failure must surface");
        assert!(!error.is_empty());
        assert!(acl.restored().is_empty());
        assert!(
            journal_path(&fixture.root, "run-a").exists(),
            "journal must survive a failed cleanup"
        );
        std::fs::remove_dir(&lock).unwrap();
        guard
            .finish()
            .expect("retry after the lock error must clean up");
        assert_eq!(
            acl.restored(),
            vec![secret.display().to_string(), ws.display().to_string()]
        );
        let state = load_state(&fixture.root, &key).unwrap();
        assert!(state.baseline.is_empty());
        assert!(state.holders.is_empty());
        assert!(!journal_path(&fixture.root, "run-a").exists());
    }

    #[test]
    fn run_guard_hardening_error_rolls_back_when_last_holder() {
        let fixture = run_fixture();
        let other = fixture.workspace.join("secrets.json");
        std::fs::write(&other, "{\"token\":\"x\"}").unwrap();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret, &other]);
        acl.set_alive(&[100]);
        // Secrets are hardened in path order: `.env` succeeds, `secrets.json`
        // fails, so the already-hardened secret has to be rolled back too.
        acl.0.borrow_mut().fail_harden = Some(other.display().to_string());
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-a",
            100,
            "S-1-15-2-1-10-0-0",
            &ws,
            std::slice::from_ref(&ws),
            &[secret.clone(), other.clone()],
            "S-1-5-21-1",
        )
        .unwrap();
        guard.after_grant().unwrap();
        let error = guard.harden_secrets().expect_err("hardening must fail");
        assert!(error.contains("secret hardening failed"), "{error}");
        assert_eq!(acl.hardened(), vec![secret.display().to_string()]);
        assert_eq!(
            acl.restored(),
            vec![
                secret.display().to_string(),
                other.display().to_string(),
                ws.display().to_string()
            ]
        );
        let key = workspace_key(&ws);
        let state = load_state(&fixture.root, &key).unwrap();
        assert!(state.holders.is_empty());
        assert!(state.baseline.is_empty());
        assert!(!journal_path(&fixture.root, "run-a").exists());
    }

    #[test]
    fn run_guard_hardening_error_keeps_secret_closed_while_another_holder_lives() {
        let fixture = run_fixture();
        let other = fixture.workspace.join("secrets.json");
        std::fs::write(&other, "{\"token\":\"x\"}").unwrap();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret, &other]);
        acl.set_alive(&[100, 200]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let secrets = [secret.clone(), other.clone()];
        let mut first = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-a",
            100,
            "S-1-15-2-1-10-0-0",
            &ws,
            std::slice::from_ref(&ws),
            &secrets,
            "S-1-5-21-1",
        )
        .unwrap();
        first.after_grant().unwrap();
        let mut second = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-b",
            200,
            "S-1-15-2-1-20-0-0",
            &ws,
            std::slice::from_ref(&ws),
            &secrets,
            "S-1-5-21-1",
        )
        .unwrap();
        second.after_grant().unwrap();
        acl.0.borrow_mut().fail_harden = Some(other.display().to_string());
        let error = first.harden_secrets().expect_err("hardening must fail");
        assert!(error.contains("secret hardening failed"), "{error}");
        // Another holder is alive: the shared hardened state must not be
        // rolled back to the original (that would open the secret for B).
        assert!(
            acl.restored().is_empty(),
            "must not restore while another holder is alive: {:?}",
            acl.restored()
        );
        let key = workspace_key(&ws);
        let state = load_state(&fixture.root, &key).unwrap();
        assert_eq!(state.holders.len(), 1);
        assert_eq!(state.holders[0].run_id, "run-b");
        assert_eq!(state.baseline.len(), 3);
        assert!(!journal_path(&fixture.root, "run-a").exists());
        assert!(journal_path(&fixture.root, "run-b").exists());
        // B finishes cleanly: the failing path is restored from baseline too.
        acl.0.borrow_mut().fail_harden = None;
        second.harden_secrets().unwrap();
        second.finish().unwrap();
        assert_eq!(acl.restored().len(), 3);
        let clean = load_state(&fixture.root, &key).unwrap();
        assert!(clean.holders.is_empty());
        assert!(clean.baseline.is_empty());
    }

    #[test]
    fn run_guard_begin_recovers_crashed_baseline_before_snapshotting() {
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        // A crashed helper left the ACLs modified; the state still holds the
        // true original baseline and a dead holder.
        acl.snapshot_for(&fixture.workspace, "D:STALE-ws");
        acl.snapshot_for(&fixture.secret, "D:STALE-secret");
        let ws_text = fixture.workspace.display().to_string();
        let secret_text = fixture.secret.display().to_string();
        let key = workspace_key(&fixture.workspace);
        {
            let mut state = WorkspaceState::new(&fixture.workspace);
            state.holders = vec![Holder {
                run_id: "run-dead".into(),
                pid: 300,
                sid: "S-1-15-2-1-30-0-0".into(),
            }];
            state.baseline = vec![
                BaselineEntry {
                    path: ws_text.clone(),
                    kind: "grant".into(),
                    original_sddl: "D:ORIGINAL-ws".into(),
                    original_descriptor: "00".into(),
                    protected: false,
                },
                BaselineEntry {
                    path: secret_text.clone(),
                    kind: "secret".into(),
                    original_sddl: "D:ORIGINAL-secret".into(),
                    original_descriptor: "00".into(),
                    protected: false,
                },
            ];
            write_json_atomic(&workspace_state_path(&fixture.root, &key), &state).unwrap();
        }
        let mut dead = RunJournal::new("run-dead", 300, "S-1-15-2-1-30-0-0", &fixture.workspace);
        dead.phase = PHASE_ACTIVE.to_owned();
        dead.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".into(),
            original_sddl: "D:ORIGINAL-secret".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: Some("D:P".into()),
            applied_sddl: Some("D:P".into()),
        });
        save_journal(&mut dead, &journal_path(&fixture.root, "run-dead")).unwrap();

        acl.set_alive(&[400]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-new",
            400,
            "S-1-15-2-1-40-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .expect("begin after crash");
        // The crashed baseline was restored before the fresh snapshot was taken.
        assert_eq!(acl.restored(), vec![ws_text.clone(), secret_text.clone()]);
        assert!(
            guard
                .journal
                .entries
                .iter()
                .all(|entry| entry.original_sddl.starts_with("D:RESTORED-"))
        );
        assert!(
            !journal_path(&fixture.root, "run-dead").exists(),
            "begin recovery resolves the dead journal"
        );
        let state = load_state(&fixture.root, &key).unwrap();
        assert_eq!(state.holders.len(), 1);
        assert_eq!(state.holders[0].run_id, "run-new");
        assert_eq!(state.baseline.len(), 2);
        assert!(
            state
                .baseline
                .iter()
                .all(|base| base.original_sddl.starts_with("D:RESTORED-"))
        );
        guard.after_grant().unwrap();
        guard.harden_secrets().unwrap();
        guard.finish().unwrap();
        let clean = load_state(&fixture.root, &key).unwrap();
        assert!(clean.holders.is_empty());
        assert!(clean.baseline.is_empty());
    }

    #[test]
    fn run_guard_begin_does_not_restore_while_another_holder_lives() {
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        acl.set_alive(&[200, 400]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        // Dead holder 100 plus live holder 200 share the baseline.
        let key = workspace_key(&ws);
        {
            let mut state = WorkspaceState::new(&ws);
            state.holders = vec![
                Holder {
                    run_id: "run-dead".into(),
                    pid: 100,
                    sid: "S-1-15-2-1-10-0-0".into(),
                },
                Holder {
                    run_id: "run-b".into(),
                    pid: 200,
                    sid: "S-1-15-2-1-20-0-0".into(),
                },
            ];
            state.baseline = vec![BaselineEntry {
                path: secret.display().to_string(),
                kind: "secret".into(),
                original_sddl: "D:ORIGINAL-secret".into(),
                original_descriptor: "00".into(),
                protected: false,
            }];
            write_json_atomic(&workspace_state_path(&fixture.root, &key), &state).unwrap();
        }
        let guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-c",
            400,
            "S-1-15-2-1-40-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .expect("begin c");
        // Dead holder was pruned but the live holder keeps the baseline:
        // no restore happened.
        assert!(
            !acl.restored()
                .iter()
                .any(|path| path == &secret.display().to_string()),
            "must not restore the secret while B is alive: {:?}",
            acl.restored()
        );
        let state = load_state(&fixture.root, &key).unwrap();
        assert_eq!(state.holders.len(), 2);
        assert!(state.holders.iter().any(|holder| holder.run_id == "run-c"));
        assert_eq!(
            state.baseline[0].original_sddl, "D:ORIGINAL-secret",
            "the original baseline is kept, not replaced by the current hardened SDDL"
        );
        drop(guard);
    }

    // -----------------------------------------------------------------------
    // F3 / F5 / F6
    // -----------------------------------------------------------------------

    #[test]
    fn repair_rechecks_state_under_lock_and_spares_a_new_helper() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "run-dead".into(),
                pid: 4242,
                sid: String::new(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut dead = RunJournal::new("run-dead", 4242, "S-1-15-2-1-1-1-0-0", &workspace);
        dead.phase = PHASE_ACTIVE.to_owned();
        dead.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".into(),
            original_sddl: "D:AI".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: Some("D:P".into()),
            applied_sddl: Some("D:P".into()),
        });
        save_journal(&mut dead, &journal_path(root, "run-dead")).unwrap();

        // While repair classifies the dead journal (before it takes the
        // workspace lock), helper B completes begin(): new live holder,
        // baseline and journal appear on disk.
        let mut acl = FakeAcl::new();
        acl.alive_pids.insert(10);
        let hook_root = root.to_path_buf();
        let hook_ws = ws_text.clone();
        let hook_secret = secret_text.clone();
        *acl.on_alive.borrow_mut() = Some(Box::new(move |pid: u32| {
            if pid == 4242 {
                let ws_path = PathBuf::from(&hook_ws);
                let key = workspace_key(&ws_path);
                let mut fresh = WorkspaceState::new(&ws_path);
                fresh.holders = vec![Holder {
                    run_id: "run-b".into(),
                    pid: 10,
                    sid: "S-1-15-2-1-2-2-0-0".into(),
                }];
                fresh.baseline = vec![entry(&hook_secret, "secret")];
                write_json_atomic(&workspace_state_path(&hook_root, &key), &fresh).unwrap();
                let mut journal_b = RunJournal::new("run-b", 10, "S-1-15-2-1-2-2-0-0", &ws_path);
                journal_b.phase = PHASE_ACTIVE.to_owned();
                journal_b.entries.push(AclEntry {
                    path: hook_secret.clone(),
                    kind: "secret".into(),
                    original_sddl: "D:AI".into(),
                    original_descriptor: "00".into(),
                    protected: false,
                    hardened_sddl: Some("D:P".into()),
                    applied_sddl: Some("D:P".into()),
                });
                save_journal(&mut journal_b, &journal_path(&hook_root, "run-b")).unwrap();
            }
        }));
        let report = repair_with(root, false, &mut acl);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert!(
            acl.restored.is_empty(),
            "repair must not restore while the new helper B is live: {:?}",
            acl.restored
        );
        let key = workspace_key(&workspace);
        let after = load_state(root, &key).unwrap();
        assert_eq!(after.holders.len(), 1);
        assert_eq!(after.holders[0].run_id, "run-b");
        assert_eq!(after.baseline.len(), 1);
        assert!(journal_path(root, "run-b").exists());
        assert!(
            journal_path(root, "run-dead").exists(),
            "the dead journal waits until the live holder is gone"
        );
    }

    #[test]
    fn repair_removes_done_journal_left_by_a_crash_between_phase_and_unlink() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let mut done = RunJournal::new("run-done", 77, "S-1-15-2-1-1-1-0-0", &workspace);
        done.phase = PHASE_DONE.to_owned();
        save_journal(&mut done, &journal_path(root, "run-done")).unwrap();
        let mut unknown = RunJournal::new("run-live-done", 88, "S-1-15-2-1-2-2-0-0", &workspace);
        unknown.phase = PHASE_DONE.to_owned();
        save_journal(&mut unknown, &journal_path(root, "run-live-done")).unwrap();

        let mut acl = FakeAcl::new();
        acl.alive_pids.insert(88);
        let report = repair_with(root, false, &mut acl);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert!(
            report.removed_journals.contains(&"run-done".to_owned()),
            "{report:?}"
        );
        assert!(!journal_path(root, "run-done").exists());
        assert!(
            journal_path(root, "run-live-done").exists(),
            "a DONE journal whose helper process is still alive is left alone"
        );
        assert!(acl.restored.is_empty());
    }

    #[test]
    fn status_and_repair_share_one_verdict_while_a_holder_is_live() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        // B is alive. A already exited (its holder entry is gone) but its
        // per-run SID ACE is still on the workspace, covered by the shared
        // baseline that B will restore when it exits.
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "run-b".into(),
                pid: 10,
                sid: "S-1-15-2-1-2-2-0-0".into(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut acl = FakeAcl::new();
        acl.alive_pids.insert(10);
        acl.sids.insert(
            ws_text.clone(),
            vec![
                "S-1-15-2-1-1-1-0-0".to_owned(),
                "S-1-15-2-1-2-2-0-0".to_owned(),
            ],
        );
        let status = status_with(root, &acl);
        assert_eq!(status.health, "clean", "{status:?}");
        assert_eq!(status.active_runs, 1);
        assert_eq!(status.stale_runs, 0);
        assert!(status.orphan_ace_paths.is_empty(), "{status:?}");
        assert!(status.hardened_paths.is_empty(), "{status:?}");

        let mut repair_acl = FakeAcl::new();
        repair_acl.alive_pids.insert(10);
        repair_acl
            .sids
            .insert(ws_text.clone(), acl.sids[&ws_text].clone());
        let report = repair_with(root, false, &mut repair_acl);
        assert!(report.already_clean, "{report:?}");
        assert!(repair_acl.restored.is_empty());
        assert!(repair_acl.removed.is_empty());
        // The shared baseline is intact for the live holder.
        let key = workspace_key(&workspace);
        let after = load_state(root, &key).unwrap();
        assert_eq!(after.baseline.len(), 1);
    }

    #[test]
    fn run_guard_begin_recovers_from_dead_journal_when_state_is_missing() {
        // t14: `workspaces/<key>.json` deleted/lost after a crash. The dead
        // journal is the remaining source of truth: its originals must be
        // restored before the fresh snapshot, otherwise the polluted DACL
        // (hardened secret + per-run ACE) would become the new baseline.
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        acl.snapshot_for(&fixture.workspace, "D:STALE-ws");
        acl.snapshot_for(&fixture.secret, "D:STALE-secret");
        let ws_text = fixture.workspace.display().to_string();
        let secret_text = fixture.secret.display().to_string();
        let key = workspace_key(&fixture.workspace);
        assert!(
            !workspace_state_path(&fixture.root, &key).exists(),
            "precondition: the state file is missing"
        );
        let mut dead = RunJournal::new("run-dead", 300, "S-1-15-2-1-30-0-0", &fixture.workspace);
        dead.phase = PHASE_ACTIVE.to_owned();
        dead.entries.push(AclEntry {
            path: ws_text.clone(),
            kind: "grant".into(),
            original_sddl: "D:ORIGINAL-ws".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: None,
            applied_sddl: Some("D:STALE-ws".into()),
        });
        dead.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".into(),
            original_sddl: "D:ORIGINAL-secret".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: Some("D:P".into()),
            applied_sddl: Some("D:P".into()),
        });
        save_journal(&mut dead, &journal_path(&fixture.root, "run-dead")).unwrap();

        acl.set_alive(&[400]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-new",
            400,
            "S-1-15-2-1-40-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .expect("begin with missing state and a dead journal");
        assert_eq!(
            acl.restored(),
            vec![ws_text.clone(), secret_text.clone()],
            "dead-journal originals must be restored before the fresh snapshot"
        );
        assert!(
            guard
                .journal
                .entries
                .iter()
                .all(|entry| entry.original_sddl.starts_with("D:RESTORED-")),
            "new baseline must be the restored original, not D:STALE: {:?}",
            guard.journal.entries
        );
        let state = load_state(&fixture.root, &key).unwrap();
        assert_eq!(state.holders.len(), 1);
        assert_eq!(state.holders[0].run_id, "run-new");
        assert_eq!(state.baseline.len(), 2);
        assert!(
            state
                .baseline
                .iter()
                .all(|base| base.original_sddl.starts_with("D:RESTORED-"))
        );
        assert!(
            !journal_path(&fixture.root, "run-dead").exists(),
            "the recovered dead journal is removed"
        );
        guard.after_grant().unwrap();
        guard.harden_secrets().unwrap();
        guard.finish().unwrap();
        let clean = load_state(&fixture.root, &key).unwrap();
        assert!(clean.holders.is_empty());
        assert!(clean.baseline.is_empty());
        // The following repair has nothing left to fix.
        let report = repair_with(&fixture.root, false, &mut acl.clone()).clone();
        assert!(report.already_clean, "{report:?}");
    }

    #[test]
    fn run_guard_begin_reconstructs_lost_state_from_a_live_journal() {
        // State file lost while another helper is alive: its holder and the
        // true baseline must be reconstructed from its journal, so the new
        // helper neither opens the secret nor loses the original DACL.
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        let ws_text = fixture.workspace.display().to_string();
        let secret_text = fixture.secret.display().to_string();
        let mut live = RunJournal::new("run-b", 200, "S-1-15-2-1-20-0-0", &fixture.workspace);
        live.phase = PHASE_ACTIVE.to_owned();
        live.entries.push(AclEntry {
            path: ws_text.clone(),
            kind: "grant".into(),
            original_sddl: "D:ORIGINAL-ws".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: None,
            applied_sddl: Some("D:STALE-ws".into()),
        });
        live.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".into(),
            original_sddl: "D:ORIGINAL-secret".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: Some("D:P".into()),
            applied_sddl: Some("D:P".into()),
        });
        save_journal(&mut live, &journal_path(&fixture.root, "run-b")).unwrap();
        let key = workspace_key(&fixture.workspace);
        assert!(!workspace_state_path(&fixture.root, &key).exists());

        acl.set_alive(&[200, 400]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-c",
            400,
            "S-1-15-2-1-40-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .expect("begin with lost state and a live journal");
        assert!(
            acl.restored().is_empty(),
            "must not restore while the reconstructed holder B is alive: {:?}",
            acl.restored()
        );
        let state = load_state(&fixture.root, &key).unwrap();
        assert_eq!(state.holders.len(), 2);
        assert!(state.holders.iter().any(|holder| holder.run_id == "run-b"));
        assert!(state.holders.iter().any(|holder| holder.run_id == "run-c"));
        assert_eq!(state.baseline.len(), 2);
        assert!(
            state
                .baseline
                .iter()
                .all(|base| base.original_sddl.starts_with("D:ORIGINAL-"))
        );
        assert!(
            guard
                .journal
                .entries
                .iter()
                .all(|entry| entry.original_sddl.starts_with("D:ORIGINAL-"))
        );
        // C exits first: B still alive, baseline stays.
        guard.finish().unwrap();
        assert!(acl.restored().is_empty());
        let after = load_state(&fixture.root, &key).unwrap();
        assert_eq!(after.holders.len(), 1);
        assert_eq!(after.holders[0].run_id, "run-b");
        assert_eq!(after.baseline.len(), 2);
        assert!(journal_path(&fixture.root, "run-b").exists());
    }

    // -----------------------------------------------------------------------
    // Post-command reclaim (prompt flow / kill_on_drop helpers)
    // -----------------------------------------------------------------------

    #[cfg(not(windows))]
    #[test]
    fn reclaim_after_command_is_a_noop_off_windows() {
        let dir = tempfile::tempdir().unwrap();
        assert!(reclaim_after_command(dir.path()).is_none());
        assert!(!dir.path().join("sandbox-acl").exists());
    }

    #[test]
    fn state_has_pending_tracks_journals_holders_and_baseline() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        assert!(!state_has_pending(root));
        state(
            root,
            &workspace.display().to_string(),
            vec![Holder {
                run_id: "live".into(),
                pid: 10,
                sid: "S-1-15-2-2-2".into(),
            }],
            Vec::new(),
        );
        assert!(state_has_pending(root), "live holders are pending");
        state(
            root,
            &workspace.display().to_string(),
            Vec::new(),
            vec![entry(
                &workspace.join(".env").display().to_string(),
                "secret",
            )],
        );
        assert!(state_has_pending(root), "non-empty baseline is pending");
        state(
            root,
            &workspace.display().to_string(),
            Vec::new(),
            Vec::new(),
        );
        assert!(!state_has_pending(root));
        let mut journal = RunJournal::new("run", 20, "S-1-15-2-3-3", &workspace);
        journal.phase = PHASE_DONE.to_owned();
        save_journal(&mut journal, &journal_path(root, "run")).unwrap();
        assert!(state_has_pending(root), "a leftover journal is pending");
    }

    #[test]
    fn reclaim_with_restores_state_left_by_a_killed_long_lived_helper() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        // A helper killed by kill_on_drop left a dead holder, the baseline and
        // an active journal (its RunGuard::finish never ran).
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "mcp-helper".into(),
                pid: 99,
                sid: "S-1-15-2-7-7-0-0-0-0-0".into(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut journal = RunJournal::new("mcp-helper", 99, "S-1-15-2-7-7-0-0-0-0-0", &workspace);
        journal.phase = PHASE_ACTIVE.to_owned();
        journal.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".into(),
            original_sddl: "D:AI".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: Some("D:P".into()),
            applied_sddl: Some("D:P".into()),
        });
        save_journal(&mut journal, &journal_path(root, "mcp-helper")).unwrap();
        assert!(state_has_pending(root));

        let mut acl = FakeAcl::new(); // pid 99 is dead
        let report = reclaim_with(root, &mut acl, 3, std::time::Duration::ZERO);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(acl.restored, vec![secret_text.clone()]);
        assert!(
            !state_has_pending(root),
            "journal/state must be clean after reclaim: {:?}",
            load_state(root, &workspace_key(&workspace))
        );
        assert!(!journal_path(root, "mcp-helper").exists());

        // A second reclaim (another command exit) is a no-op.
        let mut again_acl = FakeAcl::new();
        let again = reclaim_with(root, &mut again_acl, 3, std::time::Duration::ZERO);
        assert!(again_acl.restored.is_empty());
        assert!(again.already_clean, "{again:?}");
    }

    #[test]
    fn reclaim_with_never_touches_a_live_helper_and_is_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "live-helper".into(),
                pid: 10,
                sid: "S-1-15-2-2-2".into(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut journal = RunJournal::new("live-helper", 10, "S-1-15-2-2-2", &workspace);
        journal.phase = PHASE_ACTIVE.to_owned();
        journal.entries.push(AclEntry {
            path: secret_text.clone(),
            kind: "secret".into(),
            original_sddl: "D:AI".into(),
            original_descriptor: "00".into(),
            protected: false,
            hardened_sddl: Some("D:P".into()),
            applied_sddl: Some("D:P".into()),
        });
        save_journal(&mut journal, &journal_path(root, "live-helper")).unwrap();

        // Another process still holds this workspace: reclaim must not restore
        // or remove anything and must return after the bounded attempts.
        let mut acl = FakeAcl::new();
        acl.alive_pids.insert(10);
        let report = reclaim_with(root, &mut acl, 3, std::time::Duration::ZERO);
        assert!(acl.restored.is_empty(), "{:?}", acl.restored);
        assert!(acl.removed.is_empty());
        assert_eq!(report.active_runs, vec!["live-helper".to_owned()]);
        assert!(journal_path(root, "live-helper").exists());
        assert!(state_has_pending(root));
        let key = workspace_key(&workspace);
        let after = load_state(root, &key).unwrap();
        assert_eq!(after.holders.len(), 1);
        assert_eq!(after.baseline.len(), 1);

        // Once that holder is gone the next reclaim restores the original.
        let mut dead_acl = FakeAcl::new();
        let report = reclaim_with(root, &mut dead_acl, 3, std::time::Duration::ZERO);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(dead_acl.restored, vec![secret_text]);
        assert!(!state_has_pending(root));
        assert!(!journal_path(root, "live-helper").exists());
    }

    // -----------------------------------------------------------------------
    // t19 code-review low findings F2–F6
    // -----------------------------------------------------------------------

    #[test]
    fn run_guard_finish_merges_all_workspace_journals_when_state_is_lost() {
        // F2: state file lost while two helpers with different grant roots
        // are alive. finish(A) must rebuild the shared baseline from every
        // non-DONE workspace journal (case-insensitive workspace comparison),
        // so the last holder restores the other helper's grant root too.
        let fixture = run_fixture();
        let extra_a = fixture.workspace.join("extra-a");
        let extra_b = fixture.workspace.join("extra-b");
        std::fs::create_dir_all(&extra_a).unwrap();
        std::fs::create_dir_all(&extra_b).unwrap();
        let acl =
            FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret, &extra_a, &extra_b]);
        acl.set_alive(&[100, 200]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut first = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-a",
            100,
            "S-1-15-2-1-0-0-0-0-0-0",
            &ws,
            &[ws.clone(), extra_a.clone()],
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .unwrap();
        first.after_grant().unwrap();
        first.harden_secrets().unwrap();
        let mut second = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-b",
            200,
            "S-1-15-2-2-0-0-0-0-0-0",
            &ws,
            &[ws.clone(), extra_b.clone()],
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .unwrap();
        second.after_grant().unwrap();
        second.harden_secrets().unwrap();
        let key = workspace_key(&ws);
        let b_path = journal_path(&fixture.root, "run-b");
        let mut b_journal: RunJournal = read_json(&b_path).unwrap();
        b_journal.workspace = b_journal.workspace.to_uppercase();
        save_journal(&mut b_journal, &b_path).unwrap();

        std::fs::remove_file(workspace_state_path(&fixture.root, &key)).unwrap();
        first.finish().expect("finish a with lost state");
        assert!(
            acl.restored().is_empty(),
            "B is still alive: {:?}",
            acl.restored()
        );
        let after_a = load_state(&fixture.root, &key).unwrap();
        assert_eq!(after_a.holders.len(), 1);
        assert_eq!(after_a.holders[0].run_id, "run-b");
        let baseline_paths: BTreeSet<String> = after_a
            .baseline
            .iter()
            .map(|base| base.path.to_lowercase())
            .collect();
        for path in [&ws, &extra_a, &extra_b, &secret] {
            assert!(
                baseline_paths.contains(&path.display().to_string().to_lowercase()),
                "missing {} in rebuilt baseline: {baseline_paths:?}",
                path.display()
            );
        }
        second.finish().expect("finish b");
        let restored = acl.restored();
        for path in [&ws, &extra_a, &extra_b, &secret] {
            assert!(
                restored.iter().any(|entry| Path::new(entry) == path),
                "grant root {} was not restored: {restored:?}",
                path.display()
            );
        }
        let clean = load_state(&fixture.root, &key).unwrap();
        assert!(clean.holders.is_empty());
        assert!(clean.baseline.is_empty());
    }

    #[test]
    fn reclaim_with_exits_early_when_only_a_live_helper_remains() {
        // F3: a foreign live helper is not recoverable by this command. Do
        // not sleep through the whole retry budget (~4 s) and keep its state.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "live-helper".into(),
                pid: 10,
                sid: "S-1-15-2-1-2-3-4-5-6-7".into(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut journal = RunJournal::new("live-helper", 10, "S-1-15-2-1-2-3-4-5-6-7", &workspace);
        journal.phase = PHASE_ACTIVE.to_owned();
        save_journal(&mut journal, &journal_path(root, "live-helper")).unwrap();

        let mut acl = FakeAcl::new();
        acl.alive_pids.insert(10);
        let started = std::time::Instant::now();
        let report = reclaim_with(root, &mut acl, 10, std::time::Duration::from_millis(100));
        let elapsed = started.elapsed();
        assert!(acl.restored.is_empty());
        assert_eq!(report.active_runs, vec!["live-helper".to_owned()]);
        assert!(
            elapsed < std::time::Duration::from_millis(500),
            "reclaim slept through the retry budget for a live foreign helper: {elapsed:?}"
        );
        assert!(state_has_pending(root));
        let hint = reclaim_pending_message(root, &report).expect("pending state must hint repair");
        assert!(hint.contains("dshr sandbox repair"), "{hint}");
        assert!(hint.contains("active run(s)"), "{hint}");
    }

    #[test]
    fn reclaim_pending_message_is_absent_after_a_clean_reclaim() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "dead".into(),
                pid: 77,
                sid: String::new(),
            }],
            vec![entry(&secret_text, "secret")],
        );
        let mut acl = FakeAcl::new();
        let report = reclaim_with(root, &mut acl, 3, std::time::Duration::ZERO);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(acl.restored, vec![secret_text]);
        assert!(
            reclaim_pending_message(root, &report).is_none(),
            "clean state must not print a repair hint"
        );
        // A failed restore keeps pending state and produces the hint.
        let dir2 = tempfile::tempdir().unwrap();
        let root2 = dir2.path();
        let ws2 = root2.join("ws");
        std::fs::create_dir_all(&ws2).unwrap();
        let secret2 = ws2.join(".env");
        std::fs::write(&secret2, "SECRET=1").unwrap();
        let secret2_text = secret2.display().to_string();
        state(
            root2,
            &ws2.display().to_string(),
            vec![Holder {
                run_id: "dead".into(),
                pid: 78,
                sid: String::new(),
            }],
            vec![entry(&secret2_text, "secret")],
        );
        let mut failing = FakeAcl::new();
        failing.fail_restore.insert(secret2_text);
        let failed = reclaim_with(root2, &mut failing, 2, std::time::Duration::ZERO);
        assert!(!failed.failed.is_empty());
        let hint = reclaim_pending_message(root2, &failed).expect("failure must hint repair");
        assert!(hint.contains("dshr sandbox repair"), "{hint}");
    }

    #[test]
    fn status_reports_unreadable_acl_state_as_stale() {
        // F4: a corrupt journal/state must not be swallowed into health=clean.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(journal_dir(root)).unwrap();
        std::fs::write(journal_dir(root).join("broken.json"), "{not json").unwrap();
        let mut acl = FakeAcl::new();
        let status = status_with(root, &acl);
        assert_eq!(status.health, "stale", "{status:?}");
        assert!(
            status
                .errors
                .iter()
                .any(|error| error.contains("broken.json")),
            "{:?}",
            status.errors
        );
        let report = repair_with(root, false, &mut acl);
        assert!(!report.failed.is_empty(), "{report:?}");

        let dir2 = tempfile::tempdir().unwrap();
        let root2 = dir2.path();
        std::fs::create_dir_all(workspaces_dir(root2)).unwrap();
        std::fs::write(workspaces_dir(root2).join("ws-1.json"), "garbage").unwrap();
        let status2 = status_with(root2, &FakeAcl::new());
        assert_eq!(status2.health, "stale", "{status2:?}");
        assert!(
            status2
                .errors
                .iter()
                .any(|error| error.contains("ws-1.json")),
            "{:?}",
            status2.errors
        );
        // A readable state with no pending work stays clean with no errors.
        let dir3 = tempfile::tempdir().unwrap();
        let clean = status_with(dir3.path(), &FakeAcl::new());
        assert_eq!(clean.health, "clean");
        assert!(clean.errors.is_empty());
    }

    #[test]
    fn repair_removes_only_per_run_sids_recorded_in_journals() {
        // F5: a per-run SID ACE belonging to another profile (not in any of
        // our journals for this workspace) must not be stripped.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let ws_text = workspace.display().to_string();
        state(root, &ws_text, Vec::new(), Vec::new());
        let ours = "S-1-15-2-1-1-1-0-0-0-0";
        let foreign = "S-1-15-2-2-2-2-2-2-2-2";
        let mut journal = RunJournal::new("run-a", 77, ours, &workspace);
        journal.phase = PHASE_ACTIVE.to_owned();
        save_journal(&mut journal, &journal_path(root, "run-a")).unwrap();
        let mut acl = FakeAcl::new();
        acl.sids
            .insert(ws_text.clone(), vec![ours.to_owned(), foreign.to_owned()]);
        let report = repair_with(root, false, &mut acl);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(
            acl.removed,
            vec![(ws_text, ours.to_owned())],
            "only the journal-recorded per-run SID may be removed"
        );
        assert!(
            !acl.removed.iter().any(|(_, sid)| sid == foreign),
            "foreign AppContainer profile SID was removed"
        );
    }

    #[test]
    fn failed_exact_restore_keeps_baseline_for_non_protected_entries() {
        // F6: the old icacls /inheritance:e fallback returned Ok for
        // non-protected entries and the baseline entry was dropped. A failed
        // exact restore must keep the baseline for a retry.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let secret = workspace.join(".env");
        std::fs::write(&secret, "SECRET=1").unwrap();
        let ws_text = workspace.display().to_string();
        let secret_text = secret.display().to_string();
        let mut baseline = entry(&secret_text, "secret");
        assert!(
            !baseline.protected,
            "non-protected entry is the former fallback case"
        );
        baseline.kind = "secret".into();
        state(
            root,
            &ws_text,
            vec![Holder {
                run_id: "dead".into(),
                pid: 88,
                sid: String::new(),
            }],
            vec![baseline],
        );
        let mut acl = FakeAcl::new();
        acl.fail_restore.insert(secret_text.clone());
        let failed = repair_with(root, false, &mut acl);
        assert!(!failed.failed.is_empty());
        assert!(failed.failed.iter().any(|f| f.path == secret_text));
        let after = load_state(root, &workspace_key(&workspace)).unwrap();
        assert_eq!(
            after.baseline.len(),
            1,
            "baseline must be kept when exact restore failed"
        );
        assert!(after.baseline[0].path == secret_text);
        let mut retry = FakeAcl::new();
        let ok = repair_with(root, false, &mut retry);
        assert!(ok.failed.is_empty(), "{:?}", ok.failed);
        assert_eq!(retry.restored, vec![secret_text]);
        assert!(
            load_state(root, &workspace_key(&workspace))
                .unwrap()
                .baseline
                .is_empty()
        );
    }

    #[test]
    fn run_guard_finish_restore_failure_keeps_baseline_and_retries() {
        // F6 via RunGuard::finish: failed exact restore must not mark the run
        // finished or clear the baseline; a retry after the failure heals it.
        let fixture = run_fixture();
        let acl = FakeRunAcl::with_paths(&[&fixture.workspace, &fixture.secret]);
        acl.set_alive(&[100]);
        let ws = fixture.workspace.clone();
        let secret = fixture.secret.clone();
        let mut guard = AclRun::begin_with_pid(
            &fixture.root,
            acl.clone(),
            "run-a",
            100,
            "S-1-15-2-10-0-0-0-0-0-0",
            &ws,
            std::slice::from_ref(&ws),
            std::slice::from_ref(&secret),
            "S-1-5-21-1",
        )
        .unwrap();
        guard.after_grant().unwrap();
        guard.harden_secrets().unwrap();
        let key = workspace_key(&ws);
        acl.0
            .borrow_mut()
            .fail_restore
            .insert(secret.display().to_string());
        let error = guard
            .finish()
            .expect_err("failed exact restore must surface");
        assert!(error.contains("ACL cleanup incomplete"), "{error}");
        assert!(journal_path(&fixture.root, "run-a").exists());
        let state = load_state(&fixture.root, &key).unwrap();
        assert!(
            state
                .baseline
                .iter()
                .any(|base| base.path == secret.display().to_string()),
            "the failed entry must stay in the baseline: {:?}",
            state.baseline
        );
        assert!(state.holders.is_empty());
        // Retry once the restore works again.
        acl.0.borrow_mut().fail_restore.clear();
        guard.finish().expect("retry finish after restore failure");
        let clean = load_state(&fixture.root, &key).unwrap();
        assert!(clean.baseline.is_empty());
        assert!(!journal_path(&fixture.root, "run-a").exists());
        assert!(
            acl.restored()
                .iter()
                .any(|path| path == &secret.display().to_string())
        );
    }
}
