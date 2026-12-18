#![forbid(unsafe_code)]
//! Minimal npm support for Cordis plugins: registry client, semver resolver and
//! a content-addressed store.
//!
//! The resolver deliberately implements a small, predictable subset of npm:
//!
//! - registry v2 packuments (`Accept: application/vnd.npm.install-v1+json`)
//!   fetched from `DSHR_NPM_REGISTRY` (default `https://registry.npmjs.org`)
//!   and cached under `<home>/npm/registry`;
//! - semver ranges, exact versions and dist-tags;
//! - transitive `dependencies`; `optionalDependencies` are installed on a
//!   best-effort basis, `devDependencies` are ignored;
//! - non-registry specs: `file:`/`link:`/`portal:` local packages and
//!   tarballs, git repositories (`git+https:`, `git+ssh:`, `git+file:`,
//!   `github:`, …) including transitive git dependencies, the `workspace:`
//!   protocol inside a pnpm/npm workspace, and npm aliases;
//! - tarballs verified against the registry `integrity` (sha512, sha1 fallback)
//!   and unpacked once into a content-addressed store (`<home>/npm/cas`);
//! - no lifecycle scripts: nothing from a package runs during installation.
//!
//! Layout follows the npm model: packages live in `<target>/node_modules` when
//! the name is free and nest under their dependent when a different version is
//! already hoisted. `dshr-npm-lock.json` records exact versions, integrity and
//! the resolved source so an offline/repeat install can reuse it.

pub mod build_policy;
pub mod git;
mod install;
mod registry;
mod store;
pub mod workspace;

pub use git::GitSpec;
pub use install::{InstallOptions, InstallReport, InstalledPackage, Installer};
pub use registry::{Packument, Registry, VersionMeta};
pub use store::Store;

use dshr_core::{DshrError, Result};
use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One package request: a name plus a version range, exact version or dist-tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageSpec {
    pub name: String,
    /// Range, exact version or dist-tag; `None` means the `latest` tag.
    pub requirement: Option<String>,
    /// Actual registry package for an npm alias (`alias@npm:target@range` or a
    /// dependency `"alias": "npm:target@range"`); `None` means `name` itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Non-registry source; `None` means the registry package named by `name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SpecSource>,
}

/// Where a package comes from when it is not a registry package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SpecSource {
    /// `file:`, `link:`, `portal:` or a bare local path.
    Local {
        path: String,
        /// `link:`/`portal:` keep the pnpm link semantics; the installer still
        /// materialises the package (hard links) so the tree stays portable.
        #[serde(default)]
        link: bool,
        /// Original prefix (`file`, `link`, `portal`) or empty for a bare path.
        #[serde(default)]
        prefix: String,
    },
    /// Git repository (`git+https:`, `git+ssh:`, `git+file:`, `github:`, …).
    Git(GitSpec),
}

impl PackageSpec {
    pub fn new(name: impl Into<String>, requirement: Option<String>) -> Self {
        let (target, requirement) = split_alias_requirement(requirement);
        Self {
            name: name.into(),
            requirement: requirement.filter(|value| !value.trim().is_empty()),
            target,
            source: None,
        }
    }

    /// Builds a spec for one dependency entry: the key is the install folder
    /// name, the value is a registry range, alias, `file:`/`link:`/`portal:`,
    /// `workspace:`-independent git URL, or local path.
    pub fn for_dependency(name: &str, requirement: &str) -> Result<Self> {
        let requirement = requirement.trim();
        if let Some(source) = parse_source(requirement)? {
            return Ok(Self {
                name: name.to_owned(),
                requirement: None,
                target: None,
                source: Some(source),
            });
        }
        if requirement.contains("://") {
            return Err(DshrError::invalid_input(format!(
                "npm: '{requirement}' is not a supported dependency spec (only registry, workspace, file:/link:/portal: and git specs are installed by the built-in resolver)"
            )));
        }
        Ok(Self::new(name, Some(requirement.to_owned())))
    }

    /// Parses `name`, `name@range`, `@scope/name@range`, npm aliases, local
    /// `file:`/`link:`/`portal:`/path specs and git specs.
    pub fn parse(spec: &str) -> Result<Self> {
        let spec = spec.trim();
        if spec.is_empty() {
            return Err(DshrError::invalid_input("npm: empty package spec"));
        }
        if let Some(rest) = spec.strip_prefix("npm:") {
            let (target, requirement) = split_spec(rest.trim());
            if target.is_empty() || target.starts_with('/') || target.contains("://") {
                return Err(DshrError::invalid_input(format!(
                    "npm: cannot parse the alias target from '{spec}'"
                )));
            }
            return Ok(Self {
                name: target,
                requirement: requirement.filter(|value| !value.trim().is_empty()),
                target: None,
                source: None,
            });
        }
        if let Some(source) = parse_source(spec)? {
            return Ok(Self {
                name: String::new(),
                requirement: None,
                target: None,
                source: Some(source),
            });
        }
        if spec.starts_with("workspace:") {
            return Err(DshrError::invalid_input(format!(
                "npm: '{spec}' is a workspace protocol spec; it is only valid in a dependency of a workspace package"
            )));
        }
        if spec.contains("://") {
            return Err(DshrError::invalid_input(format!(
                "npm: '{spec}' is not a supported package spec (only registry, file:/link:/portal: and git specs are installed by the built-in resolver)"
            )));
        }
        let (name, requirement) = split_spec(spec);
        if name.is_empty() || name.starts_with('/') {
            return Err(DshrError::invalid_input(format!(
                "npm: cannot parse the package name from '{spec}'"
            )));
        }
        let (target, requirement) = split_alias_requirement(requirement);
        if let Some(target) = &target
            && (target.is_empty() || target.starts_with('/') || target.contains("://"))
        {
            return Err(DshrError::invalid_input(format!(
                "npm: cannot parse the alias target from '{spec}'"
            )));
        }
        Ok(Self {
            name,
            requirement: requirement.filter(|value| !value.trim().is_empty()),
            target,
            source: None,
        })
    }

    /// True when the spec names a local or git source instead of the registry.
    #[must_use]
    pub fn is_non_registry(&self) -> bool {
        self.source.is_some()
    }

    /// Rewrites a relative local source path against `base` so the spec can be
    /// stored in manifests and lock files.
    pub fn resolve_local_paths(&mut self, base: &Path) -> Result<()> {
        if let Some(SpecSource::Local { path, .. }) = &mut self.source
            && !Path::new(path.as_str()).is_absolute()
        {
            let joined = base.join(path.as_str());
            *path = normalize_path(&joined).to_string_lossy().replace('\\', "/");
        }
        Ok(())
    }

    #[must_use]
    pub fn requirement(&self) -> Requirement {
        if self.source.is_some() {
            return Requirement::Invalid(self.display());
        }
        match self.requirement.as_deref() {
            None => Requirement::Tag("latest".to_owned()),
            Some(value) => Requirement::parse(value),
        }
    }

    /// Actual registry package to fetch (`name` unless this is an alias).
    #[must_use]
    pub fn registry_name(&self) -> &str {
        self.target.as_deref().unwrap_or(&self.name)
    }

    /// Dependency expression that preserves an alias in the wrapper manifest.
    #[must_use]
    pub fn manifest_spec(&self) -> String {
        if self.source.is_some() {
            return self.display();
        }
        match &self.target {
            Some(target) => match &self.requirement {
                Some(requirement) => format!("npm:{target}@{requirement}"),
                None => format!("npm:{target}"),
            },
            None => self
                .requirement
                .clone()
                .unwrap_or_else(|| "latest".to_owned()),
        }
    }

    /// `name@range` form used in lock files and reports.
    #[must_use]
    pub fn display(&self) -> String {
        if let Some(source) = &self.source {
            return match source {
                SpecSource::Local { path, prefix, .. } => {
                    if prefix.is_empty() {
                        path.clone()
                    } else {
                        format!("{prefix}:{path}")
                    }
                }
                SpecSource::Git(git) => git.original.clone(),
            };
        }
        match (&self.target, &self.requirement) {
            (Some(target), Some(requirement)) => {
                format!("{}@npm:{target}@{requirement}", self.name)
            }
            (Some(target), None) => format!("{}@npm:{target}", self.name),
            (None, Some(requirement)) => format!("{}@{requirement}", self.name),
            (None, None) => self.name.clone(),
        }
    }
}

/// Parses a non-registry spec (`None` means it is a registry spec).
fn parse_source(spec: &str) -> Result<Option<SpecSource>> {
    for (prefix, link) in [("file:", false), ("link:", true), ("portal:", true)] {
        if let Some(path) = spec.strip_prefix(prefix) {
            let path = path.trim();
            if path.is_empty() {
                return Err(DshrError::invalid_input(format!(
                    "npm: '{spec}' has no local path"
                )));
            }
            return Ok(Some(SpecSource::Local {
                path: path.to_owned(),
                link,
                prefix: prefix.trim_end_matches(':').to_owned(),
            }));
        }
    }
    if spec.starts_with('.') || spec.starts_with('/') || looks_like_windows_path(spec) {
        return Ok(Some(SpecSource::Local {
            path: spec.to_owned(),
            link: false,
            prefix: String::new(),
        }));
    }
    if let Some(git) = git::try_parse_git(spec)? {
        return Ok(Some(SpecSource::Git(git)));
    }
    if git::is_git_spec(spec) {
        return Err(DshrError::invalid_input(format!(
            "npm: cannot parse the git spec '{spec}'"
        )));
    }
    Ok(None)
}

fn looks_like_windows_path(spec: &str) -> bool {
    let bytes = spec.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
}

/// Lexically normalises a path (removes `.` and `..` components).
fn normalize_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Separates an `npm:target@range` alias requirement from an ordinary range.
fn split_alias_requirement(requirement: Option<String>) -> (Option<String>, Option<String>) {
    let Some(requirement) = requirement else {
        return (None, None);
    };
    let trimmed = requirement.trim();
    let Some(rest) = trimmed.strip_prefix("npm:") else {
        return (None, Some(requirement));
    };
    let (target, range) = split_spec(rest.trim());
    (Some(target), range)
}

/// How to pick a version out of a packument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requirement {
    Tag(String),
    Range(VersionReq),
    /// A `||` union of ranges.
    Any(Vec<VersionReq>),
    /// A dependency spec the resolver cannot honour (`workspace:^`, `link:…`).
    Invalid(String),
}

impl Requirement {
    #[must_use]
    pub fn parse(value: &str) -> Self {
        let value = value.trim();
        if value.is_empty() {
            return Self::Tag("latest".to_owned());
        }
        if value.contains('|') {
            let alternatives: Vec<&str> = value
                .split('|')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect();
            let parsed: Option<Vec<VersionReq>> = alternatives
                .iter()
                .map(|part| VersionReq::parse(&normalise_range(part)).ok())
                .collect();
            return match parsed {
                Some(ranges) if !ranges.is_empty() => Self::Any(ranges),
                _ => Self::Invalid(value.to_owned()),
            };
        }
        // npm treats a bare version as exact; the semver crate would read
        // `0.0.1-rc.1` as a caret range and pick a newer release.
        if !value.starts_with(['=', '^', '~', '>', '<', '*'])
            && let Ok(version) = Version::parse(value)
            && let Ok(range) = VersionReq::parse(&format!("={version}"))
        {
            return Self::Range(range);
        }
        match VersionReq::parse(&normalise_range(value)) {
            Ok(range) => Self::Range(range),
            Err(_) if is_tag(value) => Self::Tag(value.to_owned()),
            Err(_) => Self::Invalid(value.to_owned()),
        }
    }

    /// Stable key for de-duplicating repeated requests.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Tag(tag) => format!("tag:{tag}"),
            Self::Range(range) => format!("range:{range}"),
            Self::Any(ranges) => {
                let parts: Vec<String> = ranges.iter().map(ToString::to_string).collect();
                format!("any:{}", parts.join("|"))
            }
            Self::Invalid(spec) => format!("invalid:{spec}"),
        }
    }

    #[must_use]
    pub fn matches(&self, version: &Version) -> bool {
        match self {
            Self::Tag(tag) => tag == &version.to_string(),
            Self::Range(range) => range.matches(version),
            Self::Any(ranges) => ranges.iter().any(|range| range.matches(version)),
            Self::Invalid(_) => false,
        }
    }
}

/// npm ranges tolerate spaces (`>= 1.2.3 < 2`, `1.2.3 - 2.0.0`); the semver
/// crate does not, so normalise them before parsing.
#[must_use]
pub fn normalise_range(value: &str) -> String {
    let collapsed = value.split_whitespace().collect::<Vec<_>>().join(" ");
    // Hyphen range: `a - b` means `>=a <=b`.
    if let Some((left, right)) = collapsed.split_once(" - ")
        && !left.contains(' ')
        && !right.contains(' ')
    {
        return format!(">={left}, <={right}");
    }
    let mut out = collapsed;
    for operator in [">=", "<=", ">", "<", "=", "^", "~"] {
        out = out.replace(&format!("{operator} "), operator);
    }
    let out = out.replace(" ,", ",").replace(", ", ",");
    // In npm a space between comparators means AND; the semver crate wants a
    // comma.
    out.split_whitespace().collect::<Vec<_>>().join(", ")
}

/// npm dist-tag names are a small alphanumeric subset.
fn is_tag(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Splits `name@version` while keeping scoped names intact.
pub(crate) fn split_spec(spec: &str) -> (String, Option<String>) {
    if let Some(rest) = spec.strip_prefix('@') {
        return match rest.find('/') {
            Some(slash) => {
                let name_end = slash + 1;
                let tail = &spec[name_end + 1..];
                match tail.find('@') {
                    Some(at) => (
                        spec[..name_end + 1 + at].to_owned(),
                        Some(tail[at + 1..].to_owned()),
                    ),
                    None => (spec.to_owned(), None),
                }
            }
            None => (spec.to_owned(), None),
        };
    }
    match spec.find('@') {
        Some(at) if at > 0 => (spec[..at].to_owned(), Some(spec[at + 1..].to_owned())),
        _ => (spec.to_owned(), None),
    }
}

/// Percent-encodes a package name for a registry URL (`@scope/name`).
#[must_use]
pub fn encode_name(name: &str) -> String {
    name.replace('/', "%2F")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_registry_specs() {
        let spec = PackageSpec::parse("lodash").expect("plain");
        assert_eq!(spec.name, "lodash");
        assert_eq!(spec.requirement, None);

        let spec = PackageSpec::parse("lodash@^4.17.0").expect("range");
        assert_eq!(spec.name, "lodash");
        assert_eq!(spec.requirement.as_deref(), Some("^4.17.0"));

        let spec = PackageSpec::parse("@scope/pkg").expect("scoped");
        assert_eq!(spec.name, "@scope/pkg");
        assert_eq!(spec.requirement, None);

        let spec = PackageSpec::parse("@scope/pkg@1.2.3").expect("scoped version");
        assert_eq!(spec.name, "@scope/pkg");
        assert_eq!(spec.requirement.as_deref(), Some("1.2.3"));

        let spec = PackageSpec::parse("dsh-plugin-market@latest").expect("tag");
        assert_eq!(spec.requirement.as_deref(), Some("latest"));
    }

    #[test]
    fn rejects_non_registry_specs() {
        for spec in [
            "workspace:*",
            "https://x/y.tgz",
            "git+https://user:pass@x/y.git",
            "git+http://x/y.git",
            "",
        ] {
            assert!(PackageSpec::parse(spec).is_err(), "{spec} must be rejected");
        }
    }

    #[test]
    fn parses_local_and_git_specs() {
        let spec = PackageSpec::parse("file:../plugin").expect("file");
        assert_eq!(spec.name, "");
        assert_eq!(spec.display(), "file:../plugin");
        assert!(spec.is_non_registry());
        match spec.source.expect("source") {
            SpecSource::Local { path, link, prefix } => {
                assert_eq!(path, "../plugin");
                assert!(!link);
                assert_eq!(prefix, "file");
            }
            other => panic!("unexpected: {other:?}"),
        }

        let spec = PackageSpec::parse("link:/abs/plugin").expect("link");
        assert_eq!(spec.display(), "link:/abs/plugin");
        match spec.source.expect("source") {
            SpecSource::Local { link, .. } => assert!(link),
            other => panic!("unexpected: {other:?}"),
        }

        let spec = PackageSpec::parse("git+https://github.com/user/repo.git#main").expect("git");
        assert_eq!(spec.display(), "git+https://github.com/user/repo.git#main");
        match spec.source.expect("source") {
            SpecSource::Git(git) => {
                assert_eq!(git.url, "https://github.com/user/repo.git");
                assert_eq!(git.reference.as_deref(), Some("main"));
            }
            other => panic!("unexpected: {other:?}"),
        }

        let spec = PackageSpec::for_dependency("local", "file:../local").expect("dependency");
        assert_eq!(spec.name, "local");
        assert!(spec.is_non_registry());
        let spec = PackageSpec::for_dependency("dep", "^1.2.0").expect("registry dependency");
        assert_eq!(spec.name, "dep");
        assert_eq!(spec.requirement.as_deref(), Some("^1.2.0"));
        assert!(!spec.is_non_registry());
    }

    #[test]
    fn requirement_matches_ranges_and_tags() {
        let range = Requirement::parse("^1.2.0");
        assert!(range.matches(&Version::parse("1.9.9").expect("v")));
        assert!(!range.matches(&Version::parse("2.0.0").expect("v")));
        let tag = Requirement::parse("next");
        assert_eq!(tag, Requirement::Tag("next".to_owned()));
        assert!(
            !tag.matches(&Version::parse("1.2.3").expect("v")),
            "a dist-tag never matches a bare version"
        );
        assert_eq!(
            Requirement::parse(""),
            Requirement::Tag("latest".to_owned())
        );
    }

    #[test]
    fn normalises_npm_range_syntax() {
        let spaced = Requirement::parse(">= 2.1.2 < 3.0.0");
        assert!(
            spaced.matches(&Version::parse("2.5.0").expect("v")),
            "{spaced:?}"
        );
        assert!(!spaced.matches(&Version::parse("3.0.0").expect("v")));

        let hyphen = Requirement::parse("1.2.3 - 2.0.0");
        assert!(
            hyphen.matches(&Version::parse("1.9.9").expect("v")),
            "{hyphen:?}"
        );
        assert!(!hyphen.matches(&Version::parse("2.0.1").expect("v")));

        let union = Requirement::parse("^1.0.0 || ^3.0.0");
        assert!(
            union.matches(&Version::parse("3.2.1").expect("v")),
            "{union:?}"
        );
        assert!(!union.matches(&Version::parse("2.0.0").expect("v")));
    }

    #[test]
    fn bare_versions_are_exact() {
        let exact = Requirement::parse("0.0.1-rc.1");
        assert!(
            exact.matches(&Version::parse("0.0.1-rc.1").expect("v")),
            "{exact:?}"
        );
        assert!(
            !exact.matches(&Version::parse("0.0.1-rc.5").expect("v")),
            "a bare version must not drift to a newer prerelease"
        );
        let caret = Requirement::parse("^0.0.1-rc.1");
        assert!(caret.matches(&Version::parse("0.0.1-rc.5").expect("v")));
    }

    #[test]
    fn marks_uninstallable_specs_as_invalid() {
        for spec in ["workspace:^", "link:../vendor/x", "npm:other@1"] {
            assert!(
                matches!(Requirement::parse(spec), Requirement::Invalid(_)),
                "{spec} must be invalid"
            );
        }
        assert!(matches!(Requirement::parse("latest"), Requirement::Tag(_)));
    }

    #[test]
    fn encodes_scoped_names() {
        assert_eq!(encode_name("@scope/pkg"), "@scope%2Fpkg");
        assert_eq!(encode_name("plain"), "plain");
    }
}
