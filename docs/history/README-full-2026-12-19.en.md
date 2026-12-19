[Русский](README-full-2026-12-19.md) | English

# Dark Harness — an independent Rust implementation of the DeepSeek Harness concept

> Archived full README from 2026-12-19. Current entry point — [../../README.en.md](../../README.en.md), current status — [../STATUS.en.md](../STATUS.en.md).

**Status (2026-12-19):** version 0.3.0 + full parity (full-parity-hardening t2–t18); M0–M7 are closed, parity with DSH 0.2.2-rc.3 in the main scenarios; Cordis plugins work through the sidecar and shim (conformance n=11 — ADR-013 §6 goal 8–12), the client runtime is closed at the local owner-scope parity scope (all 24 feature ui packages are vendored, the official React shell is the stock shell on `/` and in desktop), the desktop shell is self-sufficient; the free-standing matrix is [docs/FULL-PARITY-PLAN.en.md](FULL-PARITY-PLAN.en.md), gaps, evidence and external blockers — [docs/COMPATIBILITY-GAPS.en.md](../COMPATIBILITY-GAPS.en.md), the final report — [docs/reports/full-parity-final-2026-12-18.en.md](../reports/full-parity-final-2026-12-18.en.md). Documentation is bilingual: Russian `*.md` and English `*.en.md` sit side by side, with a language switcher at the top of every file. What is open and why — [docs/TECH-DEBT.md](../TECH-DEBT.en.md); subsystem parity — [docs/PARITY.md](../PARITY.en.md).
**Project:** Dark Harness (public name since 15.12.2026). The CLI/binary `dshr`, `dshr-*` crates, `DSHR_*` variables and `~/.dshr` remain historical technical identifiers — see [ATTRIBUTION](../ATTRIBUTION.en.md) and [LIMITATIONS §6](../LIMITATIONS.en.md#6-legal-and-brand-constraints).
**Reference:** current audit — DeepSeek Harness `0.2.3-alpha.4`
[`deepseek-harness@da0d984`](../../reference/REFERENCE.md) (`apps/desktop`,
`packages/client/*`, `packages/session/*`, `benchmarks/*`); the parity matrix in
[PARITY](../PARITY.en.md) is frozen at `0.2.2-rc.3`/`39163dd`, and the perf audit —
[PERF-PLAN](PERF-PLAN.en.md). Community
[`anywhere-labs/dsh-desktop@233b76c`](../../reference/REFERENCE.md) (MIT)
**Verified:** live DeepSeek provider — [docs/PROVIDER-VERIFICATION.md](../PROVIDER-VERIFICATION.en.md) (12.11.2026)
**Repository:** https://github.com/maximusmakarov/dark-harness
**Origin:** Dark Harness historically grew as an idea-level clone (clean-room reinterpretation) of DeepSeek Harness; see [docs/ATTRIBUTION.en.md](../ATTRIBUTION.en.md).

---

## 1. Status

M0–M6 (core) are complete; M7 — workflows, agent teams, worktrees, schedules, LSP. Sandbox: macOS Seatbelt and Linux Landlock + seccomp; Windows — AppContainer by default, fails closed when unavailable.

- **Core:** workspace `core`/`config`/`cli`, configuration layers, `dshr doctor`, CI on macOS/Ubuntu/Windows, ADR-000…052.
- **LLM:** DeepSeek Anthropic Messages and OpenAI-compatible adapters, SSE decoder, retry/backoff, cancellation, cassettes and replay, live smoke.
- **Sessions:** append-only JSONL, recovery after a torn tail, `derive_messages()`, resume, fork/rewind/title/search; optional FTS5 index.
- **Context:** deterministic prompt, `AGENTS.md`, skills, compaction with a journal event.
- **Tools:** registry, schemas, `read`/`write`/`edit`/`apply_patch`/`glob`/`grep`/`bash` (persistent shell)/`todo`/`ask_user`/`present`, web, worktrees, LSP, Office, browser/CUA.
- **Agent:** turn/step loop, approvals, cancellation, step limit, subagents, shared token budget, tool allowlist.
- **External:** MCP stdio/HTTP with tools, resources, prompts and stdio sampling; `web_fetch`/`web_search`, background jobs.
- **Autonomy:** YAML workflows, agent teams with a task board, durable cron schedules with a lock.
- **Sandbox:** macOS Seatbelt, Linux Landlock + seccomp; Windows — AppContainer by default, fails closed when unavailable.
- **Interfaces:** TUI, HTTP/SSE + Web UI, ACP v1 stdio.

Tests: workspace nextest set on macOS/Ubuntu/Windows, separate desktop and web tests, web-e2e/plugin-smoke/approval-e2e and perf budgets — all in CI (main — 19.12.2026); the live DeepSeek tool loop was verified 12.11.2026.

**Where things stand now.** Desktop follows the official app's model: embedded
`dshr serve` (attach is an option), browser **Sign in with DeepSeek** (OAuth PKCE),
Settings in the web UI, provider and model from `config.yaml`; details —
[docs/DESKTOP.md](../DESKTOP.en.md). Cordis plugins — sidecar runtime, client
halves in slots, conformance **n=11**; contract — [docs/PLUGINS.md](../PLUGINS.en.md).
C-full is closed at the local owner-scope parity scope (rounds 106–114, t8 2026-12-16, t2–t4 2026-12-17: 38 official ui packages — 14 core and 24 feature, React 19.3.1, contract 1.2, shell-context, SlotMap/owner-renderer/store-seats, the official React shell by default on `/` and in desktop (Leptos is the `/legacy` fallback), conformance n=11); decisions and boundaries — [ADR-042](../adr/042-c-full-phase.en.md) and [COMPATIBILITY-GAPS](../COMPATIBILITY-GAPS.en.md).
Current UI screenshots (Settings, Connection, Quality, Market, Plugins) and the
1440×900/1280×800 dark/light matrix — [docs/screenshots/ui/README.en.md](../screenshots/ui/README.en.md).
No code rows remain open; B8 is closed by the native acceptance run on Windows Server 2019 x64 (VMware, non-elevated; [report](../reports/b8-native-2026-12-19.en.md)). The interactive macOS GUI passed the CUA check on 2026-12-19 (15/15; [report](../reports/macos-gui-2026-12-19.en.md)). Windows Authenticode is not planned (SignPath Foundation declined on 2026-12-16; personal use, unsigned), Apple Developer ID is not planned (personal use/ad-hoc), desktop differential updates — owner decision; Windows GUI smoke, federated reviews and specialized OS stands were closed on 2026-12-17; the optional Windows Authenticode pipeline remains if secrets appear;
the Windows sandbox was closed by rounds 342–346 (AppContainer, dedicated workspace,
app-local VC runtime) — [docs/TECH-DEBT.md](../TECH-DEBT.en.md).

---

## 2. What exactly we are building

DSH is **not a model**, but the harness around a model: the loop “request → tools → response”, the session log as the source of context, the plugin system, sandbox, approvals, subagents, MCP, TUI/Web/Desktop interfaces. The model comes from outside (DeepSeek API, OpenAI-compatible endpoint, local inference).

`dshr` is an independent **improved** implementation of the same product class: not a port of DSH Desktop, but a Rust-native rethinking of its concept (in detail — [docs/IMPROVEMENTS.md](../IMPROVEMENTS.en.md)).

Key differences from the reference:

- **One static binary** instead of Electron + Node + pnpm; no mandatory GUI.
- **TUI and headless are first-class surfaces**, Web/Desktop is an option.
- **WASM plugins** with a capability model for untrusted and portable code.
- **Compatibility with npm/Cordis DSH plugins** ([ADR-013](../adr/013-cordis-compat.en.md)): real `cordis` in a sidecar runtime, capability bus for `fs`/`net`/`exec`, hot reload, own npm resolver with CAS/lock and lifecycle policy; the client half — 38 official vendored ui packages (14 core + all 24 feature; React 19.3.1), contract `1.2` (`/v1/health.client_contract`), shell-context v1, the DSH catalog (122 slots with kind/scope/standard-kit plus legacy `panel`/`message.action`), SlotMap/owner-renderer/store-seats; the remaining 29 reference packages carry owner decisions (28 equivalent-in-shell, 1 external boundary AB-2), `/` and desktop serve the official React shell (t4), Leptos is the `/legacy` fallback. Contract, services and conformance — [docs/PLUGINS.md](../PLUGINS.en.md).
- **Native sandbox** and an event-sourced journal are part of the core, not wrappers.

```text
┌──────────────────────────────────────────────────────────────┐
│  CLI / TUI (ratatui)        HTTP+WS API        Web UI (T2)   │
├──────────────────────────────────────────────────────────────┤
│  Agent loop: turn → step → tool calls → turn end             │
│  ├─ System prompt assembly      ├─ Compaction / skills       │
│  ├─ Tool registry + approvals   ├─ Subagents / jobs          │
├──────────────────────────────────────────────────────────────┤
│  Session log (append-only, event-sourced, JSONL + SQLite)    │
├──────────────────────────────────────────────────────────────┤
│  Seams: LLM · FS · Shell · Sandbox · MCP · Plugins (WASM/Cordis) │
└──────────────────────────────────────────────────────────────┘
```

The key DSH principle we inherit: **“model-visible means logged”** — everything the model sees must be reconstructable from the session log. This provides resume, fork, replay, audit and testability.

---

## 3. Three scope levels (tiers)

| Tier | What it includes | Result | Estimate |
|---|---|---|---|
| **T1 — MVP** | LLM adapters (DeepSeek + OpenAI-compatible), agent loop, fs/shell/search tools, session log, resume, compaction, skills, subagents, jobs, web tools, approvals, TUI, headless mode, MCP client | A full local coding agent suitable for daily work | 4–6 mo |
| **T2 — v1** | Sandbox (macOS/Linux), plugins (WASM + Cordis compatibility), MCP server, Anthropic/Gemini LLM, HTTP/WS API, Web UI, SDK | A product comparable to DSH in the main scenarios | 7–11 mo (total) |
| **T3 — parity + improvements** | Workflows, schedules, agent teams, worktrees, LSP, Office, CUA/browser, telemetry, desktop shell (Tauri), ACP, UI plugin bridge | Parity with most DSH 0.2.x subsystems plus targeted improvements (size, startup, TUI, WASM) | 13–21 mo (total) |

Recommendation: **go through T1 → T2**, T3 — as needed. Full “everything at once” parity is the main project risk (see R1).

---

## 4. Plan documents

| Document | What is inside | When to read |
|---|---|---|
| [docs/PLAN.md](PLAN.en.md) | Strategy: principles, scope, phases M0–M7 (including M5b — Cordis compatibility), exit criteria, sprint plan, metrics, risks | Before starting and at every stage |
| [docs/ARCHITECTURE.md](../ARCHITECTURE.en.md) | Target architecture: crate workspace, key traits, turn/step flow, storage, plugins, DSH → Rust mapping, ADRs | Before writing code |
| [docs/ROADMAP.md](ROADMAP.en.md) | Task decomposition with DoD and estimates | For sprint planning |
| [docs/IMPROVEMENTS.md](../IMPROVEMENTS.en.md) | How the improved implementation differs from DSH Desktop: 10 improvements, target metrics, trade-offs | Before choosing scope |
| [docs/PROVIDER-VERIFICATION.md](../PROVIDER-VERIFICATION.en.md) | Live DeepSeek verification: Anthropic Messages wire, auth, streaming, tool round-trip | Before M1 |
| [docs/API.md](../API.en.md) | HTTP API, SSE, JSON-RPC, Web UI | For integrations and the SDK |
| [docs/WORKFLOWS.md](../WORKFLOWS.en.md) | YAML step DAGs, templates, runs | For multi-agent scenarios |
| [docs/TEAMS.md](../TEAMS.en.md) | Task board, claim, dependencies, workers | For parallel teams |
| [docs/SCHEDULES.md](../SCHEDULES.en.md) | Cron, run-due, daemon, autonomous sessions | For recurring tasks |
| [docs/MCP.md](../MCP.en.md) | stdio/HTTP MCP, resources, plugin add | For external tools |
| [docs/OFFICE.md](../OFFICE.en.md) | docx/xlsx/pptx reading and creation | For documents |
| [docs/BROWSER.md](../BROWSER.en.md) | Chrome/CUA: navigation, screenshots, actions | For the browser |
| [docs/SEARCH.md](../SEARCH.en.md) | Gate, benchmark, FTS5, reindex | For search |
| [docs/PLUGINS.md](../PLUGINS.en.md) | WASM ABI, manifests, sidecar, client half (slots/regions, bridge) | For extensions |
| [docs/TELEMETRY.md](../TELEMETRY.en.md) | OTLP/HTTP, env, spans | For observability |
| [docs/ACP.md](../ACP.en.md) | ACP v1: sessions, prompt, cancel, permissions | For editors |
| [docs/COMPATIBILITY.md](../COMPATIBILITY.en.md) | Capability and gap matrix | For parity assessment |
| [docs/DEVELOPMENT.md](../DEVELOPMENT.en.md) | Commands, CI, tests | For development |
| [docs/SERVER.md](../SERVER.en.md) | Auth, rate-limit, API | For the server |
| [docs/SDK.md](../SDK.en.md) | Rust SDK: sessions, turn, SSE | For integrations |
| [docs/INSTALL.md](../INSTALL.en.md) | Prebuilt binaries, Homebrew, systemd/launchd, Docker | For installation |
| [docs/WINDOWS.md](../WINDOWS.en.md) | Windows NSIS installer: installation, verification, building from source | For Windows users |
| [docs/RELEASE.md](../RELEASE.en.md) | Archives, SHA256SUMS, Ed25519 signature, provenance | For releases |
| [docs/CONFIG.md](../CONFIG.en.md) | Layers and `ui.language` | For configuration |
| [docs/QUALITY.md](../QUALITY.en.md) | Answer quality out of the box: defaults, what the project must add, how to measure | Before configuring and tuning |
| [docs/DESKTOP.md](../DESKTOP.en.md) | Tauri, tray, profiles, PWA, diagnostics | For desktop |
| [docs/PARITY.md](../PARITY.en.md) | Parity matrix with DSH Desktop | For parity planning |
| [docs/LSP.md](../LSP.en.md) | LSP config, tools, limitations | For code navigation |
| [docs/formal/](../formal/README.en.md) | TLA+ models and Anneal/Lean verification of the approvals decision core | Before changing protocols/policy |
| [docs/TECH-DEBT.md](../TECH-DEBT.en.md) | Technical debt register and priorities | For planning |
| [docs/LIMITATIONS.md](../LIMITATIONS.en.md) | Honest limitations: what we can and cannot do, what we need from the user | Before making a decision |
| [docs/adr/](../adr/README.en.md) | Architecture Decision Records 001–051 | When changing contracts |

---

## 5. Top-level estimates

Estimates in **ideal engineering days** (1 day = 6–8 hours of pure work), calendar = ID / 3.5 per week + 15% buffer (≈60–75% utilization with agent support).

| Stage | Content | Ideal days | Calendar |
|---|---|---|---|
| M0 | Skeleton: workspace, CI, config, CLI, logs | 3–5 | 1–1.5 wk |
| M1 | LLM layer, headless chat, session log, replay | 10–16 | 3–4 wk |
| M2 | Tools, agent loop, approvals, TUI | 15–20 | 4–6 wk |
| M3 | Prompt, resume/fork, search, compaction, skills | 10–15 | 3–4 wk |
| M4 | MCP, web, jobs, subagents | 10–15 | 3–4 wk |
| **T1 total** | | **48–70** | **4–6 mo** |
| M5 | Sandbox, plugins, config composition | 15–25 | 4–7 wk |
| M5b | npm/Cordis compatibility (runtime pack, shim, conformance) | 12–18 | 3–5 wk |
| M6 | Server API, Web UI, SDK | 15–25 | 4–7 wk |
| **T2 total** | | **90–138** | **7–11 mo** |
| M7 | Parity: workflows, schedules, teams, LSP, CUA, desktop | 84–145 | 7–11 mo |

Estimate error: **±50%** until M1 is complete, then ±25%.

---

## 6. Success criteria

1. **Daily usability:** the agent goes through the scenario “read the task → find the code → change it → run tests → show the diff” without manual intervention, with approvals on writes.
2. **Determinism:** any run is reproducible from a cassette (recorded LLM stream) byte-for-byte at the session log level.
3. **Security:** no write/command is executed without a policy; the sandbox escape suite is green at the documented enforcement level; secrets do not get into logs.
4. **Extensibility:** a new tool — one crate + registration, without changing the core; a new provider — one adapter.
5. **Performance:** time to first token < 1 s on top of the provider; harness overhead per turn < 50 ms (p95), excluding model calls.

---

## 7. Glossary

| Term | Meaning |
|---|---|
| **Turn** | One user turn: from input until the moment the agent has nothing left to do. |
| **Step** | One model request + all tools called in it. Turn = 0..N steps. |
| **Seam** | A replaceable capability: an interface declaration + provider + consumer. |
| **Session log** | Append-only session event log — the source of context for the model. |
| **Approval** | A one-time user confirmation of a dangerous action. |
| **Profile / bundle** | Plugin composition: a profile is a named set, a bundle is a shipped set of configuration lines. |
| **Skill** | A directory with `SKILL.md`, loaded into context on demand. |
| **Reasoning effort (level)** | A local name for the reasoning budget (`off`…`max`) chosen by the user; stored as `model.reasoning_effort` in `config.yaml`. |
| **Provider default** | An empty level: the key is removed, the request goes without a reasoning parameter — the model provider decides. |
| **Wire value** | What stands to the right of the level in `models.yaml` (`reasoning_efforts.<level>`), e.g. `high` or `max`; that is exactly what goes into the request, without remapping. |
| **Offered levels** | Levels declared by the model: only they are shown in the selector and validated by the API; no metadata — no control. |

---

## 8. Quick start

```sh
cargo build
./target/debug/dshr --version
./target/debug/dshr doctor
./target/debug/dshr config show --schema

# живой прогон: нужен DSH_DEEPSEEK_TOKEN или DEEPSEEK_API_KEY
./target/debug/dshr run "Explain the repository layout"

# с инструментами и авто-approval (осторожно: разрешает bash)
./target/debug/dshr run --danger "Create hello.txt and read it back"

# интерактивный TUI
./target/debug/dshr tui
./target/debug/dshr prompt

# workflow и team из .dshr/workflows / .dshr/teams
./target/debug/dshr run --danger "use workflow review with input '.'"
./target/debug/dshr run --danger "use team release"

# расписания
./target/debug/dshr schedule add --name nightly --cron "0 0 2 * * *" --prompt "Run nightly checks"
./target/debug/dshr schedule run-due

# сервер + Web UI
./target/debug/dshr serve --port 55678
# открыть http://127.0.0.1:55678 — loopback-сессия авторизуется cookie автоматически

# плагины (MCP)
./target/debug/dshr plugin add fs --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
./target/debug/dshr plugin list

# сессии
./target/debug/dshr sessions fork <id> --at 5
./target/debug/dshr sessions rewind <id> --turn 1
./target/debug/dshr sessions search "hello" --json

# офлайн-прогон по кассете
./target/debug/dshr run --cassette cassette.json "hi"

# dedicated workspace для OS-песочницы (Windows AppContainer):
# git-клон или копия без target/node_modules, исходный репозиторий не трогается
./target/debug/dshr sandbox create ~/src/project
./target/debug/dshr sandbox list

# сессии
./target/debug/dshr sessions list
./target/debug/dshr sessions show <session-id>
./target/debug/dshr sessions export <session-id> --format markdown
```

Tree:

```text
crates/core           ids, DshrError, redaction
crates/config         слои defaults < profile < user < patch
crates/llm            Message/StreamChunk/SSE/assembler/provider trait
crates/llm-deepseek   Anthropic Messages (DeepSeek)
crates/llm-openai     OpenAI-compatible (RouterAI и др.)
crates/llm-mock       cassette replay + mock SSE server
crates/session        события, derive_messages, проекции
crates/session-jsonl  append-only JSONL, repair, export
crates/tools          registry + read/write/edit/glob/grep/bash/todo/present
crates/agent          turn/step loop, approvals, observers
crates/prompt         секции промпта, AGENTS.md, детерминизм
crates/skills         discovery, каталог, skill tool
crates/compaction     оценка токенов и суммаризация
crates/mcp            MCP stdio-клиент и адаптеры инструментов
crates/jobs           фоновые процессы и job_* инструменты
crates/sandbox        политика, Seatbelt и Landlock
crates/server         HTTP/SSE API, JSON-RPC и встроенный UI
crates/workflow       YAML-DAG шагов через субагентов
crates/team           общая доска задач и конкурентные воркеры
crates/schedule       durable cron-расписания
crates/search         FTS5-индекс сессий
crates/wasm           WASM-плагины
crates/acp            ACP v1 stdio-сервер
crates/i18n           TUI ru/en
crates/sdk            типизированный HTTP/SSE клиент
crates/office         docx/xlsx/pptx
crates/browser        headless Chrome CUA
crates/lsp            LSP-клиент и инструменты навигации
crates/tui            ratatui terminal UI
crates/web            Leptos CSR web UI — `/legacy` fallback (trunk); official React shell assets — crates/server/assets/next
crates/desktop        Tauri v2 desktop shell over dshr serve
crates/cordis         JS/npm plugin sidecar (Cordis prototype)
crates/cli            run, tui, prompt, sessions, doctor, config show
.github/workflows     fmt, clippy, nextest, deny, coverage
docs/adr              001–047
```

## 9. What's next

The current post-parity backlog (P0/P1) — [POST-PARITY](POST-PARITY.en.md):
settings Account/General (✅ rounds 193, 198) / Agent presets (✅ round 194), plugin
versions/updates (✅ round 195), queue/plan docks (✅ round 192), auto review
(✅ round 196), PDF/arbitrary attachments (✅ round 197), desktop updater (✅ round 199).
Notarization is not required: the project is used personally and distributed with
an ad-hoc signature (owner's decision).

After parity (rounds 200–215): the follow-up queue is persisted and
executed by the **server** (survives reload/restart, order and items are
editable), session search/rename/delete, transcript export to
Markdown, message copy, the `Cmd/Ctrl+K` palette, composer drafts and
pasting files from the clipboard. Host services `llm` (NDJSON stream), read-only `conversation`,
`sessionPersistence`/`sessionQuery`, `jobs`, `agentPresets`,
`agentDefaultModel`, `pluginPackages`, `workspaceRegistry` are implemented;
`credentials`/`approval` remain fail-closed, client-side services
(`attachments`/`inputTriggers`/`directoryPicker`/`connection`) are not emulated by the sidecar.

Closed in round 116: the first release `v0.1.0` and the GHCR tap — bottles in GHCR, tap
`maximusmakarov/homebrew-dshr`, `brew fetch` verified
([RELEASE §Tap](../RELEASE.en.md#tap)).

**Remaining (owner decisions / accepted boundaries, not open debt):**
1. Cordis compatibility: the runtime pack, own pnpm-compatible resolver/CAS/lock, lifecycle policy (opt-in only), native addons opt-in, the mutating `configEditor` (layers/revisions/migrations), thread/projections and the client runtime (C-full at local owner-scope parity; 38 official ui packages, the official React shell by default) are closed — conformance n=11 ([CONFORMANCE](../CONFORMANCE.en.md)); accepted boundaries — the upstream pnpm manager (CLI equivalent), per-agent skills, client-only services (`attachments`/`inputTriggers`/`directoryPicker`/`connection`), 29 reference packages with owner decisions, manual golden diff; no official DeepSeek index, HTTP/lifecycle opt-in only, signing B1/B2 not planned — [docs/COMPATIBILITY-GAPS.en.md](../COMPATIBILITY-GAPS.en.md), [docs/FULL-PARITY-PLAN.en.md](FULL-PARITY-PLAN.en.md) and [docs/TECH-DEBT.en.md](../TECH-DEBT.en.md).
2. Desktop: tray and auto-update ✅ round 199 (the `.app` bundle builds); the Windows NSIS installer is built by the release pipeline and documented in [docs/WINDOWS.md](../WINDOWS.en.md); Windows builds are Authenticode-signed when release secrets are configured; differential updates are deferred by the owner.
3. Windows: AppContainer is closed and verified on a real Windows 11 VM (rounds 342–346); direct launch on a very large tree remains a documented boundary — the supported path is `dshr sandbox create`.
4. `web_fetch` distillation — a hypothesis with a gate in Deferred, not debt: reopen only via `scripts/web-fetch-distill-gate.py` on real traffic.

There are no open code rows in [TECH-DEBT](../TECH-DEBT.en.md); no external blockers remain — B1/B2 decisions and B3/B4/B7 closures are in [COMPATIBILITY-GAPS](../COMPATIBILITY-GAPS.en.md).

Exit criteria — [docs/PLAN.md §5](PLAN.en.md#5-phases), tasks — [docs/ROADMAP.md](ROADMAP.en.md).
