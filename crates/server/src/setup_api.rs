//! Setup state for a server that starts without a provider, plus the
//! provider-credential check endpoint.
//!
//! `serve` used to refuse to start when the active route had no credential.
//! It now builds an [`UnconfiguredProvider`] placeholder instead: the settings
//! endpoints keep working, a saved key rebuilds the real adapter live, and
//! `GET /v1/setup` tells the web onboarding and the desktop shell whether the
//! server still needs a provider.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::Json;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use dshr_config::credentials;
use dshr_config::models::{ModelsDocument, Protocol, ResolvedProvider};
use dshr_i18n::Lang;
use dshr_llm::{Capabilities, ChunkStream, LlmError, LlmProvider, Request};
use dshr_session::now_rfc3339;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::{AppState, authorize};

type ApiError = (StatusCode, Json<Value>);

/// Upper bound for one credential check. Long enough for a slow gateway,
/// short enough that the onboarding "Check" button never hangs the page.
const CHECK_TIMEOUT: Duration = Duration::from_secs(8);
const CHECK_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

fn error(status: StatusCode, message: impl Into<String>) -> ApiError {
    (status, Json(json!({ "error": message.into() })))
}

fn authorized(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    authorize(state, headers, None)
        .map_err(|_| error(StatusCode::UNAUTHORIZED, "missing or invalid bearer token"))
}

/// Placeholder adapter used by `serve` while the active route has no usable
/// credential.
///
/// It reports the route and model that *will* be used so `/v1/setup` and the
/// session header stay meaningful on a clean home. Any model request fails
/// with [`LlmError::MissingCredentials`], which the turn stream surfaces as the
/// typed `credential_missing` error.
#[derive(Debug, Clone)]
pub struct UnconfiguredProvider {
    provider: String,
    model: String,
    message: String,
}

impl UnconfiguredProvider {
    /// `provider` is the configured route; `message` is the same hint the
    /// adapters give ("set KEY in the environment or save it in Settings").
    #[must_use]
    pub fn new(
        provider: impl Into<String>,
        model: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            provider: provider.into(),
            model: model.into(),
            message: message.into(),
        }
    }
}

#[async_trait]
impl LlmProvider for UnconfiguredProvider {
    fn name(&self) -> &str {
        &self.provider
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }

    fn is_unconfigured(&self) -> bool {
        true
    }

    fn route(&self) -> Option<&str> {
        Some(&self.provider)
    }

    async fn stream(
        &self,
        _request: Request,
        _cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError> {
        Err(LlmError::MissingCredentials(self.message.clone()))
    }
}

/// Last credential evaluation and last provider error of this process.
#[derive(Debug, Clone)]
pub(crate) struct SetupStatus {
    credentials_checked_at: String,
    last_error: Option<Value>,
}

/// Shared setup state stored in [`AppState`].
#[derive(Clone)]
pub(crate) struct SetupHandle(Arc<Mutex<SetupStatus>>);

impl SetupHandle {
    pub(crate) fn new() -> Self {
        Self(Arc::new(Mutex::new(SetupStatus {
            credentials_checked_at: now_rfc3339(),
            last_error: None,
        })))
    }

    /// Records one credential evaluation: the timestamp moves and the last
    /// error is replaced (a successful settings apply clears it).
    pub(crate) fn record(&self, checked_at: &str, last_error: Option<Value>) {
        let mut status = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        status.credentials_checked_at = checked_at.to_owned();
        status.last_error = last_error;
    }

    fn snapshot(&self) -> SetupStatus {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

/// One `last_error` object, in the shape `/v1/setup` and failure check
/// responses use. Messages never carry a credential value.
pub(crate) fn setup_error(
    code: &str,
    message: impl Into<String>,
    provider: Option<&str>,
    checked_at: &str,
) -> Value {
    json!({
        "code": code,
        "message": message.into(),
        "provider": provider,
        "checked_at": checked_at,
    })
}

/// Localize one stored setup error (the stored object keeps the English
/// `message`; the response adds `message_key` and `fallback` and replaces
/// `message` with the text for the active `ui.language`).
fn localize_setup_error(language: Lang, mut value: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        let code = object
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("setup.error")
            .to_owned();
        if let Some(english) = object.get("message").and_then(Value::as_str) {
            let english = english.to_owned();
            object.insert(
                "message".into(),
                json!(language.setup_message(&code, &english)),
            );
            object.insert("message_key".into(), json!(code));
            object.insert("fallback".into(), json!(english));
        }
    }
    value
}

/// The `GET /v1/setup` body: whether the server has a working provider, which
/// route/model is active, and what the last credential evaluation saw.
pub(crate) fn setup_view(state: &AppState) -> Result<Value, ApiError> {
    let language = crate::errors::request_language(state);
    let snapshot = crate::models_api::providers_snapshot(state)?;
    let (route, model, _, reasoning_effort) = crate::models_api::active_model(state);
    let row = snapshot["providers"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["active"] == json!(true)))
        .cloned()
        .unwrap_or(Value::Null);
    let unconfigured = state.provider().is_unconfigured();
    let status = state.setup.snapshot();
    let provider_name = row["id"]
        .as_str()
        .filter(|value| !value.is_empty())
        .map_or_else(|| route.clone(), str::to_owned);
    // Only the active provider's error explains the setup state. A failed
    // check of another route is that route's diagnostic and must not make the
    // active one look broken (nor replace the placeholder's reason).
    let last_error = status
        .last_error
        .filter(|error| error["provider"].as_str() == Some(provider_name.as_str()))
        .or_else(|| {
            unconfigured.then(|| {
                let reference = row["key_reference"].as_str().unwrap_or_default();
                let hint = if reference.is_empty() {
                    "save an API key in Settings -> Models".to_owned()
                } else {
                    format!("set {reference} in the environment or save it in Settings -> Models")
                };
                setup_error(
                    "credential_missing",
                    format!("no credential configured for provider '{provider_name}' ({hint})"),
                    Some(&provider_name),
                    &status.credentials_checked_at,
                )
            })
        })
        .map(|error| localize_setup_error(language, error));
    let active = json!({
        "provider": provider_name,
        "model": model,
        "reasoning_effort": reasoning_effort,
        "display_name": row["display_name"]
            .as_str()
            .map_or_else(|| provider_name.clone(), str::to_owned),
        "protocol": row["protocol"].clone(),
        "base_url": row["effective_base_url"].clone(),
        "unconfigured": unconfigured,
        "usable": row["usable"].as_bool().unwrap_or(false),
        "account": row["account"].as_bool().unwrap_or(false),
        "key_reference": row["key_reference"].clone(),
        "credential_configured": row["credential_configured"].as_bool().unwrap_or(false),
        "credential_source": row["credential_source"].clone(),
        "credential_masked": row["credential_masked"].clone(),
        "error": row["error"].clone(),
        "error_message": row["message"].clone(),
        "error_message_key": row["message_key"].clone(),
        "error_code": row["code"].clone(),
    });
    Ok(json!({
        "needs_provider": unconfigured,
        "ready": !unconfigured,
        "active": active,
        "last_error": last_error,
        "credentials_checked_at": status.credentials_checked_at,
    }))
}

/// `GET /v1/setup`: stable setup snapshot for the web onboarding and the
/// desktop shell. Always `200`, also on a clean home without a provider.
pub async fn get_setup(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    authorized(&state, &headers)?;
    Ok(Json(setup_view(&state)?))
}

/// A credential resolved the way `provider_router` resolves it: the route's
/// reference first, then the adapters' historical fallbacks. The bool says
/// whether the value is the DeepSeek account grant.
struct CheckCredential {
    value: String,
    source: &'static str,
    account_token: bool,
}

fn resolve_check_credential(
    resolved: &ResolvedProvider,
    reference: &str,
    home: &Path,
) -> Option<CheckCredential> {
    let read = |name: &str| credentials::resolve(home, name);
    if let Some(found) = read(reference) {
        return Some(CheckCredential {
            value: found.value().to_owned(),
            source: found.source().id(),
            account_token: reference == "DSH_DEEPSEEK_TOKEN",
        });
    }
    let candidates: &[&str] = match resolved.protocol {
        Protocol::AnthropicMessages => &["DEEPSEEK_API_KEY", "DSH_DEEPSEEK_TOKEN"],
        Protocol::OpenAiChat => &["OPENAI_API_KEY", "ROUTERAI_API_KEY"],
    };
    for name in candidates {
        if let Some(found) = read(name) {
            return Some(CheckCredential {
                value: found.value().to_owned(),
                source: found.source().id(),
                account_token: *name == "DSH_DEEPSEEK_TOKEN",
            });
        }
    }
    None
}

/// Candidate model-listing URLs for one route. Order follows the adapters:
/// DeepSeek's Anthropic-shaped base ends in `/anthropic`, while its listing
/// lives one level up.
fn check_urls(protocol: Protocol, base_url: &str) -> Vec<String> {
    let base = base_url.trim().trim_end_matches('/');
    match protocol {
        Protocol::OpenAiChat => vec![format!("{base}/models")],
        Protocol::AnthropicMessages => {
            if let Some(root) = base.strip_suffix("/anthropic") {
                vec![format!("{root}/models"), format!("{base}/v1/models")]
            } else if base.ends_with("/v1") {
                vec![format!("{base}/models")]
            } else {
                vec![format!("{base}/v1/models"), format!("{base}/models")]
            }
        }
    }
}

fn default_base_url(protocol: Protocol) -> &'static str {
    match protocol {
        Protocol::AnthropicMessages => "https://api.deepseek.com/anthropic",
        Protocol::OpenAiChat => "https://api.openai.com/v1",
    }
}

/// What one model-listing attempt produced.
enum Attempt {
    Listed {
        url: String,
        http_status: u16,
        models: Vec<Value>,
    },
    Unsupported {
        url: String,
        http_status: u16,
    },
    Failed {
        status: &'static str,
        url: Option<String>,
        http_status: Option<u16>,
        message: String,
        retryable: bool,
    },
}

async fn attempt_listing(
    client: &reqwest::Client,
    url: &str,
    protocol: Protocol,
    credential: &CheckCredential,
) -> Attempt {
    let mut request = client.get(url).header("accept", "application/json");
    request = match protocol {
        Protocol::OpenAiChat => request.bearer_auth(&credential.value),
        Protocol::AnthropicMessages => {
            let request = request.header("anthropic-version", "2023-06-01");
            if credential.account_token {
                request.header("x-dsh-auth-token", &credential.value)
            } else {
                request.header("x-api-key", &credential.value)
            }
        }
    };
    let response = match request.send().await {
        Ok(response) => response,
        Err(failure) => {
            let timed_out = failure.is_timeout();
            let retryable = true;
            let message = if timed_out {
                format!(
                    "the provider check timed out after {} seconds",
                    CHECK_TIMEOUT.as_secs()
                )
            } else {
                format!("cannot reach the provider: {}", failure.without_url())
            };
            return Attempt::Failed {
                status: "network_error",
                url: Some(url.to_owned()),
                http_status: None,
                message,
                retryable,
            };
        }
    };
    let http_status = response.status().as_u16();
    if matches!(http_status, 404 | 405 | 501) {
        return Attempt::Unsupported {
            url: url.to_owned(),
            http_status,
        };
    }
    if http_status == 401 || http_status == 403 {
        return Attempt::Failed {
            status: "auth_rejected",
            url: Some(url.to_owned()),
            http_status: Some(http_status),
            message: format!("the provider rejected the credential (HTTP {http_status})"),
            retryable: false,
        };
    }
    if !response.status().is_success() {
        return Attempt::Failed {
            status: "http_error",
            url: Some(url.to_owned()),
            http_status: Some(http_status),
            message: format!("the provider answered HTTP {http_status}"),
            retryable: http_status == 429 || (500..=599).contains(&http_status),
        };
    }
    let text = response.text().await.unwrap_or_default();
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Attempt::Failed {
            status: "protocol_error",
            url: Some(url.to_owned()),
            http_status: Some(http_status),
            message: format!(
                "the endpoint answered HTTP {http_status} but not with a JSON model listing"
            ),
            retryable: false,
        };
    };
    if value.get("data").is_none() && value.get("models").is_none() {
        return Attempt::Failed {
            status: "protocol_error",
            url: Some(url.to_owned()),
            http_status: Some(http_status),
            message: format!("the endpoint answered HTTP {http_status} without a model listing"),
            retryable: false,
        };
    }
    Attempt::Listed {
        url: url.to_owned(),
        http_status,
        models: crate::models_api::discovered_models(&value),
    }
}

/// `POST /v1/config/providers/{id}/check`: verifies the credential of one
/// provider by asking for its model listing with the same auth headers the
/// adapters send. The key never leaves the server and never appears in the
/// result, a log line or an error message.
///
/// Known routes answer `200` with a typed result even when the check fails;
/// an unknown route is `404`. `listing_unsupported` is not an error: a provider
/// that does not expose a model listing is not reported as a bad key.
pub async fn check_provider(
    State(state): State<AppState>,
    AxumPath(route): AxumPath<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiError> {
    authorized(&state, &headers)?;
    let language = crate::errors::request_language(&state);
    let checked_at = now_rfc3339();
    let started = Instant::now();
    let home = state.config.home.clone();
    let (document, _) = ModelsDocument::load_lenient(&home)
        .map_err(|failure| error(StatusCode::INTERNAL_SERVER_ERROR, failure.to_string()))?;
    let (active_route, _, config_base_url, _) = crate::models_api::active_model(&state);
    let resolved = document.resolve(
        &route,
        (route == active_route)
            .then_some(config_base_url.as_deref())
            .flatten(),
    );
    let Some(resolved) = resolved else {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("unknown provider route '{route}'"),
        ));
    };
    let reference = resolved
        .api_key_env
        .clone()
        .unwrap_or_else(|| credentials::derive_reference(&route));
    let credential = resolve_check_credential(&resolved, &reference, &home);
    let base_url = resolved
        .effective_base_url
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default_base_url(resolved.protocol).to_owned());
    let urls = check_urls(resolved.protocol, &base_url);
    let credential_json = json!({
        "configured": credential.is_some(),
        "source": credential.as_ref().map(|found| found.source),
        "masked": credential
            .as_ref()
            .map_or_else(String::new, |found| credentials::mask(&found.value)),
        "key_reference": reference,
        "account": resolved.account,
    });

    let result = |ok: bool,
                  status: &str,
                  http_status: Option<u16>,
                  url: Option<String>,
                  models: Vec<Value>,
                  error_body: Option<Value>| {
        json!({
            "ok": ok,
            "provider": route,
            "status": status,
            "checked_at": checked_at,
            "elapsed_ms": u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            "http_status": http_status,
            "url": url,
            "models": models,
            "model_count": 0,
            "credential": credential_json,
            "error": error_body,
        })
    };

    let Some(credential) = credential else {
        let message = format!(
            "no credential configured for provider '{route}' (set {reference} in the environment or save it in Settings -> Models)"
        );
        record_check(
            &state,
            &route,
            &checked_at,
            Some(("credential_missing", &message)),
        );
        let mut body = result(
            false,
            "credential_missing",
            None,
            urls.first().cloned(),
            Vec::new(),
            Some(localize_setup_error(
                language,
                json!({
                    "code": "credential_missing",
                    "message": message,
                    "retryable": false,
                }),
            )),
        );
        fix_model_count(&mut body);
        return Ok(Json(body));
    };

    let client = reqwest::Client::builder()
        .timeout(CHECK_TIMEOUT)
        .connect_timeout(CHECK_CONNECT_TIMEOUT)
        .build()
        .map_err(|failure| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("http client: {}", failure.without_url()),
            )
        })?;
    let mut unsupported: Option<(String, u16)> = None;
    for url in &urls {
        match attempt_listing(&client, url, resolved.protocol, &credential).await {
            Attempt::Listed {
                url,
                http_status,
                models,
            } => {
                let count = models.len();
                record_check(&state, &route, &checked_at, None);
                let mut body = result(true, "ok", Some(http_status), Some(url), models, None);
                body["model_count"] = json!(count);
                return Ok(Json(body));
            }
            Attempt::Unsupported { url, http_status } => {
                unsupported = Some((url, http_status));
            }
            Attempt::Failed {
                status,
                url,
                http_status,
                message,
                retryable,
            } => {
                record_check(&state, &route, &checked_at, Some((status, &message)));
                let mut body = result(
                    false,
                    status,
                    http_status,
                    url,
                    Vec::new(),
                    Some(localize_setup_error(
                        language,
                        json!({
                            "code": status,
                            "message": message,
                            "retryable": retryable,
                        }),
                    )),
                );
                fix_model_count(&mut body);
                return Ok(Json(body));
            }
        }
    }
    // Every candidate listed 404/405/501: the provider does not expose a model
    // listing. That is not an authentication failure, so the check succeeds
    // with `listing_unsupported` and says so.
    let (url, http_status) =
        unsupported.unwrap_or_else(|| (urls.first().cloned().unwrap_or_default(), 404));
    record_check(&state, &route, &checked_at, None);
    let mut body = result(
        true,
        "listing_unsupported",
        Some(http_status),
        Some(url),
        Vec::new(),
        None,
    );
    fix_model_count(&mut body);
    Ok(Json(body))
}

fn fix_model_count(body: &mut Value) {
    let count = body["models"].as_array().map_or(0, Vec::len);
    body["model_count"] = json!(count);
}

/// Updates `/v1/setup`'s timestamp and last error after one check.
///
/// A failure is always recorded under the same typed code the check response
/// uses. A successful (or `listing_unsupported`) check clears an earlier error
/// that belonged to the same provider and leaves an unrelated one alone.
fn record_check(
    state: &AppState,
    route: &str,
    checked_at: &str,
    failure: Option<(&'static str, &str)>,
) {
    let active = crate::models_api::active_model(state).0;
    // Keep only the active provider's error: a check of another route must not
    // overwrite (or become) the reason the active provider is not ready.
    let prior = state
        .setup
        .snapshot()
        .last_error
        .filter(|error| error["provider"].as_str() == Some(active.as_str()));
    let last_error = if route == active {
        match failure {
            Some((code, message)) => Some(setup_error(code, message, Some(route), checked_at)),
            None => prior.filter(|error| error["provider"].as_str() != Some(route)),
        }
    } else {
        prior
    };
    state.setup.record(checked_at, last_error);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_timeout_sits_between_five_and_ten_seconds() {
        // The plan fixes the credential-check budget at 5-10 seconds.
        assert!(CHECK_TIMEOUT >= Duration::from_secs(5), "{CHECK_TIMEOUT:?}");
        assert!(
            CHECK_TIMEOUT <= Duration::from_secs(10),
            "{CHECK_TIMEOUT:?}"
        );
    }

    #[test]
    fn listing_urls_follow_the_protocol() {
        assert_eq!(
            check_urls(Protocol::OpenAiChat, "https://gateway.example/v1/"),
            vec!["https://gateway.example/v1/models"]
        );
        assert_eq!(
            check_urls(
                Protocol::AnthropicMessages,
                "https://api.deepseek.com/anthropic"
            ),
            vec![
                "https://api.deepseek.com/models",
                "https://api.deepseek.com/anthropic/v1/models"
            ]
        );
        assert_eq!(
            check_urls(Protocol::AnthropicMessages, "https://gateway.example/v1"),
            vec!["https://gateway.example/v1/models"]
        );
        assert_eq!(
            check_urls(Protocol::AnthropicMessages, "https://gateway.example"),
            vec![
                "https://gateway.example/v1/models",
                "https://gateway.example/models"
            ]
        );
    }

    #[test]
    fn the_placeholder_is_typed_and_names_the_configured_route() {
        let provider = UnconfiguredProvider::new(
            "deepseek-account",
            "deepseek-flash",
            "set DSH_DEEPSEEK_TOKEN in the environment or save it in Settings -> Models",
        );
        assert!(provider.is_unconfigured());
        assert_eq!(provider.name(), "deepseek-account");
        assert_eq!(provider.model(), "deepseek-flash");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let failure = runtime.block_on(async {
            let request = Request {
                model: "deepseek-flash".to_owned(),
                max_tokens: 1,
                ..Request::default()
            };
            match provider.stream(request, CancellationToken::new()).await {
                Ok(_) => panic!("the placeholder cannot stream"),
                Err(failure) => failure,
            }
        });
        assert!(
            matches!(failure, LlmError::MissingCredentials(_)),
            "{failure}"
        );
        assert!(
            failure
                .to_string()
                .starts_with("missing credentials: set DSH_DEEPSEEK_TOKEN")
        );
    }
}
