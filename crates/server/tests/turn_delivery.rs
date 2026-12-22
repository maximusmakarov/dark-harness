//! I3 turn-delivery regressions: progress while waiting, prompt cancel,
//! terminal journal records and the next turn being accepted afterwards.
//!
//! TLA model: `formal/TurnDelivery.tla` — `TerminalRecorded`, `TerminalClean`,
//! `ToolUseMatched`, `CancelMonotonic`, `QueueFIFO`, `NoLostTurnRecord`;
//! liveness `AcceptedTurnTerminal`, `PendingQuestionResolved`
//! (`TurnDelivery.cfg`, `TurnDeliveryLive.cfg`). The real-time budgets
//! (25 s attempt, 60 s idle, 1 s heartbeat/cancel) are timed tests here and in
//! `scripts/web-e2e.py` (I3-01..I3-10); TLA deliberately does not model seconds.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use dshr_agent::PermissionMode;
use dshr_llm::{
    AttemptEvent, Capabilities, ChunkStream, LlmError, LlmProvider, Request as LlmRequest,
    RetryCode, RetryMode, StopReason, StreamChunk,
};
use dshr_server::{AppState, ServerConfig, router};
use dshr_session_jsonl::SessionStore;
use dshr_tools::ToolRegistry;
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

fn state_with_provider(dir: &std::path::Path, provider: Arc<dyn LlmProvider>) -> AppState {
    state_with_provider_auto_title(dir, provider, false)
}

fn state_with_provider_auto_title(
    dir: &std::path::Path,
    provider: Arc<dyn LlmProvider>,
    auto_title: bool,
) -> AppState {
    AppState::new(
        ServerConfig {
            bind: "127.0.0.1:0".parse().expect("addr"),
            token: "test-token".into(),
            workspace: PathBuf::from(dir),
            mode: PermissionMode::DangerFull,
            system_prompt: "test".into(),
            max_steps: 4,
            max_tokens: 64,
            output_limit: 10_000,
            rate_limit_per_min: 0,
            auto_title,
            home: dir.to_path_buf(),
            profile: "default".into(),
            cordis_plugins: Vec::new(),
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
        Arc::new(SessionStore::new(dir.join("sessions"))),
    )
}

async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Body,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let request = request
        .header("content-type", "application/json")
        .body(body)
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let value = if bytes.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}))
    };
    (status, value)
}

async fn create_session(app: &axum::Router) -> String {
    let (status, created) = call(
        app,
        "POST",
        "/v1/sessions",
        Some("test-token"),
        Body::from("{}"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    created["session"]["id"]
        .as_str()
        .expect("session id")
        .to_owned()
}

/// Opens the per-session SSE feed and accumulates its data lines.
fn subscribe(app: &axum::Router, id: &str) -> Arc<Mutex<String>> {
    let app = app.clone();
    let id = id.to_owned();
    let buffer = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&buffer);
    tokio::spawn(async move {
        let request = Request::builder()
            .uri(format!("/v1/sessions/{id}/events?token=test-token"))
            .header("accept", "text/event-stream")
            .body(Body::empty())
            .expect("request");
        let response = match app.oneshot(request).await {
            Ok(response) => response,
            Err(_) => return,
        };
        let mut stream = response.into_body().into_data_stream();
        while let Some(Ok(chunk)) = stream.next().await {
            sink.lock().await.push_str(&String::from_utf8_lossy(&chunk));
        }
    });
    // Give the subscription task a moment to register on the broadcast bus.
    buffer
}

async fn wait_for_sse(buffer: &Arc<Mutex<String>>, needle: &str, deadline: Duration) -> String {
    let started = Instant::now();
    loop {
        let text = buffer.lock().await.clone();
        if text.contains(needle) {
            return text;
        }
        if started.elapsed() > deadline {
            panic!("SSE never contained {needle:?} within {deadline:?}: {text}");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn journal(dir: &std::path::Path, id: &str) -> Vec<Value> {
    let path = dir.join("sessions").join(id).join("session.v1.jsonl");
    std::fs::read_to_string(path)
        .expect("journal")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<Value>(line).expect("event json"))
        .collect()
}

async fn wait_for_journal(
    dir: &std::path::Path,
    id: &str,
    predicate: impl Fn(&[Value]) -> bool,
    deadline: Duration,
) -> Vec<Value> {
    let started = Instant::now();
    loop {
        let events = journal(dir, id);
        if predicate(&events) {
            return events;
        }
        if started.elapsed() > deadline {
            panic!("journal condition not met within {deadline:?}: {events:?}");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn kinds(events: &[Value]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| event["type"].as_str().map(str::to_owned))
        .collect()
}

/// Never answers until cancelled; reports attempt, scheduled retry and the
/// retry start through the request's progress callback.
struct StallingProvider;

#[async_trait]
impl LlmProvider for StallingProvider {
    fn name(&self) -> &str {
        "stalling"
    }

    fn model(&self) -> &str {
        "stalling-model"
    }

    fn capabilities(&self) -> Capabilities {
        Default::default()
    }

    async fn stream(
        &self,
        request: LlmRequest,
        cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError> {
        if let Some(progress) = &request.progress {
            progress.emit(&AttemptEvent::Attempt {
                attempt: 1,
                max_attempts: 6,
                deadline_ms: 1,
            });
            progress.emit(&AttemptEvent::Retry {
                retry: 1,
                max_retries: 5,
                mode: RetryMode::Normal,
                delay: Duration::from_millis(400),
                retry_after: Some(Duration::from_millis(400)),
                code: RetryCode::Timeout,
                message: "no response headers within 25000 ms".into(),
            });
            progress.emit(&AttemptEvent::RetryStarted { retry: 1 });
            progress.emit(&AttemptEvent::Attempt {
                attempt: 2,
                max_attempts: 6,
                deadline_ms: 2,
            });
        }
        cancel.cancelled().await;
        Err(LlmError::Cancelled)
    }
}

/// First call reports a terminal timeout; later calls answer "pong".
struct SwitchProvider {
    calls: AtomicUsize,
}

impl SwitchProvider {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
        }
    }
}

#[async_trait]
impl LlmProvider for SwitchProvider {
    fn name(&self) -> &str {
        "switching"
    }

    fn model(&self) -> &str {
        "switching-model"
    }

    fn capabilities(&self) -> Capabilities {
        Default::default()
    }

    async fn stream(
        &self,
        request: LlmRequest,
        _cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if call == 0 {
            if let Some(progress) = &request.progress {
                progress.emit(&AttemptEvent::Attempt {
                    attempt: 1,
                    max_attempts: 2,
                    deadline_ms: 1,
                });
                progress.emit(&AttemptEvent::Retry {
                    retry: 1,
                    max_retries: 1,
                    mode: RetryMode::Normal,
                    delay: Duration::from_millis(10),
                    retry_after: None,
                    code: RetryCode::Server,
                    message: "provider returned HTTP 502".into(),
                });
                progress.emit(&AttemptEvent::Failed {
                    retry: 1,
                    max_retries: 1,
                    mode: RetryMode::Normal,
                    code: RetryCode::Server,
                    message: "provider returned HTTP 502".into(),
                });
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
            return Err(LlmError::Transport(
                "timeout: no response headers within 25000 ms (attempt 2 of 2)".into(),
            ));
        }
        Ok(Box::pin(futures_util::stream::iter(vec![
            Ok(StreamChunk::Start {
                model: "switching-model".into(),
            }),
            Ok(StreamChunk::TextDelta {
                text: "pong".into(),
            }),
            Ok(StreamChunk::Done {
                stop_reason: StopReason::EndTurn,
            }),
        ])))
    }
}

#[tokio::test]
async fn a_stalled_turn_streams_progress_cancels_fast_and_closes_the_journal() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state_with_provider(dir.path(), Arc::new(StallingProvider)));
    let id = create_session(&app).await;
    let sse = subscribe(&app, &id);
    tokio::time::sleep(Duration::from_millis(80)).await;

    let started = Instant::now();
    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "ping"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");

    // The first visible progress (attempt/retry) arrives well under 2 s.
    let text = wait_for_sse(&sse, "\"type\":\"retry\"", Duration::from_secs(2)).await;
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
    assert!(text.contains("\"type\":\"attempt\""), "{text}");
    assert!(text.contains("\"retry\":1"), "{text}");
    assert!(text.contains("\"max_retries\":5"), "{text}");
    assert!(text.contains("\"delay_ms\":400"), "{text}");
    assert!(text.contains("\"retry_after_ms\":400"), "{text}");
    assert!(text.contains("\"failure_code\":\"TIMEOUT\""), "{text}");
    let _retry_started =
        wait_for_sse(&sse, "\"type\":\"retry_started\"", Duration::from_secs(2)).await;
    // The heartbeat keeps the stream non-silent while the second attempt hangs.
    let heartbeat = wait_for_sse(&sse, "\"type\":\"heartbeat\"", Duration::from_secs(2)).await;
    assert!(heartbeat.contains("\"attempt\":2"), "{heartbeat}");

    // While the turn is busy a second message is rejected (409), as before.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "second"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Cancel must be prompt: from the request to `cancelled` + turn_end <= 1 s.
    let cancelled_at = Instant::now();
    let (status, cancel) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/cancel"),
        Some("test-token"),
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancel["cancelled"], true);
    wait_for_sse(&sse, "\"type\":\"cancelled\"", Duration::from_secs(1)).await;
    let events = wait_for_journal(
        dir.path(),
        &id,
        |events| {
            events
                .iter()
                .any(|event| event["type"] == "turn_end" && event["reason"] == "cancelled")
        },
        Duration::from_secs(1),
    )
    .await;
    assert!(
        cancelled_at.elapsed() < Duration::from_secs(1),
        "cancel took {:?}",
        cancelled_at.elapsed()
    );
    let all = kinds(&events);
    assert_eq!(all.last().map(String::as_str), Some("turn_end"), "{all:?}");

    // busy=false: the next turn is accepted again.
    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "again"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");
}

#[tokio::test]
async fn a_provider_failure_is_terminal_visible_and_the_next_turn_is_accepted() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state_with_provider(
        dir.path(),
        Arc::new(SwitchProvider::new()),
    ));
    let id = create_session(&app).await;
    let sse = subscribe(&app, &id);
    tokio::time::sleep(Duration::from_millis(80)).await;

    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "ping"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");

    let text = wait_for_sse(&sse, "\"type\":\"error\"", Duration::from_secs(2)).await;
    assert!(text.contains("\"type\":\"retry\""), "{text}");
    assert!(text.contains("502"), "{text}");
    assert!(text.contains("timeout"), "{text}");

    let events = wait_for_journal(
        dir.path(),
        &id,
        |events| {
            events
                .iter()
                .any(|event| event["type"] == "turn_end" && event["reason"] == "error")
        },
        Duration::from_secs(2),
    )
    .await;
    let all = kinds(&events);
    assert_eq!(
        all[all.len() - 2..].to_vec(),
        vec!["assistant_attempt".to_owned(), "turn_end".to_owned()],
        "{all:?}"
    );
    let attempt = events
        .iter()
        .rev()
        .find(|event| event["type"] == "assistant_attempt")
        .expect("assistant_attempt");
    assert!(
        attempt["error"]
            .as_str()
            .is_some_and(|error| error.contains("timeout")),
        "{attempt}"
    );

    // The session payload carries the terminal outcome for the transcript.
    let (_, detail) = call(
        &app,
        "GET",
        &format!("/v1/sessions/{id}"),
        Some("test-token"),
        Body::empty(),
    )
    .await;
    let results = detail["turn_results"].as_array().expect("turn_results");
    assert_eq!(results.len(), 1, "{detail}");
    assert_eq!(results[0]["reason"], "error", "{results:?}");
    assert!(
        results[0]["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("timeout")),
        "{results:?}"
    );

    // summary.failed is true and the session is complete.
    let (_, listed) = call(
        &app,
        "GET",
        "/v1/sessions",
        Some("test-token"),
        Body::empty(),
    )
    .await;
    let row = listed["sessions"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == id))
        .expect("session row");
    assert_eq!(row["failed"], true, "{row}");

    // The next turn is accepted and completes (busy was released).
    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "again"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");
    let finished = wait_for_journal(
        dir.path(),
        &id,
        |events| {
            events
                .iter()
                .filter(|event| event["type"] == "turn_end" && event["reason"] == "completed")
                .count()
                >= 1
        },
        Duration::from_secs(2),
    )
    .await;
    let last = finished.last().expect("event");
    assert_eq!(last["type"], "turn_end", "{last}");
    assert_eq!(last["reason"], "completed", "{last}");
}

/// `todo` tool-only step -> empty answer -> the final-prose request emits an
/// attempt/retry and then waits for cancellation (RV3-F1).
struct FinalProseStallProvider {
    calls: AtomicUsize,
}

impl FinalProseStallProvider {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
        }
    }
}

#[async_trait]
impl LlmProvider for FinalProseStallProvider {
    fn name(&self) -> &str {
        "final-prose-stalling"
    }

    fn model(&self) -> &str {
        "final-prose-stalling-model"
    }

    fn capabilities(&self) -> Capabilities {
        Default::default()
    }

    async fn stream(
        &self,
        request: LlmRequest,
        cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        match call {
            0 => Ok(Box::pin(futures_util::stream::iter(vec![
                Ok(StreamChunk::Start {
                    model: "final-prose-stalling-model".into(),
                }),
                Ok(StreamChunk::ToolUseStart {
                    index: 0,
                    id: "call_1".into(),
                    name: "todo".into(),
                }),
                Ok(StreamChunk::ToolInputDelta {
                    index: 0,
                    json: json!({"items": [{"content": "x", "status": "pending"}]}).to_string(),
                }),
                Ok(StreamChunk::Done {
                    stop_reason: StopReason::ToolUse,
                }),
            ]))),
            1 => Ok(Box::pin(futures_util::stream::iter(vec![
                Ok(StreamChunk::Start {
                    model: "final-prose-stalling-model".into(),
                }),
                Ok(StreamChunk::Done {
                    stop_reason: StopReason::EndTurn,
                }),
            ]))),
            _ => {
                if let Some(progress) = &request.progress {
                    progress.emit(&AttemptEvent::Attempt {
                        attempt: 1,
                        max_attempts: 2,
                        deadline_ms: 1,
                    });
                    progress.emit(&AttemptEvent::Retry {
                        retry: 1,
                        max_retries: 1,
                        mode: RetryMode::Normal,
                        delay: Duration::from_millis(5),
                        retry_after: None,
                        code: RetryCode::Timeout,
                        message: "no response headers".into(),
                    });
                }
                cancel.cancelled().await;
                Err(LlmError::Cancelled)
            }
        }
    }
}

#[tokio::test]
async fn final_prose_cancel_emits_cancelled_and_turn_end_cancelled() {
    let dir = tempfile::tempdir().expect("tempdir");
    let app = router(state_with_provider(
        dir.path(),
        Arc::new(FinalProseStallProvider::new()),
    ));
    let id = create_session(&app).await;
    let sse = subscribe(&app, &id);
    tokio::time::sleep(Duration::from_millis(80)).await;

    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "do the work"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");

    // Progress from the final-prose request arrives (this is where the old
    // code classified its cancellation as a provider error).
    let text = wait_for_sse(&sse, "\"type\":\"retry\"", Duration::from_secs(3)).await;
    assert!(!text.contains("\"type\":\"error\""), "{text}");
    assert!(text.contains("\"type\":\"attempt\""), "{text}");

    let cancelled_at = Instant::now();
    let (status, cancel) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/cancel"),
        Some("test-token"),
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cancel["cancelled"], true);
    let text = wait_for_sse(&sse, "\"type\":\"cancelled\"", Duration::from_secs(2)).await;
    assert!(
        !text.contains("\"type\":\"error\""),
        "cancel in final prose must emit cancelled, not error: {text}"
    );
    assert!(
        cancelled_at.elapsed() < Duration::from_secs(2),
        "cancel in final prose took {:?}",
        cancelled_at.elapsed()
    );

    let events = wait_for_journal(
        dir.path(),
        &id,
        |events| {
            events
                .last()
                .is_some_and(|event| event["type"] == "turn_end" && event["reason"] == "cancelled")
        },
        Duration::from_secs(2),
    )
    .await;
    assert!(
        events.iter().any(|event| event["type"] == "tool_result"),
        "the tool-only step ran before the final-prose request: {events:?}"
    );
    assert!(
        events
            .iter()
            .all(|event| !(event["type"] == "turn_end" && event["reason"] == "error")),
        "no error terminal may be recorded for a cancelled turn: {events:?}"
    );
    assert!(
        events
            .iter()
            .all(|event| !(event["type"] == "turn_end" && event["reason"] == "completed")),
        "no completed terminal may be recorded for a cancelled turn: {events:?}"
    );
}

/// Counts the auxiliary title request separately from regular turn requests.
struct AutoTitleProvider {
    title_calls: AtomicUsize,
    answer_calls: AtomicUsize,
}

impl Default for AutoTitleProvider {
    fn default() -> Self {
        Self {
            title_calls: AtomicUsize::new(0),
            answer_calls: AtomicUsize::new(0),
        }
    }
}

#[async_trait]
impl LlmProvider for AutoTitleProvider {
    fn name(&self) -> &str {
        "auto-title-test"
    }

    fn model(&self) -> &str {
        "auto-title-model"
    }

    fn capabilities(&self) -> Capabilities {
        Default::default()
    }

    async fn stream(
        &self,
        request: LlmRequest,
        _cancel: CancellationToken,
    ) -> Result<ChunkStream, LlmError> {
        let title = request
            .system
            .as_deref()
            .is_some_and(|system| system.starts_with("Create a concise title"));
        let text = if title {
            self.title_calls.fetch_add(1, Ordering::SeqCst);
            "Generated Content Title"
        } else {
            self.answer_calls.fetch_add(1, Ordering::SeqCst);
            "main answer"
        };
        Ok(Box::pin(futures_util::stream::iter(vec![
            Ok(StreamChunk::Start {
                model: "auto-title-model".into(),
            }),
            Ok(StreamChunk::TextDelta { text: text.into() }),
            Ok(StreamChunk::Done {
                stop_reason: StopReason::EndTurn,
            }),
        ])))
    }
}

#[tokio::test]
async fn auto_title_replaces_the_first_prompt_fallback_after_the_first_turn() {
    let dir = tempfile::tempdir().expect("tempdir");
    let provider = Arc::new(AutoTitleProvider::default());
    let app = router(state_with_provider_auto_title(
        dir.path(),
        Arc::clone(&provider) as Arc<dyn LlmProvider>,
        true,
    ));
    let id = create_session(&app).await;

    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "first prompt that should not become the title"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");

    // The fallback title is still installed synchronously; the generated title
    // must replace it asynchronously. Before the fix the fallback check came
    // first, making the `auto_title` branch unreachable.
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let header = dir.path().join("sessions").join(&id).join("header.json");
        let value: Value =
            serde_json::from_str(&std::fs::read_to_string(&header).expect("read header"))
                .expect("parse header");
        if value["title"] == "Generated Content Title" {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "auto_title did not replace the fallback: {value}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(provider.title_calls.load(Ordering::SeqCst), 1);
    assert_eq!(provider.answer_calls.load(Ordering::SeqCst), 1);

    wait_for_journal(
        dir.path(),
        &id,
        |events| {
            events
                .iter()
                .any(|event| event["type"] == "turn_end" && event["reason"] == "completed")
        },
        Duration::from_secs(2),
    )
    .await;

    // A later prompt must not schedule another title request.
    let (status, accepted) = call(
        &app,
        "POST",
        &format!("/v1/sessions/{id}/turns"),
        Some("test-token"),
        Body::from(json!({"prompt": "second prompt"}).to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{accepted}");
    wait_for_journal(
        dir.path(),
        &id,
        |events| {
            events
                .iter()
                .filter(|event| event["type"] == "turn_end")
                .count()
                >= 2
        },
        Duration::from_secs(2),
    )
    .await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(provider.title_calls.load(Ordering::SeqCst), 1);
    assert_eq!(provider.answer_calls.load(Ordering::SeqCst), 2);
}
