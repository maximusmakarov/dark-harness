//! Per-session turn runtime: event bus, pending approvals/questions and the
//! optional `auto_review` reviewer.
//!
//! Extracted from the server root (W2). A `Runtime` exists per session; the
//! turn handlers create it lazily and the shell receives `ServerEvent`s from it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use async_trait::async_trait;
use dshr_agent::{
    AgentObserver, ApprovalRequest, Approver, PermissionMode, ReviewAudit, ReviewDecision,
    ReviewRecord, Reviewer, ToolCallInfo, TurnPreset,
};
use dshr_llm::{
    AttemptEvent, LlmProvider, Message, Request as LlmRequest, RetryMode, StreamChunk, Usage,
    duration_ms, unix_ms_now,
};
use dshr_tools::{ToolOutcome, UserPrompt};
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::{Mutex, broadcast, oneshot};
use tokio_util::sync::CancellationToken;

pub(crate) struct Runtime {
    pub(crate) tx: broadcast::Sender<ServerEvent>,
    pub(crate) cancel: Mutex<Option<CancellationToken>>,
    pub(crate) approvals: Arc<Mutex<HashMap<String, oneshot::Sender<bool>>>>,
    pub(crate) approval_counter: Arc<AtomicU64>,
    pub(crate) questions: Arc<Mutex<HashMap<String, oneshot::Sender<String>>>>,
    pub(crate) question_counter: Arc<AtomicU64>,
    pub(crate) busy: AtomicBool,
    /// One self-POST drain at a time; the busy flag flips only when that
    /// request reaches start_turn, which leaves a small race window.
    pub(crate) draining: AtomicBool,
    /// Last preset/access chosen for this session; a turn without explicit
    /// fields inherits them, so a reload or a second client keeps the mode.
    pub(crate) preset: Mutex<Option<TurnPreset>>,
    pub(crate) access: Mutex<Option<PermissionMode>>,
    /// Sync mirror of `access` for the agent's per-tool-call policy reader:
    /// changing access mid-turn must take effect without waiting for the next
    /// `start_turn` snapshot.
    pub(crate) live_access: Arc<RwLock<Option<PermissionMode>>>,
}

impl Runtime {
    pub(crate) fn new() -> Self {
        let (tx, _) = broadcast::channel(512);
        Self {
            tx,
            cancel: Mutex::new(None),
            approvals: Arc::new(Mutex::new(HashMap::new())),
            approval_counter: Arc::new(AtomicU64::new(1)),
            questions: Arc::new(Mutex::new(HashMap::new())),
            question_counter: Arc::new(AtomicU64::new(1)),
            busy: AtomicBool::new(false),
            draining: AtomicBool::new(false),
            preset: Mutex::new(None),
            access: Mutex::new(None),
            live_access: Arc::new(RwLock::new(None)),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    Text {
        text: String,
    },
    ToolStart {
        name: String,
        summary: String,
        /// Tool input as JSON, so the UI can render a diff preview for
        /// `edit`/`write`/`apply_patch` without re-reading the session log.
        #[serde(default)]
        input: String,
    },
    ToolEnd {
        name: String,
        ok: bool,
        content: String,
    },
    Approval {
        id: String,
        tool: String,
        summary: String,
        reason: String,
    },
    /// One `auto_review` decision: the reviewer replaced the human approver.
    Review {
        tool: String,
        summary: String,
        allow: bool,
        reason: String,
    },
    Question {
        id: String,
        question: String,
        options: Vec<String>,
    },
    /// The persisted follow-up queue changed (a queued turn was started or
    /// restored); the shell re-reads it instead of guessing.
    Queue {
        session_id: String,
        queued: usize,
    },
    /// A server-started (queued) turn began: the shell appends the user node it
    /// never saw a local send for.
    TurnStarted {
        prompt: String,
        images: Vec<String>,
    },
    Done {
        session_id: String,
        text: String,
        usage: Usage,
        steps: usize,
        tool_calls: usize,
    },
    Cancelled {
        session_id: String,
    },
    Error {
        /// Stable machine code for the failure.
        code: String,
        /// Stable message key clients can translate themselves.
        message_key: String,
        /// Localized human-readable failure text.
        message: String,
    },
    /// A model attempt started (1-based). `max_attempts` is 0 for unlimited
    /// retries (`RetryMode::Always`); `deadline_ms` is the unix epoch ms at
    /// which this attempt's header wait gives up.
    Attempt {
        attempt: u32,
        max_attempts: u32,
        deadline_ms: u64,
    },
    /// A retry was scheduled after a classified failure. The fields mirror the
    /// official `llm/retry` transcript event so the shell renders the official
    /// `message.retry.*` status with `{retry}/{maximum}`, countdown and reason.
    Retry {
        retry_id: String,
        retry: u32,
        max_retries: u32,
        mode: String,
        delay_ms: u64,
        retry_after_ms: Option<u64>,
        failure_code: String,
        failure_message: String,
        deadline_ms: u64,
    },
    /// The scheduled retry attempt started (`llm/retry-started`).
    RetryStarted {
        retry_id: String,
        retry: u32,
    },
    /// Periodic progress (about once per second) so no wait is ever silent;
    /// carries the attempt/budget/deadline/phase for the status line.
    Heartbeat {
        attempt: u32,
        max_attempts: u32,
        deadline_ms: u64,
        phase: String,
        elapsed_ms: u64,
    },
}

pub(crate) struct BroadcastObserver {
    pub(crate) tx: broadcast::Sender<ServerEvent>,
    pub(crate) questions: Arc<Mutex<HashMap<String, oneshot::Sender<String>>>>,
    pub(crate) counter: Arc<AtomicU64>,
    /// Session this observer reports for; only used in structured logs.
    pub(crate) session_id: String,
    /// Latest attempt/retry state, shared with the per-turn heartbeat task.
    pub(crate) attempt: Arc<AttemptStatus>,
    /// The retry group id of the current model request: all retries of one
    /// request share it, and the first retry (`retry == 1`) starts the group.
    pub(crate) retry_id: Arc<std::sync::Mutex<Option<String>>>,
    pub(crate) retry_counter: Arc<AtomicU64>,
}

impl BroadcastObserver {
    pub(crate) fn new(
        tx: broadcast::Sender<ServerEvent>,
        questions: Arc<Mutex<HashMap<String, oneshot::Sender<String>>>>,
        counter: Arc<AtomicU64>,
        session_id: impl Into<String>,
    ) -> Self {
        Self {
            tx,
            questions,
            counter,
            session_id: session_id.into(),
            attempt: Arc::new(AttemptStatus::new()),
            retry_id: Arc::new(std::sync::Mutex::new(None)),
            retry_counter: Arc::new(AtomicU64::new(1)),
        }
    }

    fn current_retry_id(&self) -> String {
        let mut slot = self
            .retry_id
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(id) = slot.as_ref() {
            return id.clone();
        }
        let id = format!(
            "retry-{}-{}",
            unix_ms_now(),
            self.retry_counter.fetch_add(1, Ordering::SeqCst)
        );
        *slot = Some(id.clone());
        id
    }
}

/// Snapshot of the current model attempt for the SSE heartbeat.
#[derive(Debug, Clone, Default)]
pub(crate) struct AttemptSnapshot {
    pub(crate) attempt: u32,
    pub(crate) max_attempts: u32,
    pub(crate) deadline_ms: u64,
    pub(crate) phase: &'static str,
}

/// Shared between [`BroadcastObserver`] (writer) and the turn heartbeat
/// (reader); a plain std mutex is enough for a few field copies.
#[derive(Debug, Default)]
pub(crate) struct AttemptStatus {
    snapshot: std::sync::Mutex<AttemptSnapshot>,
}

impl AttemptStatus {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn snapshot(&self) -> AttemptSnapshot {
        self.snapshot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn update(&self, change: impl FnOnce(&mut AttemptSnapshot)) {
        let mut guard = self
            .snapshot
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        change(&mut guard);
    }
}

struct HttpPrompt {
    tx: broadcast::Sender<ServerEvent>,
    questions: Arc<Mutex<HashMap<String, oneshot::Sender<String>>>>,
    counter: Arc<AtomicU64>,
}

#[async_trait]
impl dshr_tools::UserPrompt for HttpPrompt {
    async fn ask(&self, question: &str, options: &[String]) -> Option<String> {
        let id = format!("q_{}", self.counter.fetch_add(1, Ordering::SeqCst));
        let (respond, answer) = oneshot::channel();
        self.questions.lock().await.insert(id.clone(), respond);
        let _ = self.tx.send(ServerEvent::Question {
            id: id.clone(),
            question: question.to_owned(),
            options: options.to_vec(),
        });
        let answer = tokio::time::timeout(Duration::from_secs(300), answer)
            .await
            .ok()
            .and_then(Result::ok);
        self.questions.lock().await.remove(&id);
        answer
    }
}

#[async_trait]
impl AgentObserver for BroadcastObserver {
    async fn on_attempt(&self, event: &AttemptEvent) {
        match event {
            AttemptEvent::Attempt {
                attempt,
                max_attempts,
                deadline_ms,
            } => {
                if *attempt <= 1 {
                    // A new model request starts a new retry group. The
                    // official retry node uses the first retry to start it.
                    *self
                        .retry_id
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                }
                self.attempt.update(|snapshot| {
                    snapshot.attempt = *attempt;
                    snapshot.max_attempts = *max_attempts;
                    snapshot.deadline_ms = *deadline_ms;
                    snapshot.phase = "waiting";
                });
                tracing::info!(
                    target: "dshr::turn",
                    session_id = %self.session_id,
                    event = "attempt",
                    attempt = *attempt,
                    max_attempts = *max_attempts,
                    deadline_ms = *deadline_ms,
                    "llm attempt started"
                );
                let _ = self.tx.send(ServerEvent::Attempt {
                    attempt: *attempt,
                    max_attempts: *max_attempts,
                    deadline_ms: *deadline_ms,
                });
            }
            AttemptEvent::Retry {
                retry,
                max_retries,
                mode,
                delay,
                retry_after,
                code,
                message,
            } => {
                let retry_id = self.current_retry_id();
                let delay_ms = duration_ms(*delay);
                let deadline_ms = unix_ms_now().saturating_add(delay_ms);
                let max_attempts = match mode {
                    RetryMode::Normal => max_retries.saturating_add(1),
                    RetryMode::Always => 0,
                };
                self.attempt.update(|snapshot| {
                    snapshot.attempt = retry.saturating_add(1);
                    snapshot.max_attempts = max_attempts;
                    snapshot.deadline_ms = deadline_ms;
                    snapshot.phase = "retry_wait";
                });
                let retry_after_ms = retry_after.map(duration_ms);
                tracing::warn!(
                    target: "dshr::turn",
                    session_id = %self.session_id,
                    event = "retry",
                    retry = *retry,
                    max_retries = *max_retries,
                    mode = mode.id(),
                    code = code.id(),
                    delay_ms,
                    retry_after_ms = ?retry_after_ms,
                    "llm attempt failed; retry scheduled"
                );
                let _ = self.tx.send(ServerEvent::Retry {
                    retry_id,
                    retry: *retry,
                    max_retries: *max_retries,
                    mode: mode.id().to_owned(),
                    delay_ms,
                    retry_after_ms,
                    failure_code: code.id().to_owned(),
                    failure_message: message.clone(),
                    deadline_ms,
                });
            }
            AttemptEvent::RetryStarted { retry } => {
                let retry_id = self.current_retry_id();
                self.attempt.update(|snapshot| {
                    snapshot.phase = "waiting";
                });
                tracing::info!(
                    target: "dshr::turn",
                    session_id = %self.session_id,
                    event = "retry_started",
                    retry = *retry,
                    "llm retry started"
                );
                let _ = self.tx.send(ServerEvent::RetryStarted {
                    retry_id,
                    retry: *retry,
                });
            }
            AttemptEvent::Streaming {
                attempt,
                max_attempts,
                idle_timeout,
            } => {
                self.attempt.update(|snapshot| {
                    snapshot.attempt = *attempt;
                    snapshot.max_attempts = *max_attempts;
                    snapshot.deadline_ms = unix_ms_now().saturating_add(duration_ms(*idle_timeout));
                    snapshot.phase = "streaming";
                });
                tracing::info!(
                    target: "dshr::turn",
                    session_id = %self.session_id,
                    event = "streaming",
                    attempt = *attempt,
                    max_attempts = *max_attempts,
                    idle_timeout_ms = duration_ms(*idle_timeout),
                    "llm response headers received"
                );
            }
            AttemptEvent::Failed {
                retry,
                max_retries,
                mode,
                code,
                ..
            } => {
                let max_attempts = match mode {
                    RetryMode::Normal => max_retries.saturating_add(1),
                    RetryMode::Always => 0,
                };
                self.attempt.update(|snapshot| {
                    snapshot.attempt = retry.saturating_add(1);
                    snapshot.max_attempts = max_attempts;
                    snapshot.phase = "failed";
                });
                tracing::error!(
                    target: "dshr::turn",
                    session_id = %self.session_id,
                    event = "failed",
                    retry = *retry,
                    max_retries = *max_retries,
                    mode = mode.id(),
                    code = code.id(),
                    "llm request failed after retries"
                );
            }
        }
    }

    async fn on_text(&self, text: &str) {
        let _ = self.tx.send(ServerEvent::Text {
            text: text.to_owned(),
        });
    }

    async fn on_tool_start(&self, call: &ToolCallInfo) {
        let summary = call.input.to_string();
        let _ = self.tx.send(ServerEvent::ToolStart {
            name: call.name.clone(),
            summary: summary.chars().take(160).collect(),
            input: summary.chars().take(4000).collect(),
        });
    }

    async fn on_tool_end(&self, call: &ToolCallInfo, outcome: &ToolOutcome) {
        let _ = self.tx.send(ServerEvent::ToolEnd {
            name: call.name.clone(),
            ok: !outcome.is_error,
            content: outcome.content.chars().take(2000).collect(),
        });
    }

    async fn on_question(&self, question: &str, options: &[String]) -> Option<String> {
        HttpPrompt {
            tx: self.tx.clone(),
            questions: Arc::clone(&self.questions),
            counter: Arc::clone(&self.counter),
        }
        .ask(question, options)
        .await
    }

    fn prompt(&self) -> Option<Arc<dyn dshr_tools::UserPrompt>> {
        Some(Arc::new(HttpPrompt {
            tx: self.tx.clone(),
            questions: Arc::clone(&self.questions),
            counter: Arc::clone(&self.counter),
        }))
    }
}

pub(crate) struct HttpApprover {
    pub(crate) tx: broadcast::Sender<ServerEvent>,
    pub(crate) approvals: Arc<Mutex<HashMap<String, oneshot::Sender<bool>>>>,
    pub(crate) counter: Arc<AtomicU64>,
}

/// RAII slot for one pending HTTP approval.  The agent may drop the approval
/// future when the turn is cancelled; the normal removal after `answer.await`
/// then never runs, so the slot removes itself on drop (falling back to a
/// spawned cleanup if the async mutex is held elsewhere).
struct ApprovalSlot {
    approvals: Arc<Mutex<HashMap<String, oneshot::Sender<bool>>>>,
    id: String,
}

impl Drop for ApprovalSlot {
    fn drop(&mut self) {
        if let Ok(mut approvals) = self.approvals.try_lock() {
            approvals.remove(&self.id);
            return;
        }
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            let approvals = Arc::clone(&self.approvals);
            let id = self.id.clone();
            handle.spawn(async move {
                approvals.lock().await.remove(&id);
            });
        }
    }
}

#[async_trait]
impl Approver for HttpApprover {
    async fn approve(&self, request: ApprovalRequest) -> bool {
        let id = format!("appr_{}", self.counter.fetch_add(1, Ordering::SeqCst));
        let (respond, answer) = oneshot::channel();
        let slot = ApprovalSlot {
            approvals: Arc::clone(&self.approvals),
            id: id.clone(),
        };
        self.approvals.lock().await.insert(id.clone(), respond);
        let _ = self.tx.send(ServerEvent::Approval {
            id,
            tool: request.tool,
            summary: request.summary,
            reason: request.reason,
        });
        // A human may close the tab or fall asleep: without a timeout the turn
        // waits forever, `busy` stays true and every new turn gets 409. A
        // timeout is a denial, which the journal records like any other.
        let approved = wait_for_answer(answer, APPROVAL_TIMEOUT).await;
        drop(slot);
        approved
    }
}

/// How long a turn waits for a human approval before treating it as denied.
const APPROVAL_TIMEOUT: Duration = Duration::from_secs(600);

/// Waits for the human's answer, treating a timeout as a denial.
async fn wait_for_answer(answer: tokio::sync::oneshot::Receiver<bool>, timeout: Duration) -> bool {
    tokio::time::timeout(timeout, answer)
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or(false)
}

/// System prompt of the `auto_review` reviewer: one short call per would-be
/// approval, strict JSON back, deny on anything ambiguous.
const REVIEW_TIMEOUT: Duration = Duration::from_secs(30);

const REVIEW_SYSTEM: &str = "You are the auto-review gate of a coding agent. \
Decide whether exactly one tool call may run without a human approval. \
Allow reads and ordinary edits inside the workspace. Deny destructive or \
irreversible shell commands (rm -rf, git reset --hard, force push), credential \
or secret access, network exfiltration and writes outside the workspace. \
Reply with only a JSON object: {\"decision\":\"allow\"|\"deny\",\"reason\":\"short reason\"}";

pub(crate) struct LlmReviewer {
    provider: Arc<dyn LlmProvider>,
}

impl LlmReviewer {
    pub(crate) fn new(provider: Arc<dyn LlmProvider>) -> Self {
        Self { provider }
    }
}

#[async_trait]
impl Reviewer for LlmReviewer {
    async fn review(&self, request: &ApprovalRequest) -> ReviewDecision {
        let input = request.input.to_string();
        let input = if input.chars().count() > 4000 {
            let head: String = input.chars().take(4000).collect();
            format!("{head}…")
        } else {
            input
        };
        let prompt = format!(
            "Tool: {}\nWhy it needs approval: {}\nSummary: {}\nInput JSON: {}",
            request.tool, request.reason, request.summary, input
        );
        let llm_request = LlmRequest {
            model: self.provider.model().to_owned(),
            system: Some(REVIEW_SYSTEM.to_owned()),
            messages: vec![Message::user(prompt)],
            max_tokens: 256,
            ..LlmRequest::default()
        };
        // Deterministic denials run before the LLM: indirect prompt injection
        // must not talk the reviewer into `rm -rf` or a force push. The model
        // can only narrow (allow -> ask), never widen this list.
        if let Some(why) = destructive_command(request.tool.as_str(), &request.input) {
            return ReviewDecision::deny(why);
        }
        // A stalled provider must not hang the approval forever: fail closed
        // on timeout, like every other reviewer failure.
        let reviewed = tokio::time::timeout(REVIEW_TIMEOUT, async {
            let Ok(mut stream) = self
                .provider
                .stream(llm_request, CancellationToken::new())
                .await
            else {
                return ReviewDecision::deny("reviewer unavailable");
            };
            let mut text = String::new();
            while let Some(chunk) = stream.next().await {
                match chunk {
                    Ok(StreamChunk::TextDelta { text: delta }) => text.push_str(&delta),
                    Ok(StreamChunk::Done { .. }) => break,
                    Ok(_) => {}
                    Err(error) => {
                        return ReviewDecision::deny(format!("reviewer failed: {error}"));
                    }
                }
            }
            parse_review(&text)
        })
        .await;
        reviewed.unwrap_or_else(|_| ReviewDecision::deny("reviewer timed out"))
    }
}

/// Obviously destructive shell commands never reach the LLM reviewer.
fn destructive_command(tool: &str, input: &Value) -> Option<&'static str> {
    if tool != "bash" {
        return None;
    }
    let command = input["command"].as_str().unwrap_or_default();
    let lowered = command.to_ascii_lowercase();
    const PATTERNS: [(&str, &str); 12] = [
        ("rm -rf", "removing a tree"),
        ("rm -fr", "removing a tree"),
        ("git reset --hard", "discarding committed work"),
        ("git push --force", "force pushing"),
        ("git push -f", "force pushing"),
        ("git clean -fdx", "wiping untracked files"),
        ("mkfs", "formatting a filesystem"),
        ("dd if=", "raw disk writes"),
        ("shutdown", "shutting the machine down"),
        ("reboot", "rebooting the machine"),
        ("chmod -r 777 /", "world-writable root"),
        (":(){", "fork bomb"),
    ];
    PATTERNS
        .iter()
        .find(|(pattern, _)| lowered.contains(pattern))
        .map(|(_, why)| *why)
}

/// Parses the reviewer reply; anything that is not an explicit allow denies.
fn parse_review(text: &str) -> ReviewDecision {
    let Some(start) = text.find('{') else {
        return ReviewDecision::deny("reviewer returned no JSON verdict");
    };
    let Some(end) = text.rfind('}') else {
        return ReviewDecision::deny("reviewer returned no JSON verdict");
    };
    let Ok(value) = serde_json::from_str::<Value>(&text[start..=end]) else {
        return ReviewDecision::deny("reviewer returned malformed JSON");
    };
    let decision = value["decision"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let reason = value["reason"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_owned();
    match decision.as_str() {
        "allow" | "allowed" | "approve" | "approved" => {
            ReviewDecision::allow(if reason.is_empty() {
                "reviewer allowed".to_owned()
            } else {
                reason
            })
        }
        "deny" | "denied" | "reject" | "rejected" => ReviewDecision::deny(if reason.is_empty() {
            "reviewer denied".to_owned()
        } else {
            reason
        }),
        _ => ReviewDecision::deny(format!("reviewer returned an unknown verdict '{decision}'")),
    }
}

/// Durable audit: one JSON line per decision under `<home>/review-audit.jsonl`
/// plus the same record on the live session feed.
pub(crate) struct FileReviewAudit {
    pub(crate) path: PathBuf,
    pub(crate) session: String,
    pub(crate) tx: broadcast::Sender<ServerEvent>,
}

impl ReviewAudit for FileReviewAudit {
    fn record(&self, record: &ReviewRecord) {
        let entry = json!({
            "at": dshr_session::now_rfc3339(),
            "session": self.session,
            "tool": record.tool,
            "summary": record.summary,
            "allow": record.allow,
            "reason": record.reason,
        });
        let mut options = std::fs::OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        match options.open(&self.path) {
            Ok(mut file) => {
                use std::io::Write as _;
                if let Err(error) = writeln!(file, "{entry}") {
                    tracing::error!(path = %self.path.display(), %error, "review audit write failed");
                }
            }
            Err(error) => {
                tracing::error!(path = %self.path.display(), %error, "review audit open failed");
            }
        }
        let _ = self.tx.send(ServerEvent::Review {
            tool: record.tool.clone(),
            summary: record.summary.clone(),
            allow: record.allow,
            reason: record.reason.clone(),
        });
    }
}

#[cfg(test)]
mod answer_tests {
    use super::*;

    #[tokio::test]
    async fn an_unanswered_approval_times_out_to_denial() {
        let (respond, answer) = tokio::sync::oneshot::channel();
        let approved = wait_for_answer(answer, Duration::from_millis(20)).await;
        assert!(!approved);
        drop(respond);
    }

    #[tokio::test]
    async fn an_answer_is_honoured() {
        let (respond, answer) = tokio::sync::oneshot::channel();
        respond.send(true).expect("send");
        assert!(wait_for_answer(answer, Duration::from_secs(5)).await);
        let (respond, answer) = tokio::sync::oneshot::channel();
        respond.send(false).expect("send");
        assert!(!wait_for_answer(answer, Duration::from_secs(5)).await);
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn destructive_shell_commands_are_denied_without_the_llm() {
        for command in [
            "rm -rf /tmp/x",
            "git reset --hard HEAD~3",
            "git push --force origin main",
            "mkfs.ext4 /dev/sda1",
            "dd if=/dev/zero of=/dev/sda",
            "chmod -R 777 /",
        ] {
            assert!(
                destructive_command("bash", &json!({"command": command})).is_some(),
                "{command}"
            );
        }
        assert!(destructive_command("bash", &json!({"command": "ls -la"})).is_none());
        assert!(destructive_command("read", &json!({"command": "rm -rf /"})).is_none());
    }
}

#[cfg(test)]
mod log_tests {
    use super::*;
    use std::io;
    use std::sync::Mutex as StdMutex;

    #[derive(Clone, Default)]
    struct Capture(Arc<StdMutex<Vec<u8>>>);

    struct CaptureWriter(Arc<StdMutex<Vec<u8>>>);

    impl io::Write for CaptureWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("lock").extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Capture {
        type Writer = CaptureWriter;

        fn make_writer(&'a self) -> Self::Writer {
            CaptureWriter(Arc::clone(&self.0))
        }
    }

    impl Capture {
        fn text(&self) -> String {
            String::from_utf8_lossy(&self.0.lock().expect("lock")).into_owned()
        }
    }

    /// RV3-F2: every attempt-progress event is logged with the session id,
    /// attempt budget, stable code and delay/retry_after; the failure text
    /// (which may quote a provider response) never reaches the log.
    #[tokio::test]
    async fn attempt_progress_logs_carry_session_attempt_code_and_no_failure_text() {
        let capture = Capture::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(capture.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .finish();
        let _guard = tracing::subscriber::set_default(subscriber);
        let (tx, _rx) = broadcast::channel(64);
        let observer = BroadcastObserver::new(
            tx,
            Arc::new(Mutex::new(HashMap::new())),
            Arc::new(AtomicU64::new(1)),
            "ses_log_test",
        );
        let secret = "provider-response-body-must-not-be-logged";
        observer
            .on_attempt(&AttemptEvent::Attempt {
                attempt: 1,
                max_attempts: 6,
                deadline_ms: 5000,
            })
            .await;
        observer
            .on_attempt(&AttemptEvent::Retry {
                retry: 1,
                max_retries: 5,
                mode: RetryMode::Normal,
                delay: Duration::from_millis(400),
                retry_after: Some(Duration::from_millis(250)),
                code: dshr_llm::RetryCode::Timeout,
                message: secret.to_owned(),
            })
            .await;
        observer
            .on_attempt(&AttemptEvent::RetryStarted { retry: 1 })
            .await;
        observer
            .on_attempt(&AttemptEvent::Failed {
                retry: 5,
                max_retries: 5,
                mode: RetryMode::Normal,
                code: dshr_llm::RetryCode::Server,
                message: secret.to_owned(),
            })
            .await;
        drop(_guard);

        let log = capture.text();
        assert!(log.contains("ses_log_test"), "{log}");
        assert!(
            log.contains("event=\"attempt\"") || log.contains("event=attempt"),
            "{log}"
        );
        assert!(log.contains("attempt=1"), "{log}");
        assert!(log.contains("max_attempts=6"), "{log}");
        assert!(
            log.contains("event=\"retry\"") || log.contains("event=retry"),
            "{log}"
        );
        assert!(log.contains("max_retries=5"), "{log}");
        assert!(log.contains("TIMEOUT"), "{log}");
        assert!(log.contains("delay_ms=400"), "{log}");
        assert!(log.contains("250"), "{log}");
        assert!(
            log.contains("retry_started"),
            "retry_started must be logged: {log}"
        );
        assert!(log.contains("failed"), "{log}");
        assert!(log.contains("SERVER"), "{log}");
        assert!(
            !log.contains(secret),
            "the provider failure text must never be logged: {log}"
        );
    }
}
