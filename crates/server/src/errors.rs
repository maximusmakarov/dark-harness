//! Localized HTTP/SSE error text without changing the stable protocol.
//!
//! The server keeps the legacy English `error` field and every machine code /
//! `--json` output unchanged. Every error response additionally receives a
//! localized `message`, a stable `message_key` and a `code`, selected from the
//! active `ui.language` (`ru`/`en`). Responses that only carried a status code
//! get a localized JSON error body; JSON error bodies keep their original
//! fields and gain the localized ones.

use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;
use dshr_agent::AgentError;
use dshr_i18n::{Lang, ServerErrorText};
use serde_json::{Value, json};

use crate::AppState;

tokio::task_local! {
    static REQUEST_LANGUAGE: Lang;
}

/// Active request language for handlers that emit errors outside the HTTP
/// middleware (JSON-RPC and SSE turn events). Falls back to English.
#[must_use]
pub(crate) fn current_language() -> Lang {
    REQUEST_LANGUAGE
        .try_with(|language| *language)
        .unwrap_or(Lang::En)
}

/// Language of one request, read live from `ui.language` (the same merged
/// config the settings page reports), falling back to the configured startup
/// language.
#[must_use]
pub(crate) fn request_language(state: &AppState) -> Lang {
    let language = crate::settings_api::effective_ui(state).language;
    let language = if language.trim().is_empty() {
        state.config.language.as_str()
    } else {
        language.as_str()
    };
    Lang::parse(language)
}

/// Wrap a request in the task-local language, then localize its error response.
pub(crate) async fn localize_errors(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let language = request_language(&state);
    REQUEST_LANGUAGE
        .scope(language, async move {
            let response = next.run(request).await;
            localize_response(language, response).await
        })
        .await
}

async fn localize_response(language: Lang, response: Response) -> Response {
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    if let Some(content_type) = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        && !content_type.starts_with("application/json")
    {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let bytes = match to_bytes(body, 2 * 1024 * 1024).await {
        Ok(bytes) => bytes,
        Err(_) => return Response::from_parts(parts, Body::empty()),
    };
    let mut value: Value = if bytes.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(_) => return Response::from_parts(parts, Body::from(bytes)),
        }
    };
    let mut changed = false;
    if bytes.is_empty() {
        value = status_error_body(language, status);
        changed = true;
    } else if let Some(object) = value.as_object_mut()
        && let Some(english) = object.get("error").and_then(Value::as_str)
    {
        let text = language.server_error(status.as_u16(), english);
        object.entry("code").or_insert_with(|| json!(text.code));
        object
            .entry("message")
            .or_insert_with(|| json!(text.message));
        object
            .entry("message_key")
            .or_insert_with(|| json!(text.key));
        changed = true;
    }
    if !changed {
        return Response::from_parts(parts, Body::from(bytes));
    }
    let body = serde_json::to_vec(&value).unwrap_or_default();
    parts.headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(body))
}

/// Localized user-facing text for one agent turn failure on the SSE stream.
/// The English diagnostic stays available as the fallback for unknown errors.
#[must_use]
pub(crate) fn agent_turn_error(language: Lang, error: &AgentError) -> ServerErrorText {
    let (kind, detail) = match error {
        AgentError::Cancelled => ("failed", "cancelled"),
        AgentError::Denied(detail) => ("denied", detail.as_str()),
        AgentError::MaxSteps => ("max_steps", ""),
        AgentError::BudgetExceeded => ("budget", ""),
        // The placeholder adapter (and any adapter built without a key) fails
        // with `LlmError::MissingCredentials`, which the agent carries as its
        // display text. Keep that failure typed so the shell can point at the
        // Models onboarding instead of showing a generic LLM error.
        AgentError::Llm(detail) if detail.starts_with("missing credentials") => {
            ("credential_missing", detail.as_str())
        }
        AgentError::Llm(detail) => ("llm", detail.as_str()),
        AgentError::Session(detail) => ("session", detail.as_str()),
        AgentError::Tool(detail) => ("tool", detail.as_str()),
    };
    language.turn_error(kind, detail)
}

/// Localized JSON-RPC error text with its stable message key.
#[must_use]
pub(crate) fn rpc_error_text(language: Lang, message: &str) -> (&'static str, String) {
    language.rpc_error(message)
}

/// Construct the localized JSON-RPC error body for one stable numeric code.
#[must_use]
pub(crate) fn rpc_error_body(language: Lang, code: i64, message: &str) -> Value {
    let (key, localized) = rpc_error_text(language, message);
    json!({
        "code": code,
        "message": localized,
        "data": {
            "message_key": key,
            "fallback": message,
        }
    })
}

/// Generic localized error body for status-only handlers.
#[must_use]
pub(crate) fn status_error_body(language: Lang, status: StatusCode) -> Value {
    let text = language.server_status(status.as_u16());
    json!({
        "error": status.canonical_reason().unwrap_or("request failed"),
        "code": text.code,
        "message": text.message,
        "message_key": text.key,
    })
}

/// Localized fields for an error nested inside a successful response (for
/// example one unreadable market index in the index list). The caller keeps
/// its existing English `error` field and spreads these fields next to it.
#[must_use]
pub(crate) fn error_fields(language: Lang, status: StatusCode, english: &str) -> Value {
    let text = language.server_error(status.as_u16(), english);
    json!({
        "code": text.code,
        "message": text.message,
        "message_key": text.key,
    })
}
