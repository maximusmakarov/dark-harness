//! Official React 19 shell (FP-2, t4).
//!
//! Served as the default `/` route and by desktop; the Leptos shell remains
//! available at `/legacy` as the fallback/compatibility shell. This page loads
//! the shared runtime (React 19 + the vendored official `ui-*` packages) and
//! mounts the official layout/chat/sidebar/conversation stack, with dshr
//! Settings/Plugins/Market panels layered on top.

use axum::{
    extract::State,
    http::{HeaderValue, header},
    response::{Html, IntoResponse, Response},
};

/// Serves the official shell page with the shell CSP and the session cookie.
pub(crate) async fn page(State(state): State<crate::AppState>) -> Response {
    let mut response = page_with_runtime("/next-runtime.js");
    if state.config.bind.ip().is_loopback()
        && let Ok(cookie) = HeaderValue::from_str(&format!(
            "dshr_session={}; Path=/; HttpOnly; SameSite=Strict",
            state.session_cookie
        ))
    {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    response
}

/// Serves the conversation probe page with the probe runtime.
pub(crate) async fn probe_page() -> Response {
    page_with_runtime("/probe-runtime.js")
}

fn page_with_runtime(runtime: &str) -> Response {
    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>dshr · official shell</title>
<link rel="manifest" href="/manifest.webmanifest">
<link rel="stylesheet" href="/next-tokens.css">
<style>
  html, body {{ margin: 0; height: 100%; background: var(--dsw-alias-bg-base, #111); color: var(--dsw-alias-label-primary, #eee); font: 14px/1.45 -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }}
  #root {{ height: 100%; }}
</style>
</head>
<body data-ds-dark-theme>
<div id="root"></div>
<script src="{runtime}"></script>
<script src="/next-file-sidebar.js"></script>
<script src="/next-settings-panels.js"></script>
<script src="/next.js"></script>
</body>
</html>"#
    );
    let mut response = Html(html).into_response();
    for (name, value) in crate::web_assets::shell_headers() {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}

/// Serves the generated slot catalog for the official shell's plugin host.
/// The bridge in plugin frames reads the same catalog through
/// `window.__DSHR_SLOT_META__`; the official shell uses it to separate
/// standard props from owner props when it relays them to frames (t16).
pub(crate) async fn slot_catalog() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/json; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        dshr_cordis::client::SLOT_CATALOG_JSON.as_bytes(),
    )
        .into_response()
}

/// Serves the official ui-theme tokens for the prototype shell.
pub(crate) async fn tokens() -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        crate::plugin_web::UI_THEME_CSS.as_bytes(),
    )
        .into_response()
}

/// Serves the prototype application script.
pub(crate) async fn script() -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-cache"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        include_bytes!("../assets/next/next.js").as_slice(),
    )
        .into_response()
}

/// Serves the Dark Harness Settings pages contributed into the official
/// settings shell's slot ledger (Models, Agent presets, Account, Remote
/// connection and the remaining General rows).
pub(crate) async fn script_settings_panels() -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-cache"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        include_bytes!("../assets/next/settings-panels.js").as_slice(),
    )
        .into_response()
}

/// Serves the right-sidebar / document-preview module of the official shell.
pub(crate) async fn script_file_sidebar() -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "no-cache"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        include_bytes!("../assets/next/file-sidebar.js").as_slice(),
    )
        .into_response()
}
