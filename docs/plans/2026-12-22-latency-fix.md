Русский | [English](2026-12-22-latency-fix.en.md)

# I3 — задержки и пропуски ответа: причина, фикс, протокол TurnDelivery (t4)

Русский | [English](2026-12-22-latency-fix.en.md)

Статус: реализация завершена, все проверки зелёные (см. §6).

## 1. Наблюдаемый факт и root cause

Сессия `ses_01a294a7-4673-7386-8591-9fcb0849c7fe` (`~/.dshr/sessions/.../session.v1.jsonl`)
заканчивалась на `tool_result` seq 92 (11:44:34Z): ни `assistant_attempt`, ни
`assistant_message`, ни `turn_end`; `summary.failed=false`, `last_seq=92`. В
`desktop.log` в это же время — несколько 502.

Причина подтверждена кодом и воспроизведением (стенд §4.3 R0):

1. `DeepSeekProvider::new` создавал `reqwest::Client` с **total timeout 120 s**
   (`crates/llm-deepseek/src/lib.rs`), который считал и ожидание заголовков,
   и всё чтение тела. `RetryPlan::default()` — `max_retries=5` (6 попыток) с
   backoff 0.5+1+2+4+8 s. Худшее молчание до terminal: **6×120 s + ~15.5 s ≈
   735 s ≈ 12 мин 15 с**.
2. `send_with_retry` не гонял `send().await` с `CancellationToken` — только
   `sleep_or_cancel` между попытками. Cancel во время зависшего `send()`
   ждал до 120 s (в R0-репро — 117.98 s), `runtime.busy` оставался `true`.
3. В `ServerEvent` не было attempt/retry/heartbeat; SSE-поток отдавал только
   keepalive-комментарии `:` каждые ~15 s. После `tool_result` и до
   `assistant_message` UI не получал ни одного `data:`-события.
4. `maybe_compact(...).await.map_err(...)?` и `Err(error)` из
   `policy.check` выходили из `run_turn_impl` **без** `end_with_attempt`,
   т.е. без `assistant_attempt`/`turn_end` при SSE `error`.
5. Не было reconciliation после рестарта: журнал, оборванный на середине
   turn'а, навсегда оставался без terminal-записи.
6. Total timeout после заголовков обрывал длинный стрим как `Transport` без
   явного `error`-события/повтора, асимметрично retry до заголовков.

Это не «пропавший ответ», а штатный (по коду) тихий retry-loop: сервер был
закрыт раньше исчерпания 6 попыток, поэтому terminal так и не появился.

## 2. Исправление

### 2.1. LLM-слой (`crates/llm`, `llm-deepseek`, `llm-openai`)

* `crates/llm/src/attempt.rs`: `AttemptEvent`
  (`Attempt`, `Retry`, `RetryStarted`, `Streaming`, `Failed`) и
  `AttemptCallback` — локальный колбэк на `Request::progress`
  (`#[serde(skip)]`, в провод не уходит, равенство `Request` его игнорирует).
  События несут только классифицированный код (`RetryCode`), короткий текст
  без тел ответа/секретов, `delay`, `retry_after` (сырой, до clamp) и
  `deadline_ms`.
* `DEFAULT_ATTEMPT_TIMEOUT = 20 s` — ожидание **заголовков** одной попытки;
  `DEFAULT_STREAM_IDLE_TIMEOUT = 30 s` — максимальная пауза **между
  чанками** после заголовков (сбрасывается каждым чанком). Оба
  переопределяются `DSHR_LLM_ATTEMPT_TIMEOUT_MS` /
  `DSHR_LLM_STREAM_IDLE_TIMEOUT_MS` (стенды/тесты), а также
  `DeepSeekProvider::with_timeouts` / `OpenAiProvider::with_timeouts`.
  Значения подобраны так, чтобы полный худший случай (§ниже) оставался
  ≤180 s с учётом idle-хвоста последней попытки.
* `reqwest::Client` больше не имеет total timeout; есть только
  `connect_timeout(10 s)`; два ограниченных ожидания применяются по смыслу
  (`tokio::time::timeout` вокруг `send()` и вокруг `bytes.next()`).
* `send_with_retry`: `tokio::select!` с `cancel.cancelled()` вокруг
  `send()`, вокруг чтения тела ошибки и в `sleep_or_cancel`;
  attempt timeout классифицируется как `RetryCode::Timeout`. После
  исчерпания возвращает `Transport("timeout: no response headers within …")` /
  `Http { status, body }`.
* `RetryPlan::worst_case_budget(attempt_timeout)` — верхняя оценка ожидания
  только заголовков:
  `(max_retries+1) × attempt_timeout + Σ min(initial×2^(i-1), max) × (1+jitter)`.
  `RetryPlan::worst_case_terminal_budget(attempt_timeout, idle_timeout)` —
  полная верхняя граница до terminal error: header-бюджет + idle-хвост
  последней попытки (stream-ошибка терминальна, не ретраится).
  Default: `6×20 + 15.5×1.1 + 30 = 167.05 s ≤ 180 s`; `max_retries=0` →
  `20+30 = 50 s ≤ 125 s`; `always` → `None` (∞). Это же число (с ceil)
  показывает Models → Retry policy (`data-retry-budget`, en/ru) и оно растёт
  при увеличении `max_retries`.
* После заголовков: idle timeout → `Transport("timeout: model stream was idle
  for more than … ms")`; стрим, где чанки идут чаще idle-таймаута, не
  обрывается даже если длится дольше 120 s.
* `Request` получил поле `progress`; `crates/server/src/host_llm.rs`,
  `crates/agent/src/title.rs` обновлены с `..Request::default()`. Форму
  проводного JSON это не меняет (`serde(skip)`).

### 2.2. Агент (`crates/agent`)

* `stream_with_progress`: колбэк из `Request::progress` → неограниченный
  канал → `AgentObserver::on_attempt` (новый метод с дефолтом). После
  завершения future очередь событий дочищается (`try_recv`), чтобы
  `Failed`/`Retry`, отправленные в том же poll, не терялись.
* `maybe_compact` ошибка: `warn` + `end_with_attempt(Error)` (или
  `Cancelled` при отменённом токене) — журнал всегда получает
  `assistant_attempt` + `turn_end`, затем возвращается `AgentError::Llm`.
* `policy.check` `Err(other)`: сначала `append_batch(step_events)`, затем
  `end_with_attempt`, затем возврат ошибки.
* `BudgetExceeded` без assistant-сообщения закрывается
  `end_with_attempt("token budget exhausted")`.
* Финальный prose-запрос (после tool-only шага с пустым текстом) получил
  `Err(LlmError::Cancelled)` → `end_turn(Cancelled)` + `AgentError::Cancelled`
  (раньше классифицировался как `Error`/SSE `error`). Перед записью
  `Completed` (и финального prose, и обычного завершения) стоит повторная
  проверка `cancel.is_cancelled()`: отмена, пришедшая после последнего чанка,
  коммитит `Cancelled`, а не `Completed` (TurnDelivery `CancelMonotonic`).
* `end_with_attempt` логирует `session_id`, `turn`, `reason`, первые 400
  символов ошибки (без секретов).
* `title.rs`/`host_llm.rs`: сборка `Request` с `..Request::default()`.

### 2.3. Сервер (`crates/server`)

* `ServerEvent` + `AttemptStatus` (общий снимок attempt/max/deadline/phase)
  в `turn_runtime.rs`:
  * `attempt { attempt, max_attempts, deadline_ms }`;
  * `retry { retry_id, retry, max_retries, mode, delay_ms, retry_after_ms,
    failure_code, failure_message, deadline_ms }`;
  * `retry_started { retry_id, retry }`;
  * `heartbeat { attempt, max_attempts, deadline_ms, phase, elapsed_ms }`.
  `BroadcastObserver::on_attempt` обновляет снимок и шлёт события; id группы
  ретраев новый на каждый `attempt==1` (первый retry — `retry==1` —
  открывает группу в официальном `ui-chat`).
* Структурные логи (target `dshr::turn`, без тел ответов/секретов):
  `BroadcastObserver::on_attempt` пишет `session_id`, `event`, `attempt`/
  `max_attempts`/`retry`/`max_retries`/`mode`, `code`, `delay_ms`,
  `retry_after_ms`, `idle_timeout_ms` (события `attempt`, `retry`,
  `retry_started`, `streaming`, `failed`); `start_turn` после terminal
  пишет `event="terminal"`, `outcome=done|cancelled|error`, `steps`/
  `tool_calls`/`code`/`message_key` (для error — только стабильные code и
  key, локализованный текст с деталями провайдера не логируется). Текст
  `failure_message` в лог не попадает. Формат закреплён unit-тестом
  `turn_runtime::log_tests::attempt_progress_logs_carry_session_attempt_code_and_no_failure_text`.
* `start_turn` (spawn): `tokio::select!` вокруг
  `agent.run_turn_with_content` + интервал 1 s шлёт `heartbeat` (первый тик
  immediate, т.е. сразу после принятия turn). После terminal — как раньше:
  `Done`/`Cancelled`/`Error`, затем `busy=false`, `cancel=None`,
  `start_next_queued`, `publish_session`.
* `sessions_api::get_session` получил `turn_results`: по одному
  `{turn, reason}` на журнальный `turn_end`
  (`completed`/`aborted`/`interrupted`/`error {message, code}`); сообщение
  берётся из последнего `assistant_attempt` этого turn'а. Это даёт
  `ui-chat` официальные `turn/end`-узлы ошибок/отмены/прерывания после
  reload.
* `reconcile.rs`: при `AppState::new` (старт процесса, до первого запроса)
  каждый журнал, где последний `turn_start` не закрыт `turn_end`, получает
  `assistant_attempt("interrupted: …")` + `turn_end(Error)`. `summary.failed`
  становится `true`, `turn_results` → `interrupted`, повторная отправка
  начинает новый turn. Идемпотентно; единственный писатель — старт.

### 2.4. UI (`crates/server/assets/next/`)

* `next.js`: SSE `attempt`/`retry`/`retry_started`/`heartbeat` → live-transcript
  события `llm/retry` и `llm/retry-started` (форма как у официального
  `ui-chat`: `retryId, retry, mode, maxRetries, delayMs, failure{message,code},
  turn, step`) → официальные строки `message.retry.scheduled/active/status`.
* Небольшая светящаяся полоска `#next-live-status` над композером:
  `Waiting for model response · attempt N/M · …s` / `Waiting to retry model
  request (retry/max) · …s · failure` / `Receiving model response`,
  countdown по `deadline_ms` (обновление 250 ms). Скрывается на terminal.
* `buildTranscriptWindow`: применяет `payload.turn_results` к
  `turn/end` (с выравниванием с конца, т.к. compaction-сводка может
  добавлять синтетический user-turn): `completed` → `completed`,
  `aborted` → `{kind:"aborted", reason:{kind:"user"}}`, `interrupted` →
  `{kind:"interrupted"}` (официальный `message.failure.interrupted` на 8
  языках), `error` → `{kind:"error", error:{message, code}}`.
* `settings-panels.js`: Models → Retry policy показывает
  «Estimated wait budget …» по draft (20 s/attempt + backoff, jitter в
  худшую сторону + 30 s idle-хвост), `always` → без фиксированного бюджета.

### 2.5. Скрипт e2e (`scripts/web-e2e.py`)

`run_turn_delivery_e2e`: собственный temp home + Python
Anthropic-Messages stub (`stall` / `stream_stall` / `ok`) + реальный
`DeepSeekProvider` (короткие бюджеты: `DSHR_LLM_ATTEMPT_TIMEOUT_MS=800`,
`DSHR_LLM_STREAM_IDLE_TIMEOUT_MS=300`, retry 2 / 1.5 s / 2 s из
`models.yaml`). 23 проверки: см. §5.

## 3. Протокол TurnDelivery (вход для TLA-модели I4/t5)

Модель «прежде/после»: до фикса контрпримеры — `CompactionFail` без
`end_with_attempt`, `CancelRequested` во время `ModelWait` не освобождает
turn до `AttemptTimeout`, «6 попыток ×120 s» не влияет на safety, но
нарушает timed-критерий I3-02 (TLA время не моделирует — это timed-тесты).
Ниже — что верно ПОСЛЕ фикса и что МОЖНО проверять TLC.

**Состояния turn'а:** `idle → model_wait → streaming → (awaiting_question |
tool_pending) → model_wait … → terminal_done / terminal_error /
terminal_cancelled`. `busy` = `state != idle`; одна сессия — один активный
turn.

**Persisted journal (источник истины):**
* `UserSend(p)`: атомарно `turn_start` + `user_message`; `busy'=true`.
* Попытки/ретраи в журнал **не пишутся** (live-only события; `SessionEvent`
  не расширялся). Журнал видит только: `assistant_message`, `tool_result`,
  `assistant_attempt`, `compaction`, `turn_end`.
* `Finish`: `assistant_message` (если есть текст/блоки) + `turn_end(Completed)`.
* `AttemptFail` (исчерпаны попытки / non-retryable / ошибка стрима /
  ошибка compaction / policy error): `assistant_attempt(error)` +
  `turn_end(Error)`. Если в шаге уже было `assistant_message`, attempt
  всё равно пишется в error-ветках, которые им пользуются
  (`end_with_attempt`).
* `CancelCommit`: синтетические `tool_result` для всех открытых
  `tool_use` («turn cancelled before a tool result», is_error=true) +
  `turn_end(Cancelled)`.
* `MaxSteps`: `turn_end(MaxSteps)`.
* **Инвариант TerminalRecorded:** terminal ⇒ `turn_end` ровно один;
  `terminal_done ⇒ turn_end(Completed)`; `terminal_cancelled ⇒
  turn_end(Cancelled)`; `terminal_error ⇒ turn_end(Error) ∧
  (assistant_attempt ∨ assistant_message)`. Нет terminal без `turn_end`.
* **NoLostResponse:** `turn_start` в журнале ⇒ в конце концов (при
  fairness провайдера/пользователя) есть `turn_end`. Ветка
  `CompactionFail` теперь идёт через `end_with_attempt`.

**Retry/timeout (timed, не в TLA):**
* `Attempt(a)`, `a=1..N`; `N = max_retries+1` в `normal`, `∞` в `always`.
* После ошибки попытки: `AttemptRetry(r)` (r=1..max_retries, live `Retry`
  c delay/failure) → backoff → `RetryStarted` → `Attempt(r+1)`.
* Первая попытка/каждый retry видны немедленно (`attempt` ≤~0 с, heartbeat
  1 s); переходы — событиями. `Failed` — только когда попыток больше нет;
  далее `AttemptFail` в журнале.
* `AttemptTimeout` (20 s заголовков) — это тот же retry-путь; после
  последней попытки — terminal error. Полный default budget
  `6×20 + backoff 17.05 + 30 s idle = 167.05 s ≤ 180 s`.
* `CancelRequested` из любого состояния (send/backoff/stream/tool/approval/
  question) **немедленно** ведёт к `CancelCommit`: адаптерselect'ит cancel
  вокруг `send()`, спит `sleep_or_cancel`, читает стрим через `select!`;
  approval/question очищаются (`deny_pending_approvals`,
  `clear_pending_questions`). ≤1 s (CI ≤2 s).
* **CancelMonotonic:** после `cancelRequested` нельзя начинать новый
  `tool_use`/attempt и нельзя коммитить `Completed`: проверка
  `cancel.is_cancelled()` стоит и перед финальным prose-коммитом, и перед
  обычным `Completed`-коммитом; возможен только commit отмены.
  `Err(LlmError::Cancelled)` в финальном prose-запросе тоже ведёт в
  `CancelCommit`, а не в `AttemptFail`.
* Stream idle 30 s → terminal error (тот же `AttemptFail`); частичный
  текст уже отправлен live (`text`), затем приходит `error`.

**Heartbeat (live-only):** пока turn активен, каждые 1 s `heartbeat` с
`attempt/max/deadline/phase/elapsed`. Отсутствие heartbeat при активном
turn'е — нарушение liveness-наблюдения (в TLA можно как
`NoSilentWait`: в `model_wait`/`retry_wait` обязательна либо attempt-стадия,
либо heartbeat).

**Очередь (persisted queue.json):**
* `QueueAdd`: событие `Queue{queued}`; файл перезаписывается целиком.
* После terminal: `busy=false`, `cancel=None` (порядок: сначала `turn_end`
  записан, потом `busy=false`), затем `DrainNext`: pop первого (FIFO),
  `TurnStarted{prompt}`, self-POST `/turns` с `x-dshr-queued: 1`.
  `draining` CAS не даёт двойного drain; ошибка self-POST возвращает
  элемент в голову очереди (без дублей/потерь).
* `cancel A` не трогает queue.json; B стартует после terminal A ровно один раз.

**Вопрос/approval:** `pendingQuestion`/`pendingApproval` очищаются при
`CancelCommit` (`http`-слоты удаляются, oneshot дропаются); terminal ⇒
pending = ∅. Таймаут вопроса 300 s; approval-таймаут 600 s (deny).

**Рестарт (reconciliation):** при старте процесса для каждого журнала с
открытым `turn_start` дописываются `assistant_attempt("interrupted: …")` +
`turn_end(Error)`. Идемпотентно; новый turn после рестарта — отдельный
`turn_start` (второго активного нет). `summary.failed=true`,
`turn_results[last].reason="interrupted"` → UI `message.failure.interrupted`.

**Ограничения модели:** реальные секунды не выражаются; 180 s/1 s/
120 s/idle проверяются timed-тестами (unit на `worst_case_terminal_budget`,
mock-стенд §4.5, e2e §5). Retry-события live-only и не восстанавливаются
после reload (журнал их не хранит). `Streaming`-фаза не имеет отдельного
события — heartbeat несёт `phase="streaming"` в течение ≤1 s.

## 4. I3-01…I3-10 — где проверено

| ID | Реализация | Доказательство |
|---|---|---|
| I3-01 | heartbeat 1 s + attempt/retry SSE + status pill + official retry UI | `tests/turn_delivery.rs` (retry/heartbeat ≤2 s), e2e `I3-01` (first progress, pill) |
| I3-02 | 20 s/attempt + 30 s idle tail + terminal budget formula + UI budget | `retry::tests::default_request_budget_fits_the_i3_limit`, adapter `a_hung_provider_is_bounded…`, `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget`, e2e `I3-02` (terminal ≤10 s scaled) |
| I3-03 | `select!` on cancel in send/backoff/stream; queue drain | adapter `cancel_interrupts_an_inflight_send_immediately`, `cancel_during_backoff_returns_promptly`; server test cancel ≤1 s; e2e `I3-03` |
| I3-04 | `end_with_attempt` on all error paths; `turn_results`; UI error node | agent `compaction_failure_closes…`, `request_progress…`; server test error journal; e2e `I3-04` |
| I3-05 | retry events + `llm/retry(-started)` + official strings; Retry-After | adapter `retry_after_is_honored_and_reported`; e2e `I3-05` (fields + UI text) |
| I3-06 | idle timeout per chunk, total timeout removed; explicit error | adapter `a_stalled_stream_fails_with_an_explicit_timeout`, `a_long_stream_is_not_cut_while_chunks_keep_arriving`; e2e `I3-06` |
| I3-07 | persisted queue + `start_next_queued` after terminal; draining CAS | existing `a_drain_starts_the_queued_turn…`; e2e `I3-07` (queue while busy, B once, FIFO, queue.json empty) |
| I3-08 | `busy=false`, `cancel=None` after every terminal; next `/turns` 200 | server tests (after error / after cancel) e2e `I3-04/I3-08`, `I3-03/I3-08` |
| I3-10 | startup reconciliation + `interrupted` reason + localized UI | `reconcile::tests`; e2e `I3-10` (kill mid-turn, restart, journal/summary/turn_results, resend) |
| I3-09 | ≥50 tool_result session shape addressed by the same heartbeat/terminal path | agent `a_tool_result_is_followed_by_visible_attempt_progress_before_a_stalled_error`; e2e stall scenario measures post-accept progress/terminal; R0 session record compared |

## 5. Изменённые файлы

* `crates/llm/src/{attempt.rs (new), lib.rs, error.rs, retry.rs, types.rs}`
* `crates/llm-deepseek/src/lib.rs`, `crates/llm-openai/src/lib.rs`
* `crates/agent/src/{lib.rs, title.rs, tests.rs}`
* `crates/server/src/{turn_runtime.rs, turn_api.rs, sessions_api.rs, lib.rs, host_llm.rs, reconcile.rs (new)}`
* `crates/server/assets/next/{next.js, settings-panels.js}`
* `crates/server/tests/turn_delivery.rs` (new)
* `scripts/web-e2e.py`
* `docs/plans/2026-12-22-latency-fix{,.en}.md`

## 6. Верификация

```
cargo test -p dshr-agent -p dshr-server -p dshr-llm-deepseek
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
```

Отдельно: `cargo test -p dshr-llm -p dshr-llm-openai`, `cargo build --bin dshr`.

## 7. Явные ограничения

* Retry/attempt события — live-only; после reload в transcript их нет
  (журнальный `SessionEvent` не расширялся).
* `DSHR_LLM_*` таймауты — env, не строка Settings; UI показывает
  вычисленный бюджет по `max_retries`/backoff, но не редактирует сам
  20 s/attempt и 30 s idle.
* `always`-политика не ограничена по времени (осознанно).
* Полный бюджет по умолчанию 167 s — всё ещё долго для интерактивного
  ожидания, но это верхняя граница при полностью зависшем провайдере; при
  живом провайдере ответ приходит как раньше, а состояние видно каждую
  секунду и при каждом ретрае.

## 8. Repair round 2 (t18, findings RV3-F1…F3)

* **RV3-F1 (cancel в final-prose / на commit-fence).** В финальном
  prose-запросе добавлена ветка `Err(LlmError::Cancelled)` →
  `end_turn(Cancelled)` + `AgentError::Cancelled`; перед записью
  `Completed` (финальный prose и обычное завершение) добавлена проверка
  `cancel.is_cancelled()` → `turn_end(Cancelled)`. Тесты:
  `cancel_during_the_final_prose_request_commits_cancelled`,
  `a_cancel_before_the_completed_commit_records_cancelled_not_completed`
  (crates/agent), серверный `final_prose_cancel_emits_cancelled_and_turn_end_cancelled`
  (crates/server/tests/turn_delivery.rs, SSE `cancelled` + журнал
  `turn_end(cancelled)`).
* **RV3-F2 (логи attempt/retry/terminal).** Серверный `BroadcastObserver`
  теперь несёт `session_id` и логирует `attempt`/`retry`/`retry_started`/
  `streaming`/`failed` с `session_id`, attempt/max, code, `delay_ms`,
  `retry_after_ms`, без `failure_message`; `start_turn` логирует terminal
  (`outcome`, `code`/`message_key`). Unit-тест ловит вывод
  `tracing_subscriber` и проверяет формат и отсутствие текста ошибки.
  Устаревшее утверждение о `tracing::warn!` в адаптере из §2.1 удалено.
* **RV3-F3 (idle-хвост в бюджете).** `DEFAULT_ATTEMPT_TIMEOUT = 20 s`,
  `DEFAULT_STREAM_IDLE_TIMEOUT = 30 s`; добавлен
  `RetryPlan::worst_case_terminal_budget(attempt_timeout, idle_timeout)` =
  header-бюджет + idle-хвост. Default 167.05 s ≤ 180 s; UI-формула и
  тексты обновлены (20 s/attempt, +30 s idle). Scaled-тест
  `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget`
  (llm-deepseek): первая попытка висит на заголовках, вторая получает
  заголовки и молчит до idle-таймаута — время до terminal error укладывается
  в `worst_case_terminal_budget`.
