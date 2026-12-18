//! Workspace discovery for the `workspace:` protocol.
//!
//! A local package installed with `file:`/`link:` (or a git checkout) may
//! declare `"dep": "workspace:*"`/`workspace:^`/`workspace:^1.2.0`. pnpm
//! resolves those against the monorepo's workspace packages; published
//! registry packages have no workspace, which is why the registry resolver
//! rewrites them to registry metadata. This module finds the nearest
//! `pnpm-workspace.yaml` (or `package.json#workspaces`) and maps package names
//! to their directories.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use semver::Version;

/// One workspace package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspacePackage {
    pub dir: PathBuf,
    pub version: Version,
}

/// A discovered workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub root: PathBuf,
    pub packages: BTreeMap<String, WorkspacePackage>,
}

/// Per-install memo of workspace lookups.
#[derive(Debug, Default)]
pub struct WorkspaceCache {
    cache: BTreeMap<PathBuf, Option<Workspace>>,
}

impl WorkspaceCache {
    #[must_use]
    pub fn lookup(&mut self, package_dir: &Path) -> Option<&Workspace> {
        let key = package_dir.to_path_buf();
        if !self.cache.contains_key(&key) {
            let found = find_workspace(package_dir);
            self.cache.insert(key.clone(), found);
        }
        self.cache.get(&key).and_then(Option::as_ref)
    }
}

/// Finds the nearest workspace containing `start` and indexes its packages.
#[must_use]
pub fn find_workspace(start: &Path) -> Option<Workspace> {
    let mut current = Some(start);
    while let Some(directory) = current {
        if let Some(patterns) = workspace_patterns(directory) {
            let packages = collect_packages(directory, &patterns);
            return Some(Workspace {
                root: directory.to_path_buf(),
                packages,
            });
        }
        current = directory.parent();
    }
    None
}

/// Reads `packages` from `pnpm-workspace.yaml` or `package.json#workspaces`.
fn workspace_patterns(directory: &Path) -> Option<Vec<String>> {
    let pnpm = directory.join("pnpm-workspace.yaml");
    if let Ok(text) = std::fs::read_to_string(&pnpm) {
        let patterns = parse_pnpm_workspace(&text);
        if !patterns.is_empty() {
            return Some(patterns);
        }
    }
    let manifest = directory.join("package.json");
    let text = std::fs::read_to_string(manifest).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let workspaces = value.get("workspaces")?;
    let array = match workspaces {
        serde_json::Value::Array(array) => array,
        serde_json::Value::Object(object) => object.get("packages")?.as_array()?,
        _ => return None,
    };
    let patterns: Vec<String> = array
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|pattern| !pattern.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    (!patterns.is_empty()).then_some(patterns)
}

/// Minimal `pnpm-workspace.yaml` reader: extracts the `packages:` list items.
fn parse_pnpm_workspace(text: &str) -> Vec<String> {
    let mut patterns = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !line.starts_with([' ', '\t']) {
            inside = trimmed == "packages:";
            continue;
        }
        if !inside {
            continue;
        }
        let Some(item) = trimmed.strip_prefix('-') else {
            continue;
        };
        let item = item.trim().trim_matches(['"', '\'']).trim();
        if !item.is_empty() {
            patterns.push(item.to_owned());
        }
    }
    patterns
}

fn collect_packages(root: &Path, patterns: &[String]) -> BTreeMap<String, WorkspacePackage> {
    let positives: Vec<&str> = patterns
        .iter()
        .filter(|pattern| !pattern.starts_with('!'))
        .map(String::as_str)
        .collect();
    let negatives: Vec<&str> = patterns
        .iter()
        .filter_map(|pattern| pattern.strip_prefix('!'))
        .collect();
    let mut packages = BTreeMap::new();
    let mut budget = 20_000_usize;
    walk_workspace(root, root, 0, &mut budget, &mut |directory, relative| {
        if !matches_any(&positives, relative) || matches_any(&negatives, relative) {
            return;
        }
        let manifest = directory.join("package.json");
        let Ok(text) = std::fs::read_to_string(manifest) else {
            return;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return;
        };
        let Some(name) = value.get("name").and_then(serde_json::Value::as_str) else {
            return;
        };
        let version = value
            .get("version")
            .and_then(serde_json::Value::as_str)
            .and_then(|version| Version::parse(version).ok())
            .unwrap_or_else(|| Version::new(0, 0, 0));
        packages
            .entry(name.to_owned())
            .or_insert_with(|| WorkspacePackage {
                dir: directory.to_path_buf(),
                version,
            });
    });
    packages
}

fn walk_workspace(
    root: &Path,
    directory: &Path,
    depth: usize,
    budget: &mut usize,
    visit: &mut dyn FnMut(&Path, &str),
) {
    if depth > 8 || *budget == 0 {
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
        if !kind.is_dir() || kind.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == "node_modules" || name == ".git" || name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        visit(&path, &relative);
        walk_workspace(root, &path, depth + 1, budget, visit);
    }
}

fn matches_any(patterns: &[&str], relative: &str) -> bool {
    patterns
        .iter()
        .any(|pattern| glob_match(pattern.trim_matches('/'), relative))
}

/// Glob matcher for workspace patterns: `*` and `?` inside one path segment,
/// `**` across segments.
fn glob_match(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    let path: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    glob_segments(&pattern, &path)
}

fn glob_segments(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((head, rest)) => {
            if *head == "**" {
                (0..=path.len()).any(|skip| glob_segments(rest, &path[skip..]))
            } else {
                match path.split_first() {
                    Some((part, tail)) if segment_match(head, part) => glob_segments(rest, tail),
                    _ => false,
                }
            }
        }
    }
}

fn segment_match(pattern: &str, value: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let value: Vec<char> = value.chars().collect();
    segment_match_at(&pattern, &value)
}

fn segment_match_at(pattern: &[char], value: &[char]) -> bool {
    match pattern.split_first() {
        None => value.is_empty(),
        Some(('*', rest)) => (0..=value.len()).any(|skip| segment_match_at(rest, &value[skip..])),
        Some(('?', rest)) => !value.is_empty() && segment_match_at(rest, &value[1..]),
        Some((expected, rest)) => value
            .split_first()
            .is_some_and(|(first, tail)| first == expected && segment_match_at(rest, tail)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_workspace_globs() {
        assert!(glob_match("packages/*", "packages/a"));
        assert!(!glob_match("packages/*", "packages/a/b"));
        assert!(glob_match("packages/**", "packages/a/b"));
        assert!(glob_match("packages/**", "packages"));
        assert!(glob_match("apps/web-*", "apps/web-console"));
        assert!(!glob_match("apps/web-*", "apps/api"));
    }

    #[test]
    fn parses_pnpm_workspace_lists() {
        let patterns = parse_pnpm_workspace(
            "packages:\n  - 'packages/*'\n  - \"apps/**\"\n  - '!**/test/**'\ncatalog:\n  zod: ^3\n",
        );
        assert_eq!(patterns, vec!["packages/*", "apps/**", "!**/test/**"]);
    }

    #[test]
    fn discovers_workspace_packages() {
        let root = tempfile::tempdir().expect("root");
        std::fs::write(
            root.path().join("pnpm-workspace.yaml"),
            "packages:\n  - 'packages/*'\n",
        )
        .expect("workspace");
        for (dir, name, version) in [
            ("packages/core", "@scope/core", "1.2.0"),
            ("packages/app", "app", "0.1.0"),
            ("other/ignored", "ignored", "1.0.0"),
        ] {
            let package = root.path().join(dir);
            std::fs::create_dir_all(&package).expect("dir");
            std::fs::write(
                package.join("package.json"),
                serde_json::json!({"name": name, "version": version}).to_string(),
            )
            .expect("manifest");
        }
        let workspace = find_workspace(&root.path().join("packages/app")).expect("workspace");
        assert_eq!(workspace.root, root.path());
        assert_eq!(
            workspace
                .packages
                .get("@scope/core")
                .map(|package| package.version.to_string())
                .as_deref(),
            Some("1.2.0")
        );
        assert!(!workspace.packages.contains_key("ignored"));
    }
}
