//! Dependency resolution and materialisation of a `node_modules` tree.
//!
//! The resolver understands three package origins: registry packuments, local
//! directories/tarballs (`file:`/`link:`/`portal:` or a bare path) and git
//! repositories (`git+https:`, `git+ssh:`, `git+file:`, `github:`, …). Git and
//! local packages are ordinary nodes in the tree: their dependencies are
//! resolved recursively, including nested git repositories (a transitive git
//! dependency of a registry tarball is fetched with git instead of failing).
//!
//! Layout and store semantics are unchanged: packages live in
//! `<target>/node_modules`, conflicting versions nest, registry tarballs are
//! verified and unpacked once into the content-addressed store, and the lock
//! file records exact versions, integrity and the resolved source. A repeat
//! install reuses compatible lock entries, which is also what makes
//! `--offline` work without cached registry metadata.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Component, Path, PathBuf};

use dshr_core::{DshrError, Result};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::git::{GitCache, GitSpec};
use crate::registry::{Packument, Registry, VersionMeta};
use crate::store::Store;
use crate::workspace::WorkspaceCache;
use crate::{PackageSpec, Requirement, SpecSource};

/// Name of the generated lock file.
pub const LOCK_FILE: &str = "dshr-npm-lock.json";

/// Safety valve against peer-dependency cycles: a real tree stays far below it.
const MAX_PACKAGES: usize = 1500;
/// Nesting cap; deeper placement means a peer loop, not a real dependency.
const MAX_DEPTH: usize = 64;

/// Knobs for one install run.
#[derive(Debug, Clone, Default)]
pub struct InstallOptions {
    /// Install `optionalDependencies` when they resolve (best effort).
    pub include_optional: bool,
    /// Read metadata only from the cache; tarballs and git checkouts must
    /// already be in the store/cache.
    pub offline: bool,
}

/// One package placed in the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub name: String,
    pub version: String,
    /// Path relative to the install target, e.g. `node_modules/a`.
    pub path: String,
    pub resolved: String,
    pub integrity: String,
    pub dependencies: BTreeMap<String, String>,
}

/// One root spec resolved by the install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootInstall {
    /// The top-level spec as given (`a@^1`, `file:../x`, `git+…#commit`).
    pub spec: String,
    /// Install folder name (alias, dependency key or package name).
    pub name: String,
    pub version: String,
    pub path: String,
}

/// Result of an install run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub packages: Vec<InstalledPackage>,
    pub lock_path: PathBuf,
    /// Top-level specs mapped to the installed packages.
    pub roots: Vec<RootInstall>,
}

impl InstallReport {
    #[must_use]
    pub fn version_of(&self, name: &str) -> Option<&str> {
        self.packages
            .iter()
            .find(|package| package.name == name)
            .map(|package| package.version.as_str())
    }

    #[must_use]
    pub fn path_of(&self, name: &str) -> Option<&str> {
        self.packages
            .iter()
            .find(|package| package.name == name)
            .map(|package| package.path.as_str())
    }

    #[must_use]
    pub fn root(&self, spec: &str) -> Option<&RootInstall> {
        self.roots.iter().find(|root| root.spec == spec)
    }

    /// First root package; convenient for a single-spec CLI install.
    #[must_use]
    pub fn first_root(&self) -> Option<&RootInstall> {
        self.roots.first()
    }
}

/// Resolves and installs packages into a target directory.
#[derive(Debug, Clone)]
pub struct Installer {
    registry: Registry,
    store: Store,
    git: GitCache,
    offline: bool,
    client: reqwest::Client,
}

impl Installer {
    #[must_use]
    pub fn for_home(home: &Path) -> Self {
        Self {
            registry: Registry::for_home(home),
            store: Store::for_home(home),
            git: GitCache::for_home(home),
            offline: false,
            client: client(),
        }
    }

    /// Installer pointed at an explicit registry (tests, mirrors).
    #[must_use]
    pub fn with_registry(base: impl Into<String>, home: &Path) -> Self {
        Self {
            registry: Registry::new(base, home.join("npm").join("registry")),
            store: Store::for_home(home),
            git: GitCache::for_home(home),
            offline: false,
            client: client(),
        }
    }

    #[must_use]
    pub fn offline(mut self) -> Self {
        self.registry = self.registry.offline();
        self.offline = true;
        self
    }

    #[must_use]
    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    #[must_use]
    pub fn store(&self) -> &Store {
        &self.store
    }

    #[must_use]
    pub fn git_cache(&self) -> &GitCache {
        &self.git
    }

    /// Resolves the install folder name of `spec` and, for git specs, pins the
    /// resolved commit into `spec` so the following install reuses the cached
    /// checkout instead of fetching twice.
    ///
    /// Local directory/tarball specs and git specs get their name from the
    /// package manifest; a spec with an explicit `name` (a dependency key)
    /// keeps it.
    pub fn resolve_package_name(&self, spec: &mut PackageSpec, offline: bool) -> Result<String> {
        if !spec.name.is_empty() {
            return Ok(spec.name.clone());
        }
        match &mut spec.source {
            None => Err(DshrError::invalid_input(format!(
                "npm: cannot derive a package name from '{}'",
                spec.display()
            ))),
            Some(SpecSource::Local { path, .. }) => {
                let (_, manifest, _, _, _) = inspect_local(Path::new(path), &self.store, "")?;
                manifest.name.ok_or_else(|| {
                    DshrError::invalid_input(format!(
                        "npm: local package {} has no name in package.json",
                        path
                    ))
                })
            }
            Some(SpecSource::Git(git)) => {
                let (commit, checkout) = self.git.ensure(git, None, offline)?;
                let package_dir = git.package_dir(&checkout)?;
                let manifest = read_manifest(&package_dir)?;
                let name = manifest.name.ok_or_else(|| {
                    DshrError::invalid_input(format!(
                        "npm: git package {} has no name in package.json",
                        git.url
                    ))
                })?;
                let original = git_display(&git.url, &commit, git.subdir.as_deref());
                git.reference = Some(commit);
                git.semver = None;
                git.original = original;
                Ok(name)
            }
        }
    }

    /// Installs `specs` and their dependencies under `target/node_modules`.
    pub async fn install(
        &self,
        target: &Path,
        specs: &[PackageSpec],
        options: &InstallOptions,
    ) -> Result<InstallReport> {
        let offline = self.offline || options.offline;
        let options = InstallOptions {
            include_optional: options.include_optional,
            offline,
        };
        let resolvers = Resolvers {
            registry: &self.registry,
            store: &self.store,
            git: &self.git,
            client: &self.client,
        };
        let lock = LockIndex::load(target);
        let tree = build_tree(&resolvers, specs, &options, lock.as_ref()).await?;
        std::fs::create_dir_all(target)?;
        let node_modules = target.join("node_modules");
        if node_modules.exists() {
            std::fs::remove_dir_all(&node_modules)?;
        }
        std::fs::create_dir_all(&node_modules)?;

        let mut packages = Vec::new();
        for (slot, entries) in &tree.slots {
            for (name, index) in entries {
                let node = &tree.nodes[*index];
                let destination = target.join(slot).join(name);
                if let Some(parent) = destination.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let private = matches!(
                    node.source,
                    NodeSource::Local { .. } | NodeSource::Git { .. }
                );
                materialise(&node.dir, &destination, private)?;
                packages.push(InstalledPackage {
                    name: node.name.clone(),
                    version: node.version.to_string(),
                    path: posix(&slot.join(name)),
                    resolved: node.resolved.clone(),
                    integrity: node.integrity.clone(),
                    dependencies: node.dependencies.clone(),
                });
            }
        }
        packages.sort_by(|left, right| left.path.cmp(&right.path));

        let locked: BTreeMap<String, LockedPackage> = tree
            .nodes
            .iter()
            .map(|node| {
                (
                    format!("{}@{}", node.name, node.version),
                    LockedPackage {
                        resolved: node.resolved.clone(),
                        integrity: node.integrity.clone(),
                        path: node.path.clone(),
                        dependencies: node.dependencies.clone(),
                        optional_dependencies: node.optional_dependencies.clone(),
                        peer_dependencies: node.peer_dependencies.clone(),
                        source: Some(match &node.source {
                            NodeSource::Registry { registry_name } => LockSource::Registry {
                                name: registry_name.clone(),
                            },
                            NodeSource::Git { spec, commit } => LockSource::Git {
                                url: spec.url.clone(),
                                commit: commit.clone(),
                                reference: spec.reference.clone(),
                                semver: spec.semver.clone(),
                                subdir: spec.subdir.clone(),
                            },
                            NodeSource::Local {
                                path,
                                link,
                                tarball,
                            } => LockSource::Local {
                                path: posix(path),
                                link: *link,
                                tarball: *tarball,
                            },
                        }),
                    },
                )
            })
            .collect();
        let lock = LockFile {
            lockfile_version: 1,
            generated_by: "dshr-npm".to_owned(),
            roots: specs.iter().map(PackageSpec::display).collect(),
            packages: locked,
        };
        let lock_path = target.join(LOCK_FILE);
        let encoded = serde_json::to_vec_pretty(&lock)
            .map_err(|error| DshrError::config(format!("npm: lock file: {error}")))?;
        std::fs::write(&lock_path, encoded)?;

        let roots = tree
            .root_nodes
            .iter()
            .map(|(spec, index)| {
                let node = &tree.nodes[*index];
                RootInstall {
                    spec: spec.clone(),
                    name: node.name.clone(),
                    version: node.version.to_string(),
                    path: node.path.clone(),
                }
            })
            .collect();
        Ok(InstallReport {
            packages,
            lock_path,
            roots,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct LockFile {
    #[serde(rename = "lockfileVersion")]
    lockfile_version: u32,
    #[serde(rename = "generatedBy")]
    generated_by: String,
    #[serde(default)]
    roots: Vec<String>,
    #[serde(default)]
    packages: BTreeMap<String, LockedPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct LockedPackage {
    #[serde(default)]
    resolved: String,
    #[serde(default)]
    integrity: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    dependencies: BTreeMap<String, String>,
    #[serde(default, rename = "optionalDependencies")]
    optional_dependencies: BTreeMap<String, String>,
    #[serde(default, rename = "peerDependencies")]
    peer_dependencies: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<LockSource>,
}

/// Source of one locked package; absent in lock files written before t8.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum LockSource {
    Registry {
        name: String,
    },
    Git {
        url: String,
        commit: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reference: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        semver: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subdir: Option<String>,
    },
    Local {
        path: String,
        #[serde(default)]
        link: bool,
        #[serde(default)]
        tarball: bool,
    },
}

struct LockEntry {
    name: String,
    version: Version,
    package: LockedPackage,
}

/// The lock file of the install target, used to pin versions and to replay an
/// install from the local store/cache.
struct LockIndex {
    entries: Vec<LockEntry>,
}

impl LockIndex {
    fn load(target: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(target.join(LOCK_FILE)).ok()?;
        let lock: LockFile = serde_json::from_str(&text).ok()?;
        if lock.lockfile_version != 0 && lock.lockfile_version != 1 {
            return None;
        }
        let mut entries = Vec::new();
        for (key, package) in lock.packages {
            let (name, version) = crate::split_spec(&key);
            let Some(version) = version.and_then(|value| Version::parse(&value).ok()) else {
                continue;
            };
            entries.push(LockEntry {
                name,
                version,
                package,
            });
        }
        Some(Self { entries })
    }

    fn find_registry(
        &self,
        install_name: &str,
        registry_name: &str,
        requirement: &Requirement,
        offline: bool,
    ) -> Option<&LockEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.name == install_name)
            .filter(|entry| match &entry.package.source {
                Some(LockSource::Registry { name }) => name == registry_name,
                Some(_) => false,
                // Old lock files have no source: a registry entry was keyed by
                // its own name and resolved to an http(s) tarball.
                None => {
                    install_name == registry_name
                        && (entry.package.resolved.starts_with("http://")
                            || entry.package.resolved.starts_with("https://"))
                }
            })
            .filter(|entry| match requirement {
                Requirement::Range(_) | Requirement::Any(_) => requirement.matches(&entry.version),
                // A dist-tag can move; pinning it would hide updates. Only an
                // offline run, where the registry cannot be asked, trusts the
                // lock entry for a tag.
                Requirement::Tag(_) => offline,
                Requirement::Invalid(_) => false,
            })
            .max_by(|left, right| left.version.cmp(&right.version))
    }

    fn find_git(&self, install_name: Option<&str>, spec: &GitSpec) -> Option<&LockEntry> {
        self.entries
            .iter()
            .filter(|entry| install_name.is_none_or(|name| entry.name == name))
            .find(|entry| match &entry.package.source {
                Some(LockSource::Git {
                    url,
                    reference,
                    semver,
                    subdir,
                    ..
                }) => {
                    url == &spec.url
                        && subdir == &spec.subdir
                        && reference == &spec.reference
                        && semver == &spec.semver
                }
                _ => false,
            })
    }
}

#[derive(Debug, Clone)]
enum NodeSource {
    Registry {
        registry_name: String,
    },
    Git {
        spec: GitSpec,
        commit: String,
    },
    Local {
        path: PathBuf,
        link: bool,
        tarball: bool,
    },
}

struct Node {
    name: String,
    version: Version,
    resolved: String,
    integrity: String,
    dependencies: BTreeMap<String, String>,
    optional_dependencies: BTreeMap<String, String>,
    peer_dependencies: BTreeMap<String, String>,
    /// Source directory materialised into `node_modules`.
    dir: PathBuf,
    /// Directory relative local specs resolve against (`None` for registry
    /// tarballs and local tarballs, which have no directory of their own).
    local_base: Option<PathBuf>,
    path: String,
    /// Identity of the request that created the node (dedupe).
    source_key: String,
    source: NodeSource,
}

struct Tree {
    nodes: Vec<Node>,
    /// `node_modules` directories (relative to the target) and what they hold.
    slots: BTreeMap<PathBuf, BTreeMap<String, usize>>,
    /// Top-level spec display mapped to the node it resolved to.
    root_nodes: Vec<(String, usize)>,
}

#[derive(Debug, Clone)]
enum Source {
    Registry {
        registry_name: String,
        requirement: Requirement,
    },
    Local {
        path: PathBuf,
        link: bool,
    },
    Git(GitSpec),
}

impl Source {
    fn key(&self) -> String {
        match self {
            Self::Registry { registry_name, .. } => format!("registry:{registry_name}"),
            Self::Local { path, .. } => format!("local:{}", posix(path)),
            Self::Git(spec) => format!(
                "git:{}#{}#{}",
                spec.url,
                spec.ref_key(),
                spec.subdir.as_deref().unwrap_or("")
            ),
        }
    }
}

struct Request {
    from_dir: PathBuf,
    /// Install folder name; `None` means "derive from the package manifest"
    /// (top-level local/git specs).
    name: Option<String>,
    source: Source,
    optional: bool,
    /// Peer dependencies are host-level singletons: they are placed at the
    /// root and never nested.
    peer: bool,
    root: Option<String>,
}

struct Resolvers<'a> {
    registry: &'a Registry,
    store: &'a Store,
    git: &'a GitCache,
    client: &'a reqwest::Client,
}

struct Resolved {
    name: String,
    version: Version,
    resolved: String,
    integrity: String,
    dependencies: BTreeMap<String, String>,
    optional_dependencies: BTreeMap<String, String>,
    peer_dependencies: BTreeMap<String, String>,
    dir: PathBuf,
    local_base: Option<PathBuf>,
    source: NodeSource,
}

async fn build_tree(
    resolvers: &Resolvers<'_>,
    specs: &[PackageSpec],
    options: &InstallOptions,
    lock: Option<&LockIndex>,
) -> Result<Tree> {
    let mut tree = Tree {
        nodes: Vec::new(),
        slots: BTreeMap::new(),
        root_nodes: Vec::new(),
    };
    let mut packuments: BTreeMap<String, Packument> = BTreeMap::new();
    let mut peer_seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut workspace_cache = WorkspaceCache::default();
    let mut queue: VecDeque<Request> = VecDeque::new();
    for spec in specs {
        queue.push_back(root_request(spec)?);
    }

    while let Some(request) = queue.pop_front() {
        if tree.nodes.len() >= MAX_PACKAGES {
            return Err(DshrError::invalid_input(format!(
                "npm: dependency graph exceeds {MAX_PACKAGES} packages (peer-dependency cycle?)"
            )));
        }
        if request.from_dir.components().count() > MAX_DEPTH {
            return Err(DshrError::invalid_input(format!(
                "npm: {} nests deeper than {MAX_DEPTH} packages (peer-dependency cycle?)",
                request.name.as_deref().unwrap_or("package")
            )));
        }
        let candidates = candidate_slots(&request.from_dir);
        let source_key = request.source.key();
        if let Some(name) = &request.name
            && let Some(index) = visible(&tree, &candidates, name, &source_key, &request.source)
        {
            if let Some(root) = request.root {
                tree.root_nodes.push((root, index));
            }
            continue;
        }
        let resolved =
            match resolve_request(resolvers, &mut packuments, lock, &request, options).await {
                Ok(found) => found,
                Err(error) if request.optional => {
                    tracing::warn!(
                        name = %request.name.as_deref().unwrap_or("?"),
                        %error,
                        "npm: optional dependency skipped"
                    );
                    continue;
                }
                Err(error) => return Err(error),
            };
        let name = match &request.name {
            Some(name) => name.clone(),
            None => resolved.name.clone(),
        };
        if !valid_package_name(&name) {
            return Err(DshrError::invalid_input(format!(
                "npm: '{name}' is not a valid package name"
            )));
        }
        if request.name.is_none()
            && let Some(index) = visible(&tree, &candidates, &name, &source_key, &request.source)
        {
            if let Some(root) = request.root {
                tree.root_nodes.push((root, index));
            }
            continue;
        }
        let slot = if request.peer {
            let root = PathBuf::from("node_modules");
            if tree
                .slots
                .get(&root)
                .is_some_and(|entries| entries.contains_key(&name))
            {
                tracing::warn!(
                    name = %name,
                    "npm: peer dependency conflicts with the hoisted copy; skipped"
                );
                continue;
            }
            root
        } else {
            candidates
                .iter()
                .find(|slot| {
                    !tree
                        .slots
                        .get(*slot)
                        .is_some_and(|entries| entries.contains_key(&name))
                })
                .cloned()
                .unwrap_or_else(|| request.from_dir.join("node_modules"))
        };
        let node_path = slot.join(&name);
        let index = tree.nodes.len();
        tree.nodes.push(Node {
            name: name.clone(),
            version: resolved.version,
            resolved: resolved.resolved,
            integrity: resolved.integrity,
            dependencies: resolved.dependencies,
            optional_dependencies: resolved.optional_dependencies,
            peer_dependencies: resolved.peer_dependencies,
            dir: resolved.dir,
            local_base: resolved.local_base,
            path: posix(&node_path),
            source_key: source_key.clone(),
            source: resolved.source,
        });
        tree.slots
            .entry(slot.clone())
            .or_default()
            .insert(name.clone(), index);
        if let Some(root) = request.root {
            tree.root_nodes.push((root, index));
        }
        let from_dir = node_path;
        let local_base = tree.nodes[index].local_base.clone();
        let dependencies = tree.nodes[index].dependencies.clone();
        let optional_dependencies = tree.nodes[index].optional_dependencies.clone();
        let peer_dependencies = tree.nodes[index].peer_dependencies.clone();
        for (dep_name, requirement) in &dependencies {
            queue.push_back(child_request(
                dep_name,
                requirement,
                &from_dir,
                local_base.as_deref(),
                false,
                false,
                &mut workspace_cache,
            )?);
        }
        if options.include_optional {
            for (dep_name, requirement) in &optional_dependencies {
                queue.push_back(child_request(
                    dep_name,
                    requirement,
                    &from_dir,
                    local_base.as_deref(),
                    true,
                    false,
                    &mut workspace_cache,
                )?);
            }
        }
        // npm >= 7 installs peer dependencies as well; peers resolved from a
        // higher level are reused by `visible()`. They stay best effort even
        // when not marked optional in `peerDependenciesMeta`: DSH plugins pin
        // peers to host versions that may be unpublished, and the sidecar
        // provides those services itself.
        for (dep_name, requirement) in &peer_dependencies {
            let request = child_request(
                dep_name,
                requirement,
                Path::new(""),
                local_base.as_deref(),
                true,
                true,
                &mut workspace_cache,
            )?;
            if !peer_seen.insert((dep_name.clone(), request.source.key())) {
                continue;
            }
            queue.push_back(request);
        }
    }
    Ok(tree)
}

/// Builds the request for one top-level spec.
fn root_request(spec: &PackageSpec) -> Result<Request> {
    let source = match &spec.source {
        None => Source::Registry {
            registry_name: spec.registry_name().to_owned(),
            requirement: spec.requirement(),
        },
        Some(SpecSource::Local { path, link, .. }) => {
            let base = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let path = local_absolute(Path::new(path), &base);
            Source::Local { path, link: *link }
        }
        Some(SpecSource::Git(git)) => Source::Git(git.clone()),
    };
    let name = if spec.is_non_registry() && spec.name.is_empty() {
        None
    } else {
        Some(spec.name.clone())
    };
    Ok(Request {
        from_dir: PathBuf::new(),
        name,
        source,
        optional: false,
        peer: false,
        root: Some(spec.display()),
    })
}

/// Builds a request for one dependency entry of `node`.
fn child_request(
    dep_name: &str,
    raw_spec: &str,
    from_dir: &Path,
    local_base: Option<&Path>,
    optional: bool,
    peer: bool,
    workspace_cache: &mut WorkspaceCache,
) -> Result<Request> {
    if !valid_package_name(dep_name) {
        return Err(DshrError::invalid_input(format!(
            "npm: dependency name '{dep_name}' is not a valid package name"
        )));
    }
    let spec = raw_spec.trim();
    let make = |source: Source| Request {
        from_dir: from_dir.to_path_buf(),
        name: Some(dep_name.to_owned()),
        source,
        optional,
        peer,
        root: None,
    };
    if let Some(rest) = spec.strip_prefix("npm:") {
        let (target, requirement) = crate::split_spec(rest.trim());
        if target.is_empty() || target.starts_with('/') || target.contains("://") {
            return Err(DshrError::invalid_input(format!(
                "npm: cannot parse the alias target from '{spec}'"
            )));
        }
        return Ok(make(Source::Registry {
            registry_name: target,
            requirement: Requirement::parse(requirement.as_deref().unwrap_or("latest")),
        }));
    }
    if let Some(rest) = spec.strip_prefix("workspace:") {
        if let Some(base) = local_base
            && let Some(workspace) = workspace_cache.lookup(base)
            && let Some(package) = workspace.packages.get(dep_name)
        {
            let range = rest.trim();
            let accepted = match range {
                "" | "*" | "^" | "~" => true,
                other => match Requirement::parse(other) {
                    Requirement::Invalid(_) => {
                        return Err(DshrError::invalid_input(format!(
                            "npm: workspace spec '{spec}' for {dep_name} is not a range"
                        )));
                    }
                    requirement => requirement.matches(&package.version),
                },
            };
            if !accepted {
                return Err(DshrError::invalid_input(format!(
                    "npm: workspace package {dep_name}@{} does not satisfy '{spec}'",
                    package.version
                )));
            }
            return Ok(make(Source::Local {
                path: package.dir.clone(),
                link: true,
            }));
        }
        let range = rest.trim();
        let requirement = match range {
            "" | "*" | "^" | "~" => Requirement::Tag("latest".to_owned()),
            other => Requirement::parse(other),
        };
        let requirement = if matches!(requirement, Requirement::Invalid(_)) {
            tracing::warn!(
                name = dep_name,
                spec,
                "npm: workspace spec is not a range; installing the registry latest"
            );
            Requirement::Tag("latest".to_owned())
        } else {
            tracing::warn!(
                name = dep_name,
                spec,
                "npm: workspace spec rewritten for a registry install"
            );
            requirement
        };
        return Ok(make(Source::Registry {
            registry_name: dep_name.to_owned(),
            requirement,
        }));
    }
    let parsed = PackageSpec::for_dependency(dep_name, spec)?;
    let Some(source) = parsed.source else {
        return Ok(make(Source::Registry {
            registry_name: parsed.registry_name().to_owned(),
            requirement: parsed.requirement(),
        }));
    };
    match source {
        SpecSource::Git(git) => Ok(make(Source::Git(git))),
        SpecSource::Local { path, link, prefix } => match local_base {
            Some(base) => {
                let path = local_absolute(Path::new(&path), base);
                Ok(make(Source::Local { path, link }))
            }
            None if !prefix.is_empty() => {
                tracing::warn!(
                    name = dep_name,
                    spec,
                    "npm: local path dependency rewritten to the registry latest"
                );
                Ok(make(Source::Registry {
                    registry_name: dep_name.to_owned(),
                    requirement: Requirement::Tag("latest".to_owned()),
                }))
            }
            None => Err(DshrError::invalid_input(format!(
                "npm: published package dependency '{dep_name}' cannot use the local path '{spec}'"
            ))),
        },
    }
}

/// Makes a local spec path absolute and canonical when it exists.
fn local_absolute(path: &Path, base: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    std::fs::canonicalize(&joined).unwrap_or_else(|_| normalize_lexical(&joined))
}

fn normalize_lexical(path: &Path) -> PathBuf {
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

async fn resolve_request(
    resolvers: &Resolvers<'_>,
    packuments: &mut BTreeMap<String, Packument>,
    lock: Option<&LockIndex>,
    request: &Request,
    options: &InstallOptions,
) -> Result<Resolved> {
    match &request.source {
        Source::Registry {
            registry_name,
            requirement,
        } => {
            resolve_registry(
                resolvers,
                packuments,
                lock,
                request.name.as_deref(),
                registry_name,
                requirement,
                options,
            )
            .await
        }
        Source::Local { path, link } => {
            let name_hint = request.name.as_deref().unwrap_or("");
            let (dir, manifest, resolved, integrity, tarball) =
                inspect_local(path, resolvers.store, name_hint)?;
            let name = manifest.name.clone().ok_or_else(|| {
                DshrError::invalid_input(format!(
                    "npm: local package {} has no name in package.json",
                    path.display()
                ))
            })?;
            let version = manifest_version(&manifest);
            let local_base = (!tarball).then(|| dir.clone());
            Ok(Resolved {
                name,
                version,
                resolved,
                integrity,
                dependencies: manifest.dependencies,
                optional_dependencies: manifest.optional_dependencies,
                peer_dependencies: manifest.peer_dependencies,
                dir,
                local_base,
                source: NodeSource::Local {
                    path: path.clone(),
                    link: *link,
                    tarball,
                },
            })
        }
        Source::Git(spec) => {
            let locked_commit = lock
                .and_then(|index| index.find_git(request.name.as_deref(), spec))
                .and_then(|entry| match &entry.package.source {
                    Some(LockSource::Git { commit, .. }) => Some(commit.clone()),
                    _ => None,
                });
            let (commit, checkout) =
                resolvers
                    .git
                    .ensure(spec, locked_commit.as_deref(), options.offline)?;
            let package_dir = spec.package_dir(&checkout)?;
            let manifest = read_manifest(&package_dir)?;
            let name = manifest.name.clone().ok_or_else(|| {
                DshrError::invalid_input(format!(
                    "npm: git package {} has no name in package.json",
                    spec.url
                ))
            })?;
            let version = manifest_version(&manifest);
            let resolved = git_display(&spec.url, &commit, spec.subdir.as_deref());
            let integrity = format!("git:{commit}");
            Ok(Resolved {
                name,
                version,
                resolved,
                integrity,
                dependencies: manifest.dependencies,
                optional_dependencies: manifest.optional_dependencies,
                peer_dependencies: manifest.peer_dependencies,
                local_base: Some(package_dir.clone()),
                dir: package_dir,
                source: NodeSource::Git {
                    spec: spec.clone(),
                    commit,
                },
            })
        }
    }
}

async fn resolve_registry(
    resolvers: &Resolvers<'_>,
    packuments: &mut BTreeMap<String, Packument>,
    lock: Option<&LockIndex>,
    install_name: Option<&str>,
    registry_name: &str,
    requirement: &Requirement,
    options: &InstallOptions,
) -> Result<Resolved> {
    let install_name = install_name.unwrap_or(registry_name);
    if let Some(entry) = lock.and_then(|index| {
        index.find_registry(install_name, registry_name, requirement, options.offline)
    }) && let Ok(mut meta) = meta_from_lock(&entry.package)
    {
        meta.version = entry.version.clone();
        let dir = resolvers
            .store
            .ensure(resolvers.client, registry_name, &meta, options.offline)
            .await?;
        return Ok(Resolved {
            name: registry_name.to_owned(),
            version: meta.version.clone(),
            resolved: meta.tarball.clone(),
            integrity: integrity_from_meta(&meta),
            dependencies: meta.dependencies.clone(),
            optional_dependencies: meta.optional_dependencies.clone(),
            peer_dependencies: meta.peer_dependencies.clone(),
            dir,
            local_base: None,
            source: NodeSource::Registry {
                registry_name: registry_name.to_owned(),
            },
        });
    }
    if !packuments.contains_key(registry_name) {
        let packument = resolvers.registry.packument(registry_name).await?;
        packuments.insert(registry_name.to_owned(), packument);
    }
    let meta = packuments[registry_name].resolve(requirement)?;
    let dir = resolvers
        .store
        .ensure(resolvers.client, registry_name, meta, options.offline)
        .await?;
    Ok(Resolved {
        name: registry_name.to_owned(),
        version: meta.version.clone(),
        resolved: meta.tarball.clone(),
        integrity: integrity_from_meta(meta),
        dependencies: meta.dependencies.clone(),
        optional_dependencies: meta.optional_dependencies.clone(),
        peer_dependencies: meta.peer_dependencies.clone(),
        dir,
        local_base: None,
        source: NodeSource::Registry {
            registry_name: registry_name.to_owned(),
        },
    })
}

fn meta_from_lock(package: &LockedPackage) -> Result<VersionMeta> {
    let label = package.integrity.trim();
    if label.is_empty() || label == "unknown" {
        return Err(DshrError::invalid_input(
            "npm: lock entry has no integrity".to_owned(),
        ));
    }
    let (integrity, shasum) = if let Some(hex) = label.strip_prefix("sha1-") {
        (None, Some(hex.to_owned()))
    } else {
        (Some(label.to_owned()), None)
    };
    Ok(VersionMeta {
        version: Version::new(0, 0, 0),
        tarball: package.resolved.clone(),
        integrity,
        shasum,
        dependencies: package.dependencies.clone(),
        optional_dependencies: package.optional_dependencies.clone(),
        peer_dependencies: package.peer_dependencies.clone(),
        peer_optional: BTreeSet::new(),
    })
}

fn integrity_from_meta(meta: &VersionMeta) -> String {
    meta.integrity
        .clone()
        .or_else(|| meta.shasum.as_ref().map(|value| format!("sha1-{value}")))
        .unwrap_or_else(|| "unknown".to_owned())
}

fn git_display(url: &str, commit: &str, subdir: Option<&str>) -> String {
    match subdir {
        Some(subdir) => format!("git+{url}#{commit}::path:{subdir}"),
        None => format!("git+{url}#{commit}"),
    }
}

/// Directory and manifest of a local directory or tarball package.
fn inspect_local(
    path: &Path,
    store: &Store,
    name_hint: &str,
) -> Result<(PathBuf, Manifest, String, String, bool)> {
    let canonical = std::fs::canonicalize(path).map_err(|error| {
        DshrError::invalid_input(format!("npm: local package {}: {error}", path.display()))
    })?;
    let resolved = format!("file:{}", posix(&canonical));
    if canonical.is_file() {
        let label = if name_hint.is_empty() {
            canonical
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "tarball".to_owned())
        } else {
            name_hint.to_owned()
        };
        let (integrity, dir) = store.ensure_local_tarball(&canonical, &label)?;
        let manifest = read_manifest(&dir)?;
        return Ok((dir, manifest, resolved, integrity, true));
    }
    if canonical.is_dir() {
        let manifest = read_manifest(&canonical)?;
        return Ok((canonical, manifest, resolved, "local".to_owned(), false));
    }
    Err(DshrError::invalid_input(format!(
        "npm: local package {} is neither a directory nor a tarball",
        path.display()
    )))
}

#[derive(Debug, Default)]
struct Manifest {
    name: Option<String>,
    version: Option<String>,
    dependencies: BTreeMap<String, String>,
    optional_dependencies: BTreeMap<String, String>,
    peer_dependencies: BTreeMap<String, String>,
}

fn read_manifest(directory: &Path) -> Result<Manifest> {
    let path = directory.join("package.json");
    let text = std::fs::read_to_string(&path).map_err(|error| {
        DshrError::config(format!("npm: cannot read {}: {error}", path.display()))
    })?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|error| {
        DshrError::config(format!(
            "npm: {} is not valid JSON: {error}",
            path.display()
        ))
    })?;
    let object = value.as_object().ok_or_else(|| {
        DshrError::config(format!("npm: {} must be a JSON object", path.display()))
    })?;
    let map = |key: &str| -> BTreeMap<String, String> {
        object
            .get(key)
            .and_then(serde_json::Value::as_object)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter_map(|(name, requirement)| {
                        requirement
                            .as_str()
                            .map(|requirement| (name.clone(), requirement.to_owned()))
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(Manifest {
        name: object
            .get("name")
            .and_then(serde_json::Value::as_str)
            .map(ToOwned::to_owned),
        version: object
            .get("version")
            .and_then(serde_json::Value::as_str)
            .map(ToOwned::to_owned),
        dependencies: map("dependencies"),
        optional_dependencies: map("optionalDependencies"),
        peer_dependencies: map("peerDependencies"),
    })
}

fn manifest_version(manifest: &Manifest) -> Version {
    manifest
        .version
        .as_deref()
        .and_then(|version| Version::parse(version).ok())
        .unwrap_or_else(|| {
            if let Some(version) = &manifest.version {
                tracing::warn!(%version, "npm: package version is not semver; using 0.0.0");
            }
            Version::new(0, 0, 0)
        })
}

/// Package names are used as path components; reject anything that could
/// escape `node_modules` (including manifests of untrusted git/local packages).
fn valid_package_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 214 || name.trim() != name {
        return false;
    }
    if name.chars().any(|character| {
        character.is_control()
            || character.is_whitespace()
            || matches!(character, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
    }) {
        return false;
    }
    if let Some(rest) = name.strip_prefix('@') {
        let Some((scope, package)) = rest.split_once('/') else {
            return false;
        };
        !scope.is_empty()
            && !package.is_empty()
            && !package.contains('/')
            && scope != "."
            && scope != ".."
            && package != "."
            && package != ".."
            && !scope.starts_with('.')
            && !package.starts_with('.')
    } else {
        !name.contains('/') && name != "." && name != ".." && !name.starts_with('.')
    }
}

/// `node_modules` directories visible from `from_dir`, shallowest first.
fn candidate_slots(from_dir: &Path) -> Vec<PathBuf> {
    let mut slots = Vec::new();
    let mut dir = from_dir.to_path_buf();
    loop {
        if !dir.as_os_str().is_empty() {
            slots.push(dir.join("node_modules"));
        }
        match strip_package_dir(&dir) {
            Some(parent) => dir = parent,
            None => break,
        }
    }
    slots.push(PathBuf::from("node_modules"));
    slots.reverse();
    slots.dedup();
    slots
}

/// Drops a trailing `node_modules/<name>` pair.
fn strip_package_dir(dir: &Path) -> Option<PathBuf> {
    let mut components: Vec<Component<'_>> = dir.components().collect();
    if components.len() < 2 {
        return None;
    }
    let name = components.pop()?;
    let marker = components.pop()?;
    if marker.as_os_str() != "node_modules" || !matches!(name, Component::Normal(_)) {
        return None;
    }
    let mut out = PathBuf::new();
    for component in components {
        out.push(component.as_os_str());
    }
    Some(out)
}

fn visible(
    tree: &Tree,
    candidates: &[PathBuf],
    name: &str,
    source_key: &str,
    source: &Source,
) -> Option<usize> {
    for slot in candidates {
        if let Some(index) = tree.slots.get(slot).and_then(|entries| entries.get(name)) {
            let node = &tree.nodes[*index];
            if node.source_key != source_key {
                continue;
            }
            match source {
                Source::Registry { requirement, .. } => {
                    if requirement.matches(&node.version) {
                        return Some(*index);
                    }
                }
                _ => return Some(*index),
            }
        }
    }
    None
}

/// Populates `destination` from the store or a local/git checkout.
///
/// Packages are hard-linked instead of symlinked: Node resolves a symlinked
/// package to its real path, so imports from inside the package would walk up
/// the store directory and miss the `node_modules` tree (the problem pnpm
/// solves with per-package `node_modules` links). Directories are real
/// directories, regular files are hard links (one copy of the bytes), and links
/// inside a package are recreated as links after checking they stay inside the
/// package. A local/git checkout also skips its own `node_modules`/`.git`.
fn materialise(source: &Path, destination: &Path, skip_private: bool) -> Result<()> {
    materialise_tree(source, source, destination, skip_private)
}

fn materialise_tree(
    root: &Path,
    source: &Path,
    destination: &Path,
    skip_private: bool,
) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        if skip_private && (name == "node_modules" || name == ".git") {
            continue;
        }
        let from = entry.path();
        let to = destination.join(&name);
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            let link = std::fs::read_link(&from)?;
            let relative = from.strip_prefix(root).unwrap_or(&from);
            if !link_is_safe(relative, &link) {
                return Err(DshrError::invalid_input(format!(
                    "npm: link '{}' -> '{}' leaves the package",
                    relative.display(),
                    link.display()
                )));
            }
            create_symlink(&link, &to)?;
            continue;
        }
        if kind.is_dir() {
            materialise_tree(root, &from, &to, skip_private)?;
            continue;
        }
        if std::fs::hard_link(&from, &to).is_err() {
            // Different filesystem or an unsupported target: a copy is correct,
            // just less cheap.
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// A symlink inside a package must be relative and stay inside the package.
fn link_is_safe(relative: &Path, link: &Path) -> bool {
    if link.is_absolute() {
        return false;
    }
    let mut depth = relative
        .parent()
        .map(|parent| {
            parent
                .components()
                .filter(|component| matches!(component, Component::Normal(_)))
                .count() as i64
        })
        .unwrap_or(0);
    for component in link.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            Component::CurDir => {}
            _ => return false,
        }
    }
    true
}

#[cfg(unix)]
fn create_symlink(link: &Path, target: &Path) -> Result<()> {
    std::os::unix::fs::symlink(link, target)?;
    Ok(())
}

/// Copies the link's contents where symlinks are unavailable.
///
/// Lives outside the `cfg(not(unix))` block on purpose: a host build then
/// compiles and type-checks it, instead of leaving it for a Windows-only CI leg
/// to discover.
/// Reported and lock-file paths are always forward-slashed: npm lock files are
/// portable text, not native paths.
fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg_attr(unix, allow(dead_code))]
fn copy_instead_of_link(link: &Path, target: &Path) -> Result<()> {
    std::fs::copy(link, target).map_err(|error| {
        DshrError::config(format!(
            "npm: cannot recreate symlink {} -> {}: {error}",
            target.display(),
            link.display()
        ))
    })?;
    Ok(())
}

#[cfg(not(unix))]
fn create_symlink(link: &Path, target: &Path) -> Result<()> {
    copy_instead_of_link(link, target)
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("dshr/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_slots_are_ordered_shallow_first() {
        assert_eq!(
            candidate_slots(Path::new("")),
            vec![PathBuf::from("node_modules")]
        );
        assert_eq!(
            candidate_slots(Path::new("node_modules/a")),
            vec![
                PathBuf::from("node_modules"),
                PathBuf::from("node_modules/a/node_modules")
            ]
        );
        assert_eq!(
            candidate_slots(Path::new("node_modules/a/node_modules/b")),
            vec![
                PathBuf::from("node_modules"),
                PathBuf::from("node_modules/a/node_modules"),
                PathBuf::from("node_modules/a/node_modules/b/node_modules"),
            ]
        );
    }

    #[test]
    fn strips_package_directories() {
        assert_eq!(
            strip_package_dir(Path::new("node_modules/a")),
            Some(PathBuf::new())
        );
        assert_eq!(
            strip_package_dir(Path::new("node_modules/a/node_modules/b")),
            Some(PathBuf::from("node_modules/a"))
        );
        assert_eq!(strip_package_dir(Path::new("")), None);
        assert_eq!(strip_package_dir(Path::new("node_modules")), None);
        assert_eq!(
            strip_package_dir(Path::new("node_modules/node_modules")),
            Some(PathBuf::new())
        );
    }

    #[test]
    fn validates_package_names() {
        for name in ["lodash", "@scope/pkg", "a-b.c"] {
            assert!(valid_package_name(name), "{name}");
        }
        for name in [
            "",
            ".",
            "..",
            "../escape",
            "@scope/../x",
            "@scope",
            "a/b",
            "a\\b",
            "@scope/a/b",
            "with space",
            "x:y",
        ] {
            assert!(!valid_package_name(name), "{name} must be rejected");
        }
    }

    #[test]
    fn copy_fallback_copies_the_contents() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let source = dir.path().join("source.js");
        let target = dir.path().join("target.js");
        std::fs::write(&source, b"export default 1;").expect("write");
        copy_instead_of_link(&source, &target).expect("copy");
        assert_eq!(
            std::fs::read(&target).expect("read back"),
            b"export default 1;"
        );
    }

    #[test]
    fn copy_fallback_reports_a_missing_source() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let error =
            copy_instead_of_link(&dir.path().join("absent.js"), &dir.path().join("target.js"))
                .expect_err("a missing source must fail");
        let message = error.to_string();
        assert!(
            message.contains("cannot recreate symlink"),
            "unexpected message: {message}"
        );
    }

    #[test]
    fn local_materialisation_skips_private_directories() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let source = dir.path().join("source");
        std::fs::create_dir_all(source.join("node_modules/dep")).expect("node_modules");
        std::fs::create_dir_all(source.join(".git")).expect(".git");
        std::fs::write(source.join("package.json"), "{}").expect("manifest");
        std::fs::write(source.join("index.js"), "x").expect("index");
        let target = dir.path().join("target");
        materialise(&source, &target, true).expect("materialise");
        assert!(target.join("package.json").is_file());
        assert!(!target.join("node_modules").exists());
        assert!(!target.join(".git").exists());
    }

    #[test]
    #[cfg(unix)]
    fn materialisation_rejects_links_that_escape_the_package() {
        let dir = tempfile::TempDir::new().expect("temp dir");
        let source = dir.path().join("source");
        std::fs::create_dir_all(&source).expect("source");
        std::fs::write(source.join("package.json"), "{}").expect("manifest");
        std::os::unix::fs::symlink("../../outside", source.join("bad")).expect("link");
        let error = materialise(&source, &dir.path().join("target"), true)
            .expect_err("escaping link must fail");
        assert!(error.to_string().contains("leaves the package"), "{error}");
    }

    #[test]
    fn lock_registry_selection_matches_ranges_and_offline_tags() {
        let index = LockIndex {
            entries: vec![
                LockEntry {
                    name: "a".into(),
                    version: Version::parse("1.2.0").expect("v"),
                    package: LockedPackage {
                        resolved: "https://example.test/a.tgz".into(),
                        integrity: "sha512-AAAA".into(),
                        source: Some(LockSource::Registry { name: "a".into() }),
                        ..LockedPackage::default()
                    },
                },
                LockEntry {
                    name: "a".into(),
                    version: Version::parse("2.0.0").expect("v"),
                    package: LockedPackage {
                        resolved: "https://example.test/a2.tgz".into(),
                        integrity: "sha512-BBBB".into(),
                        source: Some(LockSource::Registry { name: "a".into() }),
                        ..LockedPackage::default()
                    },
                },
            ],
        };
        let found = index
            .find_registry("a", "a", &Requirement::parse("^1.0.0"), false)
            .expect("range");
        assert_eq!(found.version.to_string(), "1.2.0");
        assert!(
            index
                .find_registry("a", "a", &Requirement::parse("latest"), false)
                .is_none(),
            "online tag resolution must ask the registry"
        );
        assert!(
            index
                .find_registry("a", "a", &Requirement::parse("latest"), true)
                .is_some(),
            "offline tag resolution uses the lock"
        );
        assert!(
            index
                .find_registry("alias", "a", &Requirement::parse("^1"), false)
                .is_none(),
            "install names are part of the identity"
        );
        assert!(
            index
                .find_git(
                    Some("a"),
                    &GitSpec {
                        url: "https://example.test/a.git".into(),
                        reference: None,
                        semver: None,
                        subdir: None,
                        original: "git+https://example.test/a.git".into(),
                    }
                )
                .is_none()
        );
    }
}
