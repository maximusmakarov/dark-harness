//! Experimental React 19 shell prototype (`/next`).
//!
//! It is deliberately separate from the Leptos shell: the C-full track needs
//! the official `ui-*` packages and a React host, while the Leptos shell
//! remains the default until visual parity is proven. This page loads the
//! shared runtime (React 19 + official primitives + ui-theme tokens) and draws
//! the session list and transcript with official components.

use axum::{
    http::{HeaderValue, header},
    response::{Html, IntoResponse, Response},
};

/// Serves the prototype page with the shell CSP.
pub(crate) async fn page() -> Response {
    page_with_runtime("/next-runtime.js")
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
<title>dshr · next shell</title>
<link rel="stylesheet" href="/next-tokens.css">
<style>
  html, body {{ margin: 0; height: 100%; background: var(--dsw-alias-bg-base, #111); color: var(--dsw-alias-label-primary, #eee); font: 14px/1.45 -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; }}
  #root {{ height: 100%; }}
</style>
</head>
<body data-ds-dark-theme>
<div id="root"></div>
<script src="{runtime}"></script>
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
