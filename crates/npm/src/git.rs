//! Git package sources: spec parsing and a commit-addressed checkout cache.
//!
//! A git dependency (top-level or transitive) is fetched with the system `git`
//! binary — the same tool pnpm uses — into `<home>/npm/git/<url-hash>/commits/
//! <commit>/`, stripped of its `.git` directory and reused by commit. The
//! cache makes `--offline` installs and lock-file replays possible without the
//! network.
//!
//! Supported spellings follow npm/pnpm: `git+https://`, `git+ssh://`,
//! `git+file://`, `git@host:path`, `github:`/`gitlab:`/`bitbucket:`, a bare
//! `https://…/repo.git` URL, an optional `#<branch|tag|commit>`, `#semver:<range>`
//! and the pnpm `&path:/<subdir>` / npm `::path:<subdir>` subdirectory suffixes.

use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use dshr_core::{DshrError, Result};
use ring::digest;
use serde::{Deserialize, Serialize};

/// Boundary for any single git command.
const GIT_TIMEOUT: Duration = Duration::from_secs(180);
/// Fetch is cloned shallowly; this keeps a hostile repository from cloning
/// forever through a huge tag list.
const MAX_LS_REMOTE_BYTES: usize = 16 * 1024 * 1024;

/// A parsed git package spec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitSpec {
    /// Clone URL without the `git+` prefix and without the `#fragment`.
    pub url: String,
    /// Branch, tag or 40-hex commit from `#…`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    /// Range from `#semver:<range>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver: Option<String>,
    /// Package subdirectory inside the repository (`&path:/…` / `::path:…`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subdir: Option<String>,
    /// Original spec text, used in manifests and lock roots.
    pub original: String,
}

impl GitSpec {
    /// The pinned commit when the spec names a 40-hex SHA directly.
    #[must_use]
    pub fn commit(&self) -> Option<String> {
        self.reference
            .as_deref()
            .and_then(|reference| (is_commit(reference)).then(|| reference.to_ascii_lowercase()))
    }

    /// Stable key for the requested ref (not the resolved commit).
    #[must_use]
    pub fn ref_key(&self) -> String {
        if let Some(commit) = self.commit() {
            return format!("commit:{commit}");
        }
        if let Some(reference) = &self.reference {
            return format!("ref:{reference}");
        }
        if let Some(semver) = &self.semver {
            return format!("semver:{semver}");
        }
        "HEAD".to_owned()
    }

    /// Package directory relative to a checkout root.
    pub fn package_dir(&self, checkout: &Path) -> Result<PathBuf> {
        let Some(subdir) = &self.subdir else {
            return Ok(checkout.to_path_buf());
        };
        let mut dir = checkout.to_path_buf();
        for component in Path::new(subdir).components() {
            match component {
                Component::Normal(part) => dir.push(part),
                _ => {
                    return Err(DshrError::invalid_input(format!(
                        "npm: git subdirectory '{subdir}' must be a relative path"
                    )));
                }
            }
        }
        Ok(dir)
    }
}

/// Parses a spec that names a git repository; `Ok(None)` means the spec is
/// not a git spec.
pub fn try_parse_git(spec: &str) -> Result<Option<GitSpec>> {
    let text = spec.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let (base, fragment) = match text.split_once('#') {
        Some((base, fragment)) => (base, Some(fragment)),
        None => (text, None),
    };
    let (reference, semver, subdir) = parse_fragment(fragment)?;
    let url = if let Some(rest) = base.strip_prefix("git+") {
        normalize_git_url(rest)?
    } else if let Some(rest) = base.strip_prefix("github:") {
        shorthand("github.com", rest)?
    } else if let Some(rest) = base.strip_prefix("gitlab:") {
        shorthand("gitlab.com", rest)?
    } else if let Some(rest) = base.strip_prefix("bitbucket:") {
        shorthand("bitbucket.org", rest)?
    } else if let Some(rest) = base.strip_prefix("git@") {
        scp_like(rest)?
    } else if base.starts_with("https://")
        && base.split('?').next().unwrap_or(base).ends_with(".git")
    {
        normalize_git_url(base)?
    } else if base.starts_with("http://") && base.ends_with(".git") {
        return Err(DshrError::invalid_input(format!(
            "npm: '{text}' uses insecure http://; use git+https:// or git+ssh://"
        )));
    } else if base.starts_with("git://") {
        return Err(DshrError::invalid_input(format!(
            "npm: '{text}' uses the unauthenticated git:// protocol; use git+https:// or git+ssh://"
        )));
    } else {
        return Ok(None);
    };
    Ok(Some(GitSpec {
        url,
        reference,
        semver,
        subdir,
        original: text.to_owned(),
    }))
}

/// True when the spec looks like a git spec (used to decide legacy fallback).
#[must_use]
pub fn is_git_spec(spec: &str) -> bool {
    let spec = spec.trim();
    spec.starts_with("git+")
        || spec.starts_with("git:")
        || spec.starts_with("git@")
        || spec.starts_with("github:")
        || spec.starts_with("gitlab:")
        || spec.starts_with("bitbucket:")
        || (spec.starts_with("http") && spec.contains(".git"))
}

fn is_commit(value: &str) -> bool {
    value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn parse_fragment(
    fragment: Option<&str>,
) -> Result<(Option<String>, Option<String>, Option<String>)> {
    let Some(fragment) = fragment else {
        return Ok((None, None, None));
    };
    let fragment = fragment.trim();
    if fragment.is_empty() {
        return Ok((None, None, None));
    }
    let (head, raw_subdir) = if let Some((head, subdir)) = fragment.split_once("::path:") {
        (head, Some(subdir))
    } else if let Some((head, subdir)) = fragment.split_once("&path:") {
        (head, Some(subdir))
    } else if let Some((head, subdir)) = fragment.split_once("&path=") {
        (head, Some(subdir))
    } else if let Some((head, subdir)) = fragment.split_once("?path=") {
        (head, Some(subdir))
    } else {
        (fragment, None)
    };
    let subdir = match raw_subdir {
        None => None,
        Some(raw) => {
            let raw = raw.trim().trim_start_matches('/');
            if raw.is_empty() || raw.contains('&') || raw.contains('?') {
                return Err(DshrError::invalid_input(format!(
                    "npm: invalid git package subdirectory in '#{fragment}'"
                )));
            }
            for component in Path::new(raw).components() {
                if !matches!(component, Component::Normal(_)) {
                    return Err(DshrError::invalid_input(format!(
                        "npm: git package subdirectory '{raw}' must stay inside the repository"
                    )));
                }
            }
            Some(raw.replace('\\', "/"))
        }
    };
    let head = head.trim();
    if let Some(range) = head.strip_prefix("semver:") {
        let range = range.trim();
        if range.is_empty() {
            return Err(DshrError::invalid_input(
                "npm: '#semver:' needs a range".to_owned(),
            ));
        }
        return Ok((None, Some(range.to_owned()), subdir));
    }
    if head.is_empty() {
        return Ok((None, None, subdir));
    }
    validate_reference(head)?;
    Ok((Some(head.to_owned()), None, subdir))
}

fn validate_reference(reference: &str) -> Result<()> {
    if reference.starts_with('-')
        || reference.contains(char::is_whitespace)
        || reference.contains("..")
        || reference.contains(['~', '^', ':', '?', '*', '[', '\\', '#', '\0'])
        || reference.contains("@{")
        || reference.ends_with('/')
        || reference.ends_with('.')
        || reference.ends_with(".lock")
    {
        return Err(DshrError::invalid_input(format!(
            "npm: invalid git ref '{reference}'"
        )));
    }
    Ok(())
}

fn shorthand(host: &str, rest: &str) -> Result<String> {
    let rest = rest.trim().trim_end_matches('/');
    let mut parts = rest.split('/');
    let owner = parts.next().unwrap_or_default();
    let repository = parts.next().unwrap_or_default();
    if owner.is_empty()
        || repository.is_empty()
        || parts.next().is_some()
        || owner.contains(['.', ' '])
        || repository.contains(' ')
        || owner == ".."
        || repository == ".."
    {
        return Err(DshrError::invalid_input(format!(
            "npm: cannot parse the repository from '{host}:{rest}'"
        )));
    }
    let repository = repository.strip_suffix(".git").unwrap_or(repository);
    Ok(format!("https://{host}/{owner}/{repository}.git"))
}

fn scp_like(rest: &str) -> Result<String> {
    let Some((host, path)) = rest.split_once(':') else {
        return Err(DshrError::invalid_input(
            "npm: git@ spec must have the form git@host:user/repo.git".to_owned(),
        ));
    };
    if host.is_empty() || host.contains('@') || host.contains('/') || path.trim().is_empty() {
        return Err(DshrError::invalid_input(
            "npm: git@ spec must have the form git@host:user/repo.git".to_owned(),
        ));
    }
    let path = path.trim().trim_start_matches('/');
    Ok(format!("ssh://git@{host}/{path}"))
}

fn normalize_git_url(url: &str) -> Result<String> {
    let url = url.trim();
    if url.is_empty() || url.chars().any(char::is_control) || url.contains(' ') {
        return Err(DshrError::invalid_input(
            "npm: git URL must not be empty or contain whitespace".to_owned(),
        ));
    }
    if let Some(rest) = url.strip_prefix("file://") {
        // file:///abs/path only; a remote host over file:// is refused.
        if !rest.starts_with('/') {
            return Err(DshrError::invalid_input(format!(
                "npm: git file URL '{url}' must be an absolute file:/// path"
            )));
        }
        if url.contains('@') || url.contains('?') {
            return Err(DshrError::invalid_input(format!(
                "npm: git file URL '{url}' must not carry credentials or a query"
            )));
        }
        return Ok(url.to_owned());
    }
    let (rest, scheme) = if let Some(rest) = url.strip_prefix("https://") {
        (rest, "https")
    } else if let Some(rest) = url.strip_prefix("ssh://") {
        (rest, "ssh")
    } else if url.starts_with("http://") {
        return Err(DshrError::invalid_input(format!(
            "npm: '{url}' uses insecure http://; use git+https:// or git+ssh://"
        )));
    } else if url.starts_with("git://") {
        return Err(DshrError::invalid_input(format!(
            "npm: '{url}' uses the unauthenticated git:// protocol; use git+https:// or git+ssh://"
        )));
    } else {
        return Err(DshrError::invalid_input(format!(
            "npm: unsupported git URL '{url}' (use git+https://, git+ssh:// or git+file://)"
        )));
    };
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.is_empty() {
        return Err(DshrError::invalid_input(format!(
            "npm: git URL '{url}' has no host"
        )));
    }
    if authority.contains('@') {
        let (user, host) = authority.split_once('@').unwrap_or_default();
        if scheme == "https" || user.contains(':') || host.contains('@') {
            return Err(DshrError::invalid_input(format!(
                "npm: git URL '{url}' must not embed credentials; configure the git credential helper instead"
            )));
        }
        if user.is_empty() || host.is_empty() {
            return Err(DshrError::invalid_input(format!(
                "npm: git URL '{url}' has an invalid user or host"
            )));
        }
    } else if scheme == "ssh" {
        return Err(DshrError::invalid_input(format!(
            "npm: git URL '{url}' must name a user (git+ssh://user@host/...)"
        )));
    }
    if rest.contains('?') {
        return Err(DshrError::invalid_input(format!(
            "npm: git URL '{url}' must not carry a query string"
        )));
    }
    Ok(url.to_owned())
}

/// Commit-addressed checkout cache under `<home>/npm/git`.
#[derive(Debug, Clone)]
pub struct GitCache {
    root: PathBuf,
}

impl GitCache {
    #[must_use]
    pub fn for_home(home: &Path) -> Self {
        Self {
            root: home.join("npm").join("git"),
        }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn url_dir(&self, url: &str) -> PathBuf {
        let hash = digest::digest(&digest::SHA256, url.as_bytes());
        self.root.join(hex(hash.as_ref()))
    }

    fn ref_record(&self, spec: &GitSpec) -> PathBuf {
        let key = digest::digest(&digest::SHA256, spec.ref_key().as_bytes());
        self.url_dir(&spec.url)
            .join("refs")
            .join(format!("{}.json", hex(key.as_ref())))
    }

    fn commit_dir(&self, url: &str, commit: &str) -> PathBuf {
        self.url_dir(url).join("commits").join(commit)
    }

    /// Cached commit for the requested ref, if any.
    #[must_use]
    pub fn cached_commit(&self, spec: &GitSpec) -> Option<String> {
        if let Some(commit) = spec.commit() {
            return Some(commit);
        }
        let text = std::fs::read_to_string(self.ref_record(spec)).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        let commit = value.get("commit")?.as_str()?;
        is_commit(commit).then(|| commit.to_ascii_lowercase())
    }

    /// Whether a checkout for `spec` at `commit` is already on disk and usable.
    pub fn cached_checkout(&self, spec: &GitSpec, commit: &str) -> Result<Option<PathBuf>> {
        let dir = self.commit_dir(&spec.url, commit);
        if !dir.is_dir() {
            return Ok(None);
        }
        let package = spec.package_dir(&dir)?;
        if package.join("package.json").is_file() {
            Ok(Some(dir))
        } else {
            Ok(None)
        }
    }

    /// Returns `(commit, checkout_dir)` for `spec`.
    ///
    /// `locked_commit` pins the commit recorded in the lock file. Offline runs
    /// only use the cache: the ref record for branches/tags and the commit
    /// directory for the checkout.
    pub fn ensure(
        &self,
        spec: &GitSpec,
        locked_commit: Option<&str>,
        offline: bool,
    ) -> Result<(String, PathBuf)> {
        let locked = match locked_commit {
            Some(commit) => Some(validate_commit(commit)?),
            None => None,
        };
        let pinned = locked.clone().or_else(|| spec.commit());
        let mut target_commit = pinned.clone();
        if target_commit.is_none() && offline {
            target_commit = self.cached_commit(spec);
        }
        if let Some(commit) = &target_commit {
            if let Some(dir) = self.cached_checkout(spec, commit)? {
                return Ok((commit.clone(), dir));
            }
            if offline {
                return Err(DshrError::not_found(format!(
                    "npm: git checkout {}@{} is not cached (offline); run once online first",
                    spec.url, commit
                )));
            }
        }
        if offline && target_commit.is_none() {
            return Err(DshrError::not_found(format!(
                "npm: no cached commit for git {} ({}) in offline mode",
                spec.url,
                spec.ref_key()
            )));
        }

        let scheme = scheme_of(&spec.url)?;
        std::fs::create_dir_all(&self.root)?;
        let staging = self
            .root
            .join(format!(".tmp-{}-{}", std::process::id(), unique_suffix()));
        let _ = std::fs::remove_dir_all(&staging);
        std::fs::create_dir_all(&staging)?;
        let guard = Cleanup(staging.clone());
        let _ = &guard;

        run_git(&staging, scheme, &["init", "--quiet", "--template="])?;
        run_git(&staging, scheme, &["remote", "add", "origin", &spec.url])?;

        let fetch_target = if let Some(commit) = &target_commit {
            commit.clone()
        } else if let Some(reference) = &spec.reference {
            reference.clone()
        } else if let Some(range) = &spec.semver {
            select_semver_tag(&staging, scheme, &spec.url, range)?
        } else {
            "HEAD".to_owned()
        };
        run_git(
            &staging,
            scheme,
            &[
                "fetch",
                "--quiet",
                "--depth",
                "1",
                "--no-tags",
                "--",
                "origin",
                &fetch_target,
            ],
        )?;
        let commit =
            String::from_utf8_lossy(&run_git(&staging, scheme, &["rev-parse", "FETCH_HEAD"])?)
                .trim()
                .to_ascii_lowercase();
        validate_commit(&commit)?;
        if let Some(expected) = &target_commit
            && expected != &commit
        {
            return Err(DshrError::invalid_input(format!(
                "npm: git {} resolved to {commit}, expected {expected}",
                spec.url
            )));
        }
        run_git(
            &staging,
            scheme,
            &["checkout", "--quiet", "--detach", "FETCH_HEAD"],
        )?;
        let package_dir = spec.package_dir(&staging)?;
        if !package_dir.join("package.json").is_file() {
            return Err(DshrError::invalid_input(format!(
                "npm: git {} at {commit} has no package.json{}",
                spec.url,
                spec.subdir
                    .as_deref()
                    .map(|subdir| format!(" in {subdir}"))
                    .unwrap_or_default()
            )));
        }
        let _ = std::fs::remove_dir_all(staging.join(".git"));

        let destination = self.commit_dir(&spec.url, &commit);
        if destination.is_dir() {
            // Another process fetched the same commit first.
            drop(guard);
            let _ = std::fs::remove_dir_all(&staging);
        } else {
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent)?;
            }
            match std::fs::rename(&staging, &destination) {
                Ok(()) => {
                    drop(guard);
                }
                Err(_) if destination.is_dir() => {
                    drop(guard);
                    let _ = std::fs::remove_dir_all(&staging);
                }
                Err(error) => return Err(error.into()),
            }
        }
        if spec.commit().is_none() {
            self.record_ref(spec, &commit)?;
        }
        Ok((commit, destination))
    }

    fn record_ref(&self, spec: &GitSpec, commit: &str) -> Result<()> {
        let path = self.ref_record(spec);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let staging = path.with_extension("json.part");
        let document = serde_json::json!({
            "ref": spec.ref_key(),
            "commit": commit,
        });
        let encoded = serde_json::to_vec_pretty(&document)
            .map_err(|error| DshrError::config(format!("npm: git ref record: {error}")))?;
        std::fs::write(&staging, encoded)?;
        std::fs::rename(&staging, &path)?;
        Ok(())
    }
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        if self.0.exists() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn validate_commit(commit: &str) -> Result<String> {
    if !is_commit(commit) {
        return Err(DshrError::invalid_input(format!(
            "npm: '{commit}' is not a full 40-hex git commit"
        )));
    }
    Ok(commit.to_ascii_lowercase())
}

fn unique_suffix() -> u128 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    nanos ^ (u128::from(count) << 64)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scheme {
    Https,
    Ssh,
    File,
}

fn scheme_of(url: &str) -> Result<Scheme> {
    if url.starts_with("file://") {
        Ok(Scheme::File)
    } else if url.starts_with("https://") {
        Ok(Scheme::Https)
    } else if url.starts_with("ssh://") {
        Ok(Scheme::Ssh)
    } else {
        Err(DshrError::invalid_input(format!(
            "npm: unsupported git URL '{url}'"
        )))
    }
}

fn safety_args(scheme: Scheme) -> Vec<&'static str> {
    let mut args = vec![
        "-c",
        "core.askPass=",
        "-c",
        "core.hooksPath=/dev/null",
        "-c",
        "core.fsmonitor=false",
        "-c",
        "submodule.recurse=false",
        "-c",
        "gc.auto=0",
        "-c",
        "maintenance.auto=false",
        "-c",
        "protocol.allow=never",
    ];
    match scheme {
        Scheme::File => args.extend(["-c", "protocol.file.allow=always"]),
        Scheme::Https | Scheme::Ssh => args.extend([
            "-c",
            "protocol.https.allow=always",
            "-c",
            "protocol.ssh.allow=always",
            "-c",
            "http.followRedirects=false",
        ]),
    }
    args
}

fn configure_env(command: &mut Command, scheme: Scheme) {
    let has_ssh =
        std::env::var_os("GIT_SSH").is_some() || std::env::var_os("GIT_SSH_COMMAND").is_some();
    for (key, _value) in std::env::vars_os() {
        if let Some(text) = key.to_str()
            && text.starts_with("GIT_")
            && !matches!(text, "GIT_SSH" | "GIT_SSH_COMMAND")
        {
            command.env_remove(&key);
        }
    }
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .env("GCM_INTERACTIVE", "never")
        .env("GIT_LFS_SKIP_SMUDGE", "1")
        .env("LC_ALL", "C")
        .env(
            "GIT_ALLOW_PROTOCOL",
            match scheme {
                Scheme::File => "file",
                Scheme::Https => "https",
                Scheme::Ssh => "ssh",
            },
        );
    if !has_ssh {
        command.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes");
    }
}

fn run_git(directory: &Path, scheme: Scheme, args: &[&str]) -> Result<Vec<u8>> {
    let mut command = Command::new("git");
    command
        .current_dir(directory)
        .args(safety_args(scheme))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    configure_env(&mut command, scheme);
    let mut child = command.spawn().map_err(|error| {
        DshrError::invalid_input(format!(
            "git is required for git package specs but could not be started: {error}; install git or use a registry package spec"
        ))
    })?;
    // Drain both pipes on dedicated threads: a verbose command (ls-remote on a
    // large repository) would otherwise block on a full pipe while we wait.
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let stdout_reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(stdout) = stdout.as_mut() {
            let _ = stdout.read_to_end(&mut buffer);
        }
        buffer
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(stderr) = stderr.as_mut() {
            let _ = stderr.read_to_end(&mut buffer);
        }
        buffer
    });
    let deadline = Instant::now() + GIT_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(DshrError::invalid_input(format!(
                        "git {} timed out after {} seconds",
                        args.first().copied().unwrap_or("command"),
                        GIT_TIMEOUT.as_secs()
                    )));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => {
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(DshrError::invalid_input(format!(
                    "git {} failed: {error}",
                    args.first().copied().unwrap_or("command")
                )));
            }
        }
    };
    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
    if !status.success() {
        let stderr = String::from_utf8_lossy(&stderr);
        let tail: String = stderr
            .chars()
            .rev()
            .take(600)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        return Err(DshrError::invalid_input(format!(
            "git {} failed: {}",
            args.first().copied().unwrap_or("command"),
            tail.trim()
        )));
    }
    Ok(stdout)
}

/// Picks the highest tag matching a semver range (`#semver:^1`).
fn select_semver_tag(repo: &Path, scheme: Scheme, url: &str, range: &str) -> Result<String> {
    let requirement = crate::Requirement::parse(range);
    if matches!(
        requirement,
        crate::Requirement::Invalid(_) | crate::Requirement::Tag(_)
    ) {
        return Err(DshrError::invalid_input(format!(
            "npm: '#semver:{range}' is not a semver range"
        )));
    }
    let output = run_git(repo, scheme, &["ls-remote", "--tags", "--refs", "--", url])?;
    if output.len() > MAX_LS_REMOTE_BYTES {
        return Err(DshrError::invalid_input(format!(
            "npm: git ls-remote for {url} returned more than {MAX_LS_REMOTE_BYTES} bytes"
        )));
    }
    let mut best: Option<(semver::Version, String)> = None;
    for line in String::from_utf8_lossy(&output).lines() {
        let Some((_, reference)) = line.split_once('\t') else {
            continue;
        };
        let Some(tag) = reference.strip_prefix("refs/tags/") else {
            continue;
        };
        let version_text = tag.strip_prefix('v').unwrap_or(tag);
        let Ok(version) = semver::Version::parse(version_text) else {
            continue;
        };
        if !requirement.matches(&version) {
            continue;
        }
        if best.as_ref().is_none_or(|(current, _)| version > *current) {
            best = Some((version, tag.to_owned()));
        }
    }
    best.map(|(_, tag)| tag).ok_or_else(|| {
        DshrError::not_found(format!(
            "npm: no tag of {url} matches semver range '{range}'"
        ))
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_git_spellings() {
        let spec = try_parse_git("git+https://github.com/user/repo.git#main")
            .expect("parse")
            .expect("git");
        assert_eq!(spec.url, "https://github.com/user/repo.git");
        assert_eq!(spec.reference.as_deref(), Some("main"));
        assert_eq!(spec.ref_key(), "ref:main");

        let spec = try_parse_git("github:user/repo#semver:^1.2.0::path:packages/a")
            .expect("parse")
            .expect("git");
        assert_eq!(spec.url, "https://github.com/user/repo.git");
        assert_eq!(spec.semver.as_deref(), Some("^1.2.0"));
        assert_eq!(spec.subdir.as_deref(), Some("packages/a"));

        let commit = "0123456789abcdef0123456789abcdef01234567";
        let spec = try_parse_git(&format!("git+ssh://git@host/user/repo.git#{commit}"))
            .expect("parse")
            .expect("git");
        assert_eq!(spec.url, "ssh://git@host/user/repo.git");
        assert_eq!(spec.commit().as_deref(), Some(commit));
        assert_eq!(spec.ref_key(), format!("commit:{commit}"));

        let spec = try_parse_git("git@github.com:user/repo.git#dev")
            .expect("parse")
            .expect("git");
        assert_eq!(spec.url, "ssh://git@github.com/user/repo.git");
        assert_eq!(spec.reference.as_deref(), Some("dev"));

        let spec = try_parse_git("git+https://github.com/user/repo.git#abc&path:/packages/x")
            .expect("parse")
            .expect("git");
        assert_eq!(spec.reference.as_deref(), Some("abc"));
        assert_eq!(spec.subdir.as_deref(), Some("packages/x"));

        let spec = try_parse_git("git+file:///tmp/repo#main")
            .expect("parse")
            .expect("git");
        assert_eq!(spec.url, "file:///tmp/repo");
        assert_eq!(spec.reference.as_deref(), Some("main"));

        let spec = try_parse_git("https://github.com/user/repo.git")
            .expect("parse")
            .expect("git");
        assert_eq!(spec.url, "https://github.com/user/repo.git");
        assert!(spec.reference.is_none());
    }

    #[test]
    fn rejects_unsafe_git_specs() {
        for spec in [
            "git+http://example.com/x.git",
            "git://example.com/x.git",
            "git+https://user:pass@example.com/x.git",
            "git+https://token@example.com/x.git",
            "git+ssh://example.com/x.git",
            "git+file://host/x",
            "git+https://example.com/x.git#-bad",
            "git+https://example.com/x.git#a..b",
            "git+https://example.com/x.git#main&path:/../x",
            "git+https://example.com/x.git#semver:",
            "git+https://example.com/x.git#main#extra",
        ] {
            let error = try_parse_git(spec).expect_err(spec);
            assert!(
                !error.to_string().is_empty(),
                "{spec} must be rejected with a message"
            );
        }
        assert!(
            try_parse_git("@scope/name@1.0.0")
                .expect("not git")
                .is_none()
        );
        assert!(try_parse_git("file:../x").expect("not git").is_none());
        assert!(
            try_parse_git("https://example.com/package.tgz")
                .expect("not git")
                .is_none()
        );
    }
}
