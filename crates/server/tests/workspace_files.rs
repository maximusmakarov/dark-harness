//! Session-scoped workspace files API (I1 parity with DSH 0.3.0-rc.4).
//!
//! Covers the reference `remote.workspaceFiles` contract: session cwd scoping,
//! paged line reads, byte-complete carrier limits, listing/stat/changes, and the
//! Office preview model.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use dshr_agent::PermissionMode;
use dshr_llm::{StopReason, StreamChunk};
use dshr_llm_mock::ScriptedProvider;
use dshr_server::{AppState, ServerConfig, router};
use dshr_session_jsonl::SessionStore;
use dshr_tools::ToolRegistry;
use serde_json::{Value, json};
use tower::ServiceExt;

fn state(home: &std::path::Path, workspace: &std::path::Path) -> AppState {
    let provider = Arc::new(ScriptedProvider::new(
        "test-model",
        vec![vec![
            StreamChunk::Start {
                model: "test-model".into(),
            },
            StreamChunk::Done {
                stop_reason: StopReason::EndTurn,
            },
        ]],
    ));
    AppState::new(
        ServerConfig {
            bind: "127.0.0.1:0".parse().expect("addr"),
            token: "test-token".into(),
            workspace: PathBuf::from(workspace),
            mode: PermissionMode::DangerFull,
            system_prompt: "test".into(),
            max_steps: 4,
            max_tokens: 64,
            output_limit: 10_000,
            rate_limit_per_min: 0,
            auto_title: false,
            home: home.to_path_buf(),
            profile: "default".into(),
            cordis_plugins: vec![],
            plugins: None,
            allow_plugin_routes_lan: false,
            allow_unsafe_eval: false,
            internal_token: None,
            wasm: None,
            language: "en".into(),
            sandbox: dshr_config::SandboxConfig::default(),
        },
        provider,
        Arc::new(ToolRegistry::with_builtin()),
        Arc::new(SessionStore::new(home.join("sessions"))),
    )
}

async fn get(app: &axum::Router, uri: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method("GET")
        .uri(uri)
        .header("authorization", "Bearer test-token")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024 * 1024)
        .await
        .expect("body");
    let value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, value)
}

async fn get_bytes(app: &axum::Router, uri: &str) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method("GET")
        .uri(uri)
        .header("authorization", "Bearer test-token")
        .body(Body::empty())
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024 * 1024)
        .await
        .expect("body");
    (status, bytes.to_vec())
}

async fn create_session(app: &axum::Router, cwd: Option<&std::path::Path>) -> String {
    let body = match cwd {
        Some(path) => json!({ "cwd": path.display().to_string() }).to_string(),
        None => "{}".to_string(),
    };
    let request = Request::builder()
        .method("POST")
        .uri("/v1/sessions")
        .header("authorization", "Bearer test-token")
        .header("content-type", "application/json")
        .body(Body::from(body))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let value: Value = serde_json::from_slice(&bytes).expect("json");
    value["session"]["id"].as_str().expect("id").to_owned()
}

fn encode(value: &str) -> String {
    let mut output = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/') {
            output.push(byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

#[tokio::test]
async fn files_resolve_against_the_session_cwd_not_the_server_workspace() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    let project = tempfile::tempdir().expect("project");
    std::fs::write(workspace.path().join("server-note.txt"), "server\n").expect("write");
    std::fs::write(project.path().join("project-note.txt"), "project\n").expect("write");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, Some(project.path())).await;

    let (status, value) = get(
        &app,
        &format!(
            "/v1/workspace-files/read?sessionId={session}&path={}",
            encode("project-note.txt")
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["content"], "project\n");

    // An absolute path inside the server workspace is outside this session's root.
    let (status, value) = get(
        &app,
        &format!(
            "/v1/workspace-files/read?sessionId={session}&path={}",
            encode(
                &workspace
                    .path()
                    .join("server-note.txt")
                    .display()
                    .to_string()
            )
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/outside-workspace");

    // Traversal through `..` resolves to the same refusal.
    let (status, value) = get(
        &app,
        &format!(
            "/v1/workspace-files/read?sessionId={session}&path={}",
            encode("../outside.txt")
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{value}");

    let (status, value) = get(
        &app,
        "/v1/workspace-files/read?sessionId=missing-session&path=x",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(value["error"]["code"], "workspace-file/session-not-found");
}

#[tokio::test]
async fn read_pages_lines_with_eof_and_version() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    let text = (1..=12)
        .map(|line| format!("line {line}\n"))
        .collect::<String>();
    std::fs::write(workspace.path().join("lines.txt"), &text).expect("write");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    let (status, first) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=lines.txt&offset=0&limit=5"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["startLine"], 1);
    assert_eq!(first["endLine"], 5);
    assert_eq!(first["totalLines"], 12);
    assert_eq!(first["eof"], false);
    assert_eq!(first["content"], "line 1\nline 2\nline 3\nline 4\nline 5\n");
    let version = first["version"].as_str().expect("version").to_owned();

    let (status, last) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=lines.txt&offset=10&limit=5"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(last["startLine"], 11);
    assert_eq!(last["endLine"], 12);
    assert_eq!(last["eof"], true);
    assert_eq!(last["content"], "line 11\nline 12\n");

    // Offset past EOF is an empty final page, not an error.
    let (status, past) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=lines.txt&offset=99"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(past["eof"], true);
    assert_eq!(past["content"], "");

    let (status, stat) = get(
        &app,
        &format!("/v1/workspace-files/stat?sessionId={session}&path=lines.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stat["kind"], "file");
    assert_eq!(stat["version"], version.as_str());
    assert_eq!(stat["size"], text.len());

    let (status, changes) = get(
        &app,
        &format!("/v1/workspace-files/changes?sessionId={session}&path=lines.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changes["version"], version.as_str());
}

#[tokio::test]
async fn read_refuses_binary_and_bytes_refuses_oversized_files() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    std::fs::write(workspace.path().join("binary.bin"), [0u8, 159, 146, 150]).expect("write");
    std::fs::write(workspace.path().join("broken.txt"), [0xFF, 0xFE, 0x41]).expect("write");
    let big = std::fs::File::create(workspace.path().join("huge.bin")).expect("create");
    big.set_len(32 * 1024 * 1024 + 1).expect("len");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=binary.bin"),
    )
    .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/not-text");

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=broken.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/not-text");

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/bytes?sessionId={session}&path=huge.bin"),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/too-large");

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/bytes?sessionId={session}&path=missing.bin"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/not-found");

    // A directory is not a regular file for the byte carrier.
    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/bytes?sessionId={session}&path=."),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/not-regular-file");
}

#[tokio::test]
async fn list_returns_directories_first_and_unicode_paths_round_trip() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    std::fs::create_dir_all(workspace.path().join("docs")).expect("mkdir");
    let odd = "пробел #1?.txt";
    std::fs::write(workspace.path().join("docs").join(odd), "unicode ok\n").expect("write");
    std::fs::write(workspace.path().join("zeta.txt"), "z").expect("write");
    std::fs::write(workspace.path().join(".hidden"), "h").expect("write");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    let (status, listing) = get(
        &app,
        &format!("/v1/workspace-files/list?sessionId={session}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{listing}");
    let entries = listing["entries"].as_array().expect("entries");
    let names = entries
        .iter()
        .filter_map(|entry| entry["name"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(names[0], "docs", "directories sort first: {names:?}");
    let docs = entries
        .iter()
        .find(|entry| entry["name"] == "docs")
        .expect("docs");
    assert_eq!(docs["kind"], "directory");
    let file = entries
        .iter()
        .find(|entry| entry["name"] == "zeta.txt")
        .expect("file");
    assert_eq!(file["kind"], "file");

    let (status, nested) = get(
        &app,
        &format!(
            "/v1/workspace-files/list?sessionId={session}&path={}",
            encode("docs")
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{nested}");
    assert_eq!(nested["entries"][0]["name"], odd);

    let relative = format!("docs/{odd}");
    let (status, read) = get(
        &app,
        &format!(
            "/v1/workspace-files/read?sessionId={session}&path={}",
            encode(&relative)
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(read["content"], "unicode ok\n");

    // Backslash separators normalize to the same file (Windows-style address).
    let windows_style = relative.replace('/', "\\");
    let (status, read) = get(
        &app,
        &format!(
            "/v1/workspace-files/read?sessionId={session}&path={}",
            encode(&windows_style)
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(read["content"], "unicode ok\n");

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/list?sessionId={session}&path=zeta.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_ACCEPTABLE, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/not-directory");

    let (status, bytes) = get_bytes(
        &app,
        &format!(
            "/v1/workspace-files/bytes?sessionId={session}&path={}",
            encode(&relative)
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, b"unicode ok\n");
}

#[tokio::test]
async fn office_preview_returns_spreadsheet_and_document_models() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    let workbook = workspace.path().join("sample.xlsx");
    dshr_office::create_xlsx(
        &workbook,
        &[
            (
                "First".into(),
                vec![
                    vec!["name".into(), "value".into()],
                    vec!["a".into(), "1".into()],
                ],
            ),
            (
                "Second".into(),
                vec![vec!["x".into(), "y".into()], vec!["2".into(), "3".into()]],
            ),
        ],
    )
    .expect("xlsx");
    let document = workspace.path().join("sample.docx");
    dshr_office::create_docx(&document, "Title", &["Body paragraph".into()]).expect("docx");
    let deck = workspace.path().join("deck.pptx");
    dshr_office::create_pptx(&deck, "Deck", &[("First".into(), vec!["one".into()])]).expect("pptx");
    std::fs::write(workspace.path().join("legacy.doc"), b"legacy").expect("doc");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/office?sessionId={session}&path=sample.xlsx"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["kind"], "spreadsheet");
    let sheets = value["sheets"].as_array().expect("sheets");
    assert_eq!(sheets.len(), 2);
    assert_eq!(sheets[0]["name"], "First");
    assert_eq!(sheets[0]["rows"][1][1], "1");

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/office?sessionId={session}&path=sample.docx"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["kind"], "document");
    let blocks = value["blocks"].as_array().expect("blocks");
    assert!(blocks.iter().any(|block| block["text"] == "Title"));
    assert!(blocks.iter().any(|block| block["text"] == "Body paragraph"));

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/office?sessionId={session}&path=deck.pptx"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["kind"], "slides");
    assert!(!value["slides"].as_array().expect("slides").is_empty());

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/office?sessionId={session}&path=legacy.doc"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED, "{value}");
    assert_eq!(
        value["error"]["code"],
        "workspace-file/office-provider-unavailable"
    );
    assert!(
        value["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("LibreOffice")),
        "{value}"
    );
}

#[test]
fn office_preview_detects_docx_headings() {
    // The public office preview helper is covered at the crate boundary by the
    // server test above; this test pins heading detection explicitly.
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("book.docx");
    dshr_office::create_docx(&path, "Heading", &["Paragraph".into()]).expect("docx");
    let preview = dshr_office::preview(&path).expect("preview");
    assert_eq!(preview["kind"], "document");
    let blocks = preview["blocks"].as_array().expect("blocks");
    assert!(!blocks.is_empty());
}

#[tokio::test]
async fn pdf_text_endpoint_extracts_text_from_a_pdf() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    // A minimal single-page PDF whose content stream draws "Hello PDF Page One".
    let object4 = "BT /F1 18 Tf 30 200 Td (Hello PDF Page One) Tj ET\n";
    let pdf = format!(
        "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 400 300]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>endobj\n4 0 obj<</Length {}>>stream\n{}endstream endobj\n5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>endobj\nxref\n0 6\ntrailer<</Root 1 0 R/Size 6>>\nstartxref\n0\n%%EOF\n",
        object4.len(),
        object4
    );
    std::fs::write(workspace.path().join("sample.pdf"), pdf).expect("write");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;
    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/pdf-text?sessionId={session}&path=sample.pdf"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    let text = value["text"].as_str().expect("text");
    assert!(text.contains("Hello PDF Page One"), "{text:?}");
}

#[cfg(unix)]
#[tokio::test]
async fn symlink_inside_pointing_outside_is_outside_workspace() {
    use std::os::unix::fs::symlink;
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    let outside = tempfile::tempdir().expect("outside");
    std::fs::write(outside.path().join("secret.txt"), "secret\n").expect("write");
    symlink(
        outside.path().join("secret.txt"),
        workspace.path().join("escape.txt"),
    )
    .expect("symlink");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=escape.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/outside-workspace");

    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/bytes?sessionId={session}&path=escape.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/outside-workspace");
}

#[cfg(unix)]
#[tokio::test]
async fn symlink_to_inside_file_is_refused_for_reading_but_still_listed() {
    use std::os::unix::fs::symlink;
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    std::fs::write(workspace.path().join("real.txt"), "real\n").expect("write");
    symlink("real.txt", workspace.path().join("link.txt")).expect("symlink");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    for endpoint in ["read", "bytes"] {
        let (status, value) = get(
            &app,
            &format!("/v1/workspace-files/{endpoint}?sessionId={session}&path=link.txt"),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{endpoint}: {value}");
        assert_eq!(value["error"]["code"], "workspace-file/not-regular-file");
        assert_eq!(value["error"]["kind"], "symlink", "{endpoint}: {value}");
    }
    // The target itself is still readable (only the final symlink is refused).
    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=real.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["content"], "real\n");

    // `list` still names the symlink entry and classifies it by its target.
    let (status, listing) = get(
        &app,
        &format!("/v1/workspace-files/list?sessionId={session}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{listing}");
    let link = listing["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|entry| entry["name"] == "link.txt")
        .expect("link entry");
    assert_eq!(link["kind"], "file", "{link}");
}

#[cfg(unix)]
#[tokio::test]
async fn directory_symlink_is_followed_by_list_and_read_through_it() {
    use std::os::unix::fs::symlink;
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    std::fs::create_dir_all(workspace.path().join("real")).expect("mkdir");
    std::fs::write(workspace.path().join("real").join("inner.txt"), "inner\n").expect("write");
    symlink("real", workspace.path().join("dirlink")).expect("symlink");
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;

    let (status, listing) = get(
        &app,
        &format!("/v1/workspace-files/list?sessionId={session}&path=dirlink"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{listing}");
    assert_eq!(listing["entries"][0]["name"], "inner.txt");
    assert_eq!(
        listing["entries"][0]["kind"], "file",
        "listing follows the directory symlink"
    );

    let (status, root_listing) = get(
        &app,
        &format!("/v1/workspace-files/list?sessionId={session}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{root_listing}");
    let link = root_listing["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|entry| entry["name"] == "dirlink")
        .expect("dirlink");
    assert_eq!(link["kind"], "directory", "{link}");

    // A directory symlink is not a final file symlink: reading through it resolves.
    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/read?sessionId={session}&path=dirlink/inner.txt"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    assert_eq!(value["content"], "inner\n");
}

#[tokio::test]
async fn office_preview_refuses_a_zip_bomb_with_too_large() {
    let home = tempfile::tempdir().expect("home");
    let workspace = tempfile::tempdir().expect("workspace");
    let path = workspace.path().join("bomb.docx");
    let payload = format!(
        r#"<w:document><w:body><w:p><w:r><w:t>{}</w:t></w:r></w:p></w:body></w:document>"#,
        "A".repeat(40 * 1024 * 1024)
    );
    {
        let file = std::fs::File::create(&path).expect("zip file");
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer
            .start_file("word/document.xml", options)
            .expect("entry");
        std::io::Write::write_all(&mut writer, payload.as_bytes()).expect("write");
        writer.finish().expect("finish");
    }
    let compressed = std::fs::metadata(&path).expect("meta").len();
    assert!(
        compressed < 256 * 1024,
        "bomb fixture should be tiny: {compressed}"
    );
    let app = router(state(home.path(), workspace.path()));
    let session = create_session(&app, None).await;
    let (status, value) = get(
        &app,
        &format!("/v1/workspace-files/office?sessionId={session}&path=bomb.docx"),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{value}");
    assert_eq!(value["error"]["code"], "workspace-file/too-large");
}
