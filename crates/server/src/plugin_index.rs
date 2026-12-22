//! DSH-compatible plugin market indexes (format 1).
//!
//! DeepSeek Harness ships no index source: a market is a format-1 JSON index
//! served from any static host. This module lets the user add trusted index
//! URLs (`plugins.market_indexes` in the user layer), browse/search their
//! entries and install a listed npm or git version through the existing
//! `plugin npm add` path.
//!
//! Installation is fail-closed: `POST /v1/plugins/market/preview` describes the
//! exact target first, `POST /v1/plugins/market/install` refuses to run without
//! an explicit `confirm: true`, plain-http indexes require
//! `plugins.allow_insecure_market_indexes: true`, and npm lifecycle scripts stay
//! disabled (`npm_config_ignore_scripts=1`) unless the confirmed request also
//! opts in with `allow_lifecycle_scripts: true`.

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::process::Stdio;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use base64::Engine as _;
use dshr_i18n::Lang;
use node_semver::Range as NodeRange;
use semver::Version;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::errors;
use crate::host_capabilities::{
    CapabilityBlock, Requirement, evaluate, manifest, range_allows_exact,
    requirements_from_declaration,
};
use crate::{AppState, authorize, authorize_service};

/// A successful index payload may be reused for five minutes.
const CACHE_TTL: Duration = Duration::from_secs(300);
/// A failed fetch is only remembered for a short bounded window. A transient
/// upstream 502/504 must not stick for the full cache TTL (I2-01): an
/// immediate duplicate request can reuse the failure (and is logged with
/// `cache=hit`), while a Retry (`refresh=true`) or any request after this
/// window hits the network again.
const NEGATIVE_CACHE_TTL: Duration = Duration::from_secs(2);
const INSTALL_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_INDEX_BYTES: usize = 16 * 1024 * 1024;
const MAX_INLINE_ICON_BYTES: usize = 32 * 1024;
const PACKAGE_NAME_MAX_LENGTH: usize = 214;
const GIT_COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const GIT_FETCH_TIMEOUT: Duration = Duration::from_secs(90);
const INSECURE_INDEX_DISABLED: &str = "plain http:// market indexes are disabled; set plugins.allow_insecure_market_indexes: true in the user config to allow them";

const LIFECYCLE_WARNING: &str = "Installing this package may run npm lifecycle scripts (preinstall, install, postinstall, prepare) from the package and its dependencies with your user's privileges. They are blocked by default (npm_config_ignore_scripts=1); they run only when the confirmed install also sets allow_lifecycle_scripts: true.";

type ApiError = (StatusCode, Json<Value>);

fn api_error(status: StatusCode, message: impl Into<String>) -> ApiError {
    (status, Json(json!({"error": message.into()})))
}

struct InstallSlotGuard(String);

impl Drop for InstallSlotGuard {
    fn drop(&mut self) {
        if let Some(active) = ACTIVE_INSTALLS.get() {
            active
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .remove(&self.0);
        }
    }
}

static ACTIVE_INSTALLS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

/// One install per profile/plugin at a time. A second click (or another
/// client) gets an immediate 409 instead of starting a competing installer
/// over the same package directory.
fn claim_install_slot(key: String) -> Option<InstallSlotGuard> {
    let mut active = ACTIVE_INSTALLS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if !active.insert(key.clone()) {
        return None;
    }
    Some(InstallSlotGuard(key))
}

#[derive(Clone)]
struct CacheEntry {
    at: Instant,
    result: Result<Value, String>,
}

fn cache() -> &'static Mutex<HashMap<String, CacheEntry>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CacheEntry>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GitScheme {
    Https,
    Ssh,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GitIndexSource {
    url: String,
    repository: String,
    path: String,
    ref_name: Option<String>,
    scheme: GitScheme,
}

fn valid_ssh_user(text: &str) -> bool {
    let mut characters = text.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphanumeric() || first == '_')
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
        })
}

fn valid_github_repository(path: &str) -> bool {
    let trimmed = path.trim_end_matches('/');
    let segments: Vec<&str> = trimmed.trim_start_matches('/').split('/').collect();
    segments.len() == 2
        && segments.iter().all(|segment| {
            !segment.is_empty()
                && segment.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
                })
        })
}

fn validate_git_index_path(path: &str) -> Result<(), String> {
    if path
        .chars()
        .any(|character| character.is_control() || character == '\\')
    {
        return Err("use an index file path relative to the repository root".to_owned());
    }
    if path
        .split('/')
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err("use an index file path relative to the repository root".to_owned());
    }
    Ok(())
}

fn validate_git_ref(value: &str) -> Result<(), String> {
    let invalid_character = value.chars().any(|character| {
        character.is_control()
            || character.is_whitespace()
            || matches!(character, '~' | '^' | ':' | '?' | '*' | '[' | '\\')
    });
    let invalid_segment = value
        .split('/')
        .any(|part| part.is_empty() || part.starts_with('.') || part.ends_with(".lock"));
    if value.is_empty()
        || invalid_character
        || invalid_segment
        || value == "@"
        || value == "HEAD"
        || value.starts_with('-')
        || value.contains("..")
        || value.contains("@{")
        || value.ends_with('.')
    {
        return Err("use a Git branch name or a full commit SHA".to_owned());
    }
    Ok(())
}

/// Parses and canonicalizes a `git+https`, `git+ssh` or local `git+file` index
/// address. The optional `path` and `ref` query parameters select the index
/// file (default `index.json`) and a branch or full commit.
fn parse_git_index_source(input: &str) -> Result<GitIndexSource, String> {
    let text = input.trim();
    let rest = text.strip_prefix("git+").ok_or_else(|| {
        "git index addresses must start with git+https://, git+ssh:// or git+file://".to_owned()
    })?;
    let mut remote = reqwest::Url::parse(rest)
        .map_err(|error| format!("git index address is not a valid URL: {error}"))?;
    let scheme = match remote.scheme() {
        "https" => GitScheme::Https,
        "ssh" => GitScheme::Ssh,
        "file" => GitScheme::File,
        _ => {
            return Err(
                "git index addresses must use git+https://, git+ssh:// or git+file://".to_owned(),
            );
        }
    };
    if text
        .chars()
        .any(|character| character.is_whitespace() || character == '\\')
    {
        return Err("git index addresses must not contain whitespace or backslashes".to_owned());
    }
    if remote.fragment().is_some() || rest.contains('#') {
        return Err("git index addresses cannot contain a # fragment".to_owned());
    }
    let ssh = scheme == GitScheme::Ssh;
    if remote.password().is_some()
        || (ssh && !valid_ssh_user(remote.username()))
        || (!ssh && !remote.username().is_empty())
    {
        return Err(
            "git index addresses cannot contain credentials; SSH addresses include an SSH user"
                .to_owned(),
        );
    }
    let hostname = remote.host_str().unwrap_or_default().to_owned();
    let pathname = remote.path().to_owned();
    let valid_repository = match scheme {
        GitScheme::File => {
            !pathname.is_empty()
                && pathname != "/"
                && (hostname.is_empty() || hostname == "localhost")
        }
        _ => !hostname.is_empty() && !pathname.is_empty() && pathname != "/",
    };
    if !valid_repository {
        return Err("use a Git repository address with a host and repository path".to_owned());
    }
    if scheme != GitScheme::File && hostname.eq_ignore_ascii_case("github.com") {
        if !valid_github_repository(&pathname) {
            return Err(
                "use the GitHub repository address and specify the index file separately"
                    .to_owned(),
            );
        }
        let project = pathname.trim_end_matches('/');
        let project = if project.ends_with(".git") {
            project.to_owned()
        } else {
            format!("{project}.git")
        };
        remote.set_path(&project);
    }
    let mut path = "index.json".to_owned();
    let mut requested_ref: Option<String> = None;
    let mut path_options = 0usize;
    let mut ref_options = 0usize;
    for (key, value) in remote.query_pairs() {
        match key.as_ref() {
            "path" => {
                path_options += 1;
                path = value.into_owned();
            }
            "ref" => {
                ref_options += 1;
                requested_ref = Some(value.into_owned());
            }
            other => {
                return Err(format!(
                    "a Git index address accepts one path and one ref option, not {other:?}"
                ));
            }
        }
    }
    if path_options > 1 || ref_options > 1 {
        return Err("a Git index address accepts one path and one ref option".to_owned());
    }
    validate_git_index_path(&path)?;
    if let Some(value) = &requested_ref {
        validate_git_ref(value)?;
    }
    let ref_name = requested_ref.map(|value| {
        if value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit()) {
            value.to_ascii_lowercase()
        } else {
            value
        }
    });
    remote.set_query(None);
    let repository = remote.to_string();
    if path != "index.json" || ref_name.is_some() {
        let mut pairs = remote.query_pairs_mut();
        if path != "index.json" {
            pairs.append_pair("path", &path);
        }
        if let Some(ref_name) = &ref_name {
            pairs.append_pair("ref", ref_name);
        }
    }
    let url = format!("git+{}", remote.as_str());
    Ok(GitIndexSource {
        url,
        repository,
        path,
        ref_name,
        scheme,
    })
}

/// Canonicalizes an index source URL. HTTPS URLs and `git+https`/`git+ssh`/
/// `git+file` repository addresses without credentials or a fragment are
/// accepted by default; plain HTTP requires the explicit
/// `plugins.allow_insecure_market_indexes` opt-in.
pub(crate) fn normalize_index_url(raw: &str, allow_insecure: bool) -> Result<String, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("index URL must not be empty".to_owned());
    }
    if text.starts_with("git+") {
        return parse_git_index_source(text).map(|source| source.url);
    }
    let url =
        reqwest::Url::parse(text).map_err(|error| format!("index URL is not absolute: {error}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(
            "index URLs must use https://, http://, git+https://, git+ssh:// or git+file://"
                .to_owned(),
        );
    }
    if url.scheme() == "http" && !allow_insecure {
        return Err(INSECURE_INDEX_DISABLED.to_owned());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("index URLs must not contain a user name or password".to_owned());
    }
    if url.fragment().is_some() {
        return Err("index URLs must not contain a # fragment".to_owned());
    }
    Ok(url.to_string())
}

/// Display form of a rejected index source: credentials in the userinfo are
/// removed so an error listing never echoes a password or token.
fn redact_index_source(raw: &str) -> String {
    let text = raw.trim();
    if let Ok(mut url) = reqwest::Url::parse(text) {
        if !url.username().is_empty() || url.password().is_some() {
            let _ = url.set_password(None);
            let _ = url.set_username("");
            return url.to_string();
        }
        return text.to_owned();
    }
    if let Some((scheme, rest)) = text.split_once("://")
        && let Some((_, host)) = rest.rsplit_once('@')
    {
        return format!("{scheme}://{host}");
    }
    text.to_owned()
}

async fn fetch_http_index_bytes(url: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|error| format!("HTTP client: {error}"))?;
    let response = client
        .get(url)
        .header("User-Agent", "dshr-server")
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| format!("could not fetch {url}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "{url} answered HTTP {}",
            response.status().as_u16()
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_INDEX_BYTES as u64)
    {
        return Err(format!(
            "{url} exceeds the {MAX_INDEX_BYTES}-byte index limit"
        ));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("could not read {url}: {error}"))?;
    if bytes.len() > MAX_INDEX_BYTES {
        return Err(format!(
            "{url} exceeds the {MAX_INDEX_BYTES}-byte index limit"
        ));
    }
    Ok(bytes.to_vec())
}

fn git_safety_args(scheme: GitScheme) -> Vec<&'static str> {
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
        GitScheme::File => args.extend(["-c", "protocol.file.allow=always"]),
        GitScheme::Https | GitScheme::Ssh => args.extend([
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

fn configure_git_env(command: &mut tokio::process::Command, scheme: GitScheme) {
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
                GitScheme::File => "file",
                GitScheme::Https | GitScheme::Ssh => "https:ssh",
            },
        );
    if !has_ssh {
        command.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes");
    }
}

async fn git_output(
    repository: &Path,
    args: &[&str],
    scheme: GitScheme,
) -> Result<std::process::Output, String> {
    let mut command = tokio::process::Command::new("git");
    command
        .current_dir(repository)
        .args(git_safety_args(scheme))
        .args(args)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    configure_git_env(&mut command, scheme);
    tokio::time::timeout(GIT_COMMAND_TIMEOUT, command.output())
        .await
        .map_err(|_| {
            format!(
                "git {} timed out",
                args.first().copied().unwrap_or("command")
            )
        })?
        .map_err(|error| format!("could not run git: {error}"))
}

async fn run_git(repository: &Path, args: &[&str], scheme: GitScheme) -> Result<Vec<u8>, String> {
    let output = git_output(repository, args, scheme).await?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr
            .chars()
            .rev()
            .take(600)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        return Err(format!(
            "git {} failed: {}",
            args.first().copied().unwrap_or("command"),
            tail.trim()
        ));
    }
    Ok(output.stdout)
}

async fn read_git_index_file(source: &GitIndexSource) -> Result<Vec<u8>, String> {
    let temp = tempfile::Builder::new()
        .prefix("dshr-market-git-")
        .tempdir()
        .map_err(|error| format!("could not create a temporary directory for git: {error}"))?;
    let repository = temp.path().join("repository");
    std::fs::create_dir_all(&repository)
        .map_err(|error| format!("could not create a temporary git repository: {error}"))?;
    run_git(
        &repository,
        &["init", "--quiet", "--bare", "--template="],
        source.scheme,
    )
    .await?;
    run_git(
        &repository,
        &["config", "remote.origin.url", &source.repository],
        source.scheme,
    )
    .await?;
    run_git(
        &repository,
        &["config", "remote.origin.promisor", "true"],
        source.scheme,
    )
    .await?;
    run_git(
        &repository,
        &["config", "remote.origin.partialclonefilter", "blob:none"],
        source.scheme,
    )
    .await?;
    let target = match &source.ref_name {
        Some(value)
            if value.len() == 40
                && value.chars().all(|character| character.is_ascii_hexdigit()) =>
        {
            value.clone()
        }
        Some(value) => format!("refs/heads/{value}"),
        None => "HEAD".to_owned(),
    };
    let fetch_args = [
        "fetch",
        "--quiet",
        "--depth",
        "1",
        "--filter=blob:none",
        "--no-tags",
        "--",
        "origin",
        &target,
    ];
    run_git(&repository, &fetch_args, source.scheme).await?;
    let commit = String::from_utf8_lossy(
        &run_git(&repository, &["rev-parse", "FETCH_HEAD"], source.scheme).await?,
    )
    .trim()
    .to_owned();
    if commit.is_empty() {
        return Err(format!(
            "git fetch resolved no commit for {}",
            source.repository
        ));
    }
    let tree = run_git(
        &repository,
        &["ls-tree", "-z", &commit, "--", &source.path],
        source.scheme,
    )
    .await?;
    let mut blob: Option<String> = None;
    for entry in tree.split(|byte| *byte == 0) {
        if entry.is_empty() {
            continue;
        }
        let Some(tab) = entry.iter().position(|byte| *byte == b'\t') else {
            continue;
        };
        let header = String::from_utf8_lossy(&entry[..tab]);
        let file_path = &entry[tab + 1..];
        let mut fields = header.split_whitespace();
        let mode = fields.next().unwrap_or_default();
        let kind = fields.next().unwrap_or_default();
        let object = fields.next().unwrap_or_default();
        if matches!(mode, "100644" | "100755")
            && kind == "blob"
            && file_path == source.path.as_bytes()
        {
            blob = Some(object.to_owned());
            break;
        }
    }
    let blob = blob.ok_or_else(|| format!("no regular index file at {}", source.path))?;
    let size = String::from_utf8_lossy(
        &run_git(&repository, &["cat-file", "-s", &blob], source.scheme).await?,
    )
    .trim()
    .parse::<u64>()
    .map_err(|_| format!("git reported an invalid size for {}", source.path))?;
    if size > MAX_INDEX_BYTES as u64 {
        return Err(format!(
            "{} exceeds the {MAX_INDEX_BYTES}-byte index limit",
            source.path
        ));
    }
    let bytes = run_git(&repository, &["cat-file", "blob", &blob], source.scheme).await?;
    if bytes.len() > MAX_INDEX_BYTES {
        return Err(format!(
            "{} exceeds the {MAX_INDEX_BYTES}-byte index limit",
            source.path
        ));
    }
    Ok(bytes)
}

async fn fetch_git_index_bytes(url: &str) -> Result<Vec<u8>, String> {
    let source = parse_git_index_source(url)?;
    tokio::time::timeout(GIT_FETCH_TIMEOUT, read_git_index_file(&source))
        .await
        .map_err(|_| format!("fetching {url} timed out"))?
}

async fn fetch_index_uncached(url: &str) -> Result<Value, String> {
    let bytes = if url.starts_with("git+") {
        fetch_git_index_bytes(url).await?
    } else {
        fetch_http_index_bytes(url).await?
    };
    if bytes.len() > MAX_INDEX_BYTES {
        return Err(format!(
            "{url} exceeds the {MAX_INDEX_BYTES}-byte index limit"
        ));
    }
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("{url} is not valid JSON: {error}"))?;
    validate_index(&value, url)?;
    Ok(value)
}

struct IndexFetch {
    result: Result<Value, String>,
    cache_hit: bool,
    elapsed: Duration,
    upstream_attempt: u32,
}

fn cached_index(url: &str, accept_cached_error: bool) -> Option<Result<Value, String>> {
    let guard = cache().lock().unwrap_or_else(|error| error.into_inner());
    let entry = guard.get(url)?;
    let ttl = if entry.result.is_ok() {
        CACHE_TTL
    } else if accept_cached_error {
        NEGATIVE_CACHE_TTL
    } else {
        return None;
    };
    (entry.at.elapsed() < ttl).then(|| entry.result.clone())
}

/// Fetches an index, reusing a fresh cached payload. Successful payloads live
/// for [`CACHE_TTL`]; failures only for [`NEGATIVE_CACHE_TTL`]. Callers that
/// must act on the current index (preview/install) pass
/// `accept_cached_error = false` so a short-lived failure never blocks them.
async fn fetch_index_with(url: &str, refresh: bool, accept_cached_error: bool) -> IndexFetch {
    let started = Instant::now();
    if !refresh && let Some(result) = cached_index(url, accept_cached_error) {
        return IndexFetch {
            result,
            cache_hit: true,
            elapsed: started.elapsed(),
            upstream_attempt: 0,
        };
    }
    let result = fetch_index_uncached(url).await;
    let elapsed = started.elapsed();
    {
        let mut guard = cache().lock().unwrap_or_else(|error| error.into_inner());
        guard.insert(
            url.to_owned(),
            CacheEntry {
                at: Instant::now(),
                result: result.clone(),
            },
        );
    }
    IndexFetch {
        result,
        cache_hit: false,
        elapsed,
        upstream_attempt: 1,
    }
}

#[cfg(test)]
async fn fetch_index(url: &str, refresh: bool) -> Result<Value, String> {
    fetch_index_with(url, refresh, true).await.result
}

/// One structured line describing a failed market request (I2-06): route,
/// redacted index URL, reason, cache hit/miss, duration and whether an
/// upstream attempt was made. Exposed for the format unit test.
fn market_failure_line(
    route: &str,
    url: &str,
    reason: &str,
    cache_hit: bool,
    elapsed: Duration,
    upstream_attempt: u32,
) -> String {
    let reason: String = reason
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .take(400)
        .collect();
    format!(
        "market request failed route={route} url={} reason={reason} cache={} duration_ms={} upstream_attempt={upstream_attempt}",
        redact_index_source(url),
        if cache_hit { "hit" } else { "miss" },
        elapsed.as_millis()
    )
}

fn log_market_failure(
    route: &str,
    url: &str,
    reason: &str,
    cache_hit: bool,
    elapsed: Duration,
    upstream_attempt: u32,
) {
    tracing::error!(
        target: "dshr::plugin_market",
        "{}",
        market_failure_line(route, url, reason, cache_hit, elapsed, upstream_attempt)
    );
}

fn object<'a>(value: &'a Value, path: &str) -> Result<&'a Map<String, Value>, String> {
    value
        .as_object()
        .ok_or_else(|| format!("{path} must be an object"))
}

fn nonempty_string<'a>(value: &'a Value, path: &str) -> Result<&'a str, String> {
    value
        .as_str()
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| format!("{path} must be a non-empty string"))
}

fn localized(value: &Value, path: &str) -> Result<(), String> {
    if value.is_string() {
        return nonempty_string(value, path).map(|_| ());
    }
    let entries = object(value, path)?;
    for (language, member) in entries {
        if !valid_language_id(language) {
            return Err(format!(
                "{path}.{language} must be keyed by a lowercase language id"
            ));
        }
        nonempty_string(member, &format!("{path}.{language}"))?;
    }
    if !entries.contains_key("en") {
        return Err(format!("{path} must contain en"));
    }
    Ok(())
}

fn valid_language_id(text: &str) -> bool {
    let mut parts = text.split('-');
    let Some(first) = parts.next() else {
        return false;
    };
    if !(2..=8).contains(&first.len()) || !first.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return false;
    }
    parts.all(|part| {
        (1..=8).contains(&part.len())
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    })
}

fn http_url_with(value: &Value, path: &str, protocols: &[&str]) -> Result<reqwest::Url, String> {
    let text = nonempty_string(value, path)?;
    let url = reqwest::Url::parse(text).map_err(|_| format!("{path} must be an absolute URL"))?;
    if !protocols.contains(&url.scheme()) {
        return Err(format!("{path} must use {}", protocols.join(" or ")));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(format!("{path} must not contain credentials"));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(format!("{path} must not contain a query or fragment"));
    }
    Ok(url)
}

fn validate_homepage(value: &Value, path: &str) -> Result<(), String> {
    let text = nonempty_string(value, path)?;
    let url = reqwest::Url::parse(text).map_err(|_| format!("{path} must be an absolute URL"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(format!("{path} must use https: or http:"));
    }
    Ok(())
}

fn validate_icon(value: &Value, path: &str, index_url: &str) -> Result<(), String> {
    let text = nonempty_string(value, path)?;
    if text.starts_with("data:") {
        let Some((meta, payload)) = text.split_once(',') else {
            return Err(format!("{path} must be a base64 data URL"));
        };
        if !matches!(
            meta,
            "data:image/svg+xml;base64"
                | "data:image/png;base64"
                | "data:image/jpeg;base64"
                | "data:image/webp;base64"
        ) {
            return Err(format!("{path} must be an SVG, PNG, JPEG or WebP data URL"));
        }
        if payload.is_empty() {
            return Err(format!(
                "{path} must be a base64 SVG, PNG, JPEG, or WebP data URL"
            ));
        }
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(payload)
            .map_err(|_| format!("{path} has invalid base64 payload"))?;
        if decoded.len() > MAX_INLINE_ICON_BYTES {
            return Err(format!(
                "{path} inline icon exceeds {MAX_INLINE_ICON_BYTES} bytes"
            ));
        }
        return Ok(());
    }
    let base = reqwest::Url::parse(index_url).map_err(|_| "invalid index URL".to_owned())?;
    let is_git = base.scheme().starts_with("git+");
    let resolved = if is_git {
        reqwest::Url::parse(text).map_err(|_| {
            format!("{path} must be an absolute HTTPS URL or a data URL for git indexes")
        })?
    } else {
        base.join(text)
            .map_err(|_| format!("{path} must be a URL reference"))?
    };
    if resolved.scheme() != "https"
        && (is_git
            || resolved.origin().ascii_serialization() != base.origin().ascii_serialization())
    {
        return Err(format!(
            "{path} must resolve to https:// or the index origin"
        ));
    }
    Ok(())
}

fn validate_repository(value: &Value, path: &str) -> Result<(), String> {
    let repository = object(value, path)?;
    let url = repository
        .get("url")
        .ok_or_else(|| format!("{path}.url is required"))?;
    http_url_with(url, &format!("{path}.url"), &["http", "https"])?;
    if let Some(directory) = repository.get("directory") {
        let text = nonempty_string(directory, &format!("{path}.directory"))?;
        validate_relative_path(text, &format!("{path}.directory"))?;
    }
    Ok(())
}

fn validate_relative_path(value: &str, path: &str) -> Result<(), String> {
    if value.starts_with('/') || value.ends_with('/') || value.contains('\\') {
        return Err(format!("{path} must be a relative POSIX path"));
    }
    for segment in value.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(format!("{path} must not contain empty or dot segments"));
        }
        if !segment.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '@' | '+' | '-')
        }) {
            return Err(format!("{path} contains an invalid path segment"));
        }
    }
    Ok(())
}

fn validate_declaration(value: &Value, path: &str, sort: bool) -> Result<(), String> {
    let declaration = object(value, path)?;
    let title = declaration
        .get("title")
        .ok_or_else(|| format!("{path}.title is required"))?;
    localized(title, &format!("{path}.title"))?;
    if sort {
        match declaration.get("order").and_then(Value::as_str) {
            Some("asc" | "desc") => {}
            _ => return Err(format!("{path}.order must be \"asc\" or \"desc\"")),
        }
    }
    Ok(())
}

fn validate_declarations(
    metadata: &Map<String, Value>,
    key: &str,
    path: &str,
    sort: bool,
) -> Result<BTreeSet<String>, String> {
    let Some(group) = metadata.get(key) else {
        return Ok(BTreeSet::new());
    };
    let entries = object(group, &format!("{path}.{key}"))?;
    let mut ids = BTreeSet::new();
    for (id, value) in entries {
        if id.is_empty() {
            return Err(format!("{path}.{key} must not declare an empty id"));
        }
        validate_declaration(value, &format!("{path}.{key}.{id}"), sort)?;
        ids.insert(id.clone());
    }
    Ok(ids)
}

type MetadataDeclarations = (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>);

fn validate_metadata(metadata: Option<&Value>, path: &str) -> Result<MetadataDeclarations, String> {
    let Some(metadata) = metadata else {
        return Ok((BTreeSet::new(), BTreeSet::new(), BTreeSet::new()));
    };
    let object = object(metadata, path)?;
    let categories = validate_declarations(object, "categories", path, false)?;
    let labels = validate_declarations(object, "labels", path, false)?;
    let sort_keys = validate_declarations(object, "sortKeys", path, true)?;
    Ok((categories, labels, sort_keys))
}

fn validate_plugin(
    plugin: &Value,
    path: &str,
    index_url: &str,
    categories: &BTreeSet<String>,
    labels: &BTreeSet<String>,
    sort_keys: &BTreeSet<String>,
) -> Result<(), String> {
    let plugin = object(plugin, path)?;
    let name = plugin
        .get("name")
        .ok_or_else(|| format!("{path}.name is required"))?;
    let name = nonempty_string(name, &format!("{path}.name"))?;
    if name.len() > PACKAGE_NAME_MAX_LENGTH || !valid_market_package_name(name) {
        return Err(format!("{path}.name must be a valid npm package name"));
    }
    if let Some(title) = plugin.get("title") {
        localized(title, &format!("{path}.title"))?;
    }
    if let Some(description) = plugin.get("description") {
        localized(description, &format!("{path}.description"))?;
    }
    if let Some(icon) = plugin.get("icon") {
        validate_icon(icon, &format!("{path}.icon"), index_url)?;
    }
    if let Some(author) = plugin.get("author") {
        nonempty_string(author, &format!("{path}.author"))?;
    }
    if let Some(homepage) = plugin.get("homepage") {
        validate_homepage(homepage, &format!("{path}.homepage"))?;
    }
    if let Some(repository) = plugin.get("repository") {
        validate_repository(repository, &format!("{path}.repository"))?;
    }
    validate_plugin_metadata(
        plugin.get("metadata"),
        &format!("{path}.metadata"),
        categories,
        labels,
        sort_keys,
    )?;
    let versions = plugin
        .get("versions")
        .ok_or_else(|| format!("{path}.versions is required"))?
        .as_array()
        .ok_or_else(|| format!("{path}.versions must be an array"))?;
    if versions.is_empty() {
        return Err(format!("{path}.versions must list at least one version"));
    }
    let mut seen_versions = BTreeSet::new();
    for (position, version) in versions.iter().enumerate() {
        let at = format!("{path}.versions[{position}]");
        let version = object(version, &at)?;
        let value = version
            .get("version")
            .ok_or_else(|| format!("{at}.version is required"))?;
        let value = nonempty_string(value, &format!("{at}.version"))?;
        Version::parse(value)
            .map_err(|_| format!("{at}.version must be an exact SemVer version"))?;
        if !seen_versions.insert(value.to_owned()) {
            return Err(format!("{at}.version duplicates {value:?}"));
        }
        let published = version
            .get("publishTimestamp")
            .ok_or_else(|| format!("{at}.publishTimestamp is required"))?;
        let valid_timestamp = published.as_f64().is_some_and(|value| {
            value.is_finite() && value.fract() == 0.0 && (0.0..1e11).contains(&value)
        });
        if !valid_timestamp {
            return Err(format!(
                "{at}.publishTimestamp must be an integer number of Unix seconds in [0, 10^11)"
            ));
        }
        let source = version
            .get("source")
            .ok_or_else(|| format!("{at}.source is required"))?;
        validate_source(source, &format!("{at}.source"))?;
        if let Some(engines) = version.get("engines") {
            validate_engines(engines, &format!("{at}.engines"))?;
        }
    }
    Ok(())
}

fn valid_market_package_name(name: &str) -> bool {
    let (scope, package) = match name.strip_prefix('@') {
        Some(rest) => match rest.split_once('/') {
            Some((scope, package)) => (Some(scope), package),
            None => return false,
        },
        None => (None, name),
    };
    let valid_segment = |segment: &str| {
        let mut characters = segment.chars();
        let Some(first) = characters.next() else {
            return false;
        };
        (first.is_ascii_lowercase() || first.is_ascii_digit())
            && characters.all(|character| {
                character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || matches!(character, '.' | '_' | '~' | '-')
            })
    };
    scope.is_none_or(valid_segment) && valid_segment(package)
}

fn validate_plugin_metadata(
    value: Option<&Value>,
    path: &str,
    categories: &BTreeSet<String>,
    labels: &BTreeSet<String>,
    sort_keys: &BTreeSet<String>,
) -> Result<(), String> {
    let Some(value) = value else {
        return Ok(());
    };
    if value.is_null() {
        return Ok(());
    }
    let metadata = object(value, path)?;
    if let Some(category) = metadata.get("category")
        && !category.is_null()
    {
        let id = nonempty_string(category, &format!("{path}.category"))?;
        if !categories.contains(id) {
            return Err(format!("{path}.category references undeclared id {id:?}"));
        }
    }
    if let Some(keywords) = metadata.get("keywords")
        && !keywords.is_null()
    {
        let list = keywords
            .as_array()
            .ok_or_else(|| format!("{path}.keywords must be an array"))?;
        for (position, keyword) in list.iter().enumerate() {
            if !keyword.is_string() {
                return Err(format!("{path}.keywords[{position}] must be a string"));
            }
        }
    }
    if let Some(list) = metadata.get("labels")
        && !list.is_null()
    {
        let list = list
            .as_array()
            .ok_or_else(|| format!("{path}.labels must be an array"))?;
        let mut seen = BTreeSet::new();
        for (position, label) in list.iter().enumerate() {
            let id = nonempty_string(label, &format!("{path}.labels[{position}]"))?;
            if !labels.contains(id) {
                return Err(format!(
                    "{path}.labels[{position}] references undeclared id {id:?}"
                ));
            }
            if !seen.insert(id) {
                return Err(format!("{path}.labels must not repeat a label"));
            }
        }
    }
    if let Some(values) = metadata.get("sortKeys")
        && !values.is_null()
    {
        let values = object(values, &format!("{path}.sortKeys"))?;
        for (id, value) in values {
            if !sort_keys.contains(id) {
                return Err(format!(
                    "{path}.sortKeys.{id} references undeclared id {id:?}"
                ));
            }
            if !value.is_null() && !value.as_f64().is_some_and(f64::is_finite) {
                return Err(format!(
                    "{path}.sortKeys.{id} must be a finite number or null"
                ));
            }
        }
    }
    Ok(())
}

fn validate_engines(value: &Value, path: &str) -> Result<(), String> {
    let engines = object(value, path)?;
    if let Some(dsh) = engines.get("dsh") {
        let range = nonempty_string(dsh, &format!("{path}.dsh"))?;
        if range.starts_with("workspace:") {
            return Err(format!("{path}.dsh must not be a workspace: range"));
        }
        if NodeRange::parse(range).is_err() {
            return Err(format!("{path}.dsh must be a SemVer range"));
        }
    }
    Ok(())
}

fn validate_source(source: &Value, path: &str) -> Result<(), String> {
    let source = object(source, path)?;
    match source.get("type").and_then(Value::as_str) {
        Some("npm") => {
            if let Some(registry) = source.get("registry") {
                http_url_with(registry, &format!("{path}.registry"), &["http", "https"])?;
            }
            Ok(())
        }
        Some("git") => {
            let commit = source
                .get("commit")
                .ok_or_else(|| format!("{path}.commit is required"))?;
            let commit = nonempty_string(commit, &format!("{path}.commit"))?;
            if commit.len() != 40
                || !commit
                    .chars()
                    .all(|character| matches!(character, '0'..='9' | 'a'..='f'))
            {
                return Err(format!(
                    "{path}.commit must be a lowercase 40-hex-digit commit SHA"
                ));
            }
            let url = source
                .get("url")
                .ok_or_else(|| format!("{path}.url is required"))?;
            validate_git_source_url(url, &format!("{path}.url"))?;
            if let Some(path_value) = source.get("path") {
                let relative = nonempty_string(path_value, &format!("{path}.path"))?;
                validate_relative_path(relative, &format!("{path}.path"))?;
            }
            Ok(())
        }
        _ => Err(format!("{path}.type must be \"npm\" or \"git\"")),
    }
}

fn validate_git_source_url(value: &Value, path: &str) -> Result<(), String> {
    let text = nonempty_string(value, path)?;
    let url = http_url_with(value, path, &["https"])?;
    if url.as_str() != text {
        return Err(format!("{path} must be a canonical URL"));
    }
    let segments: Vec<&str> = url.path().trim_start_matches('/').split('/').collect();
    if segments.len() < 2 || segments.iter().any(|segment| segment.is_empty()) {
        return Err(format!(
            "{path} must name a repository with at least two path segments"
        ));
    }
    let lower = url.path().to_ascii_lowercase();
    if lower.ends_with(".tgz") || lower.ends_with(".tar.gz") {
        return Err(format!("{path} must name a repository, not a tarball"));
    }
    Ok(())
}

/// Validates one format-1 plugin market index document. Unknown fields are
/// ignored; known fields and source discriminators follow the DSH format rules.
pub(crate) fn validate_index(value: &Value, index_url: &str) -> Result<(), String> {
    let root = object(value, "$")?;
    if root.get("format").and_then(Value::as_f64) != Some(1.0) {
        return Err("$.format must be 1".to_owned());
    }
    let title = root
        .get("title")
        .ok_or_else(|| "$.title is required".to_owned())?;
    localized(title, "$.title")?;
    if let Some(description) = root.get("description") {
        localized(description, "$.description")?;
    }
    let (categories, labels, sort_keys) = validate_metadata(root.get("metadata"), "$.metadata")?;
    let plugins = root
        .get("plugins")
        .ok_or_else(|| "$.plugins is required".to_owned())?
        .as_array()
        .ok_or_else(|| "$.plugins must be an array".to_owned())?;
    let mut names = BTreeSet::new();
    for (position, plugin) in plugins.iter().enumerate() {
        let path = format!("$.plugins[{position}]");
        validate_plugin(plugin, &path, index_url, &categories, &labels, &sort_keys)?;
        let name = plugin
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !names.insert(name.to_owned()) {
            return Err(format!("{path}.name duplicates {name:?}"));
        }
    }
    Ok(())
}

fn localized_text(value: Option<&Value>) -> Option<String> {
    let value = value?;
    if let Some(text) = value.as_str() {
        return Some(text.to_owned());
    }
    let object = value.as_object()?;
    object
        .get("en")
        .and_then(Value::as_str)
        .or_else(|| object.values().find_map(Value::as_str))
        .map(str::to_owned)
}

fn resolved_icon(icon: Option<&Value>, index_url: &str) -> Option<String> {
    let text = icon?.as_str()?;
    if text.starts_with("data:") {
        return Some(text.to_owned());
    }
    let base = reqwest::Url::parse(index_url).ok()?;
    Some(base.join(text).ok()?.to_string())
}

fn install_spec(
    name: &str,
    version: &Map<String, Value>,
) -> Result<(String, Option<String>), String> {
    let version_id = version
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let source = version
        .get("source")
        .and_then(Value::as_object)
        .ok_or_else(|| "version source is not an object".to_owned())?;
    match source.get("type").and_then(Value::as_str) {
        Some("npm") => Ok((
            format!("{name}@{version_id}"),
            source
                .get("registry")
                .and_then(Value::as_str)
                .map(str::to_owned),
        )),
        Some("git") => {
            let url = source
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let repository = if url.ends_with(".git") {
                url.to_owned()
            } else {
                format!("{url}.git")
            };
            let commit = source
                .get("commit")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let path = source
                .get("path")
                .and_then(Value::as_str)
                .map(|path| format!("&path:/{path}"))
                .unwrap_or_default();
            Ok((format!("git+{repository}#{commit}{path}"), None))
        }
        _ => Err("unsupported market source type".to_owned()),
    }
}

/// npm understands git subdirectories with the `::path:` parameter, while the
/// DSH format-1 install target uses pnpm's `&path:/...` spelling. Translate the
/// DSH spec to the npm syntax so monorepo subdirectories install here too.
fn npm_compatible_spec(spec: &str, version: &Map<String, Value>) -> Result<String, String> {
    let source = version
        .get("source")
        .and_then(Value::as_object)
        .ok_or_else(|| "version source is not an object".to_owned())?;
    match source.get("type").and_then(Value::as_str) {
        Some("npm") => Ok(spec.to_owned()),
        Some("git") => {
            let url = source
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let repository = if url.ends_with(".git") {
                url.to_owned()
            } else {
                format!("{url}.git")
            };
            let commit = source
                .get("commit")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let path = source.get("path").and_then(Value::as_str);
            Ok(match path {
                Some(path) => format!("git+{repository}#{commit}::path:{path}"),
                None => format!("git+{repository}#{commit}"),
            })
        }
        _ => Err("unsupported market source type".to_owned()),
    }
}

/// The market often pins an npm-published package to a git commit. GitHub
/// fetches can be slow or flaky, while the same immutable `name@version` is
/// normally available from the npm registry. Use that fast path when the
/// exact published version exists; otherwise keep the index's git spec.
async fn registry_npm_spec_for(name: &str, version: &str) -> Option<String> {
    let url = format!("https://registry.npmjs.org/{name}/{version}");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .ok()?;
    let response = client
        .get(&url)
        .header("User-Agent", "dshr-server")
        .header("Accept", "application/json")
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let value: Value = response.json().await.ok()?;
    let tarball = value
        .get("dist")
        .and_then(|dist| dist.get("tarball"))
        .and_then(Value::as_str)?;
    if tarball.is_empty() {
        return None;
    }
    Some(format!("{name}@{version}"))
}

fn sorted_versions(plugin: &Value) -> Vec<Map<String, Value>> {
    let mut versions: Vec<Map<String, Value>> = plugin["versions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .cloned()
        .collect();
    versions.sort_by(|left, right| {
        let left = left["version"]
            .as_str()
            .and_then(|value| Version::parse(value).ok());
        let right = right["version"]
            .as_str()
            .and_then(|value| Version::parse(value).ok());
        right.cmp(&left)
    });
    versions
}

/// The dshr product version. It is reported separately as `dshrVersion` and is
/// never used to judge `engines.dsh` (which is a DSH API range).
fn product_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Debug, Deserialize)]
struct DshApiProfilesDocument {
    #[allow(dead_code)]
    schema: u32,
    #[allow(dead_code)]
    source: String,
    profiles: Vec<DshApiProfile>,
}

#[derive(Debug, Deserialize)]
struct DshApiProfileReference {
    #[allow(dead_code)]
    repository: String,
    #[allow(dead_code)]
    tag: String,
    #[allow(dead_code)]
    commit: String,
}

/// One supported DSH API generation. `engines.dsh` ranges are matched against
/// these versions (the DSH API surface), never against the dshr product
/// version. The single source of truth is the vendored
/// `assets/vendor/dsh-api-profiles.json`, derived from the vendor reference.
#[derive(Debug, Deserialize)]
struct DshApiProfile {
    #[allow(dead_code)]
    id: String,
    version: String,
    #[allow(dead_code)]
    #[serde(default)]
    reference: Option<DshApiProfileReference>,
}

fn dsh_api_profiles_document() -> &'static DshApiProfilesDocument {
    static DOCUMENT: OnceLock<DshApiProfilesDocument> = OnceLock::new();
    DOCUMENT.get_or_init(|| {
        let document: DshApiProfilesDocument =
            serde_json::from_str(include_str!("../assets/vendor/dsh-api-profiles.json"))
                .expect("crates/server/assets/vendor/dsh-api-profiles.json must be valid JSON");
        assert_eq!(document.schema, 1, "unsupported dsh-api-profiles schema");
        assert!(
            !document.profiles.is_empty(),
            "dsh-api-profiles.json must list at least one DSH API profile"
        );
        document
    })
}

fn dsh_api_profiles() -> &'static [DshApiProfile] {
    &dsh_api_profiles_document().profiles
}

fn api_profile_versions() -> Vec<&'static str> {
    dsh_api_profiles()
        .iter()
        .map(|profile| profile.version.as_str())
        .collect()
}

/// The primary DSH API profile reported as `runtimeVersion`. With several
/// profiles the highest version is primary.
fn primary_api_profile() -> &'static DshApiProfile {
    dsh_api_profiles()
        .iter()
        .max_by_key(|profile| Version::parse(&profile.version).ok())
        .expect("dsh-api-profiles.json lists at least one profile")
}

fn compatibility_map(
    status: &str,
    compatible: Value,
    blocking: bool,
    advisory: bool,
) -> Map<String, Value> {
    let profile = primary_api_profile();
    let mut out = Map::new();
    out.insert("status".to_owned(), json!(status));
    out.insert("compatible".to_owned(), compatible);
    out.insert("blocking".to_owned(), json!(blocking));
    out.insert("advisory".to_owned(), json!(advisory));
    out.insert("runtimeVersion".to_owned(), json!(profile.version));
    out.insert("apiProfiles".to_owned(), json!(api_profile_versions()));
    out
}

fn compatibility_of(version: &Map<String, Value>) -> Value {
    let range = version
        .get("engines")
        .and_then(Value::as_object)
        .and_then(|engines| engines.get("dsh"))
        .and_then(Value::as_str);
    let Some(range) = range else {
        return Value::Object(compatibility_map("unknown", Value::Null, false, true));
    };
    let matched = if range.trim().is_empty() {
        None
    } else {
        dsh_api_profiles()
            .iter()
            .find(|profile| range_allows_exact(range, &profile.version))
    };
    match matched {
        Some(profile) => {
            let mut out = compatibility_map("declared-compatible", Value::Bool(true), false, false);
            out.insert("matchedProfile".to_owned(), json!(profile.version));
            Value::Object(out)
        }
        None => {
            let mut out = compatibility_map("advisory-mismatch", Value::Bool(false), false, true);
            out.insert("requirements".to_owned(), json!({"engines.dsh": range}));
            out.insert("exempted".to_owned(), json!(false));
            Value::Object(out)
        }
    }
}

struct LegacyHostOverlay {
    name: &'static str,
    requirements: &'static [(&'static str, &'static str)],
    reason: &'static str,
    owner: &'static str,
}

/// Migration overlay for packages whose manifest does not yet declare
/// `dsh.capabilities`. Its requirements flow through the same host-capability
/// evaluation as explicit declarations, so the block disappears automatically
/// once the host advertises the listed contracts.
const LEGACY_HOST_OVERLAYS: &[LegacyHostOverlay] = &[LegacyHostOverlay {
    name: "@nanmicoder/dsh-agent-teams",
    requirements: &[("connection", ">=1.0.0"), ("subagents", ">=1.0.0")],
    reason: "requires the full DSH host-service set (connection and the complete subagent contract), which dshr does not provide (C-full boundary; see docs/COMPATIBILITY.md)",
    owner: "dshr-host",
}];

fn legacy_host_overlay(name: &str) -> Option<&'static LegacyHostOverlay> {
    LEGACY_HOST_OVERLAYS
        .iter()
        .find(|overlay| overlay.name == name)
}

fn legacy_requirements(name: &str) -> Vec<Requirement> {
    legacy_host_overlay(name)
        .map(|overlay| {
            overlay
                .requirements
                .iter()
                .map(|(id, range)| Requirement {
                    id: (*id).to_owned(),
                    range: (*range).to_owned(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn capability_blocked(block: CapabilityBlock) -> Value {
    let mut out = compatibility_map("capability-blocked", Value::Bool(false), true, false);
    out.insert("reason".to_owned(), json!(block.reason));
    out.insert("missing".to_owned(), json!(block.missing));
    out.insert("owner".to_owned(), json!(block.owner));
    Value::Object(out)
}

/// Marketplace compatibility from `engines.dsh` is advisory: it only declares
/// the DSH API the plugin expects. Real blockers are known missing host
/// capabilities: curated official verdicts, explicit `dsh.capabilities`
/// requirements and the legacy package overlay all use the same
/// `capability-blocked` payload.
fn compatibility_for_plugin(name: &str, version: &Map<String, Value>) -> Value {
    if let Some(block) = crate::plugin_control::official_block(name) {
        return capability_blocked(block);
    }
    let declared = requirements_from_declaration(version.get("capabilities"));
    let legacy = legacy_host_overlay(name);
    let legacy_reqs = legacy_requirements(name);
    let mut requirements = declared;
    requirements.extend(legacy_reqs.iter().cloned());
    if let Some(mut block) = evaluate(&requirements) {
        // The legacy overlay owns the reason/owner whenever its requirements
        // contribute a missing capability; otherwise the declaration does.
        if let Some(overlay) = legacy
            && evaluate(&legacy_reqs).is_some()
        {
            block.reason = overlay.reason.to_owned();
            block.owner = overlay.owner.to_owned();
        }
        return capability_blocked(block);
    }
    compatibility_of(version)
}

fn is_blocked(name: &str, version: &Map<String, Value>) -> bool {
    compatibility_for_plugin(name, version)["blocking"] == Value::Bool(true)
}

/// Only a capability block refuses an install; `engines.dsh` mismatches and
/// unknown compatibility are advisory. An explicit `force: true` overrides a
/// capability block.
fn capability_gate_error(
    name: &str,
    version: &str,
    compatibility: &Value,
    force: bool,
) -> Option<String> {
    if compatibility["blocking"] != Value::Bool(true) || force {
        return None;
    }
    let reason = compatibility
        .get("reason")
        .and_then(Value::as_str)
        .filter(|reason| !reason.is_empty())
        .unwrap_or("missing host capabilities");
    Some(format!(
        "{name}@{version} is not compatible with dshr: {reason}"
    ))
}

/// Whether an install actually bypassed a capability block (and should be
/// reported as `forced`). `force` on advisory/unknown/declared targets is a
/// no-op.
fn install_was_forced(compatibility: &Value, force: bool) -> bool {
    force && compatibility["blocking"] == Value::Bool(true)
}

fn version_is_stable(version: &Map<String, Value>) -> bool {
    version
        .get("version")
        .and_then(Value::as_str)
        .and_then(|value| Version::parse(value).ok())
        .is_some_and(|version| version.pre.is_empty())
}

/// Pick the first stable candidate, otherwise the first candidate. Candidates
/// arrive in semver-descending order (`sorted_versions`).
fn preferred_candidate<'a>(candidates: &[&'a Map<String, Value>]) -> Option<&'a str> {
    candidates
        .iter()
        .find(|version| version_is_stable(version))
        .or_else(|| candidates.first())?
        .get("version")
        .and_then(Value::as_str)
}

/// The default version is the highest stable non-capability-blocked version,
/// otherwise the highest non-blocked prerelease. Advisory `engines.dsh`
/// mismatches and unknown compatibility are eligible; capability-blocked
/// versions are skipped.
fn default_version(name: &str, versions: &[Map<String, Value>]) -> Option<String> {
    let candidates: Vec<&Map<String, Value>> = versions
        .iter()
        .filter(|version| !is_blocked(name, version))
        .collect();
    preferred_candidate(&candidates).map(str::to_owned)
}

fn normalized_source(source: Option<&Value>) -> Value {
    let Some(source) = source.and_then(Value::as_object) else {
        return Value::Null;
    };
    match source.get("type").and_then(Value::as_str) {
        Some("npm") => {
            let mut out = Map::new();
            out.insert("type".to_owned(), json!("npm"));
            if let Some(registry) = source.get("registry").and_then(Value::as_str) {
                out.insert("registry".to_owned(), json!(registry));
            }
            Value::Object(out)
        }
        Some("git") => {
            let mut out = Map::new();
            out.insert("type".to_owned(), json!("git"));
            for key in ["url", "commit", "path"] {
                if let Some(value) = source.get(key).and_then(Value::as_str) {
                    out.insert(key.to_owned(), json!(value));
                }
            }
            Value::Object(out)
        }
        _ => Value::Null,
    }
}

fn normalized_engines(version: &Map<String, Value>) -> Value {
    let mut out = Map::new();
    if let Some(range) = version
        .get("engines")
        .and_then(Value::as_object)
        .and_then(|engines| engines.get("dsh"))
        .and_then(Value::as_str)
    {
        out.insert("dsh".to_owned(), json!(range));
    }
    Value::Object(out)
}

fn normalized_plugin_metadata(plugin: &Map<String, Value>) -> Value {
    let metadata = plugin.get("metadata").and_then(Value::as_object);
    let mut out = Map::new();
    if let Some(category) = metadata
        .and_then(|metadata| metadata.get("category"))
        .filter(|value| !value.is_null())
        .and_then(Value::as_str)
    {
        out.insert("category".to_owned(), json!(category));
    }
    let keywords = metadata
        .and_then(|metadata| metadata.get("keywords"))
        .filter(|value| !value.is_null())
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    out.insert("keywords".to_owned(), Value::Array(keywords));
    let labels = metadata
        .and_then(|metadata| metadata.get("labels"))
        .filter(|value| !value.is_null())
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    out.insert("labels".to_owned(), Value::Array(labels));
    let mut sort_values = Map::new();
    if let Some(values) = metadata
        .and_then(|metadata| metadata.get("sortKeys"))
        .filter(|value| !value.is_null())
        .and_then(Value::as_object)
    {
        for (id, value) in values {
            if !value.is_null() {
                sort_values.insert(id.clone(), value.clone());
            }
        }
    }
    out.insert("sortKeys".to_owned(), Value::Object(sort_values));
    Value::Object(out)
}

fn plugin_view(plugin: &Map<String, Value>, index_url: &str, installed: &HashSet<String>) -> Value {
    let name = plugin["name"].as_str().unwrap_or_default();
    let versions = sorted_versions(&Value::Object(plugin.clone()));
    let version_rows: Vec<Value> = versions
        .iter()
        .map(|version| {
            let (spec, registry) = install_spec(name, version).unwrap_or_default();
            let install = match &registry {
                Some(registry) => json!({"spec": spec, "registry": registry}),
                None => json!({"spec": spec}),
            };
            json!({
                "version": version.get("version"),
                "publishTimestamp": version.get("publishTimestamp"),
                "source": normalized_source(version.get("source")),
                "engines": normalized_engines(version),
                "spec": spec,
                "registry": registry,
                "install": install,
                "compatibility": compatibility_for_plugin(name, version),
            })
        })
        .collect();
    let metadata = normalized_plugin_metadata(plugin);
    json!({
        "name": name,
        "title": localized_text(plugin.get("title")).unwrap_or_else(|| name.to_owned()),
        "description": localized_text(plugin.get("description")).unwrap_or_default(),
        "icon": resolved_icon(plugin.get("icon"), index_url),
        "author": plugin.get("author").and_then(Value::as_str).unwrap_or_default(),
        "homepage": plugin.get("homepage").and_then(Value::as_str).unwrap_or_default(),
        "repository": plugin.get("repository").cloned().unwrap_or(Value::Null),
        "category": metadata.get("category").cloned().unwrap_or(Value::Null),
        "labels": metadata.get("labels").cloned().unwrap_or_else(|| json!([])),
        "keywords": metadata.get("keywords").cloned().unwrap_or_else(|| json!([])),
        "metadata": metadata,
        "defaultVersion": default_version(name, &versions),
        "versions": version_rows,
        "installed": installed.contains(name),
    })
}

fn plugin_search_fields(
    index: &Map<String, Value>,
    plugin: &Map<String, Value>,
) -> Vec<(String, f64)> {
    let mut fields = Vec::new();
    let mut push = |text: &str, weight: f64| {
        if !text.is_empty() {
            fields.push((text.to_lowercase(), weight));
        }
    };
    if let Some(name) = plugin.get("name").and_then(Value::as_str) {
        push(name, 3.0);
    }
    if let Some(author) = plugin.get("author").and_then(Value::as_str) {
        push(author, 1.0);
    }
    for key in ["title", "description"] {
        let weight = if key == "title" { 3.0 } else { 1.0 };
        if let Some(value) = plugin.get(key) {
            if let Some(text) = localized_text(Some(value)) {
                push(&text, weight);
            }
            if let Some(object) = value.as_object() {
                for text in object.values().filter_map(Value::as_str) {
                    push(text, weight);
                }
            }
        }
    }
    if let Some(meta) = plugin.get("metadata").and_then(Value::as_object) {
        if let Some(keywords) = meta.get("keywords").and_then(Value::as_array) {
            for keyword in keywords.iter().filter_map(Value::as_str) {
                push(keyword, 2.0);
            }
        }
        for (field, collection) in [("category", "categories"), ("labels", "labels")] {
            let declared = index
                .get("metadata")
                .and_then(|value| value.get(collection))
                .and_then(Value::as_object);
            let Some(declared) = declared else {
                continue;
            };
            let ids: Vec<&str> = match field {
                "category" => meta
                    .get("category")
                    .and_then(Value::as_str)
                    .into_iter()
                    .collect(),
                _ => meta
                    .get("labels")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect(),
            };
            for id in ids {
                if let Some(title) = declared
                    .get(id)
                    .and_then(|value| value.get("title"))
                    .and_then(|value| localized_text(Some(value)))
                {
                    push(&title, 1.0);
                }
            }
        }
    }
    fields
}

fn plugin_matches(
    index: &Map<String, Value>,
    plugin: &Map<String, Value>,
    query: &str,
    category: Option<&str>,
    labels: &[String],
) -> Option<f64> {
    let metadata = plugin.get("metadata").and_then(Value::as_object);
    if let Some(category) = category
        && metadata
            .and_then(|meta| meta.get("category"))
            .and_then(Value::as_str)
            != Some(category)
    {
        return None;
    }
    for label in labels {
        if !metadata
            .and_then(|meta| meta.get("labels"))
            .and_then(Value::as_array)
            .is_some_and(|values| values.iter().any(|value| value.as_str() == Some(label)))
        {
            return None;
        }
    }
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.is_empty() {
        return Some(0.0);
    }
    let fields = plugin_search_fields(index, plugin);
    let mut score = 0.0;
    for token in &tokens {
        let mut best: Option<f64> = None;
        for (text, weight) in &fields {
            if text.contains(token) {
                best = Some(best.map_or(*weight, |current| current.max(*weight)));
            }
        }
        let weight = best?;
        score += weight;
    }
    Some(score)
}

fn latest_publish_timestamp(plugin: &Map<String, Value>) -> f64 {
    plugin
        .get("versions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter_map(|version| version.get("publishTimestamp").and_then(Value::as_f64))
        .fold(f64::NEG_INFINITY, f64::max)
}

fn sort_key_value(plugin: &Map<String, Value>, id: &str) -> Option<f64> {
    plugin
        .get("metadata")
        .and_then(Value::as_object)
        .and_then(|metadata| metadata.get("sortKeys"))
        .and_then(Value::as_object)
        .and_then(|sort_keys| sort_keys.get(id))
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
}

fn sort_key_default_ascending(index: &Map<String, Value>, id: &str) -> bool {
    index
        .get("metadata")
        .and_then(Value::as_object)
        .and_then(|metadata| metadata.get("sortKeys"))
        .and_then(Value::as_object)
        .and_then(|sort_keys| sort_keys.get(id))
        .and_then(Value::as_object)
        .and_then(|declaration| declaration.get("order"))
        .and_then(Value::as_str)
        .is_some_and(|order| order == "asc")
}

struct MarketSettings {
    allow_insecure: bool,
    raw_indexes: Vec<String>,
}

fn market_settings(state: &AppState) -> MarketSettings {
    // Prefer the merged config so the default DSH.SO source, profile/bundle
    // layers and user overrides are honoured. An invalid config (for example a
    // hand-written http:// source without opt-in) still has to be listed with
    // its validation error, so fall back to the raw user layer for reporting.
    let plugins = dshr_config::ConfigLoader::new(&state.config.home, &state.config.profile)
        .load()
        .ok()
        .and_then(|loaded| serde_json::to_value(loaded.config.plugins).ok())
        .or_else(|| {
            dshr_config::read_user_config(&state.config.home)
                .get("plugins")
                .cloned()
        })
        .unwrap_or_else(
            || serde_json::json!({"market_indexes": [dshr_config::DEFAULT_MARKET_INDEX]}),
        );
    let allow_insecure = plugins
        .get("allow_insecure_market_indexes")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let raw_indexes = plugins
        .get("market_indexes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    MarketSettings {
        allow_insecure,
        raw_indexes,
    }
}

fn configured_indexes(state: &AppState) -> Vec<String> {
    let settings = market_settings(state);
    let mut seen = BTreeSet::new();
    settings
        .raw_indexes
        .iter()
        .filter_map(|url| normalize_index_url(url, settings.allow_insecure).ok())
        .filter(|url| seen.insert(url.clone()))
        .collect()
}

fn is_plain_http(url: &str) -> bool {
    url.trim()
        .get(..7)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("http://"))
}

fn installed_names(state: &AppState) -> HashSet<String> {
    // Prefer the live supervisor: a just-installed plugin is reconciled there
    // before the startup config snapshot changes.
    if let Some(manager) = state.config.plugins.as_ref() {
        return manager
            .statuses()
            .into_iter()
            .map(|plugin| plugin.name)
            .collect();
    }
    state
        .config
        .cordis_plugins
        .iter()
        .map(|(name, _enabled)| name.clone())
        .collect()
}

fn index_metadata(index: &Map<String, Value>) -> Value {
    let metadata = index.get("metadata").and_then(Value::as_object);
    let group = |collection: &str| -> Value {
        let mut out = Map::new();
        for (id, value) in metadata
            .and_then(|metadata| metadata.get(collection))
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let Some(declaration) = value.as_object() else {
                continue;
            };
            let mut entry = Map::new();
            if let Some(title) = declaration.get("title") {
                entry.insert("title".to_owned(), title.clone());
            }
            if collection == "sortKeys"
                && let Some(order) = declaration.get("order")
            {
                entry.insert("order".to_owned(), order.clone());
            }
            out.insert(id.clone(), Value::Object(entry));
        }
        Value::Object(out)
    };
    json!({
        "categories": group("categories"),
        "labels": group("labels"),
        "sortKeys": group("sortKeys"),
    })
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct IndexesQuery {
    #[serde(default)]
    refresh: Option<bool>,
}

pub(crate) async fn list_indexes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<IndexesQuery>,
) -> Result<Json<Value>, ApiError> {
    authorize(&state, &headers, None).map_err(|status| api_error(status, "unauthorized"))?;
    let language = errors::request_language(&state);
    let settings = market_settings(&state);
    let refresh = query.refresh.unwrap_or(false);
    let mut indexes = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in &settings.raw_indexes {
        let (url, insecure, invalid) = match normalize_index_url(raw, settings.allow_insecure) {
            Ok(url) => {
                if !seen.insert(url.clone()) {
                    continue;
                }
                (url, false, None)
            }
            Err(error) => {
                let url = redact_index_source(raw);
                if !seen.insert(url.clone()) {
                    continue;
                }
                (url, is_plain_http(raw), Some(error))
            }
        };
        if let Some(error) = invalid {
            let localized = errors::error_fields(language, StatusCode::BAD_REQUEST, &error);
            indexes.push(json!({
                "url": url,
                "title": "",
                "description": "",
                "plugin_count": 0,
                "insecure": insecure,
                "error": error,
                "code": localized["code"],
                "message": localized["message"],
                "message_key": localized["message_key"],
            }));
            continue;
        }
        let fetched = fetch_index_with(&url, refresh, true).await;
        let entry = match fetched.result {
            Ok(index) => {
                let root = index.as_object().cloned().unwrap_or_default();
                let count = root
                    .get("plugins")
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len);
                json!({
                    "url": url,
                    "title": localized_text(root.get("title")).unwrap_or_default(),
                    "description": localized_text(root.get("description")).unwrap_or_default(),
                    "plugin_count": count,
                    "insecure": insecure,
                    "error": null,
                })
            }
            Err(error) => {
                log_market_failure(
                    "/v1/plugins/market/indexes",
                    &url,
                    &error,
                    fetched.cache_hit,
                    fetched.elapsed,
                    fetched.upstream_attempt,
                );
                let localized = errors::error_fields(language, StatusCode::BAD_GATEWAY, &error);
                json!({
                    "url": url,
                    "title": "",
                    "description": "",
                    "plugin_count": 0,
                    "insecure": insecure,
                    "error": error,
                    "code": localized["code"],
                    "message": localized["message"],
                    "message_key": localized["message_key"],
                })
            }
        };
        indexes.push(entry);
    }
    Ok(Json(json!({
        "indexes": indexes,
        "allow_insecure_market_indexes": settings.allow_insecure,
    })))
}

#[derive(Debug, Deserialize)]
pub(crate) struct SetIndexes {
    indexes: Vec<String>,
}

pub(crate) async fn set_indexes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SetIndexes>,
) -> Result<Json<Value>, ApiError> {
    authorize(&state, &headers, None).map_err(|status| api_error(status, "unauthorized"))?;
    let allow_insecure = market_settings(&state).allow_insecure;
    let mut normalized = Vec::new();
    let mut seen = BTreeSet::new();
    for raw in &body.indexes {
        let url = normalize_index_url(raw, allow_insecure)
            .map_err(|error| api_error(StatusCode::BAD_REQUEST, error))?;
        if !seen.insert(url.clone()) {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                format!("index source listed twice: {url}"),
            ));
        }
        normalized.push(url);
    }
    let _guard = state.settings_lock().await;
    let mut config = dshr_config::read_user_config(&state.config.home);
    if !config.is_object() {
        config = json!({});
    }
    let root = config
        .as_object_mut()
        .ok_or_else(|| api_error(StatusCode::INTERNAL_SERVER_ERROR, "config is not an object"))?;
    let plugins = root
        .entry("plugins".to_owned())
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "plugins is not an object"))?;
    plugins.insert("market_indexes".into(), json!(normalized));
    dshr_config::write_user_config(&state.config.home, &config)
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    Ok(Json(json!({
        "ok": true,
        "indexes": normalized,
        "allow_insecure_market_indexes": allow_insecure,
    })))
}

#[derive(Debug, Deserialize)]
pub(crate) struct IndexQuery {
    url: String,
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    labels: Option<String>,
    #[serde(default)]
    sort: Option<String>,
    #[serde(default)]
    direction: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
    #[serde(default)]
    offset: Option<usize>,
    #[serde(default)]
    refresh: Option<bool>,
}

pub(crate) async fn search_index(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<IndexQuery>,
) -> Result<Json<Value>, ApiError> {
    authorize(&state, &headers, None).map_err(|status| api_error(status, "unauthorized"))?;
    let IndexQuery {
        url,
        q,
        text,
        category,
        label,
        labels,
        sort,
        direction,
        limit,
        offset,
        refresh,
    } = query;
    let allow_insecure = market_settings(&state).allow_insecure;
    let url = normalize_index_url(&url, allow_insecure)
        .map_err(|error| api_error(StatusCode::BAD_REQUEST, error))?;
    if !configured_indexes(&state).contains(&url) {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "index URL is not a configured source",
        ));
    }
    let fetched = fetch_index_with(&url, refresh.unwrap_or(false), true).await;
    let index = fetched.result.map_err(|error| {
        log_market_failure(
            "/v1/plugins/market/index",
            &url,
            &error,
            fetched.cache_hit,
            fetched.elapsed,
            fetched.upstream_attempt,
        );
        api_error(StatusCode::BAD_GATEWAY, error)
    })?;
    let root = index
        .as_object()
        .ok_or_else(|| api_error(StatusCode::BAD_GATEWAY, "index is not an object"))?;
    let direction = match direction.as_deref().map(str::trim) {
        None | Some("") => None,
        Some("asc") => Some(true),
        Some("desc") => Some(false),
        Some(other) => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                format!("direction must be \"asc\" or \"desc\", not {other:?}"),
            ));
        }
    };
    let sort = match sort.as_deref().map(str::trim) {
        None | Some("") | Some("index") => IndexSort::Index,
        Some("relevance") => IndexSort::Relevance,
        Some("published") => IndexSort::Published,
        Some(value) => IndexSort::Key(value.strip_prefix("key:").unwrap_or(value).to_owned()),
    };
    let limit = match limit {
        None => 50,
        Some(value) if (1..=100).contains(&value) => value,
        Some(_) => {
            return Err(api_error(
                StatusCode::BAD_REQUEST,
                "limit must be an integer from 1 to 100",
            ));
        }
    };
    let offset = offset.unwrap_or(0);
    let category = category
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let mut required_labels: Vec<String> = Vec::new();
    for label in labels
        .as_deref()
        .into_iter()
        .flat_map(|value| value.split(','))
        .chain(label.as_deref())
    {
        let label = label.trim();
        if !label.is_empty() && !required_labels.iter().any(|existing| existing == label) {
            required_labels.push(label.to_owned());
        }
    }
    let query_text = text.or(q).unwrap_or_default();
    let installed = installed_names(&state);
    let mut matched: Vec<(usize, &Map<String, Value>, f64)> = root
        .get("plugins")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .enumerate()
        .filter_map(|(position, plugin)| {
            plugin_matches(
                root,
                plugin,
                &query_text,
                category.as_deref(),
                &required_labels,
            )
            .map(|score| (position, plugin, score))
        })
        .collect();
    match sort {
        IndexSort::Index => {}
        IndexSort::Relevance => {
            if query_text.split_whitespace().next().is_some() {
                matched.sort_by(|left, right| {
                    right
                        .2
                        .partial_cmp(&left.2)
                        .unwrap_or(Ordering::Equal)
                        .then(left.0.cmp(&right.0))
                });
            }
        }
        IndexSort::Published => {
            let ascending = direction.unwrap_or(false);
            matched.sort_by(|left, right| {
                let left_timestamp = latest_publish_timestamp(left.1);
                let right_timestamp = latest_publish_timestamp(right.1);
                let order = if ascending {
                    left_timestamp.partial_cmp(&right_timestamp)
                } else {
                    right_timestamp.partial_cmp(&left_timestamp)
                };
                order.unwrap_or(Ordering::Equal).then(left.0.cmp(&right.0))
            });
        }
        IndexSort::Key(id) => {
            let ascending = direction.unwrap_or_else(|| sort_key_default_ascending(root, &id));
            matched.sort_by(|left, right| {
                let left_value = sort_key_value(left.1, &id);
                let right_value = sort_key_value(right.1, &id);
                match (left_value, right_value) {
                    (None, None) => left.0.cmp(&right.0),
                    (None, Some(_)) => Ordering::Greater,
                    (Some(_), None) => Ordering::Less,
                    (Some(left_value), Some(right_value)) => {
                        let order = if ascending {
                            left_value.partial_cmp(&right_value)
                        } else {
                            right_value.partial_cmp(&left_value)
                        };
                        order.unwrap_or(Ordering::Equal).then(left.0.cmp(&right.0))
                    }
                }
            });
        }
    }
    let total = matched.len();
    let plugins: Vec<Value> = matched
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(_position, plugin, _score)| plugin_view(plugin, &url, &installed))
        .collect();
    let next_offset = offset.saturating_add(plugins.len());
    let next_offset = (next_offset < total).then_some(next_offset);
    Ok(Json(json!({
        "url": url,
        "title": localized_text(root.get("title")).unwrap_or_default(),
        "description": localized_text(root.get("description")).unwrap_or_default(),
        "dshrVersion": product_version(),
        "hostCapabilities": manifest(),
        "metadata": index_metadata(root),
        "total": total,
        "offset": offset,
        "limit": limit,
        "nextOffset": next_offset,
        "plugins": plugins,
    })))
}

enum IndexSort {
    Index,
    Relevance,
    Published,
    Key(String),
}

#[derive(Debug, Deserialize)]
pub(crate) struct PreviewFromIndex {
    url: String,
    name: String,
    version: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct InstallFromIndex {
    url: String,
    name: String,
    version: String,
    /// Explicit confirmation of the exact target shown by `preview`.
    #[serde(default)]
    confirm: bool,
    /// The user saw the compatibility warning and explicitly asked to try the
    /// install anyway. This does not make missing host services exist; it only
    /// lets an incompatible target reach the normal installer.
    #[serde(default)]
    force: bool,
    /// Opt-in to run package lifecycle scripts during the npm fallback.
    /// Ignored unless `confirm` is true.
    #[serde(default)]
    allow_lifecycle_scripts: bool,
    /// Exact pending build names the caller explicitly approved.
    #[serde(default, alias = "approvedBuilds")]
    approved_builds: Vec<String>,
}

struct ResolvedMarketVersion {
    version: String,
    source: Value,
    spec: String,
    npm_spec: String,
    registry: Option<String>,
    commit: Option<String>,
    engines: Value,
    compatibility: Value,
}

fn validate_market_request(name: &str, version: &str) -> Result<(), ApiError> {
    if !valid_market_package_name(name) || version.len() > 64 || version.trim().is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "invalid plugin name or version",
        ));
    }
    Ok(())
}

fn resolve_market_version(
    index: &Value,
    name: &str,
    version_id: &str,
) -> Result<ResolvedMarketVersion, ApiError> {
    let plugin = index
        .get("plugins")
        .and_then(Value::as_array)
        .and_then(|plugins| {
            plugins
                .iter()
                .find(|plugin| plugin["name"].as_str() == Some(name))
        })
        .and_then(Value::as_object)
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "plugin is not listed in the index"))?;
    let versions = sorted_versions(&Value::Object(plugin.clone()));
    let version = versions
        .iter()
        .find(|version| version.get("version").and_then(Value::as_str) == Some(version_id))
        .ok_or_else(|| api_error(StatusCode::NOT_FOUND, "version is not listed in the index"))?;
    let (spec, registry) =
        install_spec(name, version).map_err(|error| api_error(StatusCode::BAD_REQUEST, error))?;
    let npm_spec = npm_compatible_spec(&spec, version)
        .map_err(|error| api_error(StatusCode::BAD_REQUEST, error))?;
    let source = version.get("source").cloned().unwrap_or(Value::Null);
    let commit = source
        .get("commit")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let engines = normalized_engines(version);
    let compatibility = compatibility_for_plugin(name, version);
    Ok(ResolvedMarketVersion {
        version: version_id.to_owned(),
        source,
        spec,
        npm_spec,
        registry,
        commit,
        engines,
        compatibility,
    })
}

async fn listed_market_target(
    state: &AppState,
    route: &str,
    url: &str,
    name: &str,
    version: &str,
) -> Result<(String, ResolvedMarketVersion), ApiError> {
    let allow_insecure = market_settings(state).allow_insecure;
    let url = normalize_index_url(url, allow_insecure)
        .map_err(|error| api_error(StatusCode::BAD_REQUEST, error))?;
    if !configured_indexes(state).contains(&url) {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "index URL is not a configured source",
        ));
    }
    // Preview and install act on the exact current target: never reuse a
    // short-lived cached failure here.
    let fetched = fetch_index_with(&url, false, false).await;
    let index = fetched.result.map_err(|error| {
        log_market_failure(
            route,
            &url,
            &error,
            fetched.cache_hit,
            fetched.elapsed,
            fetched.upstream_attempt,
        );
        api_error(StatusCode::BAD_GATEWAY, error)
    })?;
    let target = resolve_market_version(&index, name, version)?;
    Ok((url, target))
}

fn lifecycle_scripts_payload() -> Value {
    json!({
        "blocked_by_default": true,
        "run_when_confirmed": false,
        "opt_in_field": "allow_lifecycle_scripts",
        "warning": LIFECYCLE_WARNING,
    })
}

fn preview_payload(url: &str, name: &str, target: &ResolvedMarketVersion) -> Value {
    json!({
        "url": url,
        "name": name,
        "version": target.version,
        "dshrVersion": product_version(),
        "hostCapabilities": manifest(),
        "source": target.source,
        "spec": target.spec,
        "npm_spec": target.npm_spec,
        "registry": target.registry,
        "commit": target.commit,
        "engines": target.engines,
        "compatibility": target.compatibility,
        "requires_confirmation": true,
        "lifecycle_scripts": lifecycle_scripts_payload(),
        "warning": LIFECYCLE_WARNING,
    })
}

pub(crate) async fn preview_install(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PreviewFromIndex>,
) -> Result<Json<Value>, ApiError> {
    authorize_service(&state, &headers).map_err(|status| api_error(status, "unauthorized"))?;
    validate_market_request(&body.name, &body.version)?;
    let (url, target) = listed_market_target(
        &state,
        "/v1/plugins/market/preview",
        &body.url,
        &body.name,
        &body.version,
    )
    .await?;
    Ok(Json(preview_payload(&url, &body.name, &target)))
}

/// Builds the `dshr plugin npm add` invocation for a market install.
///
/// Lifecycle scripts stay blocked by default (`npm_config_ignore_scripts=1`,
/// also enforced again inside the CLI's legacy npm fallback) and are allowed
/// only when the confirmed request explicitly opts in.
#[allow(clippy::too_many_arguments)]
fn market_install_command(
    executable: &std::path::Path,
    home: &std::path::Path,
    profile: &str,
    name: &str,
    npm_spec: &str,
    registry: Option<&str>,
    allow_lifecycle_scripts: bool,
    approved_builds: &[String],
) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(executable);
    command
        .arg("--home")
        .arg(home)
        .arg("--profile")
        .arg(profile)
        .arg("plugin")
        .arg("npm")
        .arg("add");
    if allow_lifecycle_scripts {
        command.arg("--allow-lifecycle-scripts");
    } else {
        command.env("npm_config_ignore_scripts", "1");
    }
    for approved in approved_builds {
        command.arg("--approved-build").arg(approved);
    }
    command
        .arg("--name")
        .arg(name)
        .arg(npm_spec)
        .stdin(std::process::Stdio::null());
    if let Some(registry) = registry {
        command.env("DSHR_NPM_REGISTRY", registry);
    }
    command
}

fn install_failure_detail(output: &str) -> String {
    let line = output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("the installer produced no output");
    line.chars().take(200).collect()
}

/// English diagnostic (stable `error` field / log) and localized user-facing
/// `message` for a failed installer run.
fn install_failure_texts(
    language: Lang,
    name: &str,
    version: &str,
    exit_code: Option<i32>,
    output: &str,
) -> (String, String) {
    let detail = install_failure_detail(output);
    match exit_code {
        Some(code) => (
            format!("plugin install command failed with exit code {code}: {detail}"),
            if language.is_ru() {
                format!(
                    "Не удалось установить плагин {name} {version}: команда установки завершилась с кодом {code}. {detail}"
                )
            } else {
                format!(
                    "Could not install plugin {name} {version}: the installer exited with code {code}. {detail}"
                )
            },
        ),
        None => (
            format!("plugin install command failed: {detail}"),
            if language.is_ru() {
                format!("Не удалось установить плагин {name} {version}: {detail}")
            } else {
                format!("Could not install plugin {name} {version}: {detail}")
            },
        ),
    }
}

enum InstallerOutcome {
    Finished(std::process::Output),
    SpawnFailed(String, Duration),
    TimedOut(Duration),
}

async fn run_installer(
    mut command: tokio::process::Command,
    timeout: Duration,
) -> InstallerOutcome {
    // A timed-out install must not leave the installer process running.
    command.kill_on_drop(true);
    let started = Instant::now();
    match tokio::time::timeout(timeout, command.output()).await {
        Ok(Ok(output)) => InstallerOutcome::Finished(output),
        Ok(Err(error)) => InstallerOutcome::SpawnFailed(error.to_string(), started.elapsed()),
        Err(_) => InstallerOutcome::TimedOut(started.elapsed()),
    }
}

pub(crate) async fn install_from_index(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<InstallFromIndex>,
) -> Result<Json<Value>, ApiError> {
    authorize_service(&state, &headers).map_err(|status| api_error(status, "unauthorized"))?;
    validate_market_request(&body.name, &body.version)?;
    let Some(_install_guard) = claim_install_slot(format!(
        "{}\0{}\0{}",
        state.config.home.display(),
        body.name,
        body.version
    )) else {
        return Err(api_error(
            StatusCode::CONFLICT,
            "another plugin installation is already in progress; wait for it to finish",
        ));
    };
    let (url, target) = listed_market_target(
        &state,
        "/v1/plugins/market/install",
        &body.url,
        &body.name,
        &body.version,
    )
    .await?;
    if let Some(message) = capability_gate_error(
        &body.name,
        &target.version,
        &target.compatibility,
        body.force,
    ) {
        return Err(api_error(StatusCode::BAD_REQUEST, message));
    }
    let forced = install_was_forced(&target.compatibility, body.force);
    if forced {
        tracing::warn!(
            name = %body.name,
            version = %target.version,
            "market install forced past a capability block"
        );
    }
    if !body.confirm {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "plugin install requires explicit confirmation: call POST /v1/plugins/market/preview, review the target and retry with \"confirm\": true",
        ));
    }
    let install_spec = if target.source.get("type").and_then(Value::as_str) == Some("git") {
        match registry_npm_spec_for(&body.name, &body.version).await {
            Some(spec) => {
                tracing::info!(
                    name = %body.name,
                    version = %body.version,
                    "market install uses the npm registry version instead of a slow git fetch"
                );
                spec
            }
            None => target.npm_spec.clone(),
        }
    } else {
        target.npm_spec.clone()
    };
    let executable = std::env::current_exe()
        .map_err(|error| api_error(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let command = market_install_command(
        &executable,
        &state.config.home,
        &state.config.profile,
        &body.name,
        &install_spec,
        target.registry.as_deref(),
        body.allow_lifecycle_scripts,
        &body.approved_builds,
    );
    let started = Instant::now();
    let output = match run_installer(command, INSTALL_TIMEOUT).await {
        InstallerOutcome::Finished(output) => output,
        InstallerOutcome::SpawnFailed(detail, elapsed) => {
            let language = errors::request_language(&state);
            let (english, message) =
                install_failure_texts(language, &body.name, &target.version, None, &detail);
            log_market_failure(
                "/v1/plugins/market/install",
                &url,
                &english,
                false,
                elapsed,
                1,
            );
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "ok": false,
                    "error": english,
                    "message": message,
                    "code": "market.install_failed",
                    "message_key": "market.install_failed",
                    "output": "",
                })),
            ));
        }
        InstallerOutcome::TimedOut(elapsed) => {
            log_market_failure(
                "/v1/plugins/market/install",
                &url,
                "plugin install timed out",
                false,
                elapsed,
                1,
            );
            return Err((
                StatusCode::GATEWAY_TIMEOUT,
                Json(json!({
                    "ok": false,
                    "error": "plugin install timed out",
                    "output": "",
                })),
            ));
        }
    };
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let text: String = text.chars().take(4000).collect();
    if !output.status.success() {
        let elapsed = started.elapsed();
        let language = errors::request_language(&state);
        let (english, message) = install_failure_texts(
            language,
            &body.name,
            &target.version,
            output.status.code(),
            &text,
        );
        log_market_failure(
            "/v1/plugins/market/install",
            &url,
            &english,
            false,
            elapsed,
            1,
        );
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({
                "ok": false,
                "error": english,
                "message": message,
                "code": "market.install_failed",
                "message_key": "market.install_failed",
                "output": text,
                "url": url,
                "name": body.name,
                "version": target.version,
            })),
        ));
    }
    let pending_builds = dshr_npm::build_policy::read(&state.config.home)
        .map(|policy| policy.pending())
        .unwrap_or_default();
    Ok(Json(json!({
        "ok": true,
        "output": text,
        "url": url,
        "name": body.name,
        "version": target.version,
        "dshrVersion": product_version(),
        "source": target.source,
        "spec": target.spec,
        "npm_spec": install_spec,
        "registry": target.registry,
        "commit": target.commit,
        "engines": target.engines,
        "compatibility": target.compatibility,
        "confirmed": true,
        "forced": forced,
        "lifecycle_scripts": if body.allow_lifecycle_scripts { "allowed" } else { "blocked" },
        "approvedBuilds": body.approved_builds,
        "pendingBuilds": pending_builds,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Value {
        json!({
            "format": 1,
            "title": {"en": "Test market", "ru": "Тестовый магазин"},
            "metadata": {
                "categories": {"tools": {"title": "Tools"}},
                "labels": {"new": {"title": "New"}},
                "sortKeys": {"stars": {"title": "Stars", "order": "desc"}}
            },
            "plugins": [
                {
                    "name": "dsh-plugin-foo",
                    "title": "Foo",
                    "description": "Adds the foo tool",
                    "author": "Jane",
                    "icon": "icons/foo.svg",
                    "metadata": {"category": "tools", "labels": ["new"], "keywords": ["foo"]},
                    "versions": [
                        {"version": "1.0.0", "publishTimestamp": 1788000000, "source": {"type": "npm"}},
                        {"version": "1.1.0", "publishTimestamp": 1790476800, "source": {"type": "npm"}, "engines": {"dsh": ">=0.2.0"}}
                    ]
                },
                {
                    "name": "@team/dsh-bar",
                    "description": "Bar",
                    "versions": [
                        {"version": "0.3.0", "publishTimestamp": 1789000000,
                         "source": {"type": "git", "url": "https://github.com/team/bar", "commit": "0123456789abcdef0123456789abcdef01234567", "path": "packages/bar"}}
                    ]
                }
            ]
        })
    }

    #[test]
    fn validates_a_format_one_index_and_builds_install_targets() {
        validate_index(&sample(), "https://market.example/index.json").expect("valid");
        let root = sample();
        let foo = &root["plugins"][0];
        let versions = sorted_versions(foo);
        assert_eq!(versions[0]["version"], "1.1.0");
        let (spec, registry) = install_spec("dsh-plugin-foo", &versions[0]).expect("spec");
        assert_eq!(spec, "dsh-plugin-foo@1.1.0");
        assert!(registry.is_none());
        let bar = &root["plugins"][1];
        let versions = sorted_versions(bar);
        let (spec, _) = install_spec("@team/dsh-bar", &versions[0]).expect("git spec");
        assert_eq!(
            spec,
            "git+https://github.com/team/bar.git#0123456789abcdef0123456789abcdef01234567&path:/packages/bar"
        );
        assert_eq!(
            npm_compatible_spec(&spec, &versions[0]).expect("npm spec"),
            "git+https://github.com/team/bar.git#0123456789abcdef0123456789abcdef01234567::path:packages/bar"
        );
    }

    #[test]
    fn rejects_bad_index_documents() {
        let mut bad = sample();
        bad["format"] = json!(2);
        assert!(validate_index(&bad, "https://market.example/index.json").is_err());

        let mut bad = sample();
        bad["plugins"][0]["versions"][0]["source"]["type"] = json!("file");
        assert!(validate_index(&bad, "https://market.example/index.json").is_err());

        let mut bad = sample();
        bad["plugins"][0]["versions"][0]["version"] = json!("latest");
        assert!(validate_index(&bad, "https://market.example/index.json").is_err());

        let mut bad = sample();
        bad["plugins"][1]["versions"][0]["source"]["commit"] = json!("abc");
        assert!(validate_index(&bad, "https://market.example/index.json").is_err());
    }

    #[test]
    fn searches_and_filters_entries() {
        let root = sample();
        let index = root.as_object().expect("object");
        let foo = index["plugins"][0].as_object().expect("foo");
        assert!(plugin_matches(index, foo, "foo", None, &[]).is_some());
        assert!(plugin_matches(index, foo, "tools", Some("tools"), &["new".to_owned()]).is_some());
        assert!(plugin_matches(index, foo, "bar", None, &[]).is_none());

        let view = plugin_view(foo, "https://market.example/index.json", &HashSet::new());
        assert_eq!(view["defaultVersion"], "1.1.0");
        assert_eq!(view["icon"], "https://market.example/icons/foo.svg");
        assert_eq!(view["versions"][0]["spec"], "dsh-plugin-foo@1.1.0");
        assert_eq!(view["versions"][0]["compatibility"]["compatible"], true);
        assert_eq!(view["metadata"]["category"], "tools");
        assert_eq!(view["metadata"]["labels"][0], "new");
    }

    #[test]
    fn normalizes_index_urls() {
        assert_eq!(
            normalize_index_url("https://Market.example/index.json", false).expect("url"),
            "https://market.example/index.json"
        );
        assert!(normalize_index_url("ftp://example/index.json", false).is_err());
        assert!(normalize_index_url("https://user:pass@example/index.json", false).is_err());
        assert!(normalize_index_url("https://example/index.json#x", false).is_err());
        assert!(normalize_index_url("http://example/index.json", false).is_err());
        assert_eq!(
            normalize_index_url("http://example/index.json", true).expect("opt-in"),
            "http://example/index.json"
        );
        assert_eq!(
            normalize_index_url(
                "git+https://GitHub.com/Team/Bar?ref=main&path=market/index.json",
                false
            )
            .expect("git url"),
            "git+https://github.com/Team/Bar.git?path=market%2Findex.json&ref=main"
        );
        assert_eq!(
            normalize_index_url("git+ssh://git@example.com/team/index.git", false)
                .expect("ssh url"),
            "git+ssh://git@example.com/team/index.git"
        );
        assert!(normalize_index_url("git+https://user:pass@example.com/team/repo", false).is_err());
        assert!(normalize_index_url("git+ssh://example.com/team/repo", false).is_err());
        assert!(normalize_index_url("git+https://example.com/team/repo?path=../x", false).is_err());
        assert!(normalize_index_url("git+https://example.com/team/repo?ref=HEAD", false).is_err());
        assert!(normalize_index_url("git+https://example.com/team/repo?ref=-bad", false).is_err());
        assert!(normalize_index_url("git+https://github.com/team", false).is_err());
        assert!(normalize_index_url("git+https://example.com/team/repo#frag", false).is_err());
    }

    #[test]
    fn preview_describes_the_target_and_warns_about_lifecycle_scripts() {
        let root = sample();
        let target = resolve_market_version(&root, "dsh-plugin-foo", "1.1.0").expect("npm target");
        let preview = preview_payload(
            "https://market.example/index.json",
            "dsh-plugin-foo",
            &target,
        );
        assert_eq!(preview["name"], "dsh-plugin-foo");
        assert_eq!(preview["version"], "1.1.0");
        assert_eq!(preview["spec"], "dsh-plugin-foo@1.1.0");
        assert_eq!(preview["source"]["type"], "npm");
        assert!(preview["registry"].is_null());
        assert!(preview["commit"].is_null());
        assert_eq!(preview["requires_confirmation"], true);
        assert_eq!(preview["lifecycle_scripts"]["blocked_by_default"], true);
        assert!(
            preview["warning"]
                .as_str()
                .expect("warning")
                .contains("lifecycle scripts")
        );

        let target = resolve_market_version(&root, "@team/dsh-bar", "0.3.0").expect("git target");
        let preview = preview_payload(
            "https://market.example/index.json",
            "@team/dsh-bar",
            &target,
        );
        assert_eq!(preview["source"]["type"], "git");
        assert_eq!(
            preview["commit"],
            "0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(
            preview["npm_spec"],
            "git+https://github.com/team/bar.git#0123456789abcdef0123456789abcdef01234567::path:packages/bar"
        );
    }

    #[test]
    fn install_command_blocks_lifecycle_scripts_by_default() {
        use std::ffi::OsStr;
        use std::path::Path;

        let blocked = market_install_command(
            Path::new("/bin/dshr"),
            Path::new("/home/user/.dshr"),
            "default",
            "demo",
            "demo@1.0.0",
            Some("https://registry.example"),
            false,
            &[],
        );
        let command = blocked.as_std();
        assert!(command.get_args().any(|arg| arg == "--name"));
        assert!(
            !command
                .get_args()
                .any(|arg| arg == OsStr::new("--allow-lifecycle-scripts"))
        );
        assert!(command.get_envs().any(|(key, value)| {
            key == OsStr::new("npm_config_ignore_scripts") && value == Some(OsStr::new("1"))
        }));
        assert!(command.get_envs().any(|(key, value)| {
            key == OsStr::new("DSHR_NPM_REGISTRY")
                && value == Some(OsStr::new("https://registry.example"))
        }));

        let allowed = market_install_command(
            Path::new("/bin/dshr"),
            Path::new("/home/user/.dshr"),
            "default",
            "demo",
            "demo@1.0.0",
            None,
            true,
            &[],
        );
        let command = allowed.as_std();
        assert!(
            command
                .get_args()
                .any(|arg| arg == OsStr::new("--allow-lifecycle-scripts"))
        );
        assert!(
            !command
                .get_envs()
                .any(|(key, _)| key == OsStr::new("npm_config_ignore_scripts"))
        );
    }

    #[test]
    fn parses_git_index_sources_with_ref_and_path() {
        let source = parse_git_index_source(
            "git+https://github.com/Team/Index?path=market/index.json&ref=release",
        )
        .expect("https source");
        assert_eq!(source.repository, "https://github.com/Team/Index.git");
        assert_eq!(source.path, "market/index.json");
        assert_eq!(source.ref_name.as_deref(), Some("release"));
        assert_eq!(
            source.url,
            "git+https://github.com/Team/Index.git?path=market%2Findex.json&ref=release"
        );

        let source =
            parse_git_index_source("git+ssh://git@example.com/team/index.git").expect("ssh source");
        assert_eq!(source.repository, "ssh://git@example.com/team/index.git");
        assert_eq!(source.path, "index.json");
        assert_eq!(source.ref_name, None);
        assert_eq!(source.url, "git+ssh://git@example.com/team/index.git");

        let uppercase = "0123456789ABCDEF0123456789ABCDEF01234567";
        let source = parse_git_index_source(&format!(
            "git+https://example.com/team/index?ref={uppercase}"
        ))
        .expect("commit ref");
        assert_eq!(
            source.ref_name.as_deref(),
            Some("0123456789abcdef0123456789abcdef01234567")
        );

        let source =
            parse_git_index_source("git+file:///tmp/market?path=custom/index.json&ref=main")
                .expect("file source");
        assert_eq!(source.repository, "file:///tmp/market");
        assert_eq!(source.path, "custom/index.json");
        assert_eq!(source.ref_name.as_deref(), Some("main"));

        for invalid in [
            "git+https://user:pass@example.com/team/index",
            "git+ssh://example.com/team/index",
            "git+ssh://user:pass@example.com/team/index",
            "git+https://example.com/team/index#fragment",
            "git+https://example.com/team/index?ref=main&ref=dev",
            "git+https://example.com/team/index?path=a&path=b",
            "git+https://example.com/team/index?other=1",
            "git+https://example.com/team/index?path=../index.json",
            "git+https://example.com/team/index?ref=-bad",
            "git+https://example.com/team/index?ref=HEAD",
            "git+https://example.com/team/index?ref=a..b",
            "git+https://github.com/team",
            "git+https://github.com/team/index/extra",
            "git+https://",
            "git+http://example.com/team/index",
        ] {
            assert!(
                parse_git_index_source(invalid).is_err(),
                "expected {invalid:?} to be rejected"
            );
        }
    }

    fn index_error(mutate: impl FnOnce(&mut Value), expected_path: &str) {
        let mut document = sample();
        mutate(&mut document);
        let error = validate_index(&document, "https://market.example/index.json")
            .expect_err("document must be invalid");
        assert!(
            error.contains(expected_path),
            "expected path {expected_path:?} in error {error:?}"
        );
    }

    #[test]
    fn validates_dsh_format_1_negative_cases_with_paths() {
        index_error(|doc| doc["format"] = json!(2), "$.format");
        index_error(|doc| doc["title"] = json!({"ru": "Рынок"}), "$.title");
        index_error(|doc| doc["title"] = Value::Null, "$.title");
        index_error(|doc| doc["description"] = Value::Null, "$.description");
        index_error(|doc| doc["metadata"] = Value::Null, "$.metadata");
        index_error(
            |doc| doc["metadata"]["labels"] = Value::Null,
            "$.metadata.labels",
        );
        index_error(
            |doc| doc["metadata"]["sortKeys"]["stars"]["order"] = json!("up"),
            "$.metadata.sortKeys.stars.order",
        );
        index_error(
            |doc| doc["metadata"]["categories"]["tools"]["title"] = json!({"EN": "Tools"}),
            "$.metadata.categories.tools.title.EN",
        );
        index_error(|doc| doc["plugins"] = json!({}), "$.plugins");
        index_error(
            |doc| doc["plugins"][0]["name"] = json!("Bad Name"),
            "$.plugins[0].name",
        );
        index_error(
            |doc| doc["plugins"][0]["title"] = Value::Null,
            "$.plugins[0].title",
        );
        index_error(
            |doc| doc["plugins"][0]["author"] = json!("   "),
            "$.plugins[0].author",
        );
        index_error(
            |doc| doc["plugins"][0]["homepage"] = json!("ftp://example.com"),
            "$.plugins[0].homepage",
        );
        index_error(
            |doc| doc["plugins"][0]["icon"] = json!("http://other.example/icon.svg"),
            "$.plugins[0].icon",
        );
        index_error(
            |doc| doc["plugins"][0]["icon"] = json!("data:image/png;base64,"),
            "$.plugins[0].icon",
        );
        index_error(
            |doc| doc["plugins"][0]["icon"] = json!("data:image/gif;base64,AAAA"),
            "$.plugins[0].icon",
        );
        index_error(
            |doc| doc["plugins"][0]["metadata"]["category"] = json!("missing"),
            "$.plugins[0].metadata.category",
        );
        index_error(
            |doc| doc["plugins"][0]["metadata"]["keywords"] = json!([1]),
            "$.plugins[0].metadata.keywords[0]",
        );
        index_error(
            |doc| doc["plugins"][0]["metadata"]["labels"] = json!(["new", "new"]),
            "$.plugins[0].metadata.labels",
        );
        index_error(
            |doc| doc["plugins"][0]["metadata"]["sortKeys"] = json!({"missing": 1}),
            "$.plugins[0].metadata.sortKeys.missing",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"] = json!([]),
            "$.plugins[0].versions",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][0]["version"] = json!("1.0"),
            "$.plugins[0].versions[0].version",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][1]["version"] = json!("1.0.0"),
            "$.plugins[0].versions[1].version",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][0]["publishTimestamp"] = json!(1.5),
            "$.plugins[0].versions[0].publishTimestamp",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][0]["publishTimestamp"] = json!(-1),
            "$.plugins[0].versions[0].publishTimestamp",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][0]["publishTimestamp"] = json!(100_000_000_000i64),
            "$.plugins[0].versions[0].publishTimestamp",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][0]["source"]["type"] = json!("file"),
            "$.plugins[0].versions[0].source.type",
        );
        index_error(
            |doc| {
                doc["plugins"][0]["versions"][0]["source"]["registry"] =
                    json!("https://registry.example/?query=1")
            },
            "$.plugins[0].versions[0].source.registry",
        );
        index_error(
            |doc| {
                doc["plugins"][1]["versions"][0]["source"]["url"] =
                    json!("http://github.com/team/bar")
            },
            "$.plugins[1].versions[0].source.url",
        );
        index_error(
            |doc| {
                doc["plugins"][1]["versions"][0]["source"]["url"] =
                    json!("https://GitHub.com/team/bar")
            },
            "$.plugins[1].versions[0].source.url",
        );
        index_error(
            |doc| {
                doc["plugins"][1]["versions"][0]["source"]["commit"] =
                    json!("0123456789ABCDEF0123456789ABCDEF01234567")
            },
            "$.plugins[1].versions[0].source.commit",
        );
        index_error(
            |doc| doc["plugins"][1]["versions"][0]["source"]["path"] = json!("../escape"),
            "$.plugins[1].versions[0].source.path",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][1]["engines"]["dsh"] = json!("workspace:^"),
            "$.plugins[0].versions[1].engines.dsh",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][1]["engines"]["dsh"] = json!("not a range"),
            "$.plugins[0].versions[1].engines.dsh",
        );
        index_error(
            |doc| doc["plugins"][0]["versions"][1]["engines"] = Value::Null,
            "$.plugins[0].versions[1].engines",
        );
        index_error(
            |doc| {
                doc["plugins"][1]["repository"] = json!({"url": "https://github.com/team/bar?x=1"})
            },
            "$.plugins[1].repository.url",
        );
        index_error(
            |doc| {
                doc["plugins"][1]["repository"] =
                    json!({"url": "https://github.com/team/bar", "directory": "../bar"})
            },
            "$.plugins[1].repository.directory",
        );
        index_error(
            |doc| doc["plugins"][1]["name"] = json!("dsh-plugin-foo"),
            "$.plugins[1].name",
        );
    }

    #[test]
    fn accepts_dsh_nulls_and_normalizes_metadata() {
        let mut document = sample();
        document["format"] = json!(1.0);
        document["title"] = json!("Plain title");
        document["plugins"][0]["metadata"] = Value::Null;
        document["plugins"][0]["versions"][0]["engines"] = json!({"dsh": "* >=0.2.2-rc.5"});
        validate_index(&document, "https://market.example/index.json")
            .expect("null plugin metadata and DSH engine ranges are valid");
        let view = plugin_view(
            document["plugins"][0].as_object().expect("plugin"),
            "https://market.example/index.json",
            &HashSet::new(),
        );
        assert_eq!(view["metadata"]["keywords"], json!([]));
        assert_eq!(view["metadata"]["labels"], json!([]));
        assert_eq!(view["metadata"]["sortKeys"], json!({}));
        assert!(view["metadata"].get("category").is_none());
        assert_eq!(view["versions"][0]["compatibility"]["compatible"], true);

        let mut document = sample();
        document["plugins"][0]["metadata"]["sortKeys"] = json!({"stars": 0});
        validate_index(&document, "https://market.example/index.json").expect("zero sort value");
        let view = plugin_view(
            document["plugins"][0].as_object().expect("plugin"),
            "https://market.example/index.json",
            &HashSet::new(),
        );
        assert_eq!(view["metadata"]["sortKeys"]["stars"], 0);

        document["plugins"][0]["metadata"]["sortKeys"] = json!({"stars": null});
        validate_index(&document, "https://market.example/index.json").expect("null sort value");
        let view = plugin_view(
            document["plugins"][0].as_object().expect("plugin"),
            "https://market.example/index.json",
            &HashSet::new(),
        );
        assert_eq!(view["metadata"]["sortKeys"], json!({}));

        let mut document = sample();
        document["plugins"][0]["icon"] = json!("icons/foo.svg");
        let error = validate_index(&document, "git+https://github.com/team/market")
            .expect_err("relative icon on a git index");
        assert!(error.contains("$.plugins[0].icon"), "{error}");
        document["plugins"][0]["icon"] = json!("https://cdn.example/icons/foo.svg");
        validate_index(&document, "git+https://github.com/team/market")
            .expect("absolute https icon on a git index");
    }

    fn market_version(range: Option<&str>, version_id: &str) -> Map<String, Value> {
        let mut value = Map::new();
        value.insert("version".to_owned(), json!(version_id));
        value.insert("publishTimestamp".to_owned(), json!(1));
        value.insert("source".to_owned(), json!({"type": "npm"}));
        if let Some(range) = range {
            value.insert("engines".to_owned(), json!({"dsh": range}));
        }
        value
    }

    #[test]
    fn dsh_api_profiles_come_from_vendor_reference() {
        let document = dsh_api_profiles_document();
        assert_eq!(document.schema, 1);
        let profiles = dsh_api_profiles();
        assert!(!profiles.is_empty());
        assert_eq!(profiles.len(), 1);
        let profile = &profiles[0];
        assert_eq!(profile.id, "dsh-0.3.0-rc.4");
        assert_eq!(profile.version, "0.3.0-rc.4");
        let decisions: Value =
            serde_json::from_str(include_str!("../assets/vendor/decisions.json"))
                .expect("decisions.json");
        let reference = &decisions["reference"];
        assert_eq!(
            reference["version"].as_str(),
            Some(profile.version.as_str())
        );
        let profile_reference = profile.reference.as_ref().expect("profile reference");
        assert_eq!(
            reference["repository"].as_str(),
            Some(profile_reference.repository.as_str())
        );
        assert_eq!(
            reference["tag"].as_str(),
            Some(profile_reference.tag.as_str())
        );
        assert_eq!(
            reference["commit"].as_str(),
            Some(profile_reference.commit.as_str())
        );
        // The catalog provenance 0.3.0-rc.1 is not a DSH API profile.
        assert!(
            api_profile_versions()
                .iter()
                .all(|version| *version != "0.3.0-rc.1")
        );
        assert_eq!(
            compatibility_of(&market_version(Some(">=0.2.0"), "1.0.0"))["runtimeVersion"],
            "0.3.0-rc.4"
        );
    }

    #[test]
    fn engines_dsh_verdict_is_independent_of_product_version() {
        assert_eq!(product_version(), env!("CARGO_PKG_VERSION"));
        let declared = compatibility_of(&market_version(Some(">=0.3.0-rc.1"), "1.0.0"));
        let advisory = compatibility_of(&market_version(Some(">=9.0.0"), "1.0.0"));
        let unknown = compatibility_of(&market_version(None, "1.0.0"));
        assert_eq!(declared["status"], "declared-compatible");
        assert_eq!(advisory["status"], "advisory-mismatch");
        assert_eq!(unknown["status"], "unknown");
        for compatibility in [&declared, &advisory, &unknown] {
            assert!(compatibility.get("dshrVersion").is_none());
            assert!(compatibility.get("productVersion").is_none());
            assert_eq!(compatibility["runtimeVersion"], "0.3.0-rc.4");
            assert_ne!(compatibility["runtimeVersion"], env!("CARGO_PKG_VERSION"));
        }
        // Overwriting the dshr product version cannot move the verdict: it is
        // computed only from engines.dsh and the supported API profiles.
        let first = compatibility_of(&market_version(Some(">=9.0.0"), "2.0.0"));
        let second = compatibility_of(&market_version(Some(">=9.0.0"), "3.0.0"));
        assert_eq!(first, second);
        assert_eq!(advisory, first);
    }

    #[test]
    fn evaluates_engines_dsh_against_supported_api_profiles() {
        let declared_ranges = [
            ">=0.3.0-rc.1",
            "^0.3.0-rc.1",
            ">=0.2.0",
            ">=0.3.0-rc.4",
            "*",
            "* >=0.2.2-rc.5",
        ];
        for range in declared_ranges {
            let compatibility = compatibility_of(&market_version(Some(range), "1.0.0"));
            assert_eq!(
                compatibility["status"], "declared-compatible",
                "{range}: {compatibility}"
            );
            assert_eq!(compatibility["compatible"], true, "{range}");
            assert_eq!(compatibility["blocking"], false, "{range}");
            assert_eq!(compatibility["advisory"], false, "{range}");
            assert_eq!(compatibility["runtimeVersion"], "0.3.0-rc.4", "{range}");
            assert_eq!(
                compatibility["apiProfiles"],
                json!(["0.3.0-rc.4"]),
                "{range}"
            );
            assert_eq!(compatibility["matchedProfile"], "0.3.0-rc.4", "{range}");
            assert!(compatibility.get("requirements").is_none(), "{range}");
            assert!(compatibility.get("exempted").is_none(), "{range}");
        }
        let mismatch_ranges = [
            ">=0.3.0",
            "^0.3.0",
            ">=9.0.0",
            ">0.3.0-rc.4",
            ">=0.3.0-rc.1 <0.3.0-rc.4",
            "",
            "   ",
            "not a semver range",
        ];
        for range in mismatch_ranges {
            let compatibility = compatibility_of(&market_version(Some(range), "1.0.0"));
            assert_eq!(
                compatibility["status"], "advisory-mismatch",
                "{range}: {compatibility}"
            );
            assert_eq!(compatibility["compatible"], false, "{range}");
            assert_eq!(compatibility["blocking"], false, "{range}");
            assert_eq!(compatibility["advisory"], true, "{range}");
            assert_eq!(compatibility["runtimeVersion"], "0.3.0-rc.4", "{range}");
            assert_eq!(
                compatibility["apiProfiles"],
                json!(["0.3.0-rc.4"]),
                "{range}"
            );
            assert_eq!(
                compatibility["requirements"]["engines.dsh"], range,
                "{range}"
            );
            assert_eq!(compatibility["exempted"], false, "{range}");
            assert!(compatibility.get("matchedProfile").is_none(), "{range}");
        }
        let unknown = compatibility_of(&market_version(None, "1.0.0"));
        assert_eq!(unknown["status"], "unknown");
        assert!(
            unknown.get("compatible").is_some_and(Value::is_null),
            "{unknown}"
        );
        assert_eq!(unknown["blocking"], false);
        assert_eq!(unknown["advisory"], true);
        assert_eq!(unknown["runtimeVersion"], "0.3.0-rc.4");
        assert_eq!(unknown["apiProfiles"], json!(["0.3.0-rc.4"]));
        assert!(unknown.get("requirements").is_none());
        assert!(unknown.get("exempted").is_none());
    }

    #[test]
    fn default_version_skips_capability_blocked_only() {
        let advisory_stable = market_version(Some(">=9.0.0"), "2.0.0");
        let declared_prerelease = market_version(Some(">=0.3.0-rc.1"), "1.2.0-rc.1");
        assert_eq!(
            default_version("dsh-plugin-foo", &[advisory_stable, declared_prerelease]).as_deref(),
            Some("2.0.0")
        );

        let stable_compatible = market_version(Some(">=0.3.0-rc.1"), "1.0.0");
        let prerelease_compatible = market_version(Some(">=0.3.0-rc.1"), "2.0.0-rc.1");
        assert_eq!(
            default_version(
                "dsh-plugin-foo",
                &[prerelease_compatible, stable_compatible]
            )
            .as_deref(),
            Some("1.0.0")
        );
        let only_prerelease = vec![market_version(Some(">=0.3.0-rc.1"), "2.0.0-rc.1")];
        assert_eq!(
            default_version("dsh-plugin-foo", &only_prerelease).as_deref(),
            Some("2.0.0-rc.1")
        );
        let unknown_stable = market_version(None, "1.0.0");
        assert_eq!(
            default_version("dsh-plugin-foo", std::slice::from_ref(&unknown_stable)).as_deref(),
            Some("1.0.0")
        );

        // The mixed blocked-stable / advisory-prerelease ordering rule.
        let blocked_stable = market_version(Some(">=0.3.0-rc.1"), "2.0.0");
        let advisory_prerelease = market_version(Some(">=9.0.0"), "2.0.0-rc.1");
        assert_eq!(
            compatibility_for_plugin("@nanmicoder/dsh-agent-teams", &blocked_stable)["blocking"],
            true
        );
        assert_eq!(
            compatibility_for_plugin("dsh-plugin-foo", &advisory_prerelease)["status"],
            "advisory-mismatch"
        );
        assert_eq!(
            preferred_candidate(&[&advisory_prerelease]),
            Some("2.0.0-rc.1")
        );

        let all_blocked = vec![
            market_version(Some(">=0.3.0-rc.1"), "2.0.0"),
            market_version(None, "1.0.0"),
        ];
        assert_eq!(
            default_version("@nanmicoder/dsh-agent-teams", &all_blocked),
            None
        );
    }

    #[test]
    fn known_host_service_boundaries_are_capability_blocks() {
        let mut version = Map::new();
        version.insert("version".to_owned(), json!("0.1.34"));
        version.insert("engines".to_owned(), json!({"dsh": ">=0.1.2-alpha.2"}));
        let blocked = compatibility_for_plugin("@nanmicoder/dsh-agent-teams", &version);
        assert_eq!(blocked["status"], "capability-blocked");
        assert_eq!(blocked["blocking"], true);
        assert_eq!(blocked["compatible"], false);
        assert_eq!(blocked["advisory"], false);
        assert_eq!(blocked["runtimeVersion"], "0.3.0-rc.4");
        assert_eq!(blocked["apiProfiles"], json!(["0.3.0-rc.4"]));
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("C-full boundary"))
        );
        assert_eq!(blocked["missing"], json!(["connection", "subagents"]));
        assert_eq!(blocked["owner"], "dshr-host");
        assert!(blocked.get("requirements").is_none());
        assert!(blocked.get("matchedProfile").is_none());
        assert!(blocked.get("exempted").is_none());

        let other = compatibility_for_plugin("dsh-plugin-foo", &version);
        assert_eq!(other["status"], "declared-compatible");
        assert_eq!(other["blocking"], false);
        assert_eq!(other["compatible"], true);
    }

    #[test]
    fn official_bundle_blocks_participate_in_market_compatibility() {
        let mut version = Map::new();
        version.insert("version".to_owned(), json!("1.0.0"));
        version.insert("engines".to_owned(), json!({"dsh": ">=0.2.0"}));
        let blocked = compatibility_for_plugin("@deepseek-ai/dsh-cua-bundle", &version);
        assert_eq!(blocked["status"], "capability-blocked");
        assert_eq!(blocked["blocking"], true);
        assert_eq!(blocked["compatible"], false);
        assert_eq!(blocked["advisory"], false);
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("computer-use"))
        );
        assert!(
            blocked["missing"]
                .as_array()
                .is_some_and(|missing| missing.iter().any(|item| item == "native-computer-use"))
        );
        assert_eq!(blocked["owner"], "dshr-runtime");

        let compatible =
            compatibility_for_plugin("@deepseek-ai/dsh-experimental-badge-skill-bundle", &version);
        assert_eq!(compatible["status"], "declared-compatible");
        assert_eq!(compatible["blocking"], false);
    }

    fn declared_version(
        engines: Option<&str>,
        requires: Value,
        version_id: &str,
    ) -> Map<String, Value> {
        let mut version = market_version(engines, version_id);
        version.insert(
            "capabilities".to_owned(),
            json!({"schema": 1, "requires": requires}),
        );
        version
    }

    #[test]
    fn declared_capability_requirements_drive_compatibility() {
        let satisfied = declared_version(
            Some(">=0.3.0-rc.1"),
            json!([{"id": "host.http-routes", "range": ">=1.0.0"}]),
            "1.0.0",
        );
        let compatible = compatibility_for_plugin("declared-plugin", &satisfied);
        assert_eq!(compatible["status"], "declared-compatible", "{compatible}");
        assert_eq!(compatible["compatible"], true, "{compatible}");
        assert_eq!(compatible["blocking"], false, "{compatible}");
        assert_eq!(compatible["advisory"], false, "{compatible}");
        assert_eq!(compatible["matchedProfile"], "0.3.0-rc.4", "{compatible}");
        assert!(compatible.get("missing").is_none(), "{compatible}");
        assert!(capability_gate_error("declared-plugin", "1.0.0", &compatible, false).is_none());

        // Satisfied requirements do not turn a missing engines.dsh into
        // compatibility: the engines verdict still applies (unknown here).
        let unknown = declared_version(
            None,
            json!([{"id": "host.http-routes", "range": ">=1.0.0"}]),
            "1.0.0",
        );
        let compatibility = compatibility_for_plugin("declared-plugin", &unknown);
        assert_eq!(compatibility["status"], "unknown", "{compatibility}");
        assert!(compatibility["compatible"].is_null(), "{compatibility}");
        assert_eq!(compatibility["blocking"], false, "{compatibility}");
        assert_eq!(compatibility["advisory"], true, "{compatibility}");

        // A valid requirement on a capability the host does not advertise is
        // a known missing capability, not unknown.
        let missing = declared_version(
            Some(">=0.3.0-rc.1"),
            json!([
                {"id": "connection", "range": ">=1.0.0"},
                {"id": "host.http-routes", "range": ">=1.0.0"}
            ]),
            "1.0.0",
        );
        let blocked = compatibility_for_plugin("declared-plugin", &missing);
        assert_eq!(blocked["status"], "capability-blocked", "{blocked}");
        assert_eq!(blocked["compatible"], false, "{blocked}");
        assert_eq!(blocked["blocking"], true, "{blocked}");
        assert_eq!(blocked["advisory"], false, "{blocked}");
        assert_eq!(blocked["missing"], json!(["connection"]), "{blocked}");
        assert_eq!(blocked["owner"], "dshr-host", "{blocked}");
        assert_eq!(blocked["runtimeVersion"], "0.3.0-rc.4", "{blocked}");
        assert_eq!(blocked["apiProfiles"], json!(["0.3.0-rc.4"]), "{blocked}");
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("connection")
                    && reason.contains("does not advertise it")),
            "{blocked}"
        );
        for absent in ["requirements", "matchedProfile", "exempted"] {
            assert!(blocked.get(absent).is_none(), "{absent}: {blocked}");
        }
        assert_eq!(default_version("declared-plugin", &[missing]), None);
        let error =
            capability_gate_error("declared-plugin", "1.0.0", &blocked, false).expect("refused");
        assert!(error.contains("declared-plugin@1.0.0"), "{error}");
        assert!(error.contains("is not compatible with dshr"), "{error}");
        assert!(error.contains("connection"), "{error}");
        assert_eq!(
            capability_gate_error("declared-plugin", "1.0.0", &blocked, true),
            None
        );
        assert!(install_was_forced(&blocked, true));
        assert!(!install_was_forced(&blocked, false));

        // A version mismatch is also a known block, with the host's provided
        // version and the requested range in the generated reason.
        let mismatched = declared_version(
            Some(">=0.3.0-rc.1"),
            json!([{"id": "host.http-routes", "range": ">=2.0.0"}]),
            "2.0.0",
        );
        let blocked = compatibility_for_plugin("declared-plugin", &mismatched);
        assert_eq!(blocked["status"], "capability-blocked", "{blocked}");
        assert_eq!(blocked["blocking"], true, "{blocked}");
        assert_eq!(blocked["missing"], json!(["host.http-routes"]), "{blocked}");
        assert_eq!(blocked["owner"], "dshr-host", "{blocked}");
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains(">=2.0.0") && reason.contains("1.0.0")),
            "{blocked}"
        );
        let satisfied_other = declared_version(
            Some(">=0.3.0-rc.1"),
            json!([{"id": "host.http-routes", "range": ">=1.0.0"}]),
            "1.5.0",
        );
        assert_eq!(
            default_version("declared-plugin", &[mismatched, satisfied_other]).as_deref(),
            Some("1.5.0")
        );

        // engines.dsh stays advisory even with declared requirements and an
        // unrelated mismatch never requires force.
        let advisory = declared_version(
            Some(">=9.0.0"),
            json!([{"id": "host.http-routes", "range": ">=1.0.0"}]),
            "3.0.0",
        );
        let compatibility = compatibility_for_plugin("declared-plugin", &advisory);
        assert_eq!(
            compatibility["status"], "advisory-mismatch",
            "{compatibility}"
        );
        assert_eq!(compatibility["blocking"], false, "{compatibility}");
        assert_eq!(compatibility["advisory"], true, "{compatibility}");
        assert!(capability_gate_error("declared-plugin", "3.0.0", &compatibility, false).is_none());
        assert!(!install_was_forced(&compatibility, true));
        assert_eq!(
            default_version("declared-plugin", &[advisory]).as_deref(),
            Some("3.0.0")
        );
    }

    #[test]
    fn malformed_capability_declaration_preserves_engines_verdict() {
        let declarations = [
            json!({"schema": 2, "requires": [{"id": "connection", "range": ">=1.0.0"}]}),
            json!({"requires": [{"id": "connection", "range": ">=1.0.0"}]}),
            json!({"schema": 1, "requires": {"id": "connection", "range": ">=1.0.0"}}),
            json!({"schema": 1, "requires": [
                {"id": "Bad Id", "range": ">=1.0.0"},
                {"id": "connection", "range": "not a range"},
                {"id": "connection", "range": "workspace:^1.0.0"}
            ]}),
            json!("garbage"),
            json!(null),
        ];
        for capabilities in declarations {
            for (engines, expected_status, compatible) in [
                (Some(">=0.3.0-rc.1"), "declared-compatible", json!(true)),
                (None, "unknown", Value::Null),
                (Some(">=9.0.0"), "advisory-mismatch", json!(false)),
            ] {
                let mut version = market_version(engines, "1.0.0");
                version.insert("capabilities".to_owned(), capabilities.clone());
                let compatibility = compatibility_for_plugin("declared-plugin", &version);
                assert_eq!(
                    compatibility["status"], expected_status,
                    "{capabilities}: {compatibility}"
                );
                assert_eq!(
                    compatibility["compatible"], compatible,
                    "{capabilities}: {compatibility}"
                );
                assert_eq!(
                    compatibility["blocking"], false,
                    "{capabilities}: {compatibility}"
                );
                assert!(
                    compatibility.get("missing").is_none(),
                    "{capabilities}: {compatibility}"
                );
            }
        }
    }

    #[test]
    fn official_verdict_wins_over_declared_capabilities() {
        let mut version = market_version(Some(">=0.3.0-rc.1"), "1.0.0");
        version.insert(
            "capabilities".to_owned(),
            json!({"schema": 1, "requires": [{"id": "host.http-routes", "range": ">=1.0.0"}]}),
        );
        let blocked = compatibility_for_plugin("@deepseek-ai/dsh-cua-bundle", &version);
        assert_eq!(blocked["status"], "capability-blocked");
        assert_eq!(blocked["blocking"], true);
        assert_eq!(blocked["owner"], "dshr-runtime");
        assert!(
            blocked["missing"]
                .as_array()
                .is_some_and(|missing| missing.iter().any(|id| id == "native-computer-use"))
        );
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("computer-use"))
        );
    }

    #[test]
    fn legacy_overlay_flows_through_declared_capability_evaluation() {
        let none = market_version(Some(">=0.3.0-rc.1"), "1.0.0");
        let blocked = compatibility_for_plugin("@nanmicoder/dsh-agent-teams", &none);
        assert_eq!(blocked["status"], "capability-blocked");
        assert_eq!(blocked["missing"], json!(["connection", "subagents"]));
        assert_eq!(blocked["owner"], "dshr-host");
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("C-full boundary"))
        );

        // A satisfied explicit requirement adds nothing to missing; the legacy
        // requirements still drive the block with the overlay reason.
        let with_satisfied = declared_version(
            Some(">=0.3.0-rc.1"),
            json!([{"id": "host.http-routes", "range": ">=1.0.0"}]),
            "1.0.0",
        );
        let blocked = compatibility_for_plugin("@nanmicoder/dsh-agent-teams", &with_satisfied);
        assert_eq!(blocked["missing"], json!(["connection", "subagents"]));
        assert_eq!(blocked["owner"], "dshr-host");
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("C-full boundary"))
        );

        // Explicit requirements come first in missing; the legacy overlay owns
        // reason/owner whenever it contributes a missing capability.
        let with_extra = declared_version(
            Some(">=0.3.0-rc.1"),
            json!([{"id": "host.http-routes", "range": ">=2.0.0"}]),
            "1.0.0",
        );
        let blocked = compatibility_for_plugin("@nanmicoder/dsh-agent-teams", &with_extra);
        assert_eq!(
            blocked["missing"],
            json!(["host.http-routes", "connection", "subagents"])
        );
        assert_eq!(blocked["owner"], "dshr-host");
        assert!(
            blocked["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("C-full boundary"))
        );

        // The same explicit requirement on an ordinary plugin uses the
        // generated declaration reason, not the legacy text.
        let declared_only = compatibility_for_plugin("declared-plugin", &with_extra);
        assert_eq!(declared_only["missing"], json!(["host.http-routes"]));
        assert!(declared_only["reason"].as_str().is_some_and(|reason| {
            reason.contains("does not advertise") || reason.contains(">=2.0.0")
        }));
    }

    #[test]
    fn capability_provided_versions_do_not_follow_product_or_api_profile_versions() {
        let product = product_version();
        let profile = primary_api_profile();
        for capability in crate::host_capabilities::PROVIDED {
            assert_ne!(capability.version, product);
            assert_ne!(capability.version, profile.version);
        }
    }

    #[test]
    fn install_gate_blocks_only_capability_blocks() {
        let advisory = compatibility_of(&market_version(Some(">=9.0.0"), "2.0.0"));
        let unknown = compatibility_of(&market_version(None, "2.0.0"));
        let declared = compatibility_of(&market_version(Some(">=0.3.0-rc.1"), "2.0.0"));
        let mut blocked_version = Map::new();
        blocked_version.insert("version".to_owned(), json!("0.1.34"));
        blocked_version.insert("engines".to_owned(), json!({"dsh": ">=0.1.2-alpha.2"}));
        let blocked = compatibility_for_plugin("@nanmicoder/dsh-agent-teams", &blocked_version);

        for (label, compatibility) in [
            ("advisory", &advisory),
            ("unknown", &unknown),
            ("declared", &declared),
        ] {
            assert_eq!(
                capability_gate_error("demo", "2.0.0", compatibility, false),
                None,
                "{label}"
            );
            assert_eq!(
                capability_gate_error("demo", "2.0.0", compatibility, true),
                None,
                "{label}"
            );
            assert!(!install_was_forced(compatibility, true), "{label}");
        }
        let error = capability_gate_error("@nanmicoder/dsh-agent-teams", "0.1.34", &blocked, false)
            .expect("capability block without force is refused");
        assert!(
            error.contains("@nanmicoder/dsh-agent-teams@0.1.34"),
            "{error}"
        );
        assert!(error.contains("is not compatible with dshr"), "{error}");
        assert!(error.contains("C-full boundary"), "{error}");
        assert_eq!(
            capability_gate_error("@nanmicoder/dsh-agent-teams", "0.1.34", &blocked, true),
            None
        );
        assert!(install_was_forced(&blocked, true));
        assert!(!install_was_forced(&blocked, false));
    }

    #[test]
    fn install_request_accepts_explicit_force_override() {
        let request: InstallFromIndex = serde_json::from_value(json!({
            "url": "https://example.test/index.json",
            "name": "@nanmicoder/dsh-agent-teams",
            "version": "0.1.34",
            "confirm": true,
            "force": true
        }))
        .expect("deserialize install request");
        assert!(request.confirm);
        assert!(request.force);
    }

    #[tokio::test]
    async fn validates_public_format_one_index_when_online() {
        const PUBLIC_INDEX_URL: &str = "https://cdn.dsh.so/market/index.json";
        let client = match reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
        {
            Ok(client) => client,
            Err(_) => return,
        };
        let response = match client
            .get(PUBLIC_INDEX_URL)
            .header("Accept", "application/json")
            .send()
            .await
        {
            Ok(response) => response,
            Err(error) => {
                eprintln!("skipping public index test: {error}");
                return;
            }
        };
        if !response.status().is_success() {
            eprintln!(
                "skipping public index test: HTTP {}",
                response.status().as_u16()
            );
            return;
        }
        let bytes = match response.bytes().await {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("skipping public index test: {error}");
                return;
            }
        };
        assert!(
            bytes.len() <= MAX_INDEX_BYTES,
            "public index exceeds the {MAX_INDEX_BYTES}-byte limit"
        );
        let value: Value = serde_json::from_slice(&bytes).expect("public index is JSON");
        validate_index(&value, PUBLIC_INDEX_URL).expect("public format-1 index validates");
        assert!(
            value["plugins"]
                .as_array()
                .is_some_and(|plugins| !plugins.is_empty()),
            "public index lists plugins"
        );
    }

    fn serve_failing_then_valid(
        body: String,
    ) -> (
        String,
        std::sync::Arc<std::sync::atomic::AtomicUsize>,
        std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) {
        use std::io::{Read, Write};
        use std::sync::atomic::{AtomicBool, AtomicUsize};

        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("addr");
        let hits = std::sync::Arc::new(AtomicUsize::new(0));
        let healthy = std::sync::Arc::new(AtomicBool::new(false));
        let hits_thread = std::sync::Arc::clone(&hits);
        let healthy_thread = std::sync::Arc::clone(&healthy);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut buffer = [0u8; 4096];
                let _ = stream.read(&mut buffer);
                hits_thread.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let response = if healthy_thread.load(std::sync::atomic::Ordering::SeqCst) {
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                } else {
                    "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 3\r\nConnection: close\r\n\r\nbad"
                        .to_owned()
                };
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });
        (format!("http://{address}/index.json"), hits, healthy)
    }

    #[tokio::test]
    async fn failed_fetch_is_not_cached_for_the_full_ttl() {
        use std::sync::atomic::Ordering;

        let (url, hits, healthy) = serve_failing_then_valid(sample().to_string());
        assert!(fetch_index(&url, false).await.is_err());
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        // Inside the short negative window a duplicate request reuses the
        // failure without hitting the upstream again.
        assert!(fetch_index(&url, false).await.is_err());
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        // Retry forces a fresh fetch even inside that window.
        healthy.store(true, Ordering::SeqCst);
        let recovered = fetch_index(&url, true).await.expect("forced refresh");
        assert_eq!(recovered["format"], 1);
        assert_eq!(hits.load(Ordering::SeqCst), 2);
        // A refreshed success is cached for the full positive TTL.
        assert!(fetch_index(&url, false).await.is_ok());
        assert_eq!(hits.load(Ordering::SeqCst), 2);

        // Without an explicit refresh, recovery still happens once the
        // bounded negative TTL (<= 2s) expires.
        let (url2, hits2, healthy2) = serve_failing_then_valid(sample().to_string());
        assert!(fetch_index(&url2, false).await.is_err());
        healthy2.store(true, Ordering::SeqCst);
        tokio::time::sleep(NEGATIVE_CACHE_TTL + Duration::from_millis(50)).await;
        assert!(fetch_index(&url2, false).await.is_ok());
        assert_eq!(hits2.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn negative_cache_window_is_bounded() {
        let url = "https://unit.invalid/negative-cache.json";
        cache()
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(
                url.to_owned(),
                CacheEntry {
                    at: Instant::now(),
                    result: Err("upstream 502".to_owned()),
                },
            );
        assert!(cached_index(url, true).is_some());
        // Preview/install never act on a cached failure.
        assert!(cached_index(url, false).is_none());
        cache()
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(
                url.to_owned(),
                CacheEntry {
                    at: Instant::now() - NEGATIVE_CACHE_TTL - Duration::from_millis(5),
                    result: Err("upstream 502".to_owned()),
                },
            );
        assert!(cached_index(url, true).is_none());
        assert!(NEGATIVE_CACHE_TTL <= Duration::from_secs(2));
        assert_eq!(CACHE_TTL, Duration::from_secs(300));
        cache()
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(url);
    }

    #[test]
    fn market_failure_log_names_route_url_reason_cache_duration_and_attempt() {
        let line = market_failure_line(
            "/v1/plugins/market/index",
            "https://user:secret@market.example/index.json",
            "https://market.example/index.json answered HTTP 502\nsecond line",
            true,
            Duration::from_millis(3),
            0,
        );
        assert!(line.contains("route=/v1/plugins/market/index"), "{line}");
        assert!(
            line.contains("url=https://market.example/index.json"),
            "{line}"
        );
        assert!(!line.contains("secret"), "{line}");
        assert!(line.contains("answered HTTP 502 second line"), "{line}");
        assert!(line.contains("cache=hit"), "{line}");
        assert!(line.contains("duration_ms=3"), "{line}");
        assert!(line.contains("upstream_attempt=0"), "{line}");
        let miss = market_failure_line(
            "/v1/plugins/market/index",
            "https://market.example/index.json",
            "boom",
            false,
            Duration::from_millis(12),
            1,
        );
        assert!(miss.contains("cache=miss"), "{miss}");
        assert!(miss.contains("upstream_attempt=1"), "{miss}");
    }

    #[test]
    fn install_failure_message_is_localized_and_keeps_the_exit_code() {
        let output = "npm ERR! 404 Not Found\nnpm ERR! code E404\n";
        let (english_ru, russian) =
            install_failure_texts(Lang::Ru, "dsh-plugin-foo", "1.0.0", Some(1), output);
        assert!(english_ru.contains("exit code 1"), "{english_ru}");
        assert!(english_ru.contains("npm ERR! code E404"), "{english_ru}");
        assert!(
            russian.contains("Не удалось установить плагин dsh-plugin-foo 1.0.0"),
            "{russian}"
        );
        assert!(russian.contains("с кодом 1"), "{russian}");
        let (_, english) =
            install_failure_texts(Lang::En, "dsh-plugin-foo", "1.0.0", Some(1), output);
        assert!(
            english.starts_with("Could not install plugin dsh-plugin-foo 1.0.0"),
            "{english}"
        );
        let (_, no_output) = install_failure_texts(Lang::En, "x", "1.0.0", None, "   \n");
        assert!(
            no_output.contains("the installer produced no output"),
            "{no_output}"
        );
    }

    #[tokio::test]
    async fn installer_timeout_kills_the_child_process() {
        let dir = tempfile::tempdir().expect("tempdir");
        let pid_file = dir.path().join("pid");
        let mut command = tokio::process::Command::new("sh");
        command
            .arg("-c")
            .arg(format!("echo $$ > {}; exec sleep 30", pid_file.display()))
            .stdin(std::process::Stdio::null());
        let outcome = run_installer(command, Duration::from_millis(200)).await;
        assert!(matches!(outcome, InstallerOutcome::TimedOut(_)));
        let pid = std::fs::read_to_string(&pid_file)
            .expect("pid file")
            .trim()
            .to_owned();
        assert!(!pid.is_empty(), "installer pid");
        let mut alive = true;
        for _ in 0..20 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            alive = std::process::Command::new("kill")
                .arg("-0")
                .arg(&pid)
                .status()
                .map(|status| status.success())
                .unwrap_or(false);
            if !alive {
                break;
            }
        }
        assert!(!alive, "timed-out installer process {pid} is still running");
    }
}
