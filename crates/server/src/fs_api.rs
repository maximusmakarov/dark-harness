//! Read-only filesystem endpoints for the shell (`openFile`, project tree).
//!
//! Extracted from the server root (W2): both are workspace/loopback-confined
//! and need only `AppState` + auth.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use serde_json::{Value, json};

use crate::{AppState, authorize};

/// Immediate subdirectories of `path`, for the project-folder tree. Local
/// only: exposing the filesystem over a LAN bind would leak the host layout.
pub(crate) async fn list_dirs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    if !state.config.bind.ip().is_loopback() {
        return Err(StatusCode::FORBIDDEN);
    }
    let requested = query.get("path").map(String::as_str).unwrap_or("/");
    let folder = if requested == "~" {
        std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .ok_or(StatusCode::BAD_REQUEST)?
    } else {
        std::path::PathBuf::from(requested)
    };
    if !folder.is_absolute() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let folder = tokio::fs::canonicalize(&folder)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    if !folder.is_dir() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut entries = Vec::new();
    let mut reader = tokio::fs::read_dir(&folder)
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?;
    while let Some(entry) = reader
        .next_entry()
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?
    {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        entries.push(json!({
            "name": entry.file_name().to_string_lossy(),
            "path": path.display().to_string(),
        }));
    }
    entries.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .cmp(&b["name"].as_str().unwrap_or_default().to_ascii_lowercase())
    });
    entries.truncate(500);
    Ok(Json(json!({
        "path": folder.display().to_string(),
        "entries": entries,
    })))
}

/// One workspace file for the shell's file inspector (`openFile` owner callback).
///
/// Read-only, workspace-confined (after canonicalization), capped at 64 KiB so a
/// plugin cannot use `openFile` to pull an unbounded payload into the UI.
pub(crate) async fn workspace_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let requested = query
        .get("path")
        .map(String::as_str)
        .map(str::trim)
        .unwrap_or_default();
    if requested.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let candidate = std::path::Path::new(requested);
    let joined = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        state.config.workspace.join(candidate)
    };
    let root = tokio::fs::canonicalize(&state.config.workspace)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let path = tokio::fs::canonicalize(&joined)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    if !path.starts_with(&root) {
        return Err(StatusCode::FORBIDDEN);
    }
    let metadata = tokio::fs::metadata(&path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    if !metadata.is_file() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let limit = 64 * 1024usize;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let truncated = bytes.len() > limit;
    let content = String::from_utf8_lossy(&bytes[..bytes.len().min(limit)]).to_string();
    let relative = path.strip_prefix(&root).unwrap_or(&path);
    Ok(Json(json!({
        "path": relative.to_string_lossy(),
        "content": content,
        "truncated": truncated,
    })))
}

// ---------------------------------------------------------------------------
// Session-scoped workspace files API (parity with 0.3.0-rc.4
// `remote.workspaceFiles`: stat / read / readBytes / list / changes).
//
// Every route resolves the workspace root of the Session referenced by
// `sessionId` (`session.header.cwd`), then confines the canonicalized target to
// that root. The JSON error envelope is `{ "error": { "code", "message" } }`
// with codes mirroring the reference `workspace-file/*` vocabulary.
// ---------------------------------------------------------------------------

use axum::body::Body;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Largest file served by `read`/`bytes` (the reference `maxFileBytes`).
pub const MAX_WORKSPACE_FILE_BYTES: u64 = 32 * 1024 * 1024;
/// Default and maximum page size for `read` in lines.
pub const DEFAULT_WORKSPACE_PAGE_LINES: usize = 5000;
/// Maximum byte size of one `read` page.
pub const MAX_WORKSPACE_PAGE_BYTES: usize = 2 * 1024 * 1024;
/// Maximum entries returned by `list`.
pub const MAX_WORKSPACE_LIST_ENTRIES: usize = 2000;
/// Largest workbook accepted by the Office preview.
pub const MAX_OFFICE_PREVIEW_BYTES: u64 = 16 * 1024 * 1024;
/// Time budget for one Office preview request (reference `timeoutMs=15000`).
pub const OFFICE_PREVIEW_TIMEOUT_SECS: u64 = 15;

/// Typed API failure rendered as the reference-shaped JSON error envelope.
pub struct FileError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    /// Reference `workspace-file/not-regular-file` / `not-directory` detail:
    /// `"directory"`, `"symlink"`, `"file"` or `"other"`. Additive field.
    pub kind: Option<&'static str>,
}

impl FileError {
    fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            kind: None,
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "workspace-file/not-found", message)
    }

    fn outside(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "workspace-file/outside-workspace",
            message,
        )
    }

    fn too_large(limit: u64) -> Self {
        Self::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "workspace-file/too-large",
            format!("file exceeds the {limit} byte preview limit"),
        )
    }

    fn not_regular(kind: &'static str) -> Self {
        Self {
            kind: Some(kind),
            ..Self::new(
                StatusCode::CONFLICT,
                "workspace-file/not-regular-file",
                different_kind_message(kind),
            )
        }
    }

    fn not_directory(kind: &'static str) -> Self {
        Self {
            kind: Some(kind),
            ..Self::new(
                StatusCode::NOT_ACCEPTABLE,
                "workspace-file/not-directory",
                format!("path is not a directory ({kind})"),
            )
        }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "workspace-file/bad-request",
            message,
        )
    }
}

fn different_kind_message(kind: &'static str) -> String {
    match kind {
        "directory" => "path is a directory, not a regular file".to_owned(),
        "symlink" => "symbolic links are not read as files".to_owned(),
        _ => "path is not a regular file".to_owned(),
    }
}

impl IntoResponse for FileError {
    fn into_response(self) -> Response {
        let mut error = json!({ "code": self.code, "message": self.message });
        if let (Some(kind), Some(object)) = (self.kind, error.as_object_mut()) {
            object.insert("kind".into(), Value::String(kind.to_owned()));
        }
        (self.status, Json(json!({ "error": error }))).into_response()
    }
}

type FileResult<T> = Result<T, FileError>;

fn unauthorized() -> FileError {
    FileError::new(
        StatusCode::UNAUTHORIZED,
        "workspace-file/unauthorized",
        "unauthorized",
    )
}

/// Normalize foreign path separators. Windows callers may pass `\` separated
/// paths; on POSIX a backslash is a legal filename character, but the file
/// address format always uses `/`, so treating `\` as a separator here keeps
/// the address contract identical on every platform (the reference
/// `parseFileAddress` does the same).
fn normalize_request_path(requested: &str) -> String {
    requested.replace('\\', "/")
}

fn is_windows_absolute(path: &str) -> bool {
    let bytes = path.as_bytes();
    (bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/')
        || path.starts_with("//")
}

/// Component-wise containment. `case_insensitive` models the Windows rule
/// (drive/UNC roots compare ASCII case-insensitively); POSIX is case-sensitive.
/// Pure so both modes are testable on any host.
fn path_within_with(root: &Path, target: &Path, case_insensitive: bool) -> bool {
    let root_parts: Vec<_> = root.components().collect();
    let target_parts: Vec<_> = target.components().collect();
    if target_parts.len() < root_parts.len() {
        return false;
    }
    root_parts
        .iter()
        .zip(target_parts.iter())
        .all(|(left, right)| {
            if case_insensitive {
                left.as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&right.as_os_str().to_string_lossy())
            } else {
                left == right
            }
        })
}

/// Whether `target` (canonicalized) is inside `root` (canonicalized). Windows
/// paths compare ASCII case-insensitively; POSIX paths are case-sensitive.
#[cfg(not(windows))]
fn path_within(root: &Path, target: &Path) -> bool {
    path_within_with(root, target, false)
}

#[cfg(windows)]
fn path_within(root: &Path, target: &Path) -> bool {
    path_within_with(root, target, true)
}

/// Turn a filesystem spelling into the `/`-separated display spelling used by
/// the workspace-files API and by `fileAddressFor`.
///
/// Windows canonicalization yields verbatim paths: `\\?\C:\x` becomes
/// `C:/x`, while a UNC verbatim path `\\?\UNC\srv\share\x` must stay
/// absolute — `//srv/share/x`, never the relative `UNC/srv/share/x` (which
/// would make `fileAddressFor` join it under the cwd and 404 on UNC shares).
fn normalize_display_path(raw: &str) -> String {
    let slashed = raw.replace('\\', "/");
    if let Some(rest) = slashed.strip_prefix("//?/") {
        if rest
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("UNC/"))
        {
            return format!("//{}", &rest[4..]);
        }
        return rest.to_owned();
    }
    if let Some(rest) = slashed.strip_prefix("//./") {
        return rest.to_owned();
    }
    slashed
}

fn display_path(path: &Path) -> String {
    normalize_display_path(&path.to_string_lossy())
}

fn relative_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(display_path)
        .unwrap_or_else(|_| display_path(path))
}

async fn session_root(state: &AppState, session_id: Option<&str>) -> FileResult<PathBuf> {
    let base = if let Some(id) = session_id.filter(|value| !value.is_empty()) {
        let session = state.store.open(id).map_err(|_| {
            FileError::new(
                StatusCode::NOT_FOUND,
                "workspace-file/session-not-found",
                format!("session '{id}' not found"),
            )
        })?;
        let cwd = session.header.cwd;
        if cwd.trim().is_empty() {
            state.config.workspace.clone()
        } else {
            PathBuf::from(cwd)
        }
    } else {
        state.config.workspace.clone()
    };
    tokio::fs::canonicalize(&base).await.map_err(|error| {
        FileError::new(
            StatusCode::NOT_FOUND,
            "workspace-file/root-not-found",
            format!("workspace root is unavailable: {error}"),
        )
    })
}

/// The pre-canonicalization path: absolute (POSIX, drive, UNC) or relative to
/// the session root.
fn joined_path(root: &Path, normalized: &str) -> PathBuf {
    let candidate = Path::new(normalized);
    if candidate.is_absolute() || is_windows_absolute(normalized) || normalized.starts_with("//") {
        PathBuf::from(normalized)
    } else {
        root.join(candidate)
    }
}

async fn resolve_existing(root: &Path, requested: &str) -> FileResult<PathBuf> {
    let normalized = normalize_request_path(requested);
    if normalized.is_empty() {
        return Err(FileError::bad_request("path is required"));
    }
    let joined = joined_path(root, &normalized);
    let canonical = tokio::fs::canonicalize(&joined)
        .await
        .map_err(|_| FileError::not_found(format!("'{requested}' not found")))?;
    if !path_within(root, &canonical) {
        return Err(FileError::outside(format!(
            "'{requested}' is outside the session workspace"
        )));
    }
    Ok(canonical)
}

/// File-reading operations refuse a final symlink, even one pointing back
/// inside the workspace (reference `dsh-api-workspace-files`: "the file-reading
/// operations also refuse a final symlink"). Called after `resolve_existing`,
/// so a link that resolves outside the workspace reports `outside-workspace`.
async fn refuse_final_symlink(root: &Path, requested: &str) -> FileResult<()> {
    let normalized = normalize_request_path(requested);
    if normalized.is_empty() {
        return Ok(());
    }
    let joined = joined_path(root, &normalized);
    match tokio::fs::symlink_metadata(&joined).await {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(FileError::not_regular("symlink")),
        _ => Ok(()),
    }
}

fn version_of(metadata: &std::fs::Metadata) -> String {
    let mtime = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0);
    format!("{mtime}:{}", metadata.len())
}

fn kind_of(metadata: &std::fs::Metadata) -> &'static str {
    if metadata.is_dir() {
        "directory"
    } else if metadata.is_file() {
        "file"
    } else {
        "other"
    }
}

fn query_param<'a>(query: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
    query.get(key).map(String::as_str)
}

/// Decode text bytes: UTF-8 (BOM tolerated), UTF-16 with BOM, and refuse NUL /
/// invalid UTF-8 so binary files report `not-text` instead of lossy mojibake.
fn decode_text(bytes: &[u8]) -> Option<String> {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8(rest.to_vec()).ok();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return decode_utf16(rest, true);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return decode_utf16(rest, false);
    }
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes.to_vec()).ok()
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            if little_endian {
                u16::from_le_bytes(*pair)
            } else {
                u16::from_be_bytes(*pair)
            }
        })
        .collect::<Vec<_>>();
    if units.contains(&0) {
        return None;
    }
    String::from_utf16(&units).ok()
}

fn not_text() -> FileError {
    FileError::new(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "workspace-file/not-text",
        "file is not UTF-8/UTF-16 text",
    )
}

async fn file_metadata(path: &Path) -> FileResult<std::fs::Metadata> {
    tokio::fs::metadata(path)
        .await
        .map_err(|_| FileError::not_found(format!("'{}' not found", display_path(path))))
}

/// `GET /v1/workspace-files/stat?sessionId=&path=`
pub(crate) async fn workspace_file_stat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Json<Value>> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let path = resolve_existing(&root, requested).await?;
    let metadata = file_metadata(&path).await?;
    Ok(Json(json!({
        "path": display_path(&path),
        "relativePath": relative_display(&root, &path),
        "name": path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        "kind": kind_of(&metadata),
        "size": metadata.len(),
        "version": version_of(&metadata),
    })))
}

/// `GET /v1/workspace-files/read?sessionId=&path=&offset=&limit=`
///
/// Line pages: `offset` is a zero-based line index, `limit` the page size
/// (default and maximum [`DEFAULT_WORKSPACE_PAGE_LINES`]). A page never exceeds
/// [`MAX_WORKSPACE_PAGE_BYTES`] unless a single line is larger.
pub(crate) async fn workspace_file_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Json<Value>> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let path = resolve_existing(&root, requested).await?;
    refuse_final_symlink(&root, requested).await?;
    let metadata = file_metadata(&path).await?;
    if !metadata.is_file() {
        return Err(FileError::not_regular(kind_of(&metadata)));
    }
    if metadata.len() > MAX_WORKSPACE_FILE_BYTES {
        return Err(FileError::too_large(MAX_WORKSPACE_FILE_BYTES));
    }
    let offset = query_param(&query, "offset")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let limit = query_param(&query, "limit")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(DEFAULT_WORKSPACE_PAGE_LINES)
        .clamp(1, DEFAULT_WORKSPACE_PAGE_LINES);
    let bytes = tokio::fs::read(&path).await.map_err(|error| {
        FileError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "workspace-file/read-failed",
            error.to_string(),
        )
    })?;
    let text = decode_text(&bytes).ok_or_else(not_text)?;
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let total_lines = lines.len();
    let start = offset.min(total_lines);
    let mut content = String::new();
    let mut end = start;
    while end < total_lines && end - start < limit {
        let line = lines[end];
        if end > start && content.len() + line.len() > MAX_WORKSPACE_PAGE_BYTES {
            break;
        }
        content.push_str(line);
        end += 1;
    }
    Ok(Json(json!({
        "path": display_path(&path),
        "relativePath": relative_display(&root, &path),
        "content": content,
        "startLine": start + 1,
        "endLine": end,
        "totalLines": total_lines,
        "eof": end >= total_lines,
        "version": version_of(&metadata),
    })))
}

/// `GET /v1/workspace-files/bytes?sessionId=&path=`
///
/// Byte-complete carrier for images, PDF, HTML and spreadsheets. Refuses files
/// above [`MAX_WORKSPACE_FILE_BYTES`] instead of truncating them.
pub(crate) async fn workspace_file_bytes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Response> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let path = resolve_existing(&root, requested).await?;
    refuse_final_symlink(&root, requested).await?;
    let metadata = file_metadata(&path).await?;
    if !metadata.is_file() {
        return Err(FileError::not_regular(kind_of(&metadata)));
    }
    if metadata.len() > MAX_WORKSPACE_FILE_BYTES {
        return Err(FileError::too_large(MAX_WORKSPACE_FILE_BYTES));
    }
    let bytes = tokio::fs::read(&path).await.map_err(|error| {
        FileError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "workspace-file/read-failed",
            error.to_string(),
        )
    })?;
    let version = version_of(&metadata);
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CACHE_CONTROL, "no-store")
        .header("x-dshr-version", version)
        .header("x-dshr-size", metadata.len().to_string())
        .body(Body::from(bytes))
        .map_err(|error| {
            FileError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "workspace-file/read-failed",
                error.to_string(),
            )
        })?;
    Ok(response)
}

struct ListedEntry {
    name: String,
    path: String,
    relative_path: String,
    kind: &'static str,
    size: u64,
}

/// `GET /v1/workspace-files/list?sessionId=&path=`
///
/// Immediate children of a directory (directories first, ASCII case-insensitive
/// name order), capped at [`MAX_WORKSPACE_LIST_ENTRIES`].
pub(crate) async fn workspace_file_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Json<Value>> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let directory = if requested.trim().is_empty() {
        root.clone()
    } else {
        resolve_existing(&root, requested).await?
    };
    let metadata = file_metadata(&directory).await?;
    if !metadata.is_dir() {
        let normalized = normalize_request_path(requested);
        let probe = if normalized.trim().is_empty() {
            root.clone()
        } else {
            joined_path(&root, &normalized)
        };
        let kind = match tokio::fs::symlink_metadata(&probe).await {
            Ok(meta) if meta.file_type().is_symlink() => "symlink",
            Ok(meta) => kind_of(&meta),
            Err(_) => "other",
        };
        return Err(FileError::not_directory(kind));
    }
    let mut reader = tokio::fs::read_dir(&directory).await.map_err(|error| {
        FileError::new(
            StatusCode::FORBIDDEN,
            "workspace-file/list-failed",
            error.to_string(),
        )
    })?;
    let mut entries = Vec::new();
    let mut truncated = false;
    while let Some(entry) = reader.next_entry().await.map_err(|error| {
        FileError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "workspace-file/list-failed",
            error.to_string(),
        )
    })? {
        let path = entry.path();
        // Follow symlinks for classification; unreadable entries stay `other`.
        let (kind, size) = match tokio::fs::metadata(&path).await {
            Ok(meta) => (kind_of(&meta), meta.len()),
            Err(_) => ("other", 0),
        };
        if entries.len() >= MAX_WORKSPACE_LIST_ENTRIES {
            truncated = true;
            break;
        }
        entries.push(ListedEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: display_path(&path),
            relative_path: relative_display(&root, &path),
            kind,
            size,
        });
    }
    entries.sort_by(|left, right| {
        let left_dir = left.kind == "directory";
        let right_dir = right.kind == "directory";
        right_dir
            .cmp(&left_dir)
            .then_with(|| {
                left.name
                    .to_ascii_lowercase()
                    .cmp(&right.name.to_ascii_lowercase())
            })
            .then_with(|| left.name.cmp(&right.name))
    });
    let items = entries
        .into_iter()
        .map(|entry| {
            json!({
                "name": entry.name,
                "path": entry.path,
                "relativePath": entry.relative_path,
                "kind": entry.kind,
                "size": entry.size,
            })
        })
        .collect::<Vec<_>>();
    Ok(Json(json!({
        "path": display_path(&directory),
        "relativePath": relative_display(&root, &directory),
        "entries": items,
        "truncated": truncated,
    })))
}

/// `GET /v1/workspace-files/changes?sessionId=&path=`
///
/// Cheap version probe used for the changed-file banner / auto refresh.
pub(crate) async fn workspace_file_changes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Json<Value>> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let path = resolve_existing(&root, requested).await?;
    let metadata = file_metadata(&path).await?;
    Ok(Json(json!({
        "path": display_path(&path),
        "kind": kind_of(&metadata),
        "size": metadata.len(),
        "version": version_of(&metadata),
    })))
}

/// `GET /v1/workspace-files/office?sessionId=&path=`
///
/// Structured Office model: Word paragraphs/headings, PowerPoint slides and
/// spreadsheet sheets (stored cell values). Legacy `.doc`/`.ppt` containers
/// need a LibreOffice host provider that this build does not bundle and report
/// `workspace-file/office-provider-unavailable` with guidance.
pub(crate) async fn workspace_file_office(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Json<Value>> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let path = resolve_existing(&root, requested).await?;
    refuse_final_symlink(&root, requested).await?;
    let metadata = file_metadata(&path).await?;
    if !metadata.is_file() {
        return Err(FileError::not_regular(kind_of(&metadata)));
    }
    if metadata.len() > MAX_OFFICE_PREVIEW_BYTES {
        return Err(FileError::too_large(MAX_OFFICE_PREVIEW_BYTES));
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "doc" | "ppt") {
        return Err(FileError::new(
            StatusCode::NOT_IMPLEMENTED,
            "workspace-file/office-provider-unavailable",
            "Legacy .doc/.ppt preview needs a LibreOffice conversion provider. Convert the file to .docx/.pptx or open it in a desktop office application.",
        ));
    }
    let version = version_of(&metadata);
    let task_path = path.clone();
    let preview = tokio::time::timeout(
        std::time::Duration::from_secs(OFFICE_PREVIEW_TIMEOUT_SECS),
        tokio::task::spawn_blocking(move || dshr_office::preview(&task_path)),
    )
    .await
    .map_err(|_| {
        FileError::new(
            StatusCode::GATEWAY_TIMEOUT,
            "workspace-file/office-timeout",
            format!("Office preview exceeded the {OFFICE_PREVIEW_TIMEOUT_SECS} s time budget"),
        )
    })?
    .map_err(|error| {
        FileError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "workspace-file/office-conversion-failed",
            format!("office preview task failed: {error}"),
        )
    })?
    .map_err(|error| {
        let (status, code) = match error {
            dshr_office::OfficeError::Unsupported(_) => (
                StatusCode::NOT_IMPLEMENTED,
                "workspace-file/office-provider-unavailable",
            ),
            dshr_office::OfficeError::TooLarge(_) => {
                (StatusCode::PAYLOAD_TOO_LARGE, "workspace-file/too-large")
            }
            _ => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "workspace-file/office-conversion-failed",
            ),
        };
        FileError::new(status, code, error.to_string())
    })?;
    let mut value = preview;
    if let Some(object) = value.as_object_mut() {
        object.insert("path".into(), Value::String(display_path(&path)));
        object.insert(
            "relativePath".into(),
            Value::String(relative_display(&root, &path)),
        );
        object.insert("version".into(), Value::String(version));
    }
    Ok(Json(value))
}

/// `GET /v1/workspace-files/pdf-text?sessionId=&path=`
///
/// Accessible text projection of a PDF (used beside the native page viewer and
/// as a non-empty fallback where the browser PDF plugin is unavailable).
pub(crate) async fn workspace_file_pdf_text(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> FileResult<Json<Value>> {
    authorize(&state, &headers, None).map_err(|_| unauthorized())?;
    let root = session_root(&state, query_param(&query, "sessionId")).await?;
    let requested = query_param(&query, "path").unwrap_or_default();
    let path = resolve_existing(&root, requested).await?;
    refuse_final_symlink(&root, requested).await?;
    let metadata = file_metadata(&path).await?;
    if !metadata.is_file() {
        return Err(FileError::not_regular(kind_of(&metadata)));
    }
    if metadata.len() > MAX_WORKSPACE_FILE_BYTES {
        return Err(FileError::too_large(MAX_WORKSPACE_FILE_BYTES));
    }
    let bytes = tokio::fs::read(&path).await.map_err(|error| {
        FileError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "workspace-file/read-failed",
            error.to_string(),
        )
    })?;
    let text = tokio::task::spawn_blocking(move || pdf_extract::extract_text_from_mem(&bytes))
        .await
        .map_err(|error| {
            FileError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "workspace-file/pdf-text-failed",
                format!("pdf text task failed: {error}"),
            )
        })?
        .map_err(|error| {
            FileError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "workspace-file/pdf-text-failed",
                error.to_string(),
            )
        })?;
    Ok(Json(
        json!({ "text": text, "version": version_of(&metadata) }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_path_handles_windows_verbatim_drive_and_unc_spellings() {
        // Verbatim drive path: the `\\?\` prefix is dropped.
        assert_eq!(normalize_display_path(r"\\?\C:\x"), "C:/x");
        assert_eq!(
            normalize_display_path(r"\\?\C:\Users\A B\file.md"),
            "C:/Users/A B/file.md"
        );
        // Verbatim UNC path stays absolute (`//srv/share/...`), never `UNC/...`.
        assert_eq!(
            normalize_display_path(r"\\?\UNC\srv\share\x"),
            "//srv/share/x"
        );
        assert_eq!(
            normalize_display_path(r"\\?\UNC\srv\share\dir\file.md"),
            "//srv/share/dir/file.md"
        );
        // Ordinary and already-slashed paths are unchanged.
        assert_eq!(normalize_display_path("C:\\x"), "C:/x");
        assert_eq!(normalize_display_path("//srv/share/x"), "//srv/share/x");
        assert_eq!(
            normalize_display_path("/tmp/a b/файл.md"),
            "/tmp/a b/файл.md"
        );
        assert_eq!(
            display_path(Path::new("/tmp/a b/файл.md")),
            "/tmp/a b/файл.md"
        );
    }

    #[test]
    fn path_within_compares_components_case_sensitively_or_not() {
        let root = Path::new("/srv/share");
        assert!(path_within_with(
            root,
            Path::new("/srv/share/dir/file"),
            false
        ));
        assert!(!path_within_with(
            root,
            Path::new("/srv/share2/file"),
            false
        ));
        assert!(!path_within_with(root, Path::new("/SRV/Share/file"), false));
        assert!(path_within_with(root, Path::new("/SRV/Share/file"), true));

        let drive = Path::new("C:/Work");
        assert!(path_within_with(drive, Path::new("c:/work/Sub/x"), true));
        assert!(!path_within_with(drive, Path::new("c:/work/Sub/x"), false));
        assert!(!path_within_with(drive, Path::new("D:/Work/x"), true));
    }

    #[test]
    fn windows_list_path_round_trips_through_the_address_spelling() {
        // A list entry produced from `\\?\UNC\srv\share\dir` is absolute
        // `//srv/share/dir/file`; fileAddressFor keeps it absolute and
        // parseFileAddress returns the same decoded path.
        let listed = normalize_display_path(r"\\?\UNC\srv\share\dir\file.md");
        assert!(listed.starts_with("//"), "{listed}");
        assert_eq!(listed, "//srv/share/dir/file.md");
        let encoded: Vec<String> = listed
            .split('/')
            .map(|segment| {
                segment
                    .bytes()
                    .map(|byte| {
                        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~')
                        {
                            (byte as char).to_string()
                        } else {
                            format!("%{:02X}", byte)
                        }
                    })
                    .collect::<String>()
            })
            .collect();
        let address = format!("dsh-resource://file/session/ses_1/{}", encoded.join("/"));
        // Two leading empty segments keep the UNC `//` on parse (path-style segments).
        assert_eq!(
            address,
            "dsh-resource://file/session/ses_1///srv/share/dir/file.md"
        );
        let tail = address
            .strip_prefix("dsh-resource://file/session/ses_1/")
            .expect("prefix");
        let decoded = tail
            .split('/')
            .map(|segment| {
                // minimal percent-decoder for the test (the UI uses decodeURIComponent)
                let mut out = Vec::new();
                let bytes = segment.as_bytes();
                let mut i = 0;
                while i < bytes.len() {
                    if bytes[i] == b'%'
                        && i + 2 < bytes.len()
                        && let Ok(value) = u8::from_str_radix(&segment[i + 1..i + 3], 16)
                    {
                        out.push(value);
                        i += 3;
                        continue;
                    }
                    out.push(bytes[i]);
                    i += 1;
                }
                String::from_utf8(out).expect("utf8")
            })
            .collect::<Vec<_>>()
            .join("/");
        assert_eq!(decoded, "//srv/share/dir/file.md");
    }
}
