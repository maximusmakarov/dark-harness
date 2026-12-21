#![forbid(unsafe_code)]
//! DeepSeek adapter speaking the Anthropic Messages wire format.
//!
//! Verified against `https://api.deepseek.com/anthropic` on 2026-11-12:
//! `POST /v1/messages`, SSE events `message_start` / `content_block_*` /
//! `message_delta` / `message_stop`, `thinking` blocks, cache usage fields.

use std::fmt;
use std::time::Duration;

use async_stream::stream;
use dshr_llm::{
    AttemptCallback, AttemptEvent, Capabilities, ChunkStream, ContentBlock, LlmError, LlmProvider,
    Request, RetryCode, RetryMode, RetryPlan, Role, SseDecoder, SseEvent, StopReason, StreamChunk,
    Usage, DEFAULT_ATTEMPT_TIMEOUT, DEFAULT_STREAM_IDLE_TIMEOUT, duration_ms, unix_ms_now,
};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

const DEFAULT_BASE_URL: &str = "https://api.deepseek.com/anthropic";
const DEFAULT_MODEL: &str = "deepseek-flash";
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Efforts the Anthropic Messages endpoint accepts, mirroring upstream.
///
/// The configuration layer knows more levels (`minimal`, `medium`, `xhigh`)
/// because other providers offer them; this endpoint rejects them instead of
/// clamping, exactly like upstream's `UNSUPPORTED_REASONING_EFFORT`.
const REASONING_EFFORTS: [&str; 4] = ["off", "low", "high", "max"];

fn check_reasoning_effort(effort: &str) -> Result<(), LlmError> {
    if REASONING_EFFORTS.contains(&effort) {
        return Ok(());
    }
    Err(LlmError::Config(format!(
        "unsupported reasoning effort '{effort}' for the DeepSeek endpoint; use one of {}",
        REASONING_EFFORTS.join(", ")
    )))
}

/// Credential mode for the official endpoint.
#[derive(Clone)]
pub enum Auth {
    ApiKey(String),
    AccountToken(String),
}

impl fmt::Debug for Auth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ApiKey(_) => formatter.write_str("ApiKey(<redacted>)"),
            Self::AccountToken(_) => formatter.write_str("AccountToken(<redacted>)"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeepSeekConfig {
    pub base_url: String,
    pub model: String,
    pub max_tokens: u32,
    pub auth: Auth,
    pub retry: RetryPlan,
    /// Reasoning effort sent on the wire, already resolved from the selected
    /// level by the caller. `None` leaves the choice to the provider.
    pub reasoning_effort: Option<String>,
}

impl fmt::Debug for DeepSeekConfigDebug<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DeepSeekConfig")
            .field("base_url", &self.0.base_url)
            .field("model", &self.0.model)
            .field("max_tokens", &self.0.max_tokens)
            .field("auth", &self.0.auth)
            .field("retry", &self.0.retry)
            .finish()
    }
}

struct DeepSeekConfigDebug<'a>(&'a DeepSeekConfig);

pub struct DeepSeekProvider {
    client: reqwest::Client,
    config: DeepSeekConfig,
    /// Bound for waiting on response headers of one attempt (I3-02).
    attempt_timeout: Duration,
    /// Bound for the pause between two streamed chunks (I3-06).
    stream_idle_timeout: Duration,
}

impl fmt::Debug for DeepSeekProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&DeepSeekConfigDebug(&self.config), formatter)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
}

impl DeepSeekProvider {
    pub fn from_env(model: Option<String>, max_tokens: Option<u32>) -> Result<Self, LlmError> {
        let base_url = std::env::var("DEEPSEEK_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        let model = model
            .or_else(|| std::env::var("DEEPSEEK_MODEL").ok())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_MODEL.to_owned());
        let max_tokens = max_tokens.unwrap_or(4096).max(1);

        let api_key = std::env::var("DEEPSEEK_API_KEY")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let account_token = std::env::var("DSH_DEEPSEEK_TOKEN")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let auth = if let Some(key) = api_key {
            Auth::ApiKey(key)
        } else if let Some(token) = account_token {
            Auth::AccountToken(token)
        } else {
            return Err(LlmError::MissingCredentials(
                "set DEEPSEEK_API_KEY or DSH_DEEPSEEK_TOKEN".to_owned(),
            ));
        };

        Self::new(DeepSeekConfig {
            base_url,
            model,
            max_tokens,
            auth,
            retry: RetryPlan::default(),
            reasoning_effort: None,
        })
    }

    pub fn new(config: DeepSeekConfig) -> Result<Self, LlmError> {
        if let Some(effort) = config.reasoning_effort.as_deref() {
            check_reasoning_effort(effort)?;
        }
        // No reqwest total timeout: it counted the whole streamed body and
        // turned a long answer into a silent transport error after 120 s.
        // The two bounded waits are enforced where their meaning is clear:
        // waiting for headers per attempt and idle time between chunks.
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|err| LlmError::Transport(err.to_string()))?;
        Ok(Self {
            client,
            config,
            attempt_timeout: env_duration(
                "DSHR_LLM_ATTEMPT_TIMEOUT_MS",
                DEFAULT_ATTEMPT_TIMEOUT,
            ),
            stream_idle_timeout: env_duration(
                "DSHR_LLM_STREAM_IDLE_TIMEOUT_MS",
                DEFAULT_STREAM_IDLE_TIMEOUT,
            ),
        })
    }

    /// Overrides the two bounded waits (tests, embeddings, e2e stands).
    #[must_use]
    pub fn with_timeouts(mut self, attempt_timeout: Duration, stream_idle_timeout: Duration) -> Self {
        self.attempt_timeout = attempt_timeout.max(Duration::from_millis(1));
        self.stream_idle_timeout = stream_idle_timeout.max(Duration::from_millis(1));
        self
    }

    /// The bounded waits this provider was built with.
    #[must_use]
    pub fn timeouts(&self) -> (Duration, Duration) {
        (self.attempt_timeout, self.stream_idle_timeout)
    }

    #[must_use]
    pub fn config(&self) -> &DeepSeekConfig {
        &self.config
    }

    /// Lists models through the same authentication as Messages.
    pub async fn list_models(&self) -> Result<Vec<ModelInfo>, LlmError> {
        let url = models_url(&self.config.base_url);
        let request = self.authorize(self.client.get(url));
        let response = tokio::time::timeout(self.attempt_timeout, request.send())
            .await
            .map_err(|_| {
                LlmError::Transport(format!(
                    "timeout: model listing got no response headers within {} ms",
                    duration_ms(self.attempt_timeout)
                ))
            })?
            .map_err(|err| LlmError::Transport(err.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmError::Http {
                status: status.as_u16(),
                body: truncate(&body, 2000),
            });
        }

        let value: Value = response
            .json()
            .await
            .map_err(|err| LlmError::Protocol(format!("invalid model listing: {err}")))?;
        let models = value["data"]
            .as_array()
            .ok_or_else(|| LlmError::Protocol("model listing has no data array".into()))?
            .iter()
            .filter_map(|entry| {
                let id = entry["id"].as_str()?;
                let name = entry["name"].as_str().unwrap_or(id);
                Some(ModelInfo {
                    id: id.to_owned(),
                    name: name.to_owned(),
                })
            })
            .collect();
        Ok(models)
    }

    async fn send_with_retry(
        &self,
        url: &str,
        body: &Value,
        cancel: &CancellationToken,
        progress: Option<&AttemptCallback>,
    ) -> Result<reqwest::Response, LlmError> {
        let plan = &self.config.retry;
        let mode = plan.mode;
        let max_retries = plan.max_retries;
        let max_attempts = match mode {
            RetryMode::Normal => max_retries.saturating_add(1),
            RetryMode::Always => 0,
        };
        let mut retry = 0u32;
        loop {
            if cancel.is_cancelled() {
                return Err(LlmError::Cancelled);
            }
            let attempt = retry.saturating_add(1);
            let deadline_ms = unix_ms_now().saturating_add(duration_ms(self.attempt_timeout));
            emit(
                progress,
                AttemptEvent::Attempt {
                    attempt,
                    max_attempts,
                    deadline_ms,
                },
            );
            // Cancel and the header deadline race the send itself: before I3
            // a cancel during a hung `send().await` waited for the whole
            // 120 s request timeout.
            let result = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(LlmError::Cancelled),
                result = tokio::time::timeout(
                    self.attempt_timeout,
                    self.authorize(self.client.post(url).json(body)).send(),
                ) => result,
            };
            let failed = match result {
                Ok(Ok(response)) if response.status().is_success() => {
                    emit(
                        progress,
                        AttemptEvent::Streaming {
                            attempt,
                            max_attempts,
                            idle_timeout: self.stream_idle_timeout,
                        },
                    );
                    return Ok(response);
                }
                Ok(Ok(response)) => {
                    let status = response.status();
                    let retry_after = retry_after(response.headers());
                    let body = tokio::select! {
                        biased;
                        _ = cancel.cancelled() => return Err(LlmError::Cancelled),
                        text = tokio::time::timeout(self.attempt_timeout, response.text()) => {
                            text.ok().and_then(Result::ok).unwrap_or_default()
                        }
                    };
                    AttemptError {
                        code: RetryCode::from_status(status.as_u16()),
                        message: format!("provider returned HTTP {}", status.as_u16()),
                        error: LlmError::Http {
                            status: status.as_u16(),
                            body: truncate(&body, 2000),
                        },
                        retry_after,
                    }
                }
                Ok(Err(err)) => AttemptError {
                    code: failure_code(&err),
                    message: truncate(&err.to_string(), 300),
                    error: LlmError::Transport(err.to_string()),
                    retry_after: None,
                },
                Err(_elapsed) => {
                    let message = format!(
                        "no response headers within {} ms (attempt {} of {})",
                        duration_ms(self.attempt_timeout),
                        attempt,
                        if max_attempts == 0 {
                            "unlimited".to_owned()
                        } else {
                            max_attempts.to_string()
                        }
                    );
                    AttemptError {
                        code: RetryCode::Timeout,
                        message: message.clone(),
                        error: LlmError::Transport(format!("timeout: {message}")),
                        retry_after: None,
                    }
                }
            };

            let next_retry = retry.saturating_add(1);
            if !plan.should_retry(failed.code) || !plan.has_attempts_left(next_retry) {
                emit(
                    progress,
                    AttemptEvent::Failed {
                        retry,
                        max_retries,
                        mode,
                        code: failed.code,
                        message: failed.message,
                    },
                );
                return Err(failed.error);
            }
            let delay = plan.delay(next_retry, failed.retry_after);
            emit(
                progress,
                AttemptEvent::Retry {
                    retry: next_retry,
                    max_retries,
                    mode,
                    delay,
                    retry_after: failed.retry_after,
                    code: failed.code,
                    message: failed.message,
                },
            );
            sleep_or_cancel(cancel, delay).await?;
            emit(progress, AttemptEvent::RetryStarted { retry: next_retry });
            retry = next_retry;
        }
    }

    fn authorize(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.config.auth {
            Auth::ApiKey(key) => request.header("x-api-key", key),
            Auth::AccountToken(token) => request.header("x-dsh-auth-token", token),
        }
        .header("anthropic-version", ANTHROPIC_VERSION)
    }
}

#[async_trait::async_trait]
impl LlmProvider for DeepSeekProvider {
    fn name(&self) -> &str {
        "deepseek"
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            tools: true,
            vision: true,
            audio: false,
            reasoning: true,
        }
    }

    async fn stream(
        &self,
        request: Request,
        cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError> {
        let progress = request.progress.clone();
        let body = request_body(
            &request,
            self.config.max_tokens,
            self.config.reasoning_effort.as_deref(),
        )?;
        let url = format!("{}/v1/messages", self.config.base_url.trim_end_matches('/'));
        let response = self
            .send_with_retry(&url, &body, &cancel, progress.as_ref())
            .await?;
        let mut bytes = response.bytes_stream();
        let mut decoder = SseDecoder::new();
        let idle_timeout = self.stream_idle_timeout;

        let stream = stream! {
            'outer: loop {
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => {
                        yield Err(LlmError::Cancelled);
                        break 'outer;
                    }
                    item = tokio::time::timeout(idle_timeout, bytes.next()) => {
                        match item {
                            Err(_) => {
                                yield Err(LlmError::Transport(format!(
                                    "timeout: model stream was idle for more than {} ms",
                                    duration_ms(idle_timeout)
                                )));
                                break 'outer;
                            }
                            Ok(None) => {
                                for event in decoder.finish() {
                                    match map_event(event) {
                                        Ok(chunks) => for chunk in chunks { yield Ok(chunk); },
                                        Err(err) => { yield Err(err); break 'outer; }
                                    }
                                }
                                break 'outer;
                            }
                            Ok(Some(Err(err))) => {
                                yield Err(LlmError::Transport(err.to_string()));
                                break 'outer;
                            }
                            Ok(Some(Ok(chunk))) => {
                                for event in decoder.push(&chunk) {
                                    match map_event(event) {
                                        Ok(chunks) => for chunk in chunks { yield Ok(chunk); },
                                        Err(err) => { yield Err(err); break 'outer; }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        };

        Ok(Box::pin(stream))
    }
}

fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .map(Duration::from_secs)
}

/// One failed HTTP attempt: classified code + the error returned when no
/// retry is left.
struct AttemptError {
    code: RetryCode,
    message: String,
    error: LlmError,
    retry_after: Option<Duration>,
}

fn emit(progress: Option<&AttemptCallback>, event: AttemptEvent) {
    if let Some(callback) = progress {
        callback.emit(&event);
    }
}

fn env_duration(name: &str, default: Duration) -> Duration {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|millis| *millis > 0)
        .map(Duration::from_millis)
        .unwrap_or(default)
}

fn failure_code(error: &reqwest::Error) -> RetryCode {
    if error.is_timeout() {
        RetryCode::Timeout
    } else {
        RetryCode::Transport
    }
}

async fn sleep_or_cancel(cancel: &CancellationToken, delay: Duration) -> Result<(), LlmError> {
    tokio::select! {
        _ = cancel.cancelled() => Err(LlmError::Cancelled),
        _ = tokio::time::sleep(delay) => Ok(()),
    }
}

fn models_url(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    let root = base.strip_suffix("/anthropic").unwrap_or(base);
    format!("{root}/models")
}

fn request_body(
    request: &Request,
    default_max_tokens: u32,
    reasoning_effort: Option<&str>,
) -> Result<Value, LlmError> {
    if let Some(effort) = reasoning_effort {
        check_reasoning_effort(effort)?;
    }
    let mut messages = Vec::new();
    for message in &request.messages {
        let role = match message.role {
            Role::System => continue,
            Role::User | Role::Tool => "user",
            Role::Assistant => "assistant",
        };
        if message
            .content
            .iter()
            .any(|block| matches!(block, ContentBlock::Audio { .. }))
        {
            return Err(LlmError::Config(
                "the Anthropic Messages API does not accept audio content".into(),
            ));
        }
        let content: Vec<Value> = message.content.iter().filter_map(block_to_wire).collect();
        if content.is_empty() {
            continue;
        }
        messages.push(json!({ "role": role, "content": content }));
    }

    let mut body = json!({
        "model": request.model,
        "max_tokens": if request.max_tokens == 0 { default_max_tokens } else { request.max_tokens },
        "stream": true,
        "messages": messages,
    });

    if let Some(system) = &request.system
        && !system.trim().is_empty()
    {
        body["system"] = json!(system);
    }
    if let Some(temperature) = request.temperature {
        body["temperature"] = json!(temperature);
    }
    if !request.stop_sequences.is_empty() {
        body["stop_sequences"] = json!(request.stop_sequences);
    }
    if !request.tools.is_empty() {
        body["tools"] = json!(
            request
                .tools
                .iter()
                .map(|tool| json!({
                    "name": tool.name,
                    "description": tool.description,
                    "input_schema": tool.input_schema,
                }))
                .collect::<Vec<_>>()
        );
    }

    // Upstream always sends a `thinking` flag because it also always picks an
    // effort. Here an absent effort means "let the provider decide", so no
    // reasoning parameter is sent at all: that preserves the pre-existing
    // request shape and avoids turning thinking on for callers who never asked
    // (this adapter does not replay signed thinking blocks, so an unexpected
    // thinking turn would break a tool loop).
    //
    // `output_config` is written as its own object because other clients put a
    // structured-output `format` under the same key.
    match reasoning_effort {
        Some("off") => body["thinking"] = json!({"type": "disabled"}),
        Some(effort) => {
            body["thinking"] = json!({"type": "enabled"});
            body["output_config"] = json!({"effort": effort});
        }
        None => {}
    }

    Ok(body)
}

fn block_to_wire(block: &ContentBlock) -> Option<Value> {
    match block {
        ContentBlock::Text { text } if !text.is_empty() => {
            Some(json!({"type": "text", "text": text}))
        }
        ContentBlock::Text { .. } => None,
        // Thinking history is not replayed: the official endpoint expects
        // provider-signed thinking blocks, which we do not retain.
        ContentBlock::Thinking { .. } => None,
        ContentBlock::ToolUse { id, name, input } => Some(json!({
            "type": "tool_use",
            "id": id,
            "name": name,
            "input": input,
        })),
        ContentBlock::ToolResult {
            tool_use_id,
            content,
            is_error,
        } => Some(json!({
            "type": "tool_result",
            "tool_use_id": tool_use_id,
            "content": content,
            "is_error": is_error,
        })),
        ContentBlock::Image { media_type, data } => Some(json!({
            "type": "image",
            "source": {"type": "base64", "media_type": media_type, "data": data},
        })),
        // Rejected in `request_body`; kept here for match exhaustiveness.
        ContentBlock::Audio { .. } => None,
    }
}

/// Maps one SSE event to normalized chunks.
pub fn map_event(event: SseEvent) -> Result<Vec<StreamChunk>, LlmError> {
    if event.data.trim().is_empty() {
        return Ok(Vec::new());
    }
    let value: Value = serde_json::from_str(&event.data)
        .map_err(|err| LlmError::Protocol(format!("invalid SSE payload: {err}")))?;

    match value["type"].as_str().unwrap_or_default() {
        "message_start" => {
            let message = &value["message"];
            let model = message["model"].as_str().unwrap_or_default().to_owned();
            let usage = usage_from(&message["usage"]);
            Ok(vec![
                StreamChunk::Start { model },
                StreamChunk::Usage { usage },
            ])
        }
        "content_block_start" => {
            let index = value["index"].as_u64().unwrap_or(0) as u32;
            let block = &value["content_block"];
            if block["type"].as_str() == Some("tool_use") {
                Ok(vec![StreamChunk::ToolUseStart {
                    index,
                    id: block["id"].as_str().unwrap_or_default().to_owned(),
                    name: block["name"].as_str().unwrap_or_default().to_owned(),
                }])
            } else {
                Ok(Vec::new())
            }
        }
        "content_block_delta" => {
            let index = value["index"].as_u64().unwrap_or(0) as u32;
            let delta = &value["delta"];
            match delta["type"].as_str().unwrap_or_default() {
                "text_delta" => Ok(vec![StreamChunk::TextDelta {
                    text: delta["text"].as_str().unwrap_or_default().to_owned(),
                }]),
                "thinking_delta" => Ok(vec![StreamChunk::ThinkingDelta {
                    text: delta["thinking"].as_str().unwrap_or_default().to_owned(),
                }]),
                "input_json_delta" => Ok(vec![StreamChunk::ToolInputDelta {
                    index,
                    json: delta["partial_json"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                }]),
                _ => Ok(Vec::new()),
            }
        }
        "message_delta" => {
            let mut chunks = Vec::new();
            let usage = usage_from(&value["usage"]);
            if usage != Usage::default() {
                chunks.push(StreamChunk::Usage { usage });
            }
            if let Some(reason) = value["delta"]["stop_reason"].as_str() {
                chunks.push(StreamChunk::Done {
                    stop_reason: stop_reason(reason),
                });
            }
            Ok(chunks)
        }
        "message_stop" | "content_block_stop" | "ping" => Ok(Vec::new()),
        "error" => {
            let message = value["error"]["message"]
                .as_str()
                .unwrap_or("provider error");
            Err(LlmError::Protocol(message.to_owned()))
        }
        other => Err(LlmError::Protocol(format!("unknown SSE event '{other}'"))),
    }
}

fn usage_from(value: &Value) -> Usage {
    Usage {
        input_tokens: value["input_tokens"].as_u64().unwrap_or(0),
        output_tokens: value["output_tokens"].as_u64().unwrap_or(0),
        cache_creation_input_tokens: value["cache_creation_input_tokens"].as_u64().unwrap_or(0),
        cache_read_input_tokens: value["cache_read_input_tokens"].as_u64().unwrap_or(0),
    }
}

fn stop_reason(value: &str) -> StopReason {
    match value {
        "end_turn" => StopReason::EndTurn,
        "tool_use" => StopReason::ToolUse,
        "max_tokens" => StopReason::MaxTokens,
        "stop_sequence" => StopReason::StopSequence,
        other => StopReason::Other(other.to_owned()),
    }
}

fn truncate(value: &str, limit: usize) -> String {
    if value.len() <= limit {
        return value.to_owned();
    }
    let mut end = limit;
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &value[..end])
}

#[cfg(test)]
mod tests {
    use super::*;
    use dshr_llm::{BlockAssembler, Message, ToolDef};

    fn config() -> DeepSeekConfig {
        DeepSeekConfig {
            base_url: DEFAULT_BASE_URL.into(),
            model: DEFAULT_MODEL.into(),
            max_tokens: 64,
            auth: Auth::ApiKey("test".into()),
            retry: RetryPlan::default(),
            reasoning_effort: None,
        }
    }

    #[test]
    fn builds_anthropic_request_body() {
        let request = Request {
            model: "deepseek-flash".into(),
            system: Some("be brief".into()),
            messages: vec![Message::user("hi")],
            max_tokens: 32,
            temperature: Some(0.2),
            tools: vec![ToolDef {
                name: "read".into(),
                description: "read file".into(),
                input_schema: json!({"type": "object"}),
            }],
            stop_sequences: vec!["STOP".into()],
            ..Request::default()
        };
        let body = request_body(&request, 64, None).expect("body");
        assert_eq!(body["model"], "deepseek-flash");
        assert_eq!(body["max_tokens"], 32);
        assert_eq!(body["system"], "be brief");
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(body["tools"][0]["name"], "read");
    }

    #[test]
    fn omits_reasoning_parameters_when_no_effort_is_selected() {
        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            ..Request::default()
        };
        let body = request_body(&request, 64, None).expect("body");
        assert!(body.get("thinking").is_none(), "{body}");
        assert!(body.get("output_config").is_none(), "{body}");
    }

    #[test]
    fn sends_thinking_enabled_and_effort_for_a_level() {
        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            ..Request::default()
        };
        for effort in ["low", "high", "max"] {
            let body = request_body(&request, 64, Some(effort)).expect("body");
            assert_eq!(body["thinking"]["type"], "enabled", "{effort}: {body}");
            assert_eq!(body["output_config"]["effort"], effort, "{body}");
        }
    }

    #[test]
    fn off_disables_thinking_without_an_effort() {
        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            ..Request::default()
        };
        let body = request_body(&request, 64, Some("off")).expect("body");
        assert_eq!(body["thinking"]["type"], "disabled", "{body}");
        assert!(body.get("output_config").is_none(), "{body}");
    }

    #[test]
    fn rejects_efforts_the_endpoint_does_not_accept() {
        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            ..Request::default()
        };
        for effort in ["minimal", "medium", "xhigh", "bogus"] {
            let error = request_body(&request, 64, Some(effort))
                .expect_err("unsupported effort must be rejected");
            assert!(error.to_string().contains(effort), "{effort}: {error}");
        }
    }

    #[test]
    fn new_rejects_an_unsupported_effort_before_any_request() {
        let mut bad = config();
        bad.reasoning_effort = Some("medium".into());
        let error = DeepSeekProvider::new(bad).expect_err("must reject before I/O");
        assert!(error.to_string().contains("medium"), "{error}");

        let mut good = config();
        good.reasoning_effort = Some("high".into());
        DeepSeekProvider::new(good).expect("supported effort builds");
    }

    #[test]
    fn rejects_audio_content() {
        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message {
                role: Role::User,
                content: vec![ContentBlock::Audio {
                    media_type: "audio/wav".into(),
                    data: "aGk=".into(),
                }],
            }],
            ..Request::default()
        };
        let error = request_body(&request, 64, None).expect_err("audio must be rejected");
        assert!(error.to_string().contains("audio"), "{error}");
    }

    #[test]
    fn maps_text_stream_events() {
        let start = map_event(SseEvent {
            event: Some("message_start".into()),
            data: json!({
                "type": "message_start",
                "message": {"model": "deepseek-flash", "usage": {"input_tokens": 11}}
            })
            .to_string(),
        })
        .expect("start");
        assert!(matches!(start[0], StreamChunk::Start { .. }));

        let delta = map_event(SseEvent {
            event: Some("content_block_delta".into()),
            data: json!({
                "type": "content_block_delta",
                "index": 0,
                "delta": {"type": "text_delta", "text": "pong"}
            })
            .to_string(),
        })
        .expect("delta");
        assert_eq!(
            delta,
            vec![StreamChunk::TextDelta {
                text: "pong".into()
            }]
        );
    }

    #[test]
    fn maps_tool_use_deltas() {
        let start = map_event(SseEvent {
            event: Some("content_block_start".into()),
            data: json!({
                "type": "content_block_start",
                "index": 1,
                "content_block": {"type": "tool_use", "id": "call_1", "name": "read"}
            })
            .to_string(),
        })
        .expect("start");
        assert_eq!(
            start,
            vec![StreamChunk::ToolUseStart {
                index: 1,
                id: "call_1".into(),
                name: "read".into(),
            }]
        );

        let delta = map_event(SseEvent {
            event: Some("content_block_delta".into()),
            data: json!({
                "type": "content_block_delta",
                "index": 1,
                "delta": {"type": "input_json_delta", "partial_json": "{\"path\":"}
            })
            .to_string(),
        })
        .expect("delta");
        assert_eq!(
            delta,
            vec![StreamChunk::ToolInputDelta {
                index: 1,
                json: "{\"path\":".into(),
            }]
        );
    }

    #[test]
    fn maps_stop_reason_and_usage() {
        let chunks = map_event(SseEvent {
            event: Some("message_delta".into()),
            data: json!({
                "type": "message_delta",
                "delta": {"stop_reason": "tool_use"},
                "usage": {"output_tokens": 7}
            })
            .to_string(),
        })
        .expect("delta");
        assert!(chunks.iter().any(|chunk| matches!(
            chunk,
            StreamChunk::Done {
                stop_reason: StopReason::ToolUse
            }
        )));
        assert!(chunks.iter().any(
            |chunk| matches!(chunk, StreamChunk::Usage { usage } if usage.output_tokens == 7)
        ));
    }

    #[test]
    fn assembles_end_to_end_from_events() {
        let mut assembler = BlockAssembler::new();
        for event in [
            json!({"type":"message_start","message":{"model":"deepseek-flash","usage":{"input_tokens":3}}}),
            json!({"type":"content_block_start","index":0,"content_block":{"type":"text"}}),
            json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"ok"}}),
            json!({"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":1}}),
        ] {
            for chunk in map_event(SseEvent {
                event: None,
                data: event.to_string(),
            })
            .expect("map")
            {
                assembler.push(chunk);
            }
        }
        let output = assembler.finish().expect("assemble");
        assert_eq!(output.content, vec![ContentBlock::text("ok")]);
        assert_eq!(output.stop_reason, Some(StopReason::EndTurn));
    }

    #[test]
    fn models_url_strips_anthropic_suffix() {
        assert_eq!(
            models_url("https://api.deepseek.com/anthropic"),
            "https://api.deepseek.com/models"
        );
    }

    #[test]
    fn caps_max_tokens_at_configured_default() {
        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            max_tokens: 0,
            ..Request::default()
        };
        assert_eq!(
            request_body(&request, 64, None).expect("body")["max_tokens"],
            64
        );
    }

    #[test]
    fn debug_redacts_credentials() {
        let provider = DeepSeekProvider::new(config()).expect("provider");
        let text = format!("{provider:?}");
        assert!(!text.contains("test"), "{text}");
        assert!(text.contains("<redacted>"));
    }

    #[tokio::test]
    async fn streams_over_http_mock() {
        use dshr_llm_mock::MockServer;
        use futures_util::StreamExt;

        let body = "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"deepseek-flash\",\"usage\":{\"input_tokens\":3}}}\n\nevent: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\"}}\n\nevent: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"pong\"}}\n\nevent: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\nevent: message_stop\ndata: {\"type\":\"message_stop\"}\n\n";

        let server = MockServer::start(body).await.expect("server");
        let provider = DeepSeekProvider::new(DeepSeekConfig {
            base_url: server.base_url(),
            model: "deepseek-flash".into(),
            max_tokens: 32,
            auth: Auth::ApiKey("test".into()),
            retry: RetryPlan::default(),
            reasoning_effort: None,
        })
        .expect("provider");

        let request = Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            max_tokens: 32,
            ..Request::default()
        };
        let mut stream = provider
            .stream(request, CancellationToken::new())
            .await
            .expect("stream");
        let mut text = String::new();
        let mut done = false;
        while let Some(item) = stream.next().await {
            match item.expect("chunk") {
                StreamChunk::TextDelta { text: delta } => text.push_str(&delta),
                StreamChunk::Done { .. } => done = true,
                _ => {}
            }
        }
        assert_eq!(text, "pong");
        assert!(done);
        server.abort();
    }

    #[test]
    #[ignore = "requires DEEPSEEK_API_KEY or DSH_DEEPSEEK_TOKEN"]
    fn live_smoke() {
        // Run with: cargo test -p dshr-llm-deepseek -- --ignored live_smoke --nocapture
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        runtime.block_on(async {
            let provider = DeepSeekProvider::from_env(None, Some(64)).expect("credentials");
            let models = provider.list_models().await.expect("models");
            assert!(!models.is_empty(), "model listing is empty");

            let request = Request {
                model: provider.model().to_owned(),
                messages: vec![Message::user("Answer with exactly one word: pong")],
                max_tokens: 64,
                ..Request::default()
            };
            let mut chunks = provider
                .stream(request, CancellationToken::new())
                .await
                .expect("stream");
            let mut text = String::new();
            while let Some(chunk) = chunks.next().await {
                match chunk.expect("chunk") {
                    StreamChunk::TextDelta { text: delta } => text.push_str(&delta),
                    StreamChunk::Done { .. } => break,
                    _ => {}
                }
            }
            assert!(!text.trim().is_empty(), "no text in live response");

            let tool_request = Request {
                model: provider.model().to_owned(),
                messages: vec![Message::user("Use the get_weather tool for Paris.")],
                max_tokens: 128,
                tools: vec![ToolDef {
                    name: "get_weather".into(),
                    description: "Get current weather for a city".into(),
                    input_schema: json!({
                        "type": "object",
                        "properties": {"city": {"type": "string"}},
                        "required": ["city"]
                    }),
                }],
                ..Request::default()
            };
            let mut chunks = provider
                .stream(tool_request, CancellationToken::new())
                .await
                .expect("tool stream");
            let mut assembler = BlockAssembler::new();
            while let Some(chunk) = chunks.next().await {
                assembler.push(chunk.expect("tool chunk"));
            }
            let output = assembler.finish().expect("tool assemble");
            assert!(
                output.content.iter().any(|block| matches!(
                    block,
                    ContentBlock::ToolUse { name, .. } if name == "get_weather"
                )),
                "no tool_use in live response: {:?}",
                output.content
            );
        });
    }

    // ---- I3 regression tests: bounded retries, cancel, idle timeout --------

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    fn timed_config(base_url: String, retry: RetryPlan) -> DeepSeekConfig {
        DeepSeekConfig {
            base_url,
            model: "deepseek-flash".into(),
            max_tokens: 32,
            auth: Auth::ApiKey("test".into()),
            retry,
            reasoning_effort: None,
        }
    }

    fn request_with_progress(
        seen: Arc<Mutex<Vec<AttemptEvent>>>,
    ) -> Request {
        let sink = Arc::clone(&seen);
        Request {
            model: "deepseek-flash".into(),
            messages: vec![Message::user("hi")],
            max_tokens: 32,
            progress: Some(AttemptCallback::new(move |event| {
                sink.lock().expect("lock").push(event.clone());
            })),
            ..Request::default()
        }
    }

    /// Accepts connections, reads the request and never answers.
    async fn hanging_server() -> (String, Arc<AtomicUsize>) {
        use tokio::io::AsyncReadExt;
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("addr");
        let accepted = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&accepted);
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                counter.fetch_add(1, Ordering::SeqCst);
                tokio::spawn(async move {
                    let mut buffer = [0_u8; 4096];
                    let _ = socket.read(&mut buffer).await;
                    // Hold the request open until the client drops it.
                    let mut sink = [0_u8; 1];
                    let _ = socket.read(&mut sink).await;
                });
            }
        });
        (format!("http://{address}"), accepted)
    }

    #[tokio::test]
    async fn a_hung_provider_is_bounded_and_reports_every_attempt() {
        let (base_url, accepted) = hanging_server().await;
        let plan = RetryPlan {
            max_retries: 2,
            initial_delay: Duration::from_millis(5),
            max_delay: Duration::from_millis(5),
            jitter_ratio: 0.0,
            ..RetryPlan::default()
        };
        let provider = DeepSeekProvider::new(timed_config(base_url, plan))
            .expect("provider")
            .with_timeouts(Duration::from_millis(60), Duration::from_secs(5));
        let events = Arc::new(Mutex::new(Vec::new()));
        let started = Instant::now();
        let error = match provider
            .stream(
                request_with_progress(Arc::clone(&events)),
                CancellationToken::new(),
            )
            .await
        {
            Ok(_) => panic!("a hung provider must fail"),
            Err(error) => error,
        };
        let elapsed = started.elapsed();
        assert!(matches!(error, LlmError::Transport(_)), "{error}");
        assert!(error.to_string().contains("no response headers"), "{error}");
        assert!(error.to_string().contains("timeout"), "{error}");
        // 3 attempts * 60 ms + 2 * 5 ms backoff, far below the old 6*120 s.
        assert!(elapsed < Duration::from_millis(800), "{elapsed:?}");
        assert_eq!(accepted.load(Ordering::SeqCst), 3);

        let seen = events.lock().expect("lock").clone();
        let attempts: Vec<u32> = seen
            .iter()
            .filter_map(|event| match event {
                AttemptEvent::Attempt { attempt, .. } => Some(*attempt),
                _ => None,
            })
            .collect();
        assert_eq!(attempts, vec![1, 2, 3]);
        let retries: Vec<(u32, u64)> = seen
            .iter()
            .filter_map(|event| match event {
                AttemptEvent::Retry {
                    retry,
                    delay,
                    code,
                    ..
                } => Some((*retry, duration_ms(*delay))).map(|pair| {
                    assert_eq!(*code, RetryCode::Timeout);
                    pair
                }),
                _ => None,
            })
            .collect();
        assert_eq!(retries, vec![(1, 5), (2, 5)]);
        assert!(seen.iter().any(|event| matches!(
            event,
            AttemptEvent::RetryStarted { retry: 1 }
        )));
        assert!(matches!(
            seen.last(),
            Some(AttemptEvent::Failed {
                retry: 2,
                max_retries: 2,
                mode: RetryMode::Normal,
                code: RetryCode::Timeout,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn cancel_interrupts_an_inflight_send_immediately() {
        let (base_url, _accepted) = hanging_server().await;
        let provider = DeepSeekProvider::new(timed_config(base_url, RetryPlan::default()))
            .expect("provider")
            .with_timeouts(Duration::from_secs(30), Duration::from_secs(30));
        let cancel = CancellationToken::new();
        let child = cancel.clone();
        let task = tokio::spawn(async move {
            provider
                .stream(
                    Request {
                        model: "deepseek-flash".into(),
                        messages: vec![Message::user("hi")],
                        max_tokens: 32,
                        ..Request::default()
                    },
                    child,
                )
                .await
                .map(|_| ())
        });
        tokio::time::sleep(Duration::from_millis(80)).await;
        let started = Instant::now();
        cancel.cancel();
        let result = tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .expect("cancel must not wait for the 30 s attempt timeout")
            .expect("task");
        assert!(matches!(result, Err(LlmError::Cancelled)), "{result:?}");
        assert!(started.elapsed() < Duration::from_millis(500), "{:?}", started.elapsed());
    }

    #[tokio::test]
    async fn cancel_during_backoff_returns_promptly() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = [0_u8; 4096];
            let _ = socket.read(&mut buffer).await;
            let _ = socket
                .write_all(
                    b"HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                )
                .await;
            let _ = socket.shutdown().await;
        });
        let plan = RetryPlan {
            max_retries: 5,
            initial_delay: Duration::from_secs(30),
            max_delay: Duration::from_secs(30),
            jitter_ratio: 0.0,
            ..RetryPlan::default()
        };
        let provider = DeepSeekProvider::new(timed_config(format!("http://{address}"), plan))
            .expect("provider")
            .with_timeouts(Duration::from_secs(5), Duration::from_secs(5));
        let events = Arc::new(Mutex::new(Vec::new()));
        let cancel = CancellationToken::new();
        let child = cancel.clone();
        let request = request_with_progress(Arc::clone(&events));
        let task = tokio::spawn(async move { provider.stream(request, child).await.map(|_| ()) });
        // Wait until the retry was scheduled and the adapter is in its sleep.
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if events
                .lock()
                .expect("lock")
                .iter()
                .any(|event| matches!(event, AttemptEvent::Retry { .. }))
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let started = Instant::now();
        cancel.cancel();
        let result = tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .expect("cancel in backoff must not wait 30 s")
            .expect("task");
        assert!(matches!(result, Err(LlmError::Cancelled)), "{result:?}");
        assert!(started.elapsed() < Duration::from_millis(500));
    }

    #[tokio::test]
    async fn a_stalled_stream_fails_with_an_explicit_timeout() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = [0_u8; 4096];
            let _ = socket.read(&mut buffer).await;
            let _ = socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n",
                )
                .await;
            let first = concat!(
                "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"deepseek-flash\",\"usage\":{\"input_tokens\":2}}}\n\n",
                "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"partial\"}}\n\n"
            );
            let _ = socket.write_all(first.as_bytes()).await;
            let _ = socket.flush().await;
            tokio::time::sleep(Duration::from_secs(2)).await;
        });
        let provider = DeepSeekProvider::new(timed_config(
            format!("http://{address}"),
            RetryPlan::default(),
        ))
        .expect("provider")
        .with_timeouts(Duration::from_secs(1), Duration::from_millis(80));
        let mut stream = provider
            .stream(
                Request {
                    model: "deepseek-flash".into(),
                    messages: vec![Message::user("hi")],
                    max_tokens: 32,
                    ..Request::default()
                },
                CancellationToken::new(),
            )
            .await
            .expect("headers arrived");
        let mut text = String::new();
        let error = loop {
            match stream.next().await {
                Some(Ok(StreamChunk::TextDelta { text: delta })) => text.push_str(&delta),
                Some(Ok(_)) => {}
                Some(Err(error)) => break error,
                None => panic!("the stalled stream ended without a timeout error"),
            }
        };
        assert_eq!(text, "partial");
        assert!(matches!(error, LlmError::Transport(_)), "{error}");
        assert!(error.to_string().contains("idle"), "{error}");
        assert!(error.to_string().contains("timeout"), "{error}");
    }

    #[tokio::test]
    async fn a_long_stream_is_not_cut_while_chunks_keep_arriving() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = [0_u8; 4096];
            let _ = socket.read(&mut buffer).await;
            let _ = socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n",
                )
                .await;
            let start = "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"deepseek-flash\",\"usage\":{\"input_tokens\":2}}}\n\n";
            let _ = socket.write_all(start.as_bytes()).await;
            // Six deltas 30 ms apart: 180 ms total, longer than the 80 ms idle
            // timeout, but no single pause reaches it.
            for letter in ["a", "b", "c", "d", "e", "f"] {
                tokio::time::sleep(Duration::from_millis(30)).await;
                let frame = format!(
                    "event: content_block_delta\ndata: {{\"type\":\"content_block_delta\",\"index\":0,\"delta\":{{\"type\":\"text_delta\",\"text\":\"{letter}\"}}}}\n\n"
                );
                if socket.write_all(frame.as_bytes()).await.is_err() {
                    return;
                }
                let _ = socket.flush().await;
            }
            let stop = concat!(
                "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":6}}\n\n",
                "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
            );
            let _ = socket.write_all(stop.as_bytes()).await;
            let _ = socket.shutdown().await;
        });
        let provider = DeepSeekProvider::new(timed_config(
            format!("http://{address}"),
            RetryPlan::default(),
        ))
        .expect("provider")
        .with_timeouts(Duration::from_secs(1), Duration::from_millis(80));
        let mut stream = provider
            .stream(
                Request {
                    model: "deepseek-flash".into(),
                    messages: vec![Message::user("hi")],
                    max_tokens: 32,
                    ..Request::default()
                },
                CancellationToken::new(),
            )
            .await
            .expect("headers arrived");
        let mut text = String::new();
        let mut done = false;
        while let Some(item) = stream.next().await {
            match item.expect("the stream must not time out while chunks keep coming") {
                StreamChunk::TextDelta { text: delta } => text.push_str(&delta),
                StreamChunk::Done { .. } => done = true,
                _ => {}
            }
        }
        assert_eq!(text, "abcdef");
        assert!(done);
    }

    #[tokio::test]
    async fn retry_after_is_honored_and_reported() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            // First attempt: 429 with Retry-After: 0. Second: a short answer.
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0_u8; 4096];
                let _ = socket.read(&mut buffer).await;
                let _ = socket
                    .write_all(
                        b"HTTP/1.1 429 Too Many Requests\r\nretry-after: 0\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
                    )
                    .await;
                let _ = socket.shutdown().await;
            }
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0_u8; 4096];
                let _ = socket.read(&mut buffer).await;
                let body = concat!(
                    "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"deepseek-flash\",\"usage\":{\"input_tokens\":1}}}\n\n",
                    "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\n\n",
                    "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":1}}\n\n",
                    "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
                );
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(response.as_bytes()).await;
                let _ = socket.shutdown().await;
            }
        });
        let plan = RetryPlan {
            max_retries: 1,
            initial_delay: Duration::from_secs(5),
            max_delay: Duration::from_secs(5),
            jitter_ratio: 0.0,
            ..RetryPlan::default()
        };
        let provider = DeepSeekProvider::new(timed_config(format!("http://{address}"), plan))
            .expect("provider")
            .with_timeouts(Duration::from_secs(2), Duration::from_secs(2));
        let events = Arc::new(Mutex::new(Vec::new()));
        let started = Instant::now();
        let mut stream = provider
            .stream(
                request_with_progress(Arc::clone(&events)),
                CancellationToken::new(),
            )
            .await
            .expect("the retry succeeds");
        let mut text = String::new();
        while let Some(item) = stream.next().await {
            if let StreamChunk::TextDelta { text: delta } = item.expect("chunk") {
                text.push_str(&delta);
            }
        }
        assert_eq!(text, "ok");
        let elapsed = started.elapsed();
        assert!(elapsed < Duration::from_secs(2), "Retry-After: 0, not 5 s: {elapsed:?}");
        let seen = events.lock().expect("lock").clone();
        let retry = seen
            .iter()
            .find_map(|event| match event {
                AttemptEvent::Retry {
                    retry_after,
                    delay,
                    code,
                    ..
                } => Some((*retry_after, duration_ms(*delay), *code)),
                _ => None,
            })
            .expect("a retry event");
        assert_eq!(retry, (Some(Duration::ZERO), 0, RetryCode::RateLimit));
    }

    /// RV3-F3: the terminal bound includes the idle tail of the last attempt.
    /// Scaled stand: attempt 1 stalls before headers (60 ms), attempt 2 gets
    /// headers + message_start and then goes silent for the 80 ms idle timeout.
    /// The measured time to the terminal error fits the documented formula
    /// `worst_case_terminal_budget(attempt_timeout, idle_timeout)`.
    #[tokio::test]
    async fn a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let address = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            // Attempt 1: accept the request and never send response headers.
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0_u8; 4096];
                let _ = socket.read(&mut buffer).await;
                let mut sink = [0_u8; 1];
                let _ = socket.read(&mut sink).await;
            }
            // Attempt 2: send headers + message_start, then stay silent.
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buffer = [0_u8; 4096];
                let _ = socket.read(&mut buffer).await;
                let _ = socket
                    .write_all(
                        b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n",
                    )
                    .await;
                let first = "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"deepseek-flash\",\"usage\":{\"input_tokens\":1}}}\n\n";
                let _ = socket.write_all(first.as_bytes()).await;
                let _ = socket.flush().await;
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        });
        let attempt_timeout = Duration::from_millis(60);
        let idle_timeout = Duration::from_millis(80);
        let plan = RetryPlan {
            max_retries: 1,
            initial_delay: Duration::from_millis(5),
            max_delay: Duration::from_millis(5),
            jitter_ratio: 0.0,
            ..RetryPlan::default()
        };
        let expected_budget = plan
            .worst_case_terminal_budget(attempt_timeout, idle_timeout)
            .expect("normal mode is bounded");
        let provider = DeepSeekProvider::new(timed_config(format!("http://{address}"), plan))
            .expect("provider")
            .with_timeouts(attempt_timeout, idle_timeout);
        let events = Arc::new(Mutex::new(Vec::new()));
        let started = Instant::now();
        let mut stream = provider
            .stream(
                request_with_progress(Arc::clone(&events)),
                CancellationToken::new(),
            )
            .await
            .expect("the second attempt receives headers after the first header stall");
        let mut error = None;
        while let Some(item) = stream.next().await {
            if let Err(err) = item {
                error = Some(err);
                break;
            }
        }
        let error = error.expect("the idle tail must fail explicitly");
        assert!(error.to_string().contains("idle"), "{error}");
        let elapsed = started.elapsed();
        assert!(
            elapsed <= expected_budget,
            "terminal after {elapsed:?}, documented bound {expected_budget:?} (attempt {attempt_timeout:?} + idle {idle_timeout:?})"
        );
        let seen = events.lock().expect("lock").clone();
        assert!(
            seen.iter().any(|event| matches!(
                event,
                AttemptEvent::Attempt { attempt: 2, .. }
            )),
            "{seen:?}"
        );
        assert!(
            seen.iter()
                .any(|event| matches!(event, AttemptEvent::Streaming { .. })),
            "{seen:?}"
        );
    }
}
