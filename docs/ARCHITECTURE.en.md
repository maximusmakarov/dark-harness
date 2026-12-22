[Русский](ARCHITECTURE.md) | English

# Architecture of `dshr`

Target architecture of the Rust analog of DeepSeek Harness. The document describes **what we are building**, not the order of work (see [PLAN.md](history/PLAN.en.md)) and not the decomposition (see [ROADMAP.md](history/ROADMAP.en.md)).

Version 1.0 · 12.11.2026

---

## 1. Overview

`dshr` is an **improved Rust implementation** of the DSH Desktop concept: an event-sourced agent runtime with replaceable seams, without Electron/Node/pnpm; plugins are WASM by default, Cordis/npm — via a separate JS runtime (see [IMPROVEMENTS.md](IMPROVEMENTS.en.md)). Three invariants:

1. **The journal is the truth.** Model history, UI, resume, fork, audit and telemetry are derived from a single append-only log.
2. **Seams are the only extension point.** LLM, FS, shell, sandbox, tools, MCP, storage, UI are traits.
3. **One engine — many surfaces.** TUI, headless and HTTP API work with one `AgentHandle`.

```text
┌───────────────────────────────────────────────────────────────────┐
│  Поверхности: dshr-cli · dshr-tui · dshr-server (HTTP/WS) · SDK   │
├───────────────────────────────────────────────────────────────────┤
│  Оркестрация: dshr-agent (turn/step) · dshr-subagent · dshr-jobs  │
│               dshr-prompt · dshr-compaction · dshr-skills         │
├───────────────────────────────────────────────────────────────────┤
│  Возможности: dshr-tools (+ tool-*) · dshr-mcp · dshr-workflow    │
├───────────────────────────────────────────────────────────────────┤
│  Инфраструктура: dshr-session (+ jsonl, index) · dshr-llm (+     │
│  адаптеры) · dshr-sandbox · dshr-plugin · dshr-config             │
├───────────────────────────────────────────────────────────────────┤
│  Ядро: dshr-core (ids, errors, время, редакция, JSON)             │
└───────────────────────────────────────────────────────────────────┘
```

---

## 2. Workspace and crates

```text
dshr/
├── Cargo.toml                 # [workspace], resolver = "3"
├── rust-toolchain.toml        # stable, edition 2024
├── crates/
│   ├── core/                  # dshr-core      ids, ошибки, время, redaction
│   ├── config/                # dshr-config    профили, бандлы, слои YAML
│   ├── llm/                   # dshr-llm       Message/StreamChunk/Adapter
│   ├── llm-deepseek/          #                SSE, DeepSeek API
│   ├── llm-openai/            #                OpenAI-совместимые
│   ├── llm-anthropic/         #                (T2)
│   ├── llm-mock/              #                mock + cassette replay
│   ├── session/               # dshr-session   события, derive_messages, проекции
│   ├── session-jsonl/         #                JSONL-хранилище, миграции
│   ├── session-index/         #                SQLite + FTS5
│   ├── prompt/                # dshr-prompt    сборка системного промпта
│   ├── tools/                 # dshr-tools     реестр, пайплайн, схемы
│   ├── tool-fs/               #                read/write/edit/patch/glob/grep
│   ├── tool-shell/            #                bash/pwsh, persistent
│   ├── tool-web/              #                search/fetch
│   ├── tool-basic/            #                todo/ask_user/present
│   ├── tool-subagent/         #                subagent_*
│   ├── tool-jobs/             #                job_*
│   ├── tool-skill/            #                skill
│   ├── agent/                 # dshr-agent     цикл, inbox, отмена
│   ├── subagent/              # dshr-subagent  дерево, провайдеры
│   ├── jobs/                  # dshr-jobs      фоновые процессы
│   ├── compaction/            # dshr-compaction
│   ├── skills/                # dshr-skills
│   ├── mcp/                   # dshr-mcp       клиент (rmcp), ресурсы
│   ├── sandbox/               # dshr-sandbox   политика + бэкенды ОС
│   ├── plugin/                # dshr-plugin    wasmtime host, манифест
│   ├── workflow/              # dshr-workflow  (T3)
│   ├── schedule/              # T3: расписания
│   ├── goal/                  # T3: цели
│   ├── agent-team/            # T3: команды агентов
│   ├── worktree/              # T3: git-ветки
│   ├── lsp/                   # T3: LSP
│   ├── telemetry/             # T3: OTel
│   ├── terminal/              # T3: persistent PTY
│   ├── server/                # dshr-server    axum REST/WS
│   ├── sdk/                   # dshr-sdk       JSON-RPC клиент/сервер
│   ├── tui/                   # dshr-tui       ratatui
│   ├── cli/                   # dshr-cli       clap-бинарь
│   └── testkit/               # dshr-testkit   фикстуры, mock LLM/MCP
├── xtask/                     # генерация схем, доков, релиз
└── docs/                      # ADR, гайды, этот план
```

Dependency rules:

- `core` depends on nothing except std/serialization.
- `llm`, `session`, `config`, `sandbox` depend only on `core`.
- `agent` does not know about TUI/server/CLI.
- `tui`, `server`, `cli` are the top layer; there are no reverse dependencies.
- No cyclic dependencies: checked by `cargo deny`/`xtask deps`.

---

## 3. Core: types and identifiers

```rust
// dshr-core/src/ids.rs
macro_rules! id_type {
    ($name:ident) => {
        #[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new() -> Self { Self(uuid::Uuid::now_v7().to_string()) }
        }
    };
}

id_type!(SessionId);
id_type!(TurnId);
id_type!(StepId);
id_type!(ToolCallId);
id_type!(JobId);
```

- **Time:** `time::OffsetDateTime` (UTC) + monotonic `seq` for event ordering.
- **Errors:** `thiserror` in libraries, `anyhow` only in the binary; each domain has its own enum with a code (`DshrError` + `code`).
- **Redaction:** `Redactor` scrubs tokens/keys/paths before writing to the log.

---

## 4. LLM layer

### 4.1. Message model

```rust
pub struct Message {
    pub role: Role,                 // System | User | Assistant | Tool
    pub content: Vec<ContentBlock>,
}

pub enum ContentBlock {
    Text { text: String },
    Image { media_type: String, data: Vec<u8> },
    Reasoning { text: String },                  // reasoning-контент провайдера
    ToolCall { id: ToolCallId, name: String, args: serde_json::Value },
    ToolResult { call_id: ToolCallId, content: String, is_error: bool },
}
```

### 4.2. Stream

```rust
pub enum StreamChunk {
    Start { model: String },
    TextDelta(String),
    ReasoningDelta(String),
    ToolCallStart { index: u32, id: String, name: String },
    ToolCallArgsDelta { index: u32, json_fragment: String },
    Usage(Usage),
    Done { stop_reason: StopReason },
}
```

Invariant: the adapter yields a **single** stream of chunks regardless of the provider format. Everything else (message assembly, tool-call JSON, retries) is the shared `BlockAssembler`.

DeepSeek/Anthropic Messages mapping: `message_start` → `Start`; `content_block_delta.text_delta` → `TextDelta`; `thinking_delta` → `ReasoningDelta`; `content_block_start` with `tool_use` → `ToolCallStart`; `input_json_delta` → `ToolCallArgsDelta`; `ping` is ignored; `message_delta/message_stop` → `Usage`/`Done`.

### 4.3. Adapter contract

```rust
#[async_trait]
pub trait LlmAdapter: Send + Sync {
    fn id(&self) -> &str;
    fn capabilities(&self) -> &Capabilities;   // tools, vision, reasoning, cache
    async fn stream(
        &self,
        request: Request,
        cancel: CancellationToken,
    ) -> Result<BoxStream<'static, Result<StreamChunk, LlmError>>, LlmError>;
}
```

- Authentication: two modes — the product's account token (`x-dsh-auth-token`, `POST /anthropic/v1/messages`) and API-key (`x-api-key`/Bearer). Model catalog — `GET /models` with the same auth, TTL cache, fallback to the built-in list.
- Retries: only idempotent errors (429/5xx/disconnect before the first token), exponential backoff with jitter, a limit.
- Cancellation: `CancellationToken` + `select!`; once text/thinking chunks have arrived, `BlockAssembler::snapshot_partial` persists them as an `AssistantMessage` before `TurnEnd(Cancelled)` (incomplete `tool_use` blocks are excluded) so the partial survives a reload; cancellation before the first chunk writes no message.
- `Usage`: prompt/completion/cached/reasoning tokens — into the event for metrics and compaction.

---

## 5. Session journal

Search: scan by default, FTS5 opt-in behind a gate — [ADR-016](adr/016-search-backend.en.md), [docs/SEARCH.md](SEARCH.en.md).

### 5.1. Events

```rust
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SessionEvent {
    SessionCreated { seq: u64, at: OffsetDateTime, model: ModelSelection },
    TurnStart { seq: u64, turn: TurnId, at: OffsetDateTime },
    UserMessage { seq: u64, turn: TurnId, content: Vec<ContentBlock> },
    StepStart { seq: u64, turn: TurnId, step: StepId, request: RequestEnvelope },
    AssistantMessage { seq: u64, turn: TurnId, step: StepId, content: Vec<ContentBlock>, usage: Usage },
    AssistantAttempt { seq: u64, turn: TurnId, step: StepId, error: String, retryable: bool },
    ToolCall { seq: u64, turn: TurnId, step: StepId, call: ToolCall },
    ToolResult { seq: u64, turn: TurnId, step: StepId, result: ToolResult },
    Compaction { seq: u64, turn: TurnId, summary: String, replaced: Range<u64> },
    PermissionDecision { seq: u64, tool: String, decision: Decision, scope: Scope },
    TurnEnd { seq: u64, turn: TurnId, reason: TurnEndReason },
}
```

The wire names of events are `snake_case` (`turn_start`, `tool_result`); in the plan text DSH notation `turn/start` is used for recognizability. The mapping is fixed by ADR-001.

Rules:
- `seq` is monotonic within a session; writing is serialized by an actor.
- An event is immutable after writing; corrections are new events.
- The model sees only the result of `derive_messages()` — a pure function of the journal.

### 5.2. Storage

```text
~/.dshr/
├── config.yaml
├── profiles/<name>/profile.yaml
├── plugins/<name>/...
├── credentials/            # ссылки; значения — в keyring
├── sessions/<project-hash>/<session-id>/
│   ├── header.json         # версия, модель, cwd, created_at
│   └── session.v1.jsonl
└── index.sqlite            # FTS5, метаданные
```

- Writing: `O_APPEND`, batches of 1–16 events, `fsync` at a turn boundary (configurable).
- Recovery: a truncated tail is discarded, `turn/end{reason: interrupted}` is inserted.
- Versioning: `session.vN.jsonl`; migrations are a chain `vN → vN+1`, old files are not renamed or deleted.
- Index: SQLite (WAL) + FTS5 over text; rebuilt from journals, not a source of truth.

### 5.3. Projections

`Projection` is a pure fold of events: `messages`, `timeline`, `usage`, `todo`, `jobs`, `files_touched`. The UI reads a projection snapshot + a stream of new events.

---

## 6. Agent loop

Tree budget — [ADR-025](adr/025-guardrails.en.md).

Autonomous runs on cron — [ADR-022](adr/022-schedules.en.md).

### 6.1. States

```text
Idle → Claiming → Assembling → Streaming → ExecutingTools → (Streaming | Stopping) → Idle
```

- **Turn** opens on the first input and closes when no work remains.
- **Step** = one model request + its tool calls.
- Inputs (user, subagent, schedule) go into the **inbox**; processed one at a time.

### 6.2. Pseudocode

```rust
pub async fn run_turn(&self, inputs: Vec<Input>) -> Result<TurnOutcome> {
    let turn = self.begin_turn()?;
    self.inbox.push(inputs);
    loop {
        let mut step = self.assemble_step().await?;      // prompt + admitted tool schemas
        let mut stream = self.llm.stream(step.request(), self.cancel.clone()).await?;
        let mut calls = Vec::new();
        while let Some(chunk) = stream.next().await {
            self.on_chunk(&mut step, chunk, &mut calls)?; // events + UI stream
        }
        self.commit_assistant(step, calls.is_empty())?;

        if calls.is_empty() {
            if self.inbox.is_empty() { break; }
            continue;
        }
        let results = self.tools.execute(calls, &self.policy).await; // bounded parallelism
        for r in results { self.commit_tool_result(r)?; }
        if self.step_count() >= self.limits.max_steps {
            return self.end_turn(TurnEndReason::MaxSteps);
        }
    }
    self.end_turn(TurnEndReason::Completed)
}
```

### 6.3. Cancellation and errors

- User cancellation → an `AssistantMessage` with the already received text/thinking (and accumulated usage) before the final `TurnEnd{reason: cancelled}`; an empty partial is not written, and in a tool flow the already recorded `AssistantMessage` with `tool_use` is not duplicated. A cancelled turn never writes `Completed`; the partial survives a reload.
- Tool error → `tool/result{is_error: true}` and continue (the model decides).
- Provider error after the stream starts → `assistant/attempt`, retry only per policy.
- A tool panic is caught (`catch_unwind` at the task boundary) and turned into a result error.

---

## 7. Tools

LSP navigation — [ADR-023](adr/023-lsp.en.md); Office — [ADR-030](adr/030-office.en.md); CUA — [ADR-031](adr/031-browser-cua.en.md).

Implementation — `dshr-tools` + `dshr-agent`; the adopted decision and boundaries — [ADR-014](adr/014-tool-approvals.en.md).

### 7.1. Contract

```rust
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &str;
    fn schema(&self) -> schemars::Schema;              // JSON Schema для модели
    fn presentation(&self) -> Presentation;            // как рисовать в UI
    async fn execute(&self, ctx: &ToolCtx<'_>, args: serde_json::Value)
        -> Result<ToolOutcome, ToolError>;
}

pub struct ToolOutcome {
    pub content: String,       // то, что увидит модель
    pub is_error: bool,
    pub spill: Option<SpillRef>, // большой вывод — в файл, в контекст — ссылка
    pub files: Vec<FileEffect>,  // какие файлы изменены (для diff/аудита)
}
```

### 7.2. Pipeline

```text
tool/call → schema validate → approval policy → sandbox policy
          → execute (timeout, cancel) → truncate/spill → tool/result
```

- **Validation:** schema + semantic checks (paths inside the workspace, NUL forbidden, size limit).
- **Parallelism:** a semaphore (8 by default), independent calls; tools sharing a resource (shell, git) — via a mutex.
- **Limits:** per-call timeout, max output in context (~30k characters), the rest — a spill file with `SpillRef`.
- **Registration:** scoped — the tool is visible only to the agent/session where it is registered (an analog of `ctx.tools` + scope).
- **Name invariant:** a name in a tool declaration sent to the model matches `^[a-zA-Z0-9_-]+$`; invalid characters from MCP/Cordis/WASM identifiers become `_`, and lookup/lifecycle use the same canonical name.
- **Schema:** the DSH-compatible `defineTool` recursively compiles authoring-style `required: true` into the parent object's `required` array (including `properties`/`items`/`oneOf`); no boolean `required` reaches the provider.

### 7.3. Approvals

```rust
pub enum PermissionMode { ReadOnly, WorkspaceWrite, DangerFull, AutoReview }

pub struct PermissionPolicy {
    pub mode: PermissionMode,
    pub rules: Vec<Rule>,          // tool/pattern → allow|deny|ask
    pub remember: RememberScope,   // session | project | command
    pub reviewer: Option<Arc<dyn Reviewer>>,  // AutoReview: вместо человека
}
```

- The decision is recorded by a `permission/decision` event (audit).
- `AutoReview` behaves like `WorkspaceWrite`, but `ask` goes to the reviewer;
  each decision is a line in `<home>/review-audit.jsonl` and an SSE `review`
  ([ADR-046](adr/046-auto-review.en.md)). Reviewer error/timeout → `deny`.
- "Remember" is limited to a scope; reset — by command.
- Unknown rule → `ask` → with no responder `deny` (fail-closed).

---

## 8. Prompt and context

Implementation — `dshr-prompt` + `dshr-skills`; decision — [ADR-015](adr/015-context-management.en.md).

Section assembly (stable prefix → provider cache):

1. Identity and behavior rules.
2. Environment: cwd, OS, git status, date, model.
3. `AGENTS.md` (global + project), hierarchy.
4. Skills catalog (name + description only).
5. Admitted tool schemas (by mode/policy).
6. Injected context (reminders, notes, goal).

Invariants:
- Sections are deterministic and versioned; golden tests on assembly.
- Tool schemas do not change between steps without a reason (otherwise the cache breaks).
- Runtime reminders are added as separate sections with a journal record.

---

## 9. Compaction

Implementation — `dshr-compaction`; journal event and cutoff — [ADR-015](adr/015-context-management.en.md).

- Trigger: `usage > threshold` (80 % of the window by default) or message count.
- Token counting: provider `usage` after the response + local estimate before the request (`tiktoken-rs`/`tokenizers`); choice — ADR-008.
- Strategy: summarize old turns via LLM + keep the last N messages; tool results > the limit are replaced with `SpillRef` links.
- Result: a `compaction` event with the range of replaced `seq` and the summary text; `derive_messages()` takes it into account.
- A later summarization starts its transcript with the previous summary and adds only events after its `replaced_until_seq`; already replaced history is not sent again. If the cutoff did not move, `maybe_compact` does not write another summary.
- Fault tolerance: a summarization error does not break the session — fallback to pruning.
- Settings: threshold, keep-last, summarization model, max summary tokens.

---

## 10. MCP

Implementation — `dshr-mcp`; stdio and HTTP/resources — [ADR-017](adr/017-external-tools.en.md), [ADR-028](adr/028-mcp-http-resources.en.md).

- Client based on `rmcp` (official Rust SDK): stdio and Streamable HTTP.
- Namespacing: `mcp__<server>__<tool>`; conflicts — a configuration error.
- Scope: a server can be available to all sessions or to one (scoped).
- Resources and prompts — separate tools/sections; server instructions are injected into the prompt.
- Fault tolerance: timeouts, reconnect with backoff, degradation without crashing the session.
- Security: an MCP server is untrusted code; its output is sanitized and its size is limited.

---

## 11. Subagents

Workflows and agent teams on top of subagents — [ADR-020](adr/020-workflows-worktrees.en.md), [ADR-021](adr/021-agent-teams.en.md).

Workflows on top of subagents — [ADR-020](adr/020-workflows-worktrees.en.md).

Implementation — `SubagentTool` + child `Agent`; M4 boundaries — [ADR-017](adr/017-external-tools.en.md).

```rust
pub trait SubagentProvider: Send + Sync {
    async fn start(&self, req: SubagentStartRequest, parent: &AgentHandle)
        -> Result<SubagentHandle, SubagentError>;
}
```

- **spawn:** new context, its own session, the parent sees only the final result.
- **fork:** inheritance of the journal up to the turn boundary (a child session with a seed).
- Tree: `parent_id`, depth, limit; messages between agents; wait/cancel.
- Budgets: tokens and time per subtree; exceeding → stop with a report.

---

## 12. Sandbox

Linux Landlock + seccomp — [ADR-024](adr/024-linux-landlock.en.md), [ADR-027](adr/027-linux-seccomp-network.en.md); Windows AppContainer — [ADR-026](adr/026-windows-appcontainer.en.md).

Implementation — `dshr-sandbox`; M5 boundaries — [ADR-018](adr/018-sandbox-plugins.en.md).

### 12.1. Policy

```rust
pub struct SandboxPolicy {
    pub fs: FsPolicy,          // ReadOnly{roots} | WorkspaceWrite{roots, deny} | DangerFull
    pub network: NetworkMode,  // None | Loopback | AllowAll | AllowList(Vec<String>)
    pub exec: ExecMode,        // Deny | AllowList | AllowAll
    pub env_allow: Vec<String>,
}
```

### 12.2. Backends

| OS | Mechanism | Status |
|---|---|---|
| macOS | Seatbelt profile (`sandbox-exec`) with rule generation from the policy | T2 |
| Linux | bwrap + Landlock (fs); seccomp-bpf — dshr extension | T2 |
| Windows | ACL restricted token + Job Object (best effort) | T3 |
| Universal fallback | Container/VM provider (Docker/Podman) | T3 |

DSH restricts only file effects with the policy (`SandboxMode`: `read-only` / `workspace-write` / `danger-full-access`); network and process visibility are outside this vocabulary and are a dshr extension (ADR-009). Enforcement in DSH is either `full` or `partial`; we must report the level the same way and not present `partial` as a full guarantee.

- Wrapper: `ConfinedArgv` — argv + env + policy; the provider must return an error if it cannot apply the policy.
- Pre-launch check: binary path, cwd, backend availability.
- Audit: every restriction and denial — an event/log.

---

## 13. Plugins: one seam, four runtimes

Everything extensible from outside goes through one trait and one lifecycle; only execution differs. The compatibility decision — [ADR-013](adr/013-cordis-compat.en.md).

| Runtime | Execution | Trust | Artifact |
|---|---|---|---|
| `native` | in-process, compiled crate | full | binary + composition line |
| `wasm` | wasmtime, Component Model, WIT | limited (capabilities) | `.wasm` + `plugin.toml` |
| `cordis` | real `cordis` in a JS runtime (sidecar process by default, embedded — option) | as in DSH, but builtins are mediated | npm package + lock |
| `external` | sidecar JSON-RPC / MCP | process in the sandbox | process + manifest |

```rust
#[async_trait]
pub trait PluginRuntime: Send + Sync {
    async fn load(&self, manifest: &PluginManifest) -> Result<LoadedPlugin>;
    async fn activate(&self, plugin: &LoadedPlugin, caps: &CapabilitySet) -> Result<()>;
    async fn replace(&self, plugin: &LoadedPlugin, next: ArtifactRef) -> Result<Replaced>;
    async fn stop(&self, plugin: &LoadedPlugin) -> Result<()>;
}
```

Common to all tiers: manifest (`plugin.toml` or `package.json`), capability model, health check before switching, version rollback, a single registry of contributions (tools, hooks, commands, UI slots) and a single audit. Calls between tiers — only through a host mediator.

### 13.1. WASM components

- `wasmtime` + Component Model, WIT; `wasmtime-wasi` with reduced rights: preopens only `/data`, `/cache`, `/tmp` (with TTL), network is not passed through.
- One host import — dispatcher `call(op, payload)`: a new capability is added by an operation, not by a new import (rationale — §13.4).
- `plugin.toml` manifest: name, version, `api_version`, capabilities (`fs.read`, `fs.write`, `net`, `exec`), extension points.
- Default limits: 64 MiB of memory per instance (configurable), fuel/epoch per call, input/output size limit; panic isolation.
- Integrity check at load: if the hash/signature does not match, the plugin is not activated.
- Hot replacement: load the new version alongside, health check, switch, rollback.
- Hooks: `on_session_start`, `on_tool_call`, `on_prompt`, `command`.

```wit
package dshr:plugin@1.0.0;

interface types {
  record outcome { content: string, is-error: bool }
}

interface host {
  /// Единственный импорт: операция + payload, ответ — JSON-строка.
  call: func(op: string, payload: string) -> result<string, string>;
}

interface tool {
  use types.{outcome};
  execute: func(args-json: string) -> result<outcome, string>;
}

world tool-plugin {
  import host;
  export tool;
}
```

### 13.2. Cordis compatibility (JS runtime)

- We run real `cordis` (MIT, we vendor the version) and real npm packages — we do not emulate the API.
- `cordis-sidecar` (default): a runtime process from the runtime pack, communication over JSON-RPC, lives in the sandbox. `cordis-embedded` (option): V8/`deno_core` in a separate isolate, "one binary" at the cost of size and startup.
- Builtins: `path`/`url`/`events`/`util`/`buffer` — pure JS; `fs` → `ctx.fs`; `child_process` → exec + approvals; `net` → deny by default; `process` → filtered env; `crypto` → host; native `.node` addons are not loaded.
- `@dshr/cordis-compat@1`: `ctx.*` services over host-RPC, binding to the DSH `0.2.x` API, a support matrix and a conformance set of real plugins (currently **n=11**: `@kt11/dsh-deepseek-balance@0.2.1`, `dsh-remote@1.1.2`, `@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`, `dsh-session-superagent@0.10.12`, `dsh-mnemon@0.5.46`, `@99galaxy/dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`, `dsh-plugin-debugging@0.8.1` and `dsh-plugin-studio@0.3.1` in smoke, rounds 79–85; the ADR-013 §6 goal of 8–12 is reached).
- Client half: the bundle is rendered in an isolated iframe and communicates with the Leptos shell through a typed `postMessage` bridge (protocol v1.2: frame token, `region`, slot mode, `context`). An eager registry frame per half publishes registrations, a separate `mode=slot` iframe per registration is mounted into the shell region to which the DSH slot key maps: the DSH 0.2.2-rc.2 catalog (since round 91 — 122 slots with `kind`/`scope`/framework standard-kit; plus legacy `panel`/`message.action`, 124 keys in total) is laid out across 17 regions, an unknown name falls back to a panel. A half may declare one package-relative classic script `dsh.client.runtime`: the host page executes it before the bundle in the same sandboxed document, the script publishes `window.__DSHR_MODULES__`, and module-table bundles resolve `require(specifier)` from that table (the path for legacy bundles and "own" React). Tier B PoC (`dsh.client.host_modules`): the half can optionally take the host module table instead of its own runtime — the host page loads one versioned immutable artifact `GET /v1/runtime/react-18.3.1.js` (React + ReactDOM UMD + `bootstrap.js` + `primitives.js` ported from reference with full `Tooltip`, reference `Menu` kernel, reference submenu page-layout and `MenuGroup`, reference `JsonBlock`, upstream markdown stack `MarkdownText` (C2.7, round 103: `markdown.js` 814 222 bytes) and, since rounds 98–101, submenu mechanics (side-card/single-page, `activeList`, hover grace) and the store module `@deepseek-ai/dsh-client-store`, 430 139 bytes) before the plugin-shipped runtime and bundle, the runtime publishes the same ids in `window.__DSHR_MODULES__`; CSP of such a frame opens the server origin for scripts and, since round 84 (C1), also for `connect-src`, so the frame can fetch its host routes; there is no external network, frames without `host_modules` remain fully network-free (`connect-src 'none'`); each iframe has its own JS realm, so this is one artifact and one load per page, not a shared JS context. C-lite (rounds 79–85): with host React (the `host_modules` contains `react`), `ctx.slots.register(entry, Component)` is treated as a React component (the reference contract), the bridge keeps one React root per frame, rerenders it on `host-state` (`theme`, `wide`, `session`, `sessions`) and provides props `useTheme()`, `useSession()`, `useSessions(selector?)`, `useHostState(selector?)` and `wide` (`wide` is computed from sidebar geometry: not collapsed and width ≥ 200 px, rounds 201–202); `ctx.get('sessions')` returns a subset of the reference service (`currentProvideInfo.getSnapshot()`/`subscribe`, `get(id)`, `list()`), an unknown name — `undefined`; render errors are caught by an error boundary and reported to the shell. The shared runtime publishes `@deepseek-ai/dsh-client-ui-primitives`, ported from reference sources (C2.1, round 93): `deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src` — atoms `Button` (variants primary/ghost/outline/toolbar, sizes md/sm, leading icon, forwardRef), `Input`, `Switch` (role switch, aria-label), `Checkbox` (native input + label, data-modal-autofocus), `Tag` (`data-tone`), `Pill`, `SegmentedControl` (tablist + indicator, roving tabindex, walk-keys, id-value/-panel), `SegmentedTabs`, `DisclosureRow` (expandOnRowClick/previewChevron/collapsedContent/headerAccessory/running shimmer), `TextShimmer`, `StateDot` (done/warning/ongoing/error/idle, SVG spinner, appearance step), `PathLabel`, `Toast` (portal, role=alert, holdMs+fade), `Modal` (portal, mask, Escape, focus), `Menu` (since round 95, C2.3 — reference kernel: data/component rows, separators/labels, reserve-icon, selection `check`/`fill`, `danger`/`current`, disabled-reason via Tooltip, `ShortcutKeys`, footer/`children` rows, one-level submenu, keyboard walk, dismissal), `MenuSurface` (forwardRef, data-menu-material/phase), `Tooltip` (since round 94, C2.2 — full reference port: label resolver, `delayMs`/`focusDelayMs`, `openOnClick` pinning, `onlyWhenClipped`/`maxWidth`, portal, nested-suppression, `aria-describedby`, pointer-modality, forward ref; `tooltip-placement.ts` and `input-modality.ts` as-is, `ShortcutKeys`) — and all **204** `Icon*`, generated from upstream `icons/artwork.ts` (exact SVG paths, stroke regular 1 / medium 1.3, inline instead of a document sprite, Proxy fallback for future names); styles — reference `--dsw-alias-*` tokens with fallbacks. Previously (rounds 79–85) this was an independent partial shim from 7 → 30+ exports; since round 93 atoms and icons are a reference port, and since round 94 (C2.2) so is the full `Tooltip`, since round 95 (C2.3) — the `Menu`/`MenuItemButton` kernel, since round 96 (C2.4) — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (the runtime artifact grew from 176 725 to 375 894 bytes by the end of round 93, 387 613 bytes after C2.2, 405 323 bytes after C2.3 and 415 972 bytes after C2.4 and 424 801 bytes after C2.5). C2.6 (rounds 98–101) also closed the submenu detail mechanics (side-card/single-page by measured width, `fixed` positioning with flip/clamp, `activeList` keyboard routing, Escape/ArrowLeft to the parent, 200-ms hover grace between levels, `data-menu-back`), C3.1 added store-seats (`@deepseek-ai/dsh-client-store` in the module table; `store: handle|factory`, framework-owned instance per scope key, `useStore(selector, eq)` + baked `actions`, inject arguments `(sessionId, actions)`), C1.5 — `webServer.registerFallback` (one fallback slot, proxying of unreserved unmatched paths), and C4.1 (round 102) connected ownerProps-plumbing (`?ownerProps={...}` → `frame.ownerProps` → props after store/seat share) to real shell sites: the shell chat/turn model opens a new turn on a user message (ordinal in `data-turn` and owner share), `sidebar.session.action` receives `{wide: true|false}` from the same geometry, `message.action` for user — `{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`), `composer.actions` — `ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`; the chain-slot frame is elected via `select(ownerProps)` (with `false` — empty DOM and a `chain-unselected` report), that is, owner-specific dispatch works without server JS; the `MarkdownText` markdown subset and the `JsonBlock` port (round 97, C2.5) do not include the upstream stack (micromark/mdast, shiki, KaTeX, footnotes, incremental streaming), `Spinner` and `useAnchoredPosition` are dshr extensions. Round 80 added the services the reference plugins rely on: `ctx.get('slots')` — the same registry as `ctx.slots` (`inject`/`register`/`remove`/`list`), plus `entries(key)`; `ctx.get('locale')` — a minimal service (`getSnapshot()` → `{active: "en", locale: "en"}`, `subscribe`); `ctx.inject(deps, callback)` — the callback is invoked only when all dependencies resolve (optional `betterSidebar`/`sidebarRight`/`webTerminals` are not mounted in dshr); the last frame error is available from inside as `window.__DSHR_LAST_ERROR__` (`{message, stack}`). Round 81 closed React contract discrepancies found by real plugins: `normalize` accepts React type objects with `$$typeof` (`React.memo`/`forwardRef`), keyed registration without `id` gets a unique id `<slot>:<key>` (and `ctx.get('slots').entries(key)` returns the reference shape with `component`/`options`), `ctx.locale.register(ns, dicts)` publishes a dictionary for the `t()` in component props (English, `{name}` substitutions), and `ctx.interval`/`ctx.timeout` are cleared with the frame; conformance was brought to n=4 (`@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`). Round 82 expanded conformance to n=6: `dsh-session-superagent@0.10.12` commits the composer dock (`conversation.composer.dock`), and `dsh-mnemon@0.5.46` is a large multi-region plugin that activates, publishes slots and verifies its own shadow registrations through the reference slot surface (`ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`, added in round 81) — no bridge changes were needed. Round 83 brought conformance to **n=9** — the ADR-013 §6 goal (8–12 real plugins) was reached: `@99galaxy/dsh-plugin-market@1.2.2` mounts into the `sidebar.footer` region (`sidebar.panellist`), `dsh-plugin-codegraph-panel@0.6.5` publishes a `settings.section` panel (upstream `immediately: true`), and `@goodandready/dsh-plugin-notify@0.4.9` — `plugins.item`/`plugins.row.config` rows (`plugins.detail` region); all three activate without errors. Plugin host HTTP routes (C1, rounds 84–86): the sidecar starts a loopback-only HTTP server (`127.0.0.1`, random port, per-process token), the host half registers routes via `ctx.inject(['webServer'])`/`webServer.register({name, kind, path, handler})` with Node `(req, res)` — `kind: "exact"` and `kind: "prefix"` (the sidecar, manager and proxy match exact before prefix, among prefixes the longest wins), the manager reads the internal `__dshr_routes` and exposes `http_route(path)`, and the dshr server proxies only allowlisted paths (method/query/body, request ≤ 1 MiB, response ≤ 8 MiB, timeout 15 s, permissive CORS for opaque-origin frames; reserved prefixes and unknown paths → dshr 404; `credentials.resolve` reads secrets only in the sidecar, they do not reach the browser; routes are removed together with the plugin). `GET /v1/plugins/status` returns per-plugin `routes` — a live route table next to `tools`; MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) are filtered out of the Cordis plugin tool registry. Plugin routes require auth (ADR-052: route auth policy plus a per-frame capability), while round 86 also closed LAN exposure with a loopback-only policy: when bound outside loopback the proxy responds 403 until `--allow-lan-plugin-routes` is explicitly passed (`ServerConfig.allow_plugin_routes_lan`). Round 87 (C1.1) added the `sessions`/`sessionProjections` services: the server writes `<home>/cordis/host.json` (`{url, token}`) and publishes `GET /v1/internal/session-snapshot` (recent ≤50 sessions, metadata and usage events only — message content and prompts do not leave the server; 404 without a token, 401 on a wrong one), and the sidecar, via `DSHR_HOST_BRIDGE`, refreshes the snapshot every 5 s and builds DSH-shaped `ctx.get('sessions')` (`list()`/`get(id)`, `header.createdAt`, DSH-shaped `log`) and `ctx.get('sessionProjections')` (`snapshot(session).values` with `sessionStats` and `tokenUsage`). Round 89 (C1.2) added slot contracts without which settings plugins remained inert: seat-`inject` in registration (`inject: () => ({...})` gives the component props; a factory error degrades the component but does not mark the plugin as failed), Cordis generators in `ctx.slots.inject`/`ctx.inject`/`ctx.effect` (the body executes, `yield` disposers are removed on teardown in reverse order) and the host service `configForms` (`ctx.get('configForms')`/`ctx.configForms` → `get(entryId)` with `{getSnapshot, subscribe, mutate(ops, revision)}`; in the frame the form is in-memory writable, for host halves bootstrap writes `<home>/cordis/config-forms/<entry>.json`). Effect: `dsh-plugin-studio` renders tabs in Settings, `dsh-plugin-debugging` — a card in Plugins with a working toggle and Save. Round 91 (C1.3) moved the slot contract to the generated DSH catalog (`crates/cordis/src/slot-catalog.json`, published as `window.__DSHR_SLOT_META__`) and reference `SlotCore` rules: undeclared/keyed/chain/duplicate registrations, shadowing winners (`single` — one, `keyed` — one per key, `list`/`chain`/`hoc` — all layers in priority → order → registration order), `children` declarations with cascading removal, deferred `ctx.slots.inject` until the slot is declared, props = standard-kit (unimplemented hooks are callable and return `undefined`, `sessionId` from host-state) → seat `inject` → `ownerProps` → `t`, and `ctx.slots.spec(key)`. This is not full React compatibility: the full design-system `@deepseek-ai/dsh-client-ui-*`, React context/shell state and the SlotMap remainder were closed in C4.2 (round 104): callback bridge for owner props, a single owner-renderer chain, `hoc` nesting of children and the full chat-view; the core renderer semantics (two core chat nodes) remains built-in; chain election by `select(ownerProps)` and owner shares of three real render sites — C4.1, round 102; store seats — C3.1) remains C-full — the owner's decision [ADR-040](adr/040-react-client-half.en.md), recorded in [ADR-041](adr/041-c-full-decision.en.md) as deferred with targeted increments.

- Host services of the sidecar per the reference contract (C1.4, round 92): `webServer` (`crates/cordis/src/bootstrap.mjs`) keeps exact and prefix routes in independent tables, a duplicate `(kind, path)` throws `webserver: duplicate <kind> route`, a path is validated as an absolute pathname without a trailing `/`, `?` and `#` and outside reserved dshr API prefixes; `getOrigin()`/`port`/`protocol` return the dshr server origin from `<home>/cordis/host.json` (host-bridge), not the loopback port of the sidecar proxy; `registerFallback` was implemented in C1.5 (rounds 98–101: one fallback slot, a second owner throws `webserver: fallback already registered`, the sidecar exposes the `fallback` flag, `CordisManager::http_fallback()` finds the owner, dshr proxies only unreserved unmatched paths), and `registerUpgrade` (WebSocket) was implemented in C4.2 (round 104): an exact-path table of upgrade routes in the sidecar (duplicate path throws, path rules as for HTTP routes, `__dshr_routes.upgrades`, per-plugin `upgrades` in the status), `CordisManager::http_upgrade(path)`, and dshr tunnels the upgraded connection (replay request-head/handshake, `copy_bidirectional`). `ctx` received a loader-context `baseUrl` — a `file://` URL of the package root from which host halves (e.g. `dsh-plugin-studio`) resolve paths. `configForms` was brought to `packages/client/ui-settings/src/client/config-form-types.ts`: snapshot exactly `{status, value, base, user, revision: number, writable}` with stable identity between reads, `mutate(ops, expectedRevision?)` with atomic `set`/`unset` and a numeric revision fence, helpers `set(field, value)`/`unset(field)`; in the frame the form is in-memory (edits do not survive reload), for host halves bootstrap keeps the file `<home>/cordis/config-forms/<entry>.json`.

### 13.3. Sidecar

For plugins that need an arbitrary runtime: a process + JSON-RPC 2.0 (stdio), the same manifest and capability model. The process lives in the sandbox, communication is over the protocol. It is also used as a workaround for plugins with native dependencies.

### 13.4. Neighboring projects: what we borrow

Comparison of the model with production examples: from each we take only what strengthens us and separately record what we do not copy.

| Project | What a plugin is there | ABI / runtime | What we borrow |
|---|---|---|---|
| [Zellij](https://github.com/zellij-org/zellij) | panels and status inside the terminal multiplexer | `wasm32-wasip1`, wasmi + WASI | one dispatcher import `host.call`, `PermissionType` with a grant cache, preopens `/data`+`/cache`+`/tmp`, memory limit per instance (in 0.44 — 16 MiB) |
| [Zed](https://github.com/zed-industries/zed) | languages, themes, LSP adapters | `wasm32-wasip2`, `zed_extension_api` | `api_version` in the manifest, compatibility matrix, SDK crate with semver |
| [dprint](https://github.com/dprint/dprint) | formatters | wasm tier + process tier | explicit separation of "sandbox" and "needs its own runtime" instead of trying to push everything into wasm |
| [swc](https://github.com/swc-project/swc) | AST transformers | wasm, wasmer/[wasmtime](https://github.com/swc-project/swc/pull/10958) | runner as a swappable backend, not part of the core |
| [Envoy](https://github.com/envoyproxy/envoy)/[Kong](https://konghq.com/blog/product-releases/webassembly-in-kong-gateway-3-4)/[APISIX](https://github.com/apache/apisix)/[NGINX](https://github.com/GetPageSpeed/ngx_wasm_module) | HTTP filters | [proxy-wasm](https://github.com/proxy-wasm/spec) | "one ABI — many hosts": an adapter seam is needed so a foreign ABI can be connected without modifying the core |
| [Traefik](https://github.com/traefik/plugindemowasm) | middlewares | http-wasm | integrity check on load: if validation fails — the plugin does not start |
| [Redpanda](https://docs.redpanda.com/current/develop/data-transforms/run-transforms/)/[Benthos](https://github.com/redpanda-data/benthos) | message stream processing | wasm + wazero, PDK | PDK approach for languages that do not yet have WIT bindings |
| [Shopify Functions](https://github.com/Shopify/shopify-function-wasm-api) | checkout logic | own wasm API + trampoline | explicit serialization of input/output boundaries, no shared memory |
| [Wassette](https://github.com/microsoft/wassette)/[hyper-mcp](https://github.com/cicero-im/hyper-mcp) | MCP tools | Wasmtime/Extism + OCI | `oci://` as a first-class artifact reference, deny-by-default permissions |
| [Extism](https://github.com/extism/extism) | plugin system framework | PDK for 10+ languages | host-controlled HTTP without WASI, limiters and timers as part of the contract, not the runtime |

**What from this becomes our decision:**

1. **One import instead of N.** The WIT world gets a single host import `call(op, payload)`; a new capability is a new operation in a typed enum, not a new import. Tool export remains typed (§13.1).
2. **Grant cache.** `PermissionGrant { capability, scope, decided_at, source }` is stored in the profile; every use of a grant is an audit event. Built-in plugins pass the check just like third-party ones — unlike Zellij, where builtin bypasses it.
3. **Default limits, not "we'll configure it later".** Memory, fuel/epoch per call, input/output ceiling, preopens only `/data` and `/cache`.
4. **API version in the manifest.** `api_version` + a "plugin × host version" matrix + an SDK crate with semver; a breaking change = a new major world version.
5. **Swappable runtime backend.** `wasmtime` by default, `wasmi` — an option for cold start and weak machines. Zellij went wasmer → wasmtime → wasmi and paid for it with migrations; for us the backend is selected by config.
6. **`oci://` on par with a local path.** CAS, signature and rollback remain, only addressing changes.
7. **A seam for foreign ABIs.** Host functions are hidden behind `host_api`; adapters for proxy-wasm / http-wasm / Extism PDK are possible without modifying the core. We do not do it now — but the architecture allows it.
8. **PDK is an option, not a foundation.** First comes our own Rust SDK on WIT; languages without ready-made bindings go to the process tier (like dprint), the PDK layer — if demand appears.

**What we do not copy:** env inheritance in the WASI context; a single synchronous dispatcher as a mandatory path (we have async and batching); protobuf over pipes (we have WIT/canonical ABI); loading plugins only at startup (we need hot replacement — we take only the integrity check); distribution through Git repositories (we have CAS/OCI); our own non-standard ABI with a trampoline.

### 13.5. What we do not do

- We do not load native `.so`/`.dylib` (Rust ABI is unstable, security is zero).
- We do not give plugins ambient authority: only through host functions — including the Cordis tier, where `fs`/`net`/`exec` are mediated rather than handed over as in Node.
- We do not promise full React compatibility for DSH client UI plugins: regions and the full slot-name vocabulary are supported by the iframe bridge; since round 77 the half can bring its own React via `dsh.client.runtime`, since round 78 — an opt-in to the host's shared React runtime via `dsh.client.host_modules` (one immutable artifact per page, CSP opens the server origin for scripts only), since round 79 (C-lite) — React slot components with host hooks/`ctx.get('sessions')` and a partial design-system shim, since round 80 — services `ctx.get('slots')`/`ctx.get('locale')`/`ctx.inject` and `__DSHR_LAST_ERROR__` diagnostics, since round 81 — the bridge React contract (types `React.memo`/`forwardRef`, keyed ids, `locale.register`/`t()`, `ctx.interval`/`ctx.timeout`) and conformance n=4, since round 82 — conformance n=6 (`@kt11/dsh-deepseek-balance@0.2.1`, `dsh-remote@1.1.2`, `@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`, `dsh-session-superagent@0.10.12`, `dsh-mnemon@0.5.46`; mnemon confirmed the reference slot surface `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`), since round 83 — conformance n=9 (the ADR-013 §6 goal of 8–12 reached: `@99galaxy/dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`), since round 84 — C1 plugin host HTTP routes (sidecar server + allowlist proxy + `connect-src` to the server origin for opt-in frames), since round 85 (C2) — a design-system shim with 30+ exports based on actual imports and conformance n=11 (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI was inert without the `pluginManager`/settings host services), and round 86 — C1 hardening (prefix routes, `routes` in `GET /v1/plugins/status`, filtering of MCP pseudo-tools, a loopback-only policy with the `--allow-lan-plugin-routes` opt-in), and round 89 (C1.2) — seat-`inject`, Cordis generators (`slots.inject`/`ctx.inject`/`ctx.effect`) and the host service `configForms`, so the settings UI of `dsh-plugin-studio` (tabs in Settings) and `dsh-plugin-debugging` (a card in Plugins) actually renders; browser `configForms` is in-memory (no reload persistence), DSH configuration engine semantics are not reproduced; round 91 (C1.3) moved the slot contract to the generated DSH catalog (122 slots, `kind`/`scope`/standard-kit) and `SlotCore` rules (undeclared/keyed/chain/duplicate, winners, children/deferred inject, standard-kit + `ownerProps`), leaving chain election, hoc nesting, store seats and owner shares of real shell sites (chain election and owner shares of three sites were closed in C4.1, round 102; store seats — in C3.1); round 93 (C2.1) ported design-system atoms and all 204 icons from reference (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`), and round 94 (C2.2) brought `Tooltip` to a full reference port (placement engine, `ShortcutKeys`, `input-modality`), and round 95 (C2.3) — the `Menu`/`MenuItemButton` kernel (rows/selection/aria, keyboard walk, one-level submenu, dismissal), and round 96 (C2.4) — reference submenu page-layout (single-page with a non-selecting back-row, Escape/ArrowLeft to the parent), 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`, and round 97 (C2.5) ported `JsonBlock` from reference and replaced the markdown shim with an API-compatible dependency-free GFM subset `MarkdownText` (reference props surface, sanitize URL, raw HTML is not rendered); round 103 (C2.7) added the upstream markdown stack — micromark/mdast, shiki, KaTeX, footnotes and incremental streaming — as a separate `markdown.js`, and rounds 98–101 closed submenu mechanics (C2.6: side-card/single-page by measured width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft, 200-ms hover grace), store-seats (C3.1: `@deepseek-ai/dsh-client-store`, framework-owned instance per scope key, `useStore`/`actions`, inject arguments), fallback routes (C1.5: `webServer.registerFallback`) and ownerProps-plumbing (`?ownerProps={...}` → `frame.ownerProps` → props), and since round 102 (C4.1) real shell render sites supply owner props (chat/turn model: turn ordinal in `data-turn` and owner share; `sidebar.session.action` → `{wide:true}`, `message.action` for user → `{source:{role,index}, kind:"user"}`, `composer.actions` → `ComposerChainProps`) and chain slots are elected via `select(ownerProps)` (with `false` — empty DOM and a `chain-unselected` report). The full design-system, React context/shell state and SlotMap remainder were closed in C4.2 (round 104: callback bridge for owner props, a single owner-renderer chain, `hoc` nesting, full chat-view, `registerUpgrade`), the core renderer semantics remains built-in (store seats — C3.1) — the decision on the full design-system remains the subject of [ADR-040](adr/040-react-client-half.en.md) (C-full — the owner's decision; [ADR-041](adr/041-c-full-decision.en.md): deferred, targeted increments; D is not recommended); C1 remnants (SSE/WebSocket/streaming, lack of authentication on plugin routes, the snapshot nature of the `sessions`/`sessionProjections` bridge with ≤ 5 s latency and simplified projections) — in TECH-DEBT.

---

## 14. Configuration and composition

Tool allowlist — [ADR-025](adr/025-guardrails.en.md).

Layers (bottom-up):

```text
defaults → profile (набор бандлов) → user config.yaml → --patch → env/CLI
```

- Format: YAML, JSON Schema validation (`schemars`), errors with the path to the field.
- Profile: a list of bundles + patches; a bundle is a directory with `bundle.yaml` and plugins.
- `dshr --dump-config` prints the resulting tree; `dshr plugin add|remove|list` manages installation.
- The lock file pins versions; updates are explicit.

---

## 15. Server and SDK

ACP v1 — [ADR-034](adr/034-acp.en.md).

Implementation — `dshr-server`; M6 boundaries — [ADR-019](adr/019-server-ui.en.md).

### 15.1. API

| Method | Path | Purpose |
|---|---|---|
| POST | `/v1/sessions` | create a session |
| GET | `/v1/sessions` | list (pagination, filters) |
| GET | `/v1/sessions/{id}` | header + projection |
| POST | `/v1/sessions/{id}/turns` | send input |
| GET | `/v1/sessions/{id}/events` | SSE event stream |
| POST | `/v1/sessions/{id}/approvals/{req}` | respond to an approval |
| GET | `/v1/sessions/{id}/files` | changed files |
| POST | `/v1/sessions/{id}/cancel` | cancel the turn |
| GET | `/v1/health` | health/ready |

- Authentication: bearer token, generated at startup/configuration; CORS for localhost.
- Stream: SSE for events, WS for interactive sessions (optional).
- OpenAPI is generated from code and checked in CI.

### 15.2. SDK

JSON-RPC 2.0 over stdio (for embedding) and an HTTP client. Python/TS bindings are thin wrappers; the protocol is versioned.

---

## 16. UI

Web UI — Leptos CSR (`crates/web`, trunk), `dist/` is embedded in the server; Tauri is deferred — [ADR-019](adr/019-server-ui.en.md).

### 16.1. TUI (T1)

- `ratatui` + `crossterm`; layout: chat, tool feed, status (model, tokens, cost), approval modals, jobs panel, diff view.
- Stream rendering with frame batching (≤ 60 fps), markdown rendering (`pulldown-cmark` + `syntect`).
- Keys: `Enter` send, `Esc` cancel, `Ctrl-C` twice — exit, `Tab` — panels.

### 16.2. Web (T2)

- Backend: `axum` + static assets; frontend — Leptos (ADR-003).
- Components: chat, call cards with diff, approval modal, session list, provider settings.
- Reconnect: projection snapshot + events with `seq`, idempotency.

### 16.3. Desktop (T3)

A thin Tauri shell over `dshr serve` (loopback HTTP/WS), not a second engine: window, tray, lifecycle, auto-update, signing. This is a direct carry-over of the DSH Desktop idea "host separate, shell thin", but without Electron/Chromium: the system webview is used. The Web UI is the same as in M6; desktop does not add a second protocol and does not expose native APIs to the page.

---

## 17. Observability

OTel traces — [ADR-033](adr/033-opentelemetry.en.md).

- `tracing` with fields `session_id`, `turn_id`, `step_id`, `tool_call_id`, `job_id`.
- OTLP export (traces + metrics) optionally.
- Metrics: TTFT, step duration, tool duration, tokens, errors by class, context size.
- Audit: a separate decision log (approvals, sandbox denials, plugin grants).

---

## 18. DSH → Rust mapping

| DSH subsystem | Role | Rust crate | Tier |
|---|---|---|---|
| `core/session` | journal and projections | `dshr-session` | T1 |
| `core/agent-loop` | turn/step loop | `dshr-agent` | T1 |
| `core/tools` | registry and pipeline | `dshr-tools` | T1 |
| `core/system-prompt` | prompt assembly | `dshr-prompt` | T1 |
| `llm/llm`, `llm-deepseek` | adapters | `dshr-llm`, `dshr-llm-*` | T1 |
| `tool-fs`, `tool-fs-search` | files/search | `dshr-tool-fs` | T1 |
| `tool-bash` | shell | `dshr-tool-shell` | T1 |
| `terminal` | persistent PTY | `dshr-terminal` | T3 |
| `tool-ask-user`, `tool-todo`, `tool-present` | UX tools | `dshr-tool-basic` | T1 |
| `web` (search/fetch) | web access | `dshr-tool-web` | T1 |
| `session-persistence-jsonl` | storage | `dshr-session-jsonl` | T1 |
| `session-query` | search | `dshr-session-index` | T1 |
| `mcp-client`, `mcp-resources` | MCP | `dshr-mcp` | T1 |
| `approval`, `permission-presets` | permissions | `dshr-agent` + `dshr-tools` | T1 |
| `sandbox-local`, `sandbox-policy` | sandbox | `dshr-sandbox` | T2 |
| `subagent`, `tool-subagent` | subagents | `dshr-subagent` | T1 |
| `jobs-local`, `tool-jobs` | background tasks | `dshr-jobs` | T1 |
| `compaction-*` | compaction | `dshr-compaction` | T1 |
| `skill`, `skill-filesystem` | skills | `dshr-skills` | T1 |
| `plugin-manager`, `extensions` | plugins | `dshr-plugin` | T2 |
| `settings`, `credentials-local` | settings/keys | `dshr-config` | T1 |
| `schedule`, `tool-schedule` | schedules | `dshr-schedule` | T3 |
| `workflow-ptc`, `tool-workflow` | workflows | `dshr-workflow` | T3 |
| `goal`, `tool-goal` | goals | `dshr-goal` | T3 |
| `agent-team` | teams | `dshr-agent-team` | T3 |
| `web-app`, `client-ui-*` | web | `dshr-server` + UI | T2 |
| `acp-app`, `sdk-app` | integrations | `dshr-sdk` | T3 |
| `worktrees`, `forge` | git | `dshr-worktree` | T3 |
| `lsp`, `office-kit`, `cua` | LSP/Office/CUA | separate crates | T3 |
| `otel`, `telemetry` | telemetry | `dshr-telemetry` | T3 |

---

## 19. ADRs (default decisions)

| ADR | Decision | Rationale | Consequences |
|---|---|---|---|
| ADR-001 | Own session format (`session.v1.jsonl`; zstd — T2), DSH import — adapter | Control over evolution, independence from 0.2.x | No direct out-of-the-box compatibility |
| ADR-002 | WASM plugins + sidecar | Security, isolation, language neutrality | Cordis/npm — via a separate runtime, see ADR-013 |
| ADR-003 | TUI immediately, Web — Leptos | Mono-Rust, shared types, less drift | Fewer ready-made UI components |
| ADR-004 | JSONL is truth, SQLite is index | Simple format, recoverability, FTS | Data duplication, index rebuild |
| ADR-005 | tokio + mpsc journal actor | Single writer, predictability | Actor is the serialization point |
| ADR-006 | `schemars` + `jsonschema` | One schema for the model and for validation | Schemas must be kept stable |
| ADR-007 | Name `dshr` (working), MIT/Apache-2.0 | Legal cleanliness | Rename before publication |
| ADR-008 | Token counter: `usage` + local estimate | A compaction threshold is needed before the first response | Two sources, calibration needed |
| ADR-009 | `network`/`exec` in the sandbox — an extension beyond file `SandboxMode` | DSH does not describe network/processes | Larger attack surface, documentation needed |
| ADR-010 | DeepSeek official — Anthropic Messages wire, two auth modes | Confirmed by a live check on 12.11.2026 | Need an Anthropic-compatible transport, not only OpenAI |
| ADR-011 | Desktop — Tauri over `dshr serve`, no Electron | Thin shell, one protocol, smaller size | Dependence on the system webview, OS differences |
| ADR-012 | YAML parser — `serde-saphyr` 2.1 | Remove `unsafe-libyaml` (RUSTSEC-2024-0449), safe Rust parser | MSRV 1.89, precise parse errors |
| ADR-013 | Cordis compatibility alongside WASM | Preserve the npm ecosystem and HMR | Runtime pack, API drift, UI bridge instead of React parity |

Each ADR at the M0 stage is documented as a separate file `docs/adr/NNN-*.md` following the template: context → options → decision → consequences.

---

## 20. Performance

| Metric | Budget |
|---|---|
| Harness overhead per turn (without LLM) | < 50 ms p95 |
| Prompt assembly (100 tools) | < 10 ms |
| Event write (fsync off / on) | < 0.1 ms / < 5 ms |
| Batch write of 8 events (one fsync) | < 10 ms |
| Session list, 1000 sessions (warm, metadata-only) | < 30 ms |
| Opening a session at 100k tokens | < 5 ms |
| Session search (10k events) | < 100 ms |
| Memory per session (100k tokens) | < 200 MB |

Control: `crates/perf` (`cargo test -p dshr-perf --release`) in every CI build — the `perf` job; p95 is measured on the hot path (prompt, append+fsync, batch-append, list of 1000 sessions by sidecar summary, opening a 100k session, search of 10k events, turn-context assembly and session memory at 100k tokens). A regression > 20 % is a blocker; `DSHR_PERF_STRICT=1` compares against the budget without tolerance. A debug run of `cargo test --workspace` skips the budgets (SKIP): they are measured only in release.
