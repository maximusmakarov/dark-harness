[Русский](2026-12-22-latency-fix.md) | English

# I3 — response delays and missing replies: cause, fix, TurnDelivery protocol (t4)

[Русский](2026-12-22-latency-fix.md) | English

Status: implementation complete; all verification commands are green (§6).

## 1. Observed fact and root cause

Session `ses_01a294a7-4673-7386-8591-9fcb0849c7fe` (`~/.dshr/sessions/.../session.v1.jsonl`)
ended on `tool_result` seq 92 (11:44:34Z) with no `assistant_attempt`, no
`assistant_message`, no `turn_end`; `summary.failed=false`, `last_seq=92`.
`desktop.log` showed several 502s at the same time.

Root cause confirmed by code and a reproduction (R0 stand §4.3):

1. `DeepSeekProvider::new` built a `reqwest::Client` with a **120 s total
   timeout** (`crates/llm-deepseek/src/lib.rs`) covering header wait *and*
   body reads. `RetryPlan::default()` allows `max_retries=5` (6 attempts)
   with 0.5+1+2+4+8 s backoff. Worst silence before terminal:
   **6×120 s + ~15.5 s ≈ 735 s ≈ 12 min 15 s**.
2. `send_with_retry` did not race `send().await` with the
   `CancellationToken` (only `sleep_or_cancel` between attempts). Cancel
   during a hung `send()` waited up to 120 s (R0 repro: 117.98 s) and
   `runtime.busy` stayed `true`.
3. `ServerEvent` had no attempt/retry/heartbeat; SSE emitted only
   keepalive comments `:` every ~15 s. Between `tool_result` and
   `assistant_message` the UI received zero `data:` events.
4. `maybe_compact(...).await.map_err(...)?` and the `Err(error)` arm of
   `policy.check` returned from `run_turn_impl` **without**
   `end_with_attempt`, i.e. an SSE `error` with no journal terminal.
5. No restart reconciliation: a journal cut mid-turn stayed without a
   terminal record forever.
6. The total timeout after headers aborted long streams as `Transport`
   without an explicit `error` event/retry, asymmetrically to pre-header
   retries.

This was not a "lost reply": it was the designed silent retry loop. The
observed server was closed before the 6 attempts were exhausted, so no
terminal record was ever written.

## 2. Fix

### 2.1. LLM layer (`crates/llm`, `llm-deepseek`, `llm-openai`)

* `crates/llm/src/attempt.rs`: `AttemptEvent` (`Attempt`, `Retry`,
  `RetryStarted`, `Streaming`, `Failed`) and `AttemptCallback` carried
  locally on `Request::progress` (`#[serde(skip)]`, never on the wire;
  `Request` equality ignores it). Events carry a classified `RetryCode`, a
  short body/secret-free text, `delay`, raw `retry_after` (before clamp) and
  `deadline_ms`.
* `DEFAULT_ATTEMPT_TIMEOUT = 20 s` waits for **response headers** of one
  attempt; `DEFAULT_STREAM_IDLE_TIMEOUT = 30 s` is the maximum pause
  **between chunks** after headers (reset by every chunk). Both can be
  overridden through `DSHR_LLM_ATTEMPT_TIMEOUT_MS` /
  `DSHR_LLM_STREAM_IDLE_TIMEOUT_MS` (stands/tests) or
  `DeepSeekProvider::with_timeouts` / `OpenAiProvider::with_timeouts`.
  The values keep the complete worst case (below) ≤180 s including the idle
  tail of the last attempt.
* The reqwest client no longer has a total timeout; it keeps
  `connect_timeout(10 s)`. The two bounded waits are applied per phase
  (`tokio::time::timeout` around `send()` and around `bytes.next()`).
* `send_with_retry`: `tokio::select!` with `cancel.cancelled()` around
  `send()`, around reading the error body and inside `sleep_or_cancel`;
  attempt timeout is classified as `RetryCode::Timeout`. Exhaustion returns
  `Transport("timeout: no response headers within …")` /
  `Http { status, body }`.
* `RetryPlan::worst_case_budget(attempt_timeout)` — header-wait upper bound:
  `(max_retries+1) × attempt_timeout + Σ min(initial×2^(i-1), max) × (1+jitter)`.
  `RetryPlan::worst_case_terminal_budget(attempt_timeout, idle_timeout)` —
  the complete bound to terminal error: header budget + the idle tail of the
  last attempt (stream errors are terminal, not retried).
  Default: `6×20 + 15.5×1.1 + 30 = 167.05 s ≤ 180 s`; `max_retries=0` →
  `20+30 = 50 s ≤ 125 s`; `always` → `None` (∞). Models → Retry policy
  displays this number (ceil, `data-retry-budget`, en/ru) and it grows when
  `max_retries` is raised.
* After headers: an idle timeout yields
  `Transport("timeout: model stream was idle for more than … ms")`; a stream
  whose chunks keep arriving faster than the idle timeout is never cut even
  if it lasts longer than 120 s.
* `Request` gained the `progress` field; `crates/server/src/host_llm.rs` and
  `crates/agent/src/title.rs` use `..Request::default()`. The JSON wire
  shape is unchanged (`serde(skip)`).

### 2.2. Agent (`crates/agent`)

* `stream_with_progress`: `Request::progress` callback → unbounded channel →
  `AgentObserver::on_attempt` (new defaulted trait method). The queue is
  drained (`try_recv`) when the future completes so `Failed`/`Retry` events
  emitted in the same poll are not lost.
* `maybe_compact` error: `warn` + `end_with_attempt(Error)` (or `Cancelled`
  when the token is cancelled) — the journal always gets `assistant_attempt`
  + `turn_end`, then `AgentError::Llm` is returned.
* `policy.check` `Err(other)`: `append_batch(step_events)` first, then
  `end_with_attempt`, then return the error.
* `BudgetExceeded` with no assistant message closes with
  `end_with_attempt("token budget exhausted")`.
* The final-prose request (after a tool-only step with empty text) now has an
  `Err(LlmError::Cancelled)` arm → `end_turn(Cancelled)` +
  `AgentError::Cancelled` (it used to be classified as `Error`/SSE `error`).
  Before writing `Completed` (both final prose and the ordinary completion)
  `cancel.is_cancelled()` is re-checked: a cancel that lands after the last
  chunk commits `Cancelled`, not `Completed` (TurnDelivery `CancelMonotonic`).
* `end_with_attempt` logs `session_id`, `turn`, `reason`, the first 400
  characters of the error (no secrets).
* `title.rs`/`host_llm.rs`: `Request` literals updated with
  `..Request::default()`.

### 2.3. Server (`crates/server`)

* `ServerEvent` + `AttemptStatus` (shared attempt/max/deadline/phase
  snapshot) in `turn_runtime.rs`:
  * `attempt { attempt, max_attempts, deadline_ms }`;
  * `retry { retry_id, retry, max_retries, mode, delay_ms, retry_after_ms,
    failure_code, failure_message, deadline_ms }`;
  * `retry_started { retry_id, retry }`;
  * `heartbeat { attempt, max_attempts, deadline_ms, phase, elapsed_ms }`.
  `BroadcastObserver::on_attempt` updates the snapshot and sends the events;
  a new retry-group id is created for every `attempt==1` (the first retry,
  `retry==1`, starts the group in official `ui-chat`).
* Structured logs (target `dshr::turn`, no response bodies/secrets):
  `BroadcastObserver::on_attempt` logs `session_id`, `event`, `attempt`/
  `max_attempts`/`retry`/`max_retries`/`mode`, `code`, `delay_ms`,
  `retry_after_ms`, `idle_timeout_ms` (events `attempt`, `retry`,
  `retry_started`, `streaming`, `failed`); after the terminal `start_turn`
  logs `event="terminal"`, `outcome=done|cancelled|error`, `steps`/
  `tool_calls`/`code`/`message_key` (for errors only the stable code/key —
  the localized text with provider detail is not logged). `failure_message`
  never reaches the log. The format is pinned by
  `turn_runtime::log_tests::attempt_progress_logs_carry_session_attempt_code_and_no_failure_text`.
* `start_turn` (spawn): `tokio::select!` around
  `agent.run_turn_with_content` plus a 1 s interval sending `heartbeat` (the
  first tick is immediate, right after the turn is accepted). After the
  terminal — as before: `Done`/`Cancelled`/`Error`, then `busy=false`,
  `cancel=None`, `start_next_queued`, `publish_session`.
* `sessions_api::get_session` gained `turn_results`: one `{turn, reason}` per
  journal `turn_end` (`completed`/`aborted`/`interrupted`/
  `error {message, code}`); the message is the last `assistant_attempt`
  error of that turn. This lets `ui-chat` render official `turn/end` error /
  cancel / interrupted nodes after a reload.
* `reconcile.rs`: at `AppState::new` (process start, before the first
  request) every journal whose last `turn_start` has no `turn_end` gets
  `assistant_attempt("interrupted: …")` + `turn_end(Error)`. `summary.failed`
  becomes `true`, `turn_results` reports `interrupted`, and a resend starts a
  fresh turn. Idempotent; the only writer is startup.

### 2.4. UI (`crates/server/assets/next/`)

* `next.js`: SSE `attempt`/`retry`/`retry_started`/`heartbeat` → live
  transcript events `llm/retry` and `llm/retry-started` (official `ui-chat`
  shape: `retryId, retry, mode, maxRetries, delayMs, failure{message,code},
  turn, step`) → official `message.retry.scheduled/active/status` rows.
* A small `#next-live-status` pill above the composer:
  `Waiting for model response · attempt N/M · …s` / `Waiting to retry model
  request (retry/max) · …s · failure` / `Receiving model response`, with a
  countdown from `deadline_ms` (250 ms updates). Hidden on terminal.
* `buildTranscriptWindow`: applies `payload.turn_results` to `turn/end`
  (aligned from the end, because a compaction summary may add a synthetic
  user turn): `completed` → `completed`, `aborted` →
  `{kind:"aborted", reason:{kind:"user"}}`, `interrupted` →
  `{kind:"interrupted"}` (official `message.failure.interrupted` in 8
  languages), `error` → `{kind:"error", error:{message, code}}`.
* `settings-panels.js`: Models → Retry policy shows "Estimated wait budget"
  from the draft (20 s/attempt + worst-case jitter backoff + a 30 s idle
  tail); `always` → no fixed budget.

### 2.5. e2e script (`scripts/web-e2e.py`)

`run_turn_delivery_e2e`: own temp home + Python Anthropic-Messages stub
(`stall` / `stream_stall` / `ok`) + real `DeepSeekProvider` (short budgets:
`DSHR_LLM_ATTEMPT_TIMEOUT_MS=800`, `DSHR_LLM_STREAM_IDLE_TIMEOUT_MS=300`,
retry 2 / 1.5 s / 2 s from `models.yaml`). 23 checks (see §5).

## 3. TurnDelivery protocol (input for the TLA model, I4/t5)

Before-fix counterexamples: `CompactionFail` without `end_with_attempt`;
`CancelRequested` during `ModelWait` not releasing the turn before
`AttemptTimeout`; "6 attempts × 120 s" does not break safety but violates the
timed I3-02 criterion (TLA does not model seconds — those are timed tests).
Below is what holds AFTER the fix and what TLC can check.

**Turn states:** `idle → model_wait → streaming → (awaiting_question |
tool_pending) → model_wait … → terminal_done / terminal_error /
terminal_cancelled`. `busy` = `state != idle`; one session has at most one
active turn.

**Persisted journal (source of truth):**
* `UserSend(p)`: atomically `turn_start` + `user_message`; `busy'=true`.
* Attempts/retries are **not** journaled (live-only events; `SessionEvent`
  was not extended). The journal contains: `assistant_message`,
  `tool_result`, `assistant_attempt`, `compaction`, `turn_end`.
* `Finish`: `assistant_message` (when there is text/blocks) +
  `turn_end(Completed)`.
* `AttemptFail` (attempts exhausted / non-retryable / stream error /
  compaction error / policy error): `assistant_attempt(error)` +
  `turn_end(Error)`. If the step already wrote an `assistant_message`, the
  error branches still write the attempt via `end_with_attempt`.
* `CancelCommit`: synthetic `tool_result` for every open `tool_use` ("turn
  cancelled before a tool result", is_error=true) + `turn_end(Cancelled)`.
* `MaxSteps`: `turn_end(MaxSteps)`.
* **TerminalRecorded:** terminal ⇒ exactly one `turn_end`;
  `terminal_done ⇒ turn_end(Completed)`; `terminal_cancelled ⇒
  turn_end(Cancelled)`; `terminal_error ⇒ turn_end(Error) ∧
  (assistant_attempt ∨ assistant_message)`. No terminal without `turn_end`.
* **NoLostResponse:** `turn_start` in the journal ⇒ eventually (under
  provider/user fairness) `turn_end`. The `CompactionFail` branch now goes
  through `end_with_attempt`.

**Retry/timeout (timed, not in TLA):**
* `Attempt(a)`, `a=1..N`; `N = max_retries+1` in `normal`, `∞` in `always`.
* After an attempt error: `AttemptRetry(r)` (r=1..max_retries, live `Retry`
  with delay/failure) → backoff → `RetryStarted` → `Attempt(r+1)`.
* The first attempt and every retry are visible immediately (`attempt` at
  ~0 s, heartbeat 1 s); transitions are events. `Failed` only when no
  attempts remain; then `AttemptFail` in the journal.
* `AttemptTimeout` (20 s headers) is the same retry path; after the last
  attempt it is terminal error. Full default budget
  `6×20 + 17.05 backoff + 30 s idle = 167.05 s ≤ 180 s`.
* `CancelRequested` from any state (send/backoff/stream/tool/approval/
  question) **immediately** leads to `CancelCommit`: the adapter selects on
  cancel around `send()`, `sleep_or_cancel`, and stream reads; approval and
  question slots are cleared (`deny_pending_approvals`,
  `clear_pending_questions`). ≤1 s (CI ≤2 s).
* **CancelMonotonic:** after `cancelRequested` no new `tool_use`/attempt may
  start and `Completed` may not be committed: `cancel.is_cancelled()` is
  checked before both the final-prose commit and the ordinary `Completed`
  commit; only the cancel commit is allowed. `Err(LlmError::Cancelled)` in
  the final-prose request also goes to `CancelCommit`, not `AttemptFail`.
* Stream idle 30 s → terminal error (same `AttemptFail`); partial text was
  already sent live (`text`), then `error` arrives.

**Heartbeat (live-only):** while a turn is active, every 1 s a `heartbeat`
with `attempt/max/deadline/phase/elapsed`. A missing heartbeat during an
active turn violates the liveness observation (TLA can model `NoSilentWait`:
in `model_wait`/`retry_wait` either an attempt stage or a heartbeat is
mandatory).

**Queue (persisted queue.json):**
* `QueueAdd`: event `Queue{queued}`; the file is rewritten whole.
* After terminal: `busy=false`, `cancel=None` (order: `turn_end` is written
  first, then `busy=false`), then `DrainNext`: pop the first entry (FIFO),
  `TurnStarted{prompt}`, self-POST `/turns` with `x-dshr-queued: 1`.
  The `draining` CAS prevents a double drain; a failed self-POST puts the
  entry back at the head (no loss, no duplicates).
* `cancel A` does not touch queue.json; B starts exactly once after A's
  terminal.

**Question/approval:** `pendingQuestion`/`pendingApproval` are cleared on
`CancelCommit` (http slots removed, oneshots dropped); terminal ⇒ pending =
∅. Question timeout 300 s; approval timeout 600 s (deny).

**Restart (reconciliation):** at process start every journal with an open
`turn_start` gets `assistant_attempt("interrupted: …")` + `turn_end(Error)`.
Idempotent; a new turn after the restart is a separate `turn_start` (no
second active turn). `summary.failed=true`,
`turn_results[last].reason="interrupted"` → UI
`message.failure.interrupted`.

**Model limits:** real seconds are not expressible; 180 s/1 s/120 s/idle are
covered by timed tests (terminal budget unit test, mock stand §4.5, e2e §5).
Retry events are live-only and are not restored after a reload (the journal
does not store them). The streaming phase has no dedicated event — the
heartbeat carries `phase="streaming"` within ≤1 s.

## 4. I3-01…I3-10 — verification map

| ID | Implementation | Evidence |
|---|---|---|
| I3-01 | 1 s heartbeat + attempt/retry SSE + status pill + official retry UI | `tests/turn_delivery.rs` (retry/heartbeat ≤2 s), e2e `I3-01` (first progress, pill) |
| I3-02 | 20 s/attempt + 30 s idle tail + terminal budget formula + UI budget | `retry::tests::default_request_budget_fits_the_i3_limit`, adapter `a_hung_provider_is_bounded…`, `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget`, e2e `I3-02` (terminal ≤10 s scaled) |
| I3-03 | `select!` on cancel in send/backoff/stream; queue drain | adapter `cancel_interrupts_an_inflight_send_immediately`, `cancel_during_backoff_returns_promptly`; server test cancel ≤1 s; e2e `I3-03` |
| I3-04 | `end_with_attempt` on all error paths; `turn_results`; UI error node | agent `compaction_failure_closes…`, `request_progress…`; server test error journal; e2e `I3-04` |
| I3-05 | retry events + `llm/retry(-started)` + official strings; Retry-After | adapter `retry_after_is_honored_and_reported`; e2e `I3-05` (fields + UI text) |
| I3-06 | idle timeout per chunk, total timeout removed; explicit error | adapter `a_stalled_stream_fails_with_an_explicit_timeout`, `a_long_stream_is_not_cut_while_chunks_keep_arriving`; e2e `I3-06` |
| I3-07 | persisted queue + `start_next_queued` after terminal; draining CAS | existing `a_drain_starts_the_queued_turn…`; e2e `I3-07` (queue while busy, B once, FIFO, queue.json empty) |
| I3-08 | `busy=false`, `cancel=None` after every terminal; next `/turns` 200 | server tests (after error / after cancel), e2e `I3-04/I3-08`, `I3-03/I3-08` |
| I3-10 | startup reconciliation + `interrupted` reason + localized UI | `reconcile::tests`; e2e `I3-10` (kill mid-turn, restart, journal/summary/turn_results, resend) |
| I3-09 | ≥50 tool_result session shape goes through the same heartbeat/terminal path | agent `a_tool_result_is_followed_by_visible_attempt_progress_before_a_stalled_error`; e2e stall scenario measures post-accept progress/terminal; R0 session record compared |

## 5. Changed files

* `crates/llm/src/{attempt.rs (new), lib.rs, error.rs, retry.rs, types.rs}`
* `crates/llm-deepseek/src/lib.rs`, `crates/llm-openai/src/lib.rs`
* `crates/agent/src/{lib.rs, title.rs, tests.rs}`
* `crates/server/src/{turn_runtime.rs, turn_api.rs, sessions_api.rs, lib.rs, host_llm.rs, reconcile.rs (new)}`
* `crates/server/assets/next/{next.js, settings-panels.js}`
* `crates/server/tests/turn_delivery.rs` (new)
* `scripts/web-e2e.py`
* `docs/plans/2026-12-22-latency-fix{,.en}.md`

## 6. Verification

```
cargo test -p dshr-agent -p dshr-server -p dshr-llm-deepseek
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
```

Also: `cargo test -p dshr-llm -p dshr-llm-openai`, `cargo build --bin dshr`.

## 7. Explicit limits

* Retry/attempt events are live-only; after a reload the transcript has no
  retry rows (the `SessionEvent` journal was not extended).
* `DSHR_LLM_*` timeouts are environment knobs, not a Settings row; the UI
  shows the computed budget from `max_retries`/backoff but does not edit the
  20 s/attempt and 30 s idle themselves.
* `always` retry mode is unbounded by design.
* The default 167 s budget is still long for an interactive wait, but it is
  the upper bound for a fully hung provider; a live provider answers as
  before, while the state is visible every second and on every retry.

## 8. Repair round 2 (t18, findings RV3-F1…F3)

* **RV3-F1 (cancel in final prose / at the commit fence).** The final-prose
  request got an `Err(LlmError::Cancelled)` arm →
  `end_turn(Cancelled)` + `AgentError::Cancelled`; before writing
  `Completed` (final prose and ordinary completion)
  `cancel.is_cancelled()` → `turn_end(Cancelled)`. Tests:
  `cancel_during_the_final_prose_request_commits_cancelled`,
  `a_cancel_before_the_completed_commit_records_cancelled_not_completed`
  (crates/agent), the server
  `final_prose_cancel_emits_cancelled_and_turn_end_cancelled`
  (crates/server/tests/turn_delivery.rs: SSE `cancelled` + journal
  `turn_end(cancelled)`).
* **RV3-F2 (attempt/retry/terminal logs).** The server `BroadcastObserver`
  now carries `session_id` and logs `attempt`/`retry`/`retry_started`/
  `streaming`/`failed` with session_id, attempt/max, code, `delay_ms`,
  `retry_after_ms`, and no `failure_message`; `start_turn` logs the terminal
  (`outcome`, `code`/`message_key`). A unit test captures the
  `tracing_subscriber` output and asserts the format and the absence of the
  failure text. The stale claim about a `tracing::warn!` in the adapter was
  removed from §2.1.
* **RV3-F3 (idle tail in the budget).** `DEFAULT_ATTEMPT_TIMEOUT = 20 s`,
  `DEFAULT_STREAM_IDLE_TIMEOUT = 30 s`; added
  `RetryPlan::worst_case_terminal_budget(attempt_timeout, idle_timeout)` =
  header budget + idle tail. Default 167.05 s ≤ 180 s; the UI formula and
  copy now say 20 s/attempt + 30 s idle. Scaled test
  `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget`
  (llm-deepseek): attempt 1 hangs on headers, attempt 2 gets headers and
  stays silent to the idle timeout — the time to terminal error fits
  `worst_case_terminal_budget`.
