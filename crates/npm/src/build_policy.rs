//! Profile build-script approval policy (`allowBuilds`).
//!
//! This is dshr's JSON equivalent of the DSH/pnpm `allowBuilds` map: package
//! names map to `true` (approved), `false` (denied) or the undecided sentinel
//! (`"set this to true or false"`). Only explicit approvals may run lifecycle
//! scripts; everything else stays at `npm_config_ignore_scripts=1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use dshr_core::{DshrError, Result};
use serde_json::{Map, Value, json};

/// Value pnpm uses for a build script that still needs a decision.
pub const UNDECIDED: &str = "set this to true or false";

/// One `allowBuilds` decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildDecision {
    Approved,
    Denied,
    Undecided,
}

/// Persisted build-script policy of one home (shared by its profiles).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildPolicy {
    pub allow_builds: BTreeMap<String, BuildDecision>,
}

impl BuildPolicy {
    /// Exact keys still waiting for the user's decision (wildcards excluded).
    #[must_use]
    pub fn pending(&self) -> Vec<String> {
        self.allow_builds
            .iter()
            .filter(|(name, decision)| {
                **decision == BuildDecision::Undecided && !name.contains(['*', '?'])
            })
            .map(|(name, _)| name.clone())
            .collect()
    }

    #[must_use]
    pub fn decision(&self, name: &str) -> Option<BuildDecision> {
        self.allow_builds.get(name).copied()
    }

    #[must_use]
    pub fn is_approved(&self, name: &str) -> bool {
        self.decision(name) == Some(BuildDecision::Approved)
    }
}

/// Location of the policy document (`<home>/cordis/build-policy.json`).
#[must_use]
pub fn policy_path(home: &Path) -> PathBuf {
    home.join("cordis").join("build-policy.json")
}

/// Reads the policy; a missing file means "nothing decided yet".
pub fn read(home: &Path) -> Result<BuildPolicy> {
    let path = policy_path(home);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(BuildPolicy::default());
        }
        Err(error) => {
            return Err(DshrError::config(format!(
                "build policy {}: {error}",
                path.display()
            )));
        }
    };
    parse(&text)
        .map_err(|error| DshrError::config(format!("build policy {}: {error}", path.display())))
}

fn parse(text: &str) -> std::result::Result<BuildPolicy, String> {
    let value: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "root must be an object".to_owned())?;
    let mut policy = BuildPolicy::default();
    let Some(builds) = object.get("allowBuilds") else {
        return Ok(policy);
    };
    let builds = builds
        .as_object()
        .ok_or_else(|| "allowBuilds must be an object".to_owned())?;
    for (name, value) in builds {
        let decision = match value {
            Value::Bool(true) => BuildDecision::Approved,
            Value::Bool(false) => BuildDecision::Denied,
            Value::String(text) if text == UNDECIDED => BuildDecision::Undecided,
            _ => {
                return Err(format!(
                    "allowBuilds['{name}'] must be true, false or \"{UNDECIDED}\""
                ));
            }
        };
        policy.allow_builds.insert(name.clone(), decision);
    }
    Ok(policy)
}

/// Persists a policy document atomically (`0600` on Unix).
pub fn save(home: &Path, policy: &BuildPolicy) -> Result<()> {
    let path = policy_path(home);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let builds: Map<String, Value> = policy
        .allow_builds
        .iter()
        .map(|(name, decision)| {
            let value = match decision {
                BuildDecision::Approved => json!(true),
                BuildDecision::Denied => json!(false),
                BuildDecision::Undecided => json!(UNDECIDED),
            };
            (name.clone(), value)
        })
        .collect();
    let document = json!({ "allowBuilds": builds });
    let encoded = serde_json::to_vec_pretty(&document)
        .map_err(|error| DshrError::config(format!("build policy: {error}")))?;
    let staging = path.with_extension("json.part");
    std::fs::write(&staging, encoded)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&staging, &path)?;
    Ok(())
}

/// Records script-bearing packages that have no decision yet.
pub fn record_pending(home: &Path, packages: &[String]) -> Result<Vec<String>> {
    let mut policy = read(home)?;
    let mut changed = false;
    for name in packages {
        if name.is_empty() || name.contains(['*', '?']) {
            continue;
        }
        if !policy.allow_builds.contains_key(name) {
            policy
                .allow_builds
                .insert(name.clone(), BuildDecision::Undecided);
            changed = true;
        }
    }
    if changed {
        save(home, &policy)?;
    }
    Ok(policy.pending())
}

/// Approves explicitly pending package names; stale names are rejected.
pub fn approve(home: &Path, packages: &[String]) -> Result<Vec<String>> {
    let mut policy = read(home)?;
    let pending = policy.pending();
    if let Some(stale) = packages.iter().find(|name| !pending.contains(name)) {
        return Err(DshrError::invalid_input(format!(
            "build approval is stale: '{stale}' is not pending"
        )));
    }
    for name in packages {
        policy
            .allow_builds
            .insert(name.clone(), BuildDecision::Approved);
    }
    save(home, &policy)?;
    Ok(policy.pending())
}

/// Marks package names as denied (never runs their scripts).
pub fn deny(home: &Path, packages: &[String]) -> Result<Vec<String>> {
    let mut policy = read(home)?;
    for name in packages {
        policy
            .allow_builds
            .insert(name.clone(), BuildDecision::Denied);
    }
    save(home, &policy)?;
    Ok(policy.pending())
}

/// Finds installed packages whose manifests declare install lifecycle scripts.
///
/// Walks `node_modules` (top-level, scoped and nested), follows real
/// directories only and stays inside a bounded entry budget.
#[must_use]
pub fn script_packages(node_modules: &Path) -> Vec<String> {
    script_package_paths(node_modules)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// Same scan as [`script_packages`], with each package directory for running
/// an explicitly approved script.
#[must_use]
pub fn script_package_paths(node_modules: &Path) -> Vec<(String, PathBuf)> {
    let mut packages = BTreeMap::new();
    let mut budget = 20_000_usize;
    walk_packages(node_modules, 0, &mut budget, &mut packages);
    packages.into_iter().collect()
}

fn walk_packages(
    directory: &Path,
    depth: usize,
    budget: &mut usize,
    packages: &mut BTreeMap<String, PathBuf>,
) {
    if depth > 12 || *budget == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if kind.is_symlink() {
            // `npm install file:`/`link:` creates a symlinked package directory;
            // inspect its manifest for scripts, but never recurse through the
            // link into an arbitrary tree.
            let path = entry.path();
            if path.is_dir() {
                record_package(&path, name.as_ref(), packages);
            }
            continue;
        }
        if !kind.is_dir() {
            continue;
        }
        if name == ".bin" || name == ".cache" {
            continue;
        }
        let path = entry.path();
        if name.starts_with('@') {
            walk_packages(&path, depth + 1, budget, packages);
            continue;
        }
        record_package(&path, name.as_ref(), packages);
        walk_packages(&path.join("node_modules"), depth + 1, budget, packages);
    }
}

fn record_package(path: &Path, fallback_name: &str, packages: &mut BTreeMap<String, PathBuf>) {
    let manifest = path.join("package.json");
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        return;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    if !has_install_scripts(&value) {
        return;
    }
    let package = value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(fallback_name)
        .to_owned();
    packages
        .entry(package)
        .or_insert_with(|| path.to_path_buf());
}

fn has_install_scripts(value: &Value) -> bool {
    value
        .get("scripts")
        .and_then(Value::as_object)
        .is_some_and(|scripts| {
            ["preinstall", "install", "postinstall"]
                .iter()
                .any(|key| scripts.get(*key).is_some_and(Value::is_string))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_pending_and_approved_decisions() {
        let home = tempfile::tempdir().expect("home");
        let pending = record_pending(
            home.path(),
            &["esbuild".to_owned(), "@scope/native".to_owned()],
        )
        .expect("record");
        assert_eq!(pending, vec!["@scope/native", "esbuild"]);
        let policy = read(home.path()).expect("read");
        assert_eq!(policy.decision("esbuild"), Some(BuildDecision::Undecided));
        assert!(!policy.is_approved("esbuild"));
        let pending = approve(home.path(), &["esbuild".to_owned()]).expect("approve");
        assert_eq!(pending, vec!["@scope/native"]);
        assert!(read(home.path()).expect("read").is_approved("esbuild"));
        let error = approve(home.path(), &["stale".to_owned()]).expect_err("stale");
        assert!(error.to_string().contains("stale"), "{error}");
        deny(home.path(), &["@scope/native".to_owned()]).expect("deny");
        assert_eq!(
            read(home.path()).expect("read").decision("@scope/native"),
            Some(BuildDecision::Denied)
        );
        assert!(PolicyFileMode::is_private(&policy_path(home.path())));
    }

    #[cfg(unix)]
    struct PolicyFileMode;

    #[cfg(unix)]
    impl PolicyFileMode {
        fn is_private(path: &Path) -> bool {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(path)
                .map(|meta| meta.permissions().mode() & 0o777 == 0o600)
                .unwrap_or(false)
        }
    }

    #[cfg(not(unix))]
    struct PolicyFileMode;

    #[cfg(not(unix))]
    impl PolicyFileMode {
        fn is_private(path: &Path) -> bool {
            path.is_file()
        }
    }

    #[test]
    fn finds_script_bearing_packages_and_ignores_others() {
        let root = tempfile::tempdir().expect("root");
        let node_modules = root.path().join("node_modules");
        for (package, body) in [
            (
                "native",
                r#"{"name":"native","scripts":{"postinstall":"node build.js"}}"#,
            ),
            (
                "plain",
                r#"{"name":"plain","scripts":{"test":"node test.js"}}"#,
            ),
            (
                "@scope/tool",
                r#"{"name":"@scope/tool","scripts":{"install":"node install.js"}}"#,
            ),
        ] {
            let dir = node_modules.join(package);
            std::fs::create_dir_all(&dir).expect("package dir");
            std::fs::write(dir.join("package.json"), body).expect("manifest");
        }
        let found = script_packages(&node_modules);
        assert_eq!(found, vec!["@scope/tool", "native"]);
    }
}
