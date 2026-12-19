#![forbid(unsafe_code)]
//! Process sandbox: policy plus platform backends.
//!
//! `confine` returns an argv that, when spawned, applies the policy. If a
//! confined mode has no available backend the call fails — fail-closed.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Filesystem-effect mode of a confined process.
///
/// `ReadOnly` denies writes except the required sinks, `WorkspaceWrite` allows
/// writes under the workspace plus explicit writable roots and the backend's
/// temp area, and `DangerFull` bypasses the backend entirely. This is an
/// explicit opt-out, never a default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum SandboxMode {
    ReadOnly,
    #[default]
    WorkspaceWrite,
    #[serde(rename = "danger-full-access")]
    DangerFull,
}

impl SandboxMode {
    /// Whether the mode asks a platform backend to confine the process.
    #[must_use]
    pub fn is_confined(self) -> bool {
        !matches!(self, Self::DangerFull)
    }

    /// Parses the helper's `--mode` value.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "read-only" => Some(Self::ReadOnly),
            "workspace-write" => Some(Self::WorkspaceWrite),
            "danger-full-access" => Some(Self::DangerFull),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum NetworkMode {
    Deny,
    Allow,
}

impl NetworkMode {
    /// Parses the helper's `--network` value.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "deny" => Some(Self::Deny),
            "allow" => Some(Self::Allow),
            _ => None,
        }
    }

    /// Default network policy for platform services (MCP servers, the Cordis
    /// sidecar): allowed on macOS/Linux, denied on Windows where AppContainer
    /// cannot grant network access. A config may override either way.
    #[must_use]
    pub fn platform_default() -> Self {
        if cfg!(target_os = "windows") {
            Self::Deny
        } else {
            Self::Allow
        }
    }
}

/// File-read policy of a confined process.
///
/// `Protected` (the default) denies known secret paths and file names while
/// keeping system tools, caches, the workspace and the temp area readable.
/// `Unrestricted` restores the previous whole-disk read scope and is an
/// explicit opt-out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ReadScope {
    #[default]
    Protected,
    Unrestricted,
}

impl ReadScope {
    /// Parses the helper's `--read-scope` value.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "protected" => Some(Self::Protected),
            "unrestricted" => Some(Self::Unrestricted),
            _ => None,
        }
    }

    /// Whether the policy denies secret paths and names.
    #[must_use]
    pub fn is_protected(self) -> bool {
        matches!(self, Self::Protected)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enforcement {
    Full,
    Partial,
}

#[derive(Debug, Clone)]
pub struct SandboxPolicy {
    pub mode: SandboxMode,
    pub workspace: PathBuf,
    pub network: NetworkMode,
    /// Extra directories writable in `workspace-write` mode. Ignored in
    /// `read-only` mode, where only the required sinks are writable.
    pub writable_roots: Vec<PathBuf>,
    /// Extra directories readable under backends that restrict reads (Windows
    /// AppContainer) and in the `protected` read policy (macOS/Linux).
    pub readable_roots: Vec<PathBuf>,
    /// `Protected` (default) denies secret paths/names; `Unrestricted` is the
    /// explicit whole-disk opt-out.
    pub read_scope: ReadScope,
    /// Extra secret paths denied in `protected` mode, in addition to the
    /// built-in home/system secrets.
    pub denied_read_paths: Vec<PathBuf>,
    /// Extra exact file/directory names denied inside readable roots, in
    /// addition to the built-in names (`.env`, `credentials.json`, ...).
    pub denied_read_names: Vec<String>,
}

impl SandboxPolicy {
    #[must_use]
    pub fn workspace_write(workspace: impl Into<PathBuf>) -> Self {
        Self {
            mode: SandboxMode::WorkspaceWrite,
            workspace: workspace.into(),
            network: NetworkMode::Deny,
            writable_roots: Vec::new(),
            readable_roots: Vec::new(),
            read_scope: ReadScope::Protected,
            denied_read_paths: Vec::new(),
            denied_read_names: Vec::new(),
        }
    }

    #[must_use]
    pub fn read_only(workspace: impl Into<PathBuf>) -> Self {
        Self {
            mode: SandboxMode::ReadOnly,
            workspace: workspace.into(),
            network: NetworkMode::Deny,
            writable_roots: Vec::new(),
            readable_roots: Vec::new(),
            read_scope: ReadScope::Protected,
            denied_read_paths: Vec::new(),
            denied_read_names: Vec::new(),
        }
    }

    /// Adds a writable root for `workspace-write` mode.
    #[must_use]
    pub fn with_writable_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.writable_roots.push(root.into());
        self
    }

    /// Adds a readable root for read-restricting backends.
    #[must_use]
    pub fn with_readable_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.readable_roots.push(root.into());
        self
    }

    /// Replaces the network policy.
    #[must_use]
    pub fn with_network(mut self, network: NetworkMode) -> Self {
        self.network = network;
        self
    }

    /// Replaces the read policy (scope plus extra denied paths/names).
    #[must_use]
    pub fn with_read_policy(
        mut self,
        scope: ReadScope,
        denied_paths: Vec<PathBuf>,
        denied_names: Vec<String>,
    ) -> Self {
        self.read_scope = scope;
        self.denied_read_paths = denied_paths;
        self.denied_read_names = denied_names;
        self
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|value| !value.is_empty()))
        .map(PathBuf::from)
}

fn expand_home(path: &Path) -> PathBuf {
    let Some(home) = home_dir() else {
        return path.to_path_buf();
    };
    let text = path.to_string_lossy();
    if text == "~" {
        return home;
    }
    if let Some(rest) = text.strip_prefix("~/").or_else(|| text.strip_prefix("~\\")) {
        return home.join(rest);
    }
    path.to_path_buf()
}

fn normalize_read_path(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    let mut suffix = Vec::new();
    let mut current = path;
    while let (Some(parent), Some(name)) = (current.parent(), current.file_name()) {
        suffix.push(name.to_os_string());
        if let Ok(canonical) = parent.canonicalize() {
            let mut result = canonical;
            for name in suffix.iter().rev() {
                result.push(name);
            }
            return result;
        }
        if parent == current {
            break;
        }
        current = parent;
    }
    path.to_path_buf()
}

/// Built-in secret paths denied in the default `protect` read scope.
#[must_use]
pub fn default_denied_read_paths() -> Vec<PathBuf> {
    let mut paths = vec![
        "/etc/shadow".to_owned(),
        "/etc/gshadow".to_owned(),
        "/etc/master.passwd".to_owned(),
        "/etc/sudoers".to_owned(),
        "/etc/sudoers.d".to_owned(),
        "/etc/ssl/private".to_owned(),
        "/etc/pki/private".to_owned(),
        "/etc/ssh/ssh_host_rsa_key".to_owned(),
        "/etc/ssh/ssh_host_ecdsa_key".to_owned(),
        "/etc/ssh/ssh_host_ed25519_key".to_owned(),
        "/etc/ssh/ssh_host_dsa_key".to_owned(),
    ];
    if let Some(home) = home_dir() {
        for relative in [
            ".ssh",
            ".aws",
            ".gnupg",
            ".azure",
            ".kube",
            ".docker",
            ".config/gcloud",
            ".config/gh",
            ".config/hub",
            ".config/op",
            ".netrc",
            ".git-credentials",
            ".pgpass",
            ".npmrc",
            ".pypirc",
            ".env",
            ".credentials.json",
            ".local/share/keyrings",
            "Library/Keychains",
            "Library/Cookies",
        ] {
            paths.push(home.join(relative).display().to_string());
        }
    }
    let mut normalized = Vec::new();
    for path in paths {
        let path = normalize_read_path(Path::new(&path));
        if !normalized.contains(&path) {
            normalized.push(path);
        }
    }
    normalized
}

/// Built-in secret file/directory names denied anywhere inside readable roots.
#[must_use]
pub fn default_denied_read_names() -> Vec<String> {
    [
        ".env",
        ".env.local",
        ".env.development",
        ".env.production",
        ".env.test",
        ".env.staging",
        ".env.preview",
        "credentials.json",
        "credentials.yaml",
        "credentials.yml",
        "credentials.toml",
        "secrets.json",
        "secrets.yaml",
        "secrets.yml",
        "id_rsa",
        "id_dsa",
        "id_ecdsa",
        "id_ed25519",
        ".ssh",
        ".aws",
        ".gnupg",
        ".azure",
        ".kube",
        ".docker",
        ".netrc",
        ".git-credentials",
        ".pgpass",
        ".npmrc",
        ".pypirc",
    ]
    .into_iter()
    .map(ToOwned::to_owned)
    .collect()
}

/// Effective read policy of a sandbox: the default secret set plus explicit
/// extra paths/names, or an explicit unrestricted opt-out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadPolicy {
    pub scope: ReadScope,
    pub denied_paths: Vec<PathBuf>,
    pub denied_names: Vec<String>,
}

impl ReadPolicy {
    /// The default protected policy plus additional denied paths/names.
    #[must_use]
    pub fn protected(extra_paths: &[PathBuf], extra_names: &[String]) -> Self {
        let mut denied_paths = default_denied_read_paths();
        for path in extra_paths {
            let path = normalize_read_path(&expand_home(path));
            if !denied_paths.contains(&path) {
                denied_paths.push(path);
            }
        }
        let mut denied_names = default_denied_read_names();
        for name in extra_names {
            let name = name.trim();
            if !name.is_empty() && !denied_names.iter().any(|known| known == name) {
                denied_names.push(name.to_owned());
            }
        }
        Self {
            scope: ReadScope::Protected,
            denied_paths,
            denied_names,
        }
    }

    /// Explicit whole-disk opt-out.
    #[must_use]
    pub fn unrestricted() -> Self {
        Self {
            scope: ReadScope::Unrestricted,
            denied_paths: Vec::new(),
            denied_names: Vec::new(),
        }
    }

    /// Effective read policy of a sandbox policy.
    #[must_use]
    pub fn from_policy(policy: &SandboxPolicy) -> Self {
        if policy.read_scope == ReadScope::Unrestricted {
            Self::unrestricted()
        } else {
            Self::protected(&policy.denied_read_paths, &policy.denied_read_names)
        }
    }

    #[must_use]
    pub fn is_protected(&self) -> bool {
        self.scope.is_protected()
    }

    /// Whether an exact path is denied (or lies under a denied path).
    #[must_use]
    pub fn is_denied(&self, path: &Path) -> bool {
        if !self.is_protected() {
            return false;
        }
        let normalized = normalize_read_path(path);
        let candidates = [path.to_path_buf(), normalized];
        for denied in &self.denied_paths {
            if candidates
                .iter()
                .any(|candidate| path_is_within(denied, candidate))
            {
                return true;
            }
        }
        candidates.iter().any(|candidate| {
            candidate.components().any(|component| match component {
                std::path::Component::Normal(name) => self.denies_name(&name.to_string_lossy()),
                _ => false,
            })
        })
    }

    /// Whether a file/directory name is denied.
    #[must_use]
    pub fn denies_name(&self, name: &str) -> bool {
        self.is_protected()
            && self
                .denied_names
                .iter()
                .any(|denied| name.eq_ignore_ascii_case(denied))
    }
}

#[cfg(windows)]
fn windows_path_key(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").to_lowercase()
}

#[cfg(windows)]
fn windows_path_is_within(parent: &str, child: &str) -> bool {
    child == parent
        || child
            .strip_prefix(parent)
            .is_some_and(|rest| rest.starts_with('\\'))
}

fn path_is_within(parent: &Path, child: &Path) -> bool {
    #[cfg(windows)]
    {
        windows_path_is_within(&windows_path_key(parent), &windows_path_key(child))
    }
    #[cfg(not(windows))]
    {
        child == parent || child.starts_with(parent)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadRule {
    /// The whole subtree may be read (and executed).
    Whole(PathBuf),
    /// Only listing this directory is allowed; children carry their own rules.
    List(PathBuf),
    /// Only this file may be read (and executed).
    File(PathBuf),
}

impl ReadRule {
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::Whole(path) | Self::List(path) | Self::File(path) => path,
        }
    }

    /// Whether this rule alone would allow reading `path`.
    #[must_use]
    pub fn covers(&self, path: &Path) -> bool {
        let path = normalize_read_path(path);
        match self {
            Self::Whole(root) => path == *root || path.starts_with(root),
            Self::List(root) | Self::File(root) => path == *root,
        }
    }
}

const LINUX_SYSTEM_READ_ROOTS: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/lib",
    "/lib32",
    "/lib64",
    "/opt",
    "/proc",
    "/sys",
    "/dev",
    "/run",
    "/tmp",
    "/var/cache",
    "/var/tmp",
    "/var/lib",
    "/var/log",
    "/nix",
    "/snap",
];

const HOME_CACHE_READ_ROOTS: &[&str] = &[
    ".cargo/registry",
    ".cargo/git",
    ".cargo/bin",
    ".cargo/config.toml",
    ".rustup",
    ".cache",
    ".npm",
    ".pnpm-store",
    ".bun",
    ".local/bin",
    ".nvm",
    ".rbenv",
    ".pyenv",
    ".sdkman",
    "go",
    ".gradle",
    ".m2",
    ".gitconfig",
    ".config/git",
    ".config/cargo",
    ".config/rustup",
    "runtimes",
];

const READ_SCAN_SKIP_DIRS: &[&str] = &[
    "node_modules",
    "target",
    ".git",
    ".hg",
    ".svn",
    "dist",
    "build",
    ".venv",
    "vendor",
    ".next",
    "__pycache__",
    ".gradle",
    ".m2",
];

fn push_existing_root(roots: &mut Vec<PathBuf>, path: PathBuf) {
    if path.exists() {
        let path = normalize_read_path(&path);
        if !roots.contains(&path) {
            roots.push(path);
        }
    }
}

/// Trusted roots granted wholesale by the protected Linux policy.
fn unix_default_read_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for root in LINUX_SYSTEM_READ_ROOTS {
        push_existing_root(&mut roots, PathBuf::from(root));
    }
    push_existing_root(&mut roots, PathBuf::from("/etc"));
    if let Some(home) = home_dir() {
        for relative in HOME_CACHE_READ_ROOTS {
            push_existing_root(&mut roots, home.join(relative));
        }
    }
    roots
}

fn unix_allowed_read_roots(policy: &SandboxPolicy) -> Vec<PathBuf> {
    let mut roots = unix_default_read_roots();
    push_existing_root(&mut roots, policy.workspace.clone());
    push_existing_root(&mut roots, std::env::temp_dir());
    for root in &policy.writable_roots {
        push_existing_root(&mut roots, root.clone());
    }
    for root in &policy.readable_roots {
        push_existing_root(&mut roots, root.clone());
    }
    roots
}

/// Marks every allowed root that contains a scanned root or a denied path as
/// scanned as well, so its subtree is split instead of granted wholesale.
fn expand_scanned_roots(allowed: &[PathBuf], read: &ReadPolicy, scanned: &mut Vec<PathBuf>) {
    loop {
        let mut changed = false;
        for root in allowed {
            if scanned.contains(root) {
                continue;
            }
            let contains_scanned = scanned
                .iter()
                .any(|child| child != root && child.starts_with(root));
            let contains_denied = read
                .denied_paths
                .iter()
                .any(|denied| denied == root || denied.starts_with(root));
            if contains_scanned || contains_denied {
                scanned.push(root.clone());
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

fn collect_read_rules(dir: &Path, read: &ReadPolicy, rules: &mut Vec<ReadRule>) -> bool {
    if read.is_denied(dir) {
        return true;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => {
            rules.push(ReadRule::Whole(dir.to_path_buf()));
            return false;
        }
    };
    let mut children = Vec::new();
    let mut denied_found = false;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if read.is_denied(&path) || read.denies_name(&name) {
            denied_found = true;
            continue;
        }
        let metadata = match std::fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        if metadata.file_type().is_symlink() {
            // Landlock resolves symlinks to their target; the target's own
            // rule decides access. A denied target has no rule.
            continue;
        }
        if metadata.is_dir() {
            if READ_SCAN_SKIP_DIRS
                .iter()
                .any(|skip| name.eq_ignore_ascii_case(skip))
            {
                children.push(ReadRule::Whole(path));
                continue;
            }
            let mut sub = Vec::new();
            if collect_read_rules(&path, read, &mut sub) {
                denied_found = true;
                children.extend(sub);
            } else {
                children.push(ReadRule::Whole(path));
            }
        } else {
            children.push(ReadRule::File(path));
        }
    }
    if denied_found {
        rules.push(ReadRule::List(dir.to_path_buf()));
        rules.extend(children);
        true
    } else {
        rules.push(ReadRule::Whole(dir.to_path_buf()));
        false
    }
}

/// Read rules for the Linux Landlock helper in the protected scope.
///
/// System roots and caches are granted wholesale. Roots that can contain a
/// denied path or name (the workspace, writable roots, `/etc`, user read
/// grants) are split: safe subtrees are granted wholesale, files are granted
/// individually, and denied entries receive no read rule.
#[must_use]
pub fn linux_read_rules(policy: &SandboxPolicy) -> Vec<ReadRule> {
    let read = ReadPolicy::from_policy(policy);
    if !read.is_protected() {
        return vec![ReadRule::Whole(PathBuf::from("/"))];
    }
    let allowed = unix_allowed_read_roots(policy);
    let trusted = unix_default_read_roots();
    let mut scanned: Vec<PathBuf> = Vec::new();
    let mut push_scanned = |path: &Path| {
        if path.exists() {
            let path = normalize_read_path(path);
            if !scanned.contains(&path) {
                scanned.push(path);
            }
        }
    };
    push_scanned(&policy.workspace);
    for root in &policy.writable_roots {
        push_scanned(root);
    }
    expand_scanned_roots(&allowed, &read, &mut scanned);
    for root in &policy.readable_roots {
        if !root.exists() {
            continue;
        }
        let root = normalize_read_path(root);
        if scanned.contains(&root) {
            continue;
        }
        if scanned.iter().any(|entry| root.starts_with(entry)) {
            // An explicit read grant inside an already-split root (for example
            // `/tmp` with a workspace beneath it) must be split too, otherwise
            // a `Whole(root)` rule would bypass the parent's denied entries.
            scanned.push(root);
            continue;
        }
        if trusted
            .iter()
            .any(|entry| root == *entry || root.starts_with(entry))
        {
            // The grant sits inside a trusted root that is already granted
            // wholesale (for example PATH entries under `/usr` added for the
            // Windows AppContainer). Scanning it would split that whole system
            // root into per-file rules: `/usr` alone then takes tens of
            // seconds and blows the MCP startup budget on Linux. It adds no
            // read access here, so leave the trusted root whole.
            continue;
        }
        scanned.push(root);
    }
    expand_scanned_roots(&allowed, &read, &mut scanned);
    let mut rules = Vec::new();
    for root in &allowed {
        if scanned.contains(root) {
            if root.is_file() {
                if !read.is_denied(root) {
                    rules.push(ReadRule::File(root.clone()));
                }
            } else {
                collect_read_rules(root, &read, &mut rules);
            }
        } else if !read.is_denied(root) {
            rules.push(ReadRule::Whole(root.clone()));
        }
    }
    rules.sort_by(|left, right| left.path().cmp(right.path()));
    rules.dedup();
    let wholes: Vec<PathBuf> = rules
        .iter()
        .filter_map(|rule| match rule {
            ReadRule::Whole(path) => Some(path.clone()),
            _ => None,
        })
        .collect();
    rules.retain(|rule| {
        let path = rule.path();
        match rule {
            ReadRule::Whole(_) => true,
            _ => !wholes
                .iter()
                .any(|whole| whole != path && path.starts_with(whole)),
        }
    });
    rules
}

/// Concrete secret paths beneath `roots` (directories and files) that a
/// read-restricting backend must deny. Used by the Windows AppContainer
/// helper; Unix backends use [`linux_read_rules`] / Seatbelt deny rules.
#[must_use]
pub fn denied_read_matches(policy: &SandboxPolicy, roots: &[PathBuf]) -> Vec<PathBuf> {
    let read = ReadPolicy::from_policy(policy);
    if !read.is_protected() {
        return Vec::new();
    }
    fn walk(dir: &Path, read: &ReadPolicy, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if read.is_denied(&path) || read.denies_name(&name) {
                out.push(path);
                continue;
            }
            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(_) => continue,
            };
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir()
                && !READ_SCAN_SKIP_DIRS
                    .iter()
                    .any(|skip| name.eq_ignore_ascii_case(skip))
            {
                walk(&path, read, out);
            }
        }
    }
    let mut matches = Vec::new();
    for root in roots {
        if !root.exists() || read.is_denied(root) {
            continue;
        }
        if root.is_file() {
            continue;
        }
        walk(root, &read, &mut matches);
    }
    matches.sort();
    matches.dedup();
    matches
}

/// Whether a path is covered by a read-rule list (helper for tests and
/// diagnostics; mirrors what the Landlock helper grants).
#[must_use]
pub fn read_rules_allow(rules: &[ReadRule], path: &Path) -> bool {
    rules.iter().any(|rule| rule.covers(path))
}

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("sandbox backend unavailable: {0}")]
    Unavailable(String),

    #[error("sandbox profile error: {0}")]
    Profile(String),

    #[error("sandbox I/O: {0}")]
    Io(String),
}

/// Error text shared by the policy check and the `__sandbox-exec` helper.
pub const WINDOWS_NETWORK_UNSUPPORTED: &str =
    "network access is not supported by the Windows AppContainer backend";

/// Rejects a policy a backend cannot enforce instead of silently weakening it.
///
/// The AppContainer backend builds its token without the `internetClient`
/// capability, so `--network allow` must fail closed. The check is compiled on
/// every host (not only under `cfg(windows)`) so the refusal is covered by the
/// normal test suite without a Windows runner.
pub fn ensure_network_supported(backend: &str, network: NetworkMode) -> Result<(), SandboxError> {
    if backend == "appcontainer" && network == NetworkMode::Allow {
        return Err(SandboxError::Profile(
            WINDOWS_NETWORK_UNSUPPORTED.to_owned(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfinedCommand {
    pub program: String,
    pub args: Vec<String>,
    pub enforcement: Enforcement,
    pub backend: String,
}

/// Harness home resolved by the CLI (`--home` / `$DSH_HOME` / `~/.dshr`).
///
/// The Windows sandbox helper receives it as `--home <dir>` so that its ACL
/// journal (`<home>/sandbox-acl`) is the same directory `dshr sandbox repair`
/// and `dshr doctor` inspect. Set once by the CLI process; the helper gets it
/// through argv, not through a mutated process environment.
static SANDBOX_HOME: std::sync::OnceLock<std::sync::Mutex<Option<PathBuf>>> =
    std::sync::OnceLock::new();

/// Record the harness home the CLI resolved for this process.
pub fn set_sandbox_home(home: impl Into<PathBuf>) {
    let slot = SANDBOX_HOME.get_or_init(|| std::sync::Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(home.into());
    }
}

/// The harness home recorded by [`set_sandbox_home`], if any.
#[must_use]
pub fn sandbox_home() -> Option<PathBuf> {
    SANDBOX_HOME
        .get()
        .and_then(|slot| slot.lock().ok().and_then(|guard| guard.clone()))
}

/// Append the helper's `--home <dir>` argument. Without a recorded home the
/// helper keeps its own `$DSH_HOME` / `~/.dshr` fallback.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn push_state_home_args(argv: &mut Vec<String>, home: Option<&Path>) {
    if let Some(home) = home {
        argv.push("--home".to_owned());
        argv.push(home.display().to_string());
    }
}

/// Appends the policy's extra roots as helper arguments. Unknown flags make
/// the helper fail closed, so an older helper cannot silently ignore a grant.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn append_policy_roots(confined: &mut Vec<String>, policy: &SandboxPolicy) {
    confined.push("--read-scope".to_owned());
    confined.push(
        match policy.read_scope {
            ReadScope::Protected => "protected",
            ReadScope::Unrestricted => "unrestricted",
        }
        .to_owned(),
    );
    for root in &policy.writable_roots {
        confined.push("--writable".to_owned());
        confined.push(root.display().to_string());
    }
    for root in &policy.readable_roots {
        confined.push("--readable".to_owned());
        confined.push(root.display().to_string());
    }
    for path in &policy.denied_read_paths {
        confined.push("--deny-read".to_owned());
        confined.push(path.display().to_string());
    }
    for name in &policy.denied_read_names {
        confined.push("--deny-name".to_owned());
        confined.push(name.clone());
    }
}

pub trait SandboxBackend: Send + Sync {
    fn name(&self) -> &str;

    fn available(&self) -> bool;

    /// Whether the backend can grant `--network allow` instead of refusing it.
    fn network_allow_supported(&self) -> bool {
        true
    }

    fn confine(
        &self,
        policy: &SandboxPolicy,
        program: &str,
        args: &[String],
    ) -> Result<ConfinedCommand, SandboxError>;
}

pub struct Sandbox {
    backend: Arc<dyn SandboxBackend>,
    policy: SandboxPolicy,
}

impl Sandbox {
    /// The backend selected for this host. Exposed for diagnostics and for
    /// callers that resolve a policy before spawning (MCP/Cordis).
    #[must_use]
    pub fn platform_backend() -> Arc<dyn SandboxBackend> {
        default_backend()
    }

    #[must_use]
    pub fn platform(policy: SandboxPolicy) -> Self {
        Self {
            backend: default_backend(),
            policy,
        }
    }

    /// Same backend with a derived policy (for example a per-shell scratch
    /// directory that must stay readable/writable inside the confinement).
    #[must_use]
    pub fn with_policy(&self, policy: SandboxPolicy) -> Self {
        Self {
            backend: Arc::clone(&self.backend),
            policy,
        }
    }

    /// Platform sandbox with an explicit helper binary path. Integration tests
    /// of other crates run in their own test harness, where `current_exe()` is
    /// not the dshr CLI that implements `__sandbox-exec`; they pass the built
    /// CLI wrapper here.
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[must_use]
    pub fn with_wrapper(policy: SandboxPolicy, wrapper: impl Into<PathBuf>) -> Self {
        let wrapper = wrapper.into();
        #[cfg(target_os = "windows")]
        {
            Self {
                backend: Arc::new(WindowsBackend { wrapper }),
                policy,
            }
        }
        #[cfg(target_os = "linux")]
        {
            Self {
                backend: Arc::new(LinuxBackend { wrapper }),
                policy,
            }
        }
    }

    #[must_use]
    pub fn with_backend(policy: SandboxPolicy, backend: Arc<dyn SandboxBackend>) -> Self {
        Self { backend, policy }
    }

    #[must_use]
    pub fn policy(&self) -> &SandboxPolicy {
        &self.policy
    }

    #[must_use]
    pub fn backend_name(&self) -> &str {
        self.backend.name()
    }

    /// Whether the platform backend can apply confinement right now.
    ///
    /// This is the same check `confine` performs before building an argv, so a
    /// diagnostic that reports `false` matches the fail-closed behaviour.
    #[must_use]
    pub fn backend_available(&self) -> bool {
        self.backend.available()
    }

    /// Whether `--network allow` is enforceable by this backend.
    ///
    /// `false` means the policy is refused fail-closed before a command runs
    /// (Windows AppContainer) and `dshr doctor` says so.
    #[must_use]
    pub fn network_allow_supported(&self) -> bool {
        self.backend.network_allow_supported()
    }

    pub fn confine(&self, program: &str, args: &[String]) -> Result<ConfinedCommand, SandboxError> {
        if self.policy.mode == SandboxMode::DangerFull {
            return Ok(ConfinedCommand {
                program: program.to_owned(),
                args: args.to_vec(),
                enforcement: Enforcement::Full,
                backend: "none".to_owned(),
            });
        }
        if !self.backend.available() {
            return Err(SandboxError::Unavailable(format!(
                "{} is not available on this host",
                self.backend.name()
            )));
        }
        let command = self.backend.confine(&self.policy, program, args)?;
        tracing::debug!(
            backend = %command.backend,
            enforcement = ?command.enforcement,
            program = %program,
            "sandboxed command"
        );
        Ok(command)
    }
}

fn default_backend() -> Arc<dyn SandboxBackend> {
    #[cfg(target_os = "macos")]
    {
        Arc::new(SeatbeltBackend)
    }
    #[cfg(target_os = "linux")]
    {
        Arc::new(LinuxBackend {
            wrapper: std::env::current_exe().unwrap_or_default(),
        })
    }
    #[cfg(target_os = "windows")]
    {
        Arc::new(WindowsBackend {
            wrapper: std::env::current_exe().unwrap_or_default(),
        })
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Arc::new(UnsupportedBackend)
    }
}

pub struct UnsupportedBackend;

impl SandboxBackend for UnsupportedBackend {
    fn name(&self) -> &str {
        "unsupported"
    }

    fn available(&self) -> bool {
        false
    }

    fn network_allow_supported(&self) -> bool {
        false
    }

    fn confine(
        &self,
        _policy: &SandboxPolicy,
        _program: &str,
        _args: &[String],
    ) -> Result<ConfinedCommand, SandboxError> {
        Err(SandboxError::Unavailable(
            "no sandbox backend for this platform".into(),
        ))
    }
}

#[cfg(target_os = "windows")]
pub struct WindowsBackend {
    wrapper: PathBuf,
}

#[cfg(target_os = "windows")]
impl SandboxBackend for WindowsBackend {
    fn name(&self) -> &str {
        "appcontainer"
    }

    fn available(&self) -> bool {
        // AppContainer is the Windows sandbox by default. Hosts where the
        // helper cannot create a profile fail closed at spawn time.
        self.wrapper.is_file()
    }

    fn network_allow_supported(&self) -> bool {
        false
    }

    fn confine(
        &self,
        policy: &SandboxPolicy,
        program: &str,
        args: &[String],
    ) -> Result<ConfinedCommand, SandboxError> {
        ensure_network_supported(self.name(), policy.network)?;
        let mode = match policy.mode {
            SandboxMode::ReadOnly => "read-only",
            SandboxMode::WorkspaceWrite => "workspace-write",
            SandboxMode::DangerFull => "danger-full-access",
        };
        let network = match policy.network {
            NetworkMode::Deny => "deny",
            NetworkMode::Allow => "allow",
        };
        let mut confined = vec![
            "__sandbox-exec".to_owned(),
            "--mode".to_owned(),
            mode.to_owned(),
            "--workspace".to_owned(),
            policy.workspace.display().to_string(),
            "--network".to_owned(),
            network.to_owned(),
        ];
        push_state_home_args(&mut confined, sandbox_home().as_deref());
        append_policy_roots(&mut confined, policy);
        confined.push("--".to_owned());
        confined.push(program.to_owned());
        confined.extend(args.iter().cloned());
        Ok(ConfinedCommand {
            program: self.wrapper.display().to_string(),
            args: confined,
            enforcement: Enforcement::Partial,
            backend: "appcontainer".to_owned(),
        })
    }
}

#[cfg(target_os = "linux")]
pub struct LinuxBackend {
    wrapper: PathBuf,
}

/// The Linux helper refuses to run without Landlock ABI v3 (TRUNCATE), so
/// report the backend unavailable on older kernels instead of letting every
/// confined command fail with exit 125.
///
/// Kept host-compiled (the kernel predicate is pure) so the old-kernel
/// fail-closed decision is unit-tested on every platform.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn landlock_v3_supported(release: &str, lsm: &str) -> bool {
    let mut parts = release.split('.');
    let major = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minor = parts.next().and_then(|part| part.parse::<u32>().ok());
    let Some((major, minor)) = major.zip(minor) else {
        return false;
    };
    let kernel = major > 6 || (major == 6 && minor >= 2);
    kernel && lsm.split(',').any(|name| name.trim() == "landlock")
}

/// Whether the running Linux kernel exposes Landlock ABI v3 or newer.
#[cfg(target_os = "linux")]
#[must_use]
pub fn landlock_v3_available() -> bool {
    let release = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    let lsm = std::fs::read_to_string("/sys/kernel/security/lsm").unwrap_or_default();
    landlock_v3_supported(&release, &lsm)
}

/// ABI v5 (Linux 6.10+) mediates device `ioctl` through `IOCTL_DEV`.
/// Kept host-compiled (pure predicate) so the mapping is unit-tested everywhere.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn landlock_v5_supported(release: &str, lsm: &str) -> bool {
    let mut parts = release.split('.');
    let major = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minor = parts.next().and_then(|part| part.parse::<u32>().ok());
    let Some((major, minor)) = major.zip(minor) else {
        return false;
    };
    let kernel = major > 6 || (major == 6 && minor >= 10);
    kernel && lsm.split(',').any(|name| name.trim() == "landlock")
}

/// Whether the running Linux kernel exposes Landlock ABI v5 or newer.
#[cfg(target_os = "linux")]
#[must_use]
pub fn landlock_v5_available() -> bool {
    let release = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    let lsm = std::fs::read_to_string("/sys/kernel/security/lsm").unwrap_or_default();
    landlock_v5_supported(&release, &lsm)
}

#[cfg(target_os = "linux")]
impl SandboxBackend for LinuxBackend {
    fn name(&self) -> &str {
        "landlock"
    }

    fn available(&self) -> bool {
        self.wrapper.is_file() && landlock_v3_available()
    }

    fn confine(
        &self,
        policy: &SandboxPolicy,
        program: &str,
        args: &[String],
    ) -> Result<ConfinedCommand, SandboxError> {
        let mode = match policy.mode {
            SandboxMode::ReadOnly => "read-only",
            SandboxMode::WorkspaceWrite => "workspace-write",
            SandboxMode::DangerFull => "danger-full-access",
        };
        let network = match policy.network {
            NetworkMode::Deny => "deny",
            NetworkMode::Allow => "allow",
        };
        let mut confined = vec![
            "__sandbox-exec".to_owned(),
            "--mode".to_owned(),
            mode.to_owned(),
            "--workspace".to_owned(),
            policy.workspace.display().to_string(),
            "--network".to_owned(),
            network.to_owned(),
        ];
        append_policy_roots(&mut confined, policy);
        confined.push("--".to_owned());
        confined.push(program.to_owned());
        confined.extend(args.iter().cloned());
        Ok(ConfinedCommand {
            program: self.wrapper.display().to_string(),
            args: confined,
            enforcement: Enforcement::Full,
            backend: "landlock".to_owned(),
        })
    }
}

#[cfg(target_os = "macos")]
pub struct SeatbeltBackend;

#[cfg(target_os = "macos")]
impl SandboxBackend for SeatbeltBackend {
    fn name(&self) -> &str {
        "seatbelt"
    }

    fn available(&self) -> bool {
        std::path::Path::new("/usr/bin/sandbox-exec").is_file()
    }

    fn confine(
        &self,
        policy: &SandboxPolicy,
        program: &str,
        args: &[String],
    ) -> Result<ConfinedCommand, SandboxError> {
        let profile = seatbelt_profile(policy)?;
        let mut confined = vec![
            "-p".to_owned(),
            profile,
            "--".to_owned(),
            program.to_owned(),
        ];
        confined.extend(args.iter().cloned());
        Ok(ConfinedCommand {
            program: "/usr/bin/sandbox-exec".to_owned(),
            args: confined,
            enforcement: Enforcement::Full,
            backend: "seatbelt".to_owned(),
        })
    }
}

#[cfg(target_os = "macos")]
fn seatbelt_profile(policy: &SandboxPolicy) -> Result<String, SandboxError> {
    let workspace = policy
        .workspace
        .canonicalize()
        .unwrap_or_else(|_| policy.workspace.clone());
    let workspace = escape(&workspace.display().to_string());
    // `$TMPDIR` is `/var/folders/...` but Seatbelt matches the resolved
    // `/private/var/...`, so the rule must use the canonical path (and no
    // trailing separator) or tools writing to temp are denied.
    let temp_dir = std::env::temp_dir();
    let temp_dir = temp_dir.canonicalize().unwrap_or(temp_dir);
    let temp = escape(temp_dir.to_string_lossy().trim_end_matches('/'));

    let mut profile = String::from(
        "(version 1)\n\
(deny default)\n\
(allow process*)\n\
(allow file-read*)\n\
(allow sysctl-read)\n\
(allow mach-lookup)\n\
(allow signal (target self))\n",
    );

    if policy.network == NetworkMode::Allow {
        profile.push_str("(allow network*)\n");
    }

    // Seatbelt evaluates the explicit deny rules after the broad read allow,
    // so known secrets stay unreadable without turning the whole profile into
    // a fragile allow-list of system paths.
    let read = ReadPolicy::from_policy(policy);
    if read.is_protected() {
        for path in &read.denied_paths {
            let resolved = path.canonicalize().unwrap_or_else(|_| path.clone());
            let resolved = resolved.display().to_string();
            let resolved = resolved.trim_end_matches('/');
            profile.push_str(&format!(
                "(deny file-read* (subpath \"{}\"))\n",
                escape(resolved)
            ));
        }
        for name in &read.denied_names {
            profile.push_str(&format!(
                "(deny file-read* (regex #\"/{}(/|$)\"))\n",
                escape_regex(name)
            ));
        }
    }

    match policy.mode {
        SandboxMode::ReadOnly => {
            profile.push_str(
                "(allow file-write-data (literal \"/dev/null\") (literal \"/dev/stdout\") (literal \"/dev/stderr\"))\n",
            );
        }
        SandboxMode::WorkspaceWrite => {
            let mut writable = vec![workspace.clone(), temp.clone()];
            for root in &policy.writable_roots {
                let resolved = root.canonicalize().unwrap_or_else(|_| root.clone());
                let resolved = escape(&resolved.display().to_string());
                if !writable.contains(&resolved) {
                    writable.push(resolved);
                }
            }
            let subpaths = writable
                .iter()
                .map(|root| format!("(subpath \"{root}\")"))
                .collect::<String>();
            profile.push_str(&format!(
                "(allow file-write* {subpaths} (literal \"/dev/null\") (literal \"/dev/stdout\") (literal \"/dev/stderr\"))\n"
            ));
        }
        SandboxMode::DangerFull => {}
    }

    Ok(profile)
}

#[cfg(target_os = "macos")]
fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(target_os = "macos")]
fn escape_regex(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        if matches!(
            character,
            '\\' | '.' | '+' | '*' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '^' | '$' | '|'
        ) {
            escaped.push('\\');
            escaped.push(character);
        } else if character == '"' {
            escaped.push_str("\\\"");
        } else {
            escaped.push(character);
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn danger_full_bypasses_backend() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sandbox = Sandbox::with_backend(
            SandboxPolicy {
                mode: SandboxMode::DangerFull,
                workspace: dir.path().to_path_buf(),
                network: NetworkMode::Allow,
                writable_roots: Vec::new(),
                readable_roots: Vec::new(),
                read_scope: ReadScope::Protected,
                denied_read_paths: Vec::new(),
                denied_read_names: Vec::new(),
            },
            Arc::new(UnsupportedBackend),
        );
        let command = sandbox
            .confine("sh", &["-c".into(), "true".into()])
            .expect("bypass");
        assert_eq!(command.program, "sh");
        assert_eq!(command.backend, "none");
    }

    #[test]
    fn confined_mode_fails_closed_without_backend() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sandbox = Sandbox::with_backend(
            SandboxPolicy::workspace_write(dir.path()),
            Arc::new(UnsupportedBackend),
        );
        let error = sandbox
            .confine("sh", &["-c".into(), "true".into()])
            .expect_err("unavailable");
        assert!(matches!(error, SandboxError::Unavailable(_)));
    }

    #[test]
    fn appcontainer_refuses_network_allow_on_every_host() {
        let error = ensure_network_supported("appcontainer", NetworkMode::Allow)
            .expect_err("--network allow must be refused for AppContainer");
        assert!(matches!(error, SandboxError::Profile(_)));
        assert!(
            error
                .to_string()
                .contains("network access is not supported"),
            "{error}"
        );
        assert!(ensure_network_supported("appcontainer", NetworkMode::Deny).is_ok());
        for backend in ["seatbelt", "landlock"] {
            assert!(
                ensure_network_supported(backend, NetworkMode::Allow).is_ok(),
                "{backend} supports --network allow"
            );
        }
        assert_eq!(NetworkMode::parse("allow"), Some(NetworkMode::Allow));
        assert_eq!(NetworkMode::parse("deny"), Some(NetworkMode::Deny));
        assert_eq!(NetworkMode::parse("other"), None);
    }

    #[test]
    fn landlock_v5_requires_linux_6_10_and_the_landlock_lsm() {
        for (release, lsm, expected) in [
            ("6.9.99", "landlock", false),
            ("6.10.0", "landlock", true),
            ("6.11.4", "lockdown,landlock,capability", true),
            ("7.0.0", "landlock", true),
            ("6.10.0", "apparmor", false),
            ("not-a-release", "landlock", false),
        ] {
            assert_eq!(
                landlock_v5_supported(release, lsm),
                expected,
                "{release} / {lsm}"
            );
        }
    }

    #[test]
    fn landlock_v3_requires_linux_6_2_and_the_landlock_lsm() {
        for (release, lsm) in [
            (
                "5.15.0-91-generic",
                "lockdown,capability,landlock,yama,apparmor",
            ),
            ("6.1.0", "landlock"),
            ("6.8.0-45-generic", "lockdown,capability,apparmor"),
            ("", "landlock"),
            ("malformed", "landlock"),
        ] {
            assert!(
                !landlock_v3_supported(release, lsm),
                "{release} / {lsm} must be refused fail-closed"
            );
        }
        for (release, lsm) in [
            ("6.2.0", "lockdown,capability,landlock,yama"),
            ("6.8.0-45-generic", "landlock"),
            ("6.10.0", "lockdown,landlock"),
        ] {
            assert!(
                landlock_v3_supported(release, lsm),
                "{release} / {lsm} supports Landlock ABI v3"
            );
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "requires a real Windows host with AppContainer"]
    fn appcontainer_wraps_command() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(dir.path()));
        let command = sandbox
            .confine("cmd", &["/C".into(), "echo ok".into()])
            .expect("confine");
        assert_eq!(command.backend, "appcontainer");
        assert_eq!(command.args[0], "__sandbox-exec");
        assert_eq!(command.enforcement, Enforcement::Partial);
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "requires a real Windows host with AppContainer"]
    fn appcontainer_rejects_network_allow() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut policy = SandboxPolicy::workspace_write(dir.path());
        policy.network = NetworkMode::Allow;
        let sandbox = Sandbox::platform(policy);
        let error = sandbox
            .confine("cmd", &["/C".into(), "echo ok".into()])
            .expect_err("network allow must fail closed");
        assert!(
            error
                .to_string()
                .contains("network access is not supported"),
            "{error}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn landlock_wraps_command() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(dir.path()));
        let command = sandbox
            .confine("sh", &["-c".into(), "true".into()])
            .expect("confine");
        assert_eq!(command.backend, "landlock");
        assert_eq!(command.args[0], "__sandbox-exec");
        assert_eq!(command.enforcement, Enforcement::Full);
    }

    #[test]
    fn helper_argv_carries_the_resolved_sandbox_home() {
        let mut argv = vec!["__sandbox-exec".to_owned()];
        push_state_home_args(&mut argv, Some(Path::new(r"C:\Users\me\dshr-home")));
        assert_eq!(
            argv,
            vec![
                "__sandbox-exec".to_owned(),
                "--home".to_owned(),
                r"C:\Users\me\dshr-home".to_owned()
            ]
        );
        // Without a recorded home the helper keeps its own fallback and the
        // argv stays exactly as before.
        let mut plain = vec!["__sandbox-exec".to_owned()];
        push_state_home_args(&mut plain, None);
        assert_eq!(plain, vec!["__sandbox-exec".to_owned()]);
    }

    #[test]
    fn sandbox_home_roundtrips_through_the_process_slot() {
        let home = std::env::temp_dir().join("dshr-sandbox-home-test");
        set_sandbox_home(home.clone());
        assert_eq!(sandbox_home(), Some(home));
    }

    #[test]
    fn protected_read_policy_denies_common_secret_names_and_home_secrets() {
        let policy = SandboxPolicy::workspace_write("/tmp/ws");
        let read = ReadPolicy::from_policy(&policy);
        assert!(read.is_protected());
        for path in [
            "/tmp/ws/.env",
            "/tmp/ws/credentials.json",
            "/tmp/ws/sub/.env.local",
            "/tmp/ws/id_rsa",
            "/tmp/ws/.ssh/id_rsa",
            "/tmp/ws/secrets.yaml",
        ] {
            assert!(read.is_denied(Path::new(path)), "{path} must be denied");
        }
        for path in [
            "/tmp/ws/main.rs",
            "/tmp/ws/README.md",
            "/tmp/ws/.env.example",
        ] {
            assert!(
                !read.is_denied(Path::new(path)),
                "{path} must stay readable"
            );
        }
        if let Some(home) = home_dir() {
            for secret in [
                ".ssh/id_rsa",
                ".aws/credentials",
                ".gnupg/secring.gpg",
                ".npmrc",
            ] {
                assert!(
                    read.is_denied(&home.join(secret)),
                    "~/{secret} must be denied"
                );
            }
        }
    }

    #[test]
    fn unrestricted_read_scope_is_an_explicit_opt_out() {
        let mut policy = SandboxPolicy::workspace_write("/tmp/ws");
        policy.read_scope = ReadScope::Unrestricted;
        let read = ReadPolicy::from_policy(&policy);
        assert!(!read.is_protected());
        assert!(!read.is_denied(Path::new("/tmp/ws/.env")));
        assert!(!read.denies_name("credentials.json"));
    }

    #[test]
    fn extra_denied_paths_and_names_are_merged() {
        let dir = tempfile::tempdir().expect("tempdir");
        let secret = dir.path().join("private");
        let policy = SandboxPolicy::workspace_write(dir.path()).with_read_policy(
            ReadScope::Protected,
            vec![secret.clone()],
            vec!["custom.secret".to_owned()],
        );
        let read = ReadPolicy::from_policy(&policy);
        assert!(read.is_denied(&secret.join("token")));
        assert!(read.is_denied(&dir.path().join("custom.secret")));
        assert!(read.is_denied(&dir.path().join(".env")));
        assert!(!read.is_denied(&dir.path().join("normal.txt")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_read_rules_exclude_secret_files_and_keep_legitimate_paths() {
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(workspace.join("sub")).expect("sub");
        std::fs::write(workspace.join(".env"), "SECRET=1\n").expect("env");
        std::fs::write(workspace.join("credentials.json"), "{}\n").expect("credentials");
        std::fs::write(workspace.join("ok.txt"), "ok\n").expect("ok");
        std::fs::write(workspace.join("sub/.env"), "SECRET=2\n").expect("sub env");
        std::fs::write(workspace.join("sub/keep.txt"), "keep\n").expect("keep");
        let policy = SandboxPolicy::workspace_write(&workspace);
        let rules = linux_read_rules(&policy);
        assert!(!read_rules_allow(&rules, &workspace.join(".env")));
        assert!(!read_rules_allow(
            &rules,
            &workspace.join("credentials.json")
        ));
        assert!(!read_rules_allow(&rules, &workspace.join("sub/.env")));
        assert!(read_rules_allow(&rules, &workspace.join("ok.txt")));
        assert!(read_rules_allow(&rules, &workspace.join("sub/keep.txt")));
        assert!(read_rules_allow(&rules, Path::new("/etc/hosts")));
        assert!(read_rules_allow(&rules, Path::new("/usr/bin/env")));
        if let Some(home) = home_dir() {
            assert!(!read_rules_allow(&rules, &home.join(".ssh/id_rsa")));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_read_rules_split_readable_root_under_system_tmp() {
        let dir = tempfile::tempdir_in("/tmp").expect("tempdir");
        let workspace = dir.path().join("ws");
        let readable = dir.path().join("granted");
        std::fs::create_dir_all(&workspace).expect("ws");
        std::fs::create_dir_all(&readable).expect("readable");
        std::fs::write(readable.join(".env"), "SECRET=1\n").expect("env");
        std::fs::write(readable.join("ok.txt"), "ok\n").expect("ok");
        let mut policy = SandboxPolicy::workspace_write(&workspace);
        policy.readable_roots.push(readable.clone());
        let rules = linux_read_rules(&policy);
        assert!(!read_rules_allow(&rules, &readable.join(".env")));
        assert!(read_rules_allow(&rules, &readable.join("ok.txt")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_read_rules_keep_trusted_roots_whole_for_redundant_grants() {
        // MCP setup grants every PATH entry as a readable root for the Windows
        // AppContainer. On Linux a redundant grant under `/usr` must not force
        // the whole trusted root to be split into per-file rules: doing so
        // recursively scans `/usr` (tens of seconds) and blows the MCP startup
        // timeout. The grant adds no access because `/usr` is already whole.
        let usr = normalize_read_path(Path::new("/usr"));
        let usr_bin = normalize_read_path(Path::new("/usr/bin"));
        assert!(usr_bin.exists(), "/usr/bin is expected on Unix");
        let mut policy = SandboxPolicy::workspace_write("/nonexistent/dshr-linux-read-rules-test");
        policy.readable_roots.push(usr_bin.clone());
        let rules = linux_read_rules(&policy);
        assert!(rules.contains(&ReadRule::Whole(usr.clone())), "{rules:?}");
        assert!(read_rules_allow(&rules, &usr_bin.join("env")));
        assert!(
            !rules
                .iter()
                .any(|rule| rule.path() == usr && !matches!(rule, ReadRule::Whole(_))),
            "trusted /usr must not be split: {rules:?}"
        );
    }

    #[test]
    fn unrestricted_linux_read_rules_grant_the_whole_disk() {
        let mut policy = SandboxPolicy::workspace_write("/tmp/ws");
        policy.read_scope = ReadScope::Unrestricted;
        assert_eq!(
            linux_read_rules(&policy),
            vec![ReadRule::Whole(PathBuf::from("/"))]
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn seatbelt_profile_mentions_workspace() {
        let dir = tempfile::tempdir().expect("tempdir");
        let profile =
            seatbelt_profile(&SandboxPolicy::workspace_write(dir.path())).expect("profile");
        assert!(profile.contains("(deny default)"), "{profile}");
        assert!(
            profile.contains(dir.path().to_str().expect("utf8")),
            "{profile}"
        );
        assert!(profile.contains("(allow file-read*)"), "{profile}");
    }

    /// The Cordis sidecar needs its `<home>/cordis` state directory and a
    /// plugin's write grants as writable roots, while a read-only policy must
    /// not gain any write grant.
    #[cfg(target_os = "macos")]
    #[test]
    fn seatbelt_profile_includes_extra_writable_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let extra = dir.path().join("extra");
        std::fs::create_dir_all(&extra).expect("extra");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("ws");
        let canonical = extra.canonicalize().expect("canonical");
        let profile = seatbelt_profile(
            &SandboxPolicy::workspace_write(&workspace).with_writable_root(&extra),
        )
        .expect("profile");
        assert!(
            profile.contains(&format!("(subpath \"{}\")", canonical.display())),
            "{profile}"
        );

        let read_only =
            seatbelt_profile(&SandboxPolicy::read_only(&workspace).with_writable_root(&extra))
                .expect("profile");
        assert!(
            !read_only.contains("(allow file-write*"),
            "read-only must not gain a write grant: {read_only}"
        );
    }

    /// The default (protected) read scope denies secret names inside the
    /// workspace, keeps genuine project files readable and allows an explicit
    /// unrestricted opt-out.
    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_protected_read_scope_denies_secrets() {
        if !sandbox_exec_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("ws");
        let secret = workspace.join(".env");
        std::fs::write(&secret, "DSHR_TEST_SECRET=1\n").expect("secret");
        let project = workspace.join("main.rs");
        std::fs::write(&project, "fn main() {}\n").expect("project");
        let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(&workspace));

        run(
            &sandbox,
            &format!(
                "cat '{}' > '{}'",
                project.display(),
                workspace.join("seen.txt").display()
            ),
        )
        .await
        .expect("project files stay readable");
        assert_eq!(
            std::fs::read_to_string(workspace.join("seen.txt")).expect("seen"),
            "fn main() {}\n"
        );

        let leaked = workspace.join("leaked.txt");
        run(
            &sandbox,
            &format!("cat '{}' > '{}'", secret.display(), leaked.display()),
        )
        .await
        .expect_err("protected read scope must deny workspace .env");
        assert!(
            !std::fs::read_to_string(&leaked)
                .unwrap_or_default()
                .contains("DSHR_TEST_SECRET"),
            "the denied secret was written to leaked.txt"
        );

        let mut unrestricted_policy = SandboxPolicy::workspace_write(&workspace);
        unrestricted_policy.read_scope = ReadScope::Unrestricted;
        let unrestricted = Sandbox::platform(unrestricted_policy);
        run(
            &unrestricted,
            &format!("cat '{}' > '{}'", secret.display(), leaked.display()),
        )
        .await
        .expect("an explicit unrestricted opt-out allows the secret");
        assert_eq!(
            std::fs::read_to_string(&leaked).expect("leaked"),
            "DSHR_TEST_SECRET=1\n"
        );
    }

    /// An extra denied directory is enforced through symlinks and the
    /// protected scope leaves system files readable.
    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_protected_read_scope_denies_extra_path_through_symlink() {
        if !sandbox_exec_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        let secrets = dir.path().join("secrets");
        std::fs::create_dir_all(&workspace).expect("ws");
        std::fs::create_dir_all(&secrets).expect("secrets");
        std::fs::write(secrets.join("token.txt"), "TOKEN=1\n").expect("token");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&secrets, workspace.join("link")).expect("symlink");
        let policy = SandboxPolicy::workspace_write(&workspace).with_read_policy(
            ReadScope::Protected,
            vec![secrets.clone()],
            Vec::new(),
        );
        let sandbox = Sandbox::platform(policy);
        let leaked = workspace.join("leaked.txt");
        run(
            &sandbox,
            &format!(
                "cat '{}' > '{}'",
                workspace.join("link/token.txt").display(),
                leaked.display()
            ),
        )
        .await
        .expect_err("a denied directory must stay denied through a symlink");
        assert!(
            !std::fs::read_to_string(&leaked)
                .unwrap_or_default()
                .contains("TOKEN=1"),
            "the denied secret was written through the symlink"
        );

        run(
            &sandbox,
            &format!(
                "cat /etc/hosts > '{}'",
                workspace.join("hosts.txt").display()
            ),
        )
        .await
        .expect("system files stay readable");
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_confines_writes() {
        // A nested agent sandbox cannot apply another seatbelt profile; the
        // check runs in CI and a normal terminal.
        let probe = std::process::Command::new("/usr/bin/sandbox-exec")
            .args(["-p", "(version 1)(allow default)", "/usr/bin/true"])
            .status();
        if !probe.is_ok_and(|status| status.success()) {
            if require_live() {
                panic!("DSHR_REQUIRE_LIVE=1 but nested sandbox-exec is unavailable");
            }
            eprintln!("skip: nested sandbox-exec is unavailable in this environment");
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("ws");
        let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(&workspace));

        let inside = workspace.join("inside.txt");
        run(&sandbox, &format!("printf ok > '{}'", inside.display()))
            .await
            .expect("inside allowed");

        // `workspace-write` also allows the system temp dir, so the escape
        // target must live outside both (a pristine `/tmp` on macOS).
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let outside = std::path::Path::new("/tmp")
            .join(format!("dshr-outside-{}-{unique}.txt", std::process::id()));
        let status = run(&sandbox, &format!("printf no > '{}'", outside.display())).await;
        let _ = std::fs::remove_file(&outside);
        assert!(status.is_err(), "outside write must fail");
        assert!(!outside.exists());
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_workspace_write_allows_temp_files() {
        if !sandbox_exec_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("ws");
        let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(&workspace));
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let target =
            std::env::temp_dir().join(format!("dshr-temp-{}-{unique}.txt", std::process::id()));
        let status = run(&sandbox, &format!("printf ok > '{}'", target.display())).await;
        let content = std::fs::read_to_string(&target).unwrap_or_default();
        let _ = std::fs::remove_file(&target);
        assert!(status.is_ok(), "temp write must be allowed: {status:?}");
        assert_eq!(content, "ok");
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_workspace_write_allows_extra_writable_root() {
        if !sandbox_exec_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("ws");
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let extra = std::path::Path::new("/tmp")
            .join(format!("dshr-extra-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&extra).expect("extra");
        let sandbox = Sandbox::platform(
            SandboxPolicy::workspace_write(&workspace).with_writable_root(&extra),
        );

        let allowed = extra.join("allowed.txt");
        run(&sandbox, &format!("printf ok > '{}'", allowed.display()))
            .await
            .expect("extra writable root must be allowed");
        assert_eq!(std::fs::read_to_string(&allowed).expect("allowed"), "ok");

        let outside = std::path::Path::new("/tmp").join(format!(
            "dshr-extra-outside-{}-{unique}.txt",
            std::process::id()
        ));
        let status = run(&sandbox, &format!("printf no > '{}'", outside.display())).await;
        assert!(
            status.is_err(),
            "a path outside the granted roots must fail"
        );
        assert!(!outside.exists());
        let _ = std::fs::remove_dir_all(&extra);
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_read_only_denies_workspace_write() {
        if !sandbox_exec_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(&workspace).expect("ws");
        let sandbox = Sandbox::platform(SandboxPolicy::read_only(&workspace));
        let inside = workspace.join("blocked.txt");
        let status = run(&sandbox, &format!("printf no > '{}'", inside.display())).await;
        assert!(status.is_err(), "read-only workspace write must fail");
        assert!(!inside.exists());
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn seatbelt_denies_symlink_escape() {
        if !sandbox_exec_available() {
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("ws");
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let outside = std::path::Path::new("/tmp")
            .join(format!("dshr-symlink-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&workspace).expect("ws");
        std::fs::create_dir_all(&outside).expect("outside");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, workspace.join("escape")).expect("symlink");
        let sandbox = Sandbox::platform(SandboxPolicy::workspace_write(&workspace));
        let target = workspace.join("escape").join("pwned.txt");
        let status = run(&sandbox, &format!("printf no > '{}'", target.display())).await;
        let escaped = outside.join("pwned.txt").exists();
        let _ = std::fs::remove_dir_all(&outside);
        assert!(status.is_err(), "symlink escape write must fail");
        assert!(!escaped);
    }

    #[cfg(target_os = "macos")]
    fn require_live() -> bool {
        std::env::var("DSHR_REQUIRE_LIVE").is_ok_and(|value| value == "1")
    }

    #[cfg(target_os = "macos")]
    fn sandbox_exec_available() -> bool {
        let available = std::process::Command::new("/usr/bin/sandbox-exec")
            .args(["-p", "(version 1)(allow default)", "/usr/bin/true"])
            .status()
            .is_ok_and(|status| status.success());
        if !available && require_live() {
            panic!("DSHR_REQUIRE_LIVE=1 but nested sandbox-exec is unavailable");
        }
        available
    }

    #[cfg(target_os = "macos")]
    async fn run(sandbox: &Sandbox, command: &str) -> Result<(), String> {
        let confined = sandbox
            .confine("sh", &["-c".to_owned(), command.to_owned()])
            .map_err(|error| error.to_string())?;
        let status = tokio::process::Command::new(&confined.program)
            .args(&confined.args)
            .status()
            .await
            .map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("exit {status}"))
        }
    }
}
