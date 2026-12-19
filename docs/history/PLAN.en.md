[Русский](PLAN.md) | English

# Master development plan for `dshr` — an improved Rust implementation of DeepSeek Harness

Version 1.0 · 12.11.2026 · reference DSH 0.2.2-rc.2

---

## 1. Goal and context

### 1.1. Goal

Create a standalone **improved** Rust implementation of the DeepSeek Harness concept in the "agent harness" layer: the turn/step loop, tools, session journal, permissions and sandbox, MCP, subagents, TUI/Web interfaces, plugins.

This is not a port of `dsh-desktop`: we preserve the product ideas (thin host, "everything is a plugin", journal as truth), but remove Electron/Node/pnpm, make one binary, TUI/headless first-class, WASM plugins and preserve compatibility with DSH plugins. Full rationale and metrics — [IMPROVEMENTS.md](../IMPROVEMENTS.en.md).

### 1.2. Why this makes sense

- **Rust provides** predictable performance, a small binary, safe concurrency, native bindings to OS sandboxes (seatbelt/landlock/seccomp/Job Objects), convenient packaging.
- **DSH proves the architecture**: everything is decomposed into seams, there is no privileged core module. Such an architecture can be reproduced in any language.
- **Niche**: a harness in Rust is needed where a single static binary, no Node runtime, a strict sandbox and embedding into other products matter.
- **Improvement, not a copy**: the same product class with less size, memory and startup time; TUI and headless without a GUI; a WASM tier for untrusted code while preserving Cordis/npm compatibility (see [IMPROVEMENTS.md](../IMPROVEMENTS.en.md)).

### 1.3. What is NOT a goal

- Model training/inference. `dshr` is an orchestrator; the model comes via API or from a local runtime (llama.cpp/candle) as a separate provider.
- A byte-for-byte port of DSH Desktop code, its prompts, UI texts and brand.
- Electron/Chromium and a mandatory GUI: the desktop shell is an optional Tauri add-on over `dshr serve`.
- Full compatibility of DSH client UI plugins (React components as a shell contract) is out of scope; Cordis host plugins get a separate runtime, UI via the regional iframe bridge ([ADR-013](../adr/013-cordis-compat.en.md)). The enabler `dsh.client.runtime` (round 77) lets the half bring its own UI stack, including React, the tier B PoC `dsh.client.host_modules` (round 78) — optionally take React 19.3.1 and a module table from the host as one immutable artifact, C-lite (round 79) — React slot components with host-hooks/`ctx.get('sessions')` and a partial design-system shim for simple UI plugins, round 80 — bridge services (`ctx.get('slots')`/`locale`, `ctx.inject`, diagnostics `__DSHR_LAST_ERROR__`) and conformance n=2 (`dsh-remote@1.1.2`), round 81 — React contract refinements (types `React.memo`/`forwardRef`, keyed-ids, `ctx.locale.register` + `t()`, `ctx.interval`/`ctx.timeout`), a primitives shim of 7 components and conformance n=4 (`@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`), round 82 — conformance n=6 (`dsh-session-superagent@0.10.12` — composer dock, `dsh-mnemon@0.5.46` — a large multi-region and reference slot surface `subscribe`/`getVersion`/`entriesOfSlot`), round 83 — conformance **n=9**, i.e. the ADR-013 §6 target range (8–12 real plugins) is closed (`dsh-plugin-market@1.2.2` — sidebar, `dsh-plugin-codegraph-panel@0.6.5` — settings panel, `@goodandready/dsh-plugin-notify@0.4.9` — plugins page rows), round 84 — **C1**: host HTTP plugin routes work end-to-end (loopback sidecar server, allowlist proxy of the dshr server, `connect-src` to the server origin for frames with `host_modules`) with recorded leftovers (`sessions`/`sessionProjections` services, SSE/WebSocket/streaming, no authentication on plugin routes), round 85 — **C2**: the design-system shim expanded from 7 to 30+ exports based on actual imports of real plugins (components `Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`Menu`/`MenuSurface`/`Modal`/`Toast`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`PathLabel`/`TextShimmer`, named `Icon*` with Proxy-fallback, `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`) and conformance n=11 (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI remained inert without the host services `pluginManager`/settings), round 86 — C1 hardening: prefix routes (exact wins), a live `routes` table in `GET /v1/plugins/status`, an MCP pseudo-tool filter and a loopback-only policy for plugin routes with opt-in `--allow-lan-plugin-routes`; round 87 — **C1.1**: the `sessions`/`sessionProjections` services in the sidecar from the server's internal snapshot (`/v1/internal/session-snapshot`, refresh every 5 s), so usage routes of real plugins compute statistics over dshr sessions (projections simplified, session content not bridged), round 89 — **C1.2**: seat `inject` in slot registrations, Cordis generators in `slots.inject`/`ctx.inject`/`ctx.effect` and the host service `configForms` (an in-memory writable form in the frame, a file-based one in host halves), so the settings UI of `dsh-plugin-studio`/`dsh-plugin-debugging` actually renders (studio — tabs in Settings, debugging — a card in Plugins), round 91 — **C1.3**: slot contract per the generated DSH catalog (122 slots with `kind`/`scope`/standard-kit; `SlotCore` rules — undeclared/keyed/chain/duplicate, shadowing-winners, `children` declarations, deferred `ctx.slots.inject`, standard-kit + `ownerProps`, `ctx.slots.spec(key)`); round 92 (**C1.4**) aligned the host services `webServer`/`ctx.baseUrl`/`configForms` with the reference contract, round 93 (**C2.1**) ported the design-system atoms and all 204 icons from the reference sources, round 94 (**C2.2**) — full `Tooltip` (placement-engine, `ShortcutKeys`, `input-modality`), and round 95 (**C2.3**) — the core of `Menu`/`MenuItemButton` (rows/selection/aria, reserve-icon, `ShortcutKeys`, footer/`children` rows, one-level submenu, keyboard walk, dismissal, `usePointerGrace`/`focusWithoutRing`, portal positioning; total runtime artifact 405 323 bytes), round 96 (**C2.4**) — reference submenu page-layout (side card or single-page with a non-selecting back-row `data-menu-back` and Escape/ArrowLeft to the parent), 200-ms hover grace between cards and `MenuGroup`/`observeStickyMenuGroups` (total runtime artifact 415 972 bytes), and round 97 (**C2.5**) — reference `JsonBlock` and an API-compatible dependency-free GFM subset `MarkdownText` (total runtime artifact 424 801 bytes), and rounds 98–101 — C2.6 submenu mechanics (side-card/single-page by measured width, `fixed` positioning with flip/clamp, `activeList` keyboard routing, Escape/ArrowLeft to the parent, 200-ms hover grace, `data-menu-back`), C3.1 store-seats (`@deepseek-ai/dsh-client-store` in the module table: `createSnapshotStore`/`defineStore`/`shallowEqual`; `store: handle|factory`, framework-owned instance on a scope-key, `useStore(selector, eq)` + baked `actions`, inject arguments `(sessionId, actions)`), C1.5 fallback routes (`webServer.registerFallback`, one place) and ownerProps plumbing (`?ownerProps={...}` → `frame.ownerProps` → props after store/seat share; total runtime artifact — 430 139 bytes), and round 102 (C4.1) added the shell chat/turn model (turn ordinal in `data-turn` and owner share), owner shares of three real render sites (`sidebar.session.action`, `message.action` for user, `composer.actions`) and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`), so what remains is the upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming), renderer semantics, `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions without a callback bridge, per-frame chain filtering and the full chat-view for `conversation.chat.node`); full React compatibility (full design-system, React context, SlotMap leftovers: `hoc` nesting, renderer semantics; chain election and owner shares of three sites are scheduled in C4.1; store seats closed in C3.1) — [ADR-040](../adr/040-react-client-half.en.md) (Proposed, C-full is an owner decision, not a C-lite leftover; per [ADR-041](../adr/041-c-full-decision.en.md) deferred, then pointed increments).
- 1:1 parity with DSH on every experimental feature (voice, translation, liveshare, CUA) — only on explicit request.

---

## 2. Principles

| № | Principle | Implementation consequence |
|---|---|---|
| P1 | **Model-visible means logged** | Any input to the model is a journal event. `derive_messages()` is the only path that builds history. |
| P2 | **Seams instead of a core** | LLM, FS, shell, sandbox, MCP, tools are traits + providers. The core knows nothing about concrete implementations. |
| P3 | **Fail-closed** | An unknown policy, a sandbox error, a missing approval → denial, not "allow just in case". |
| P4 | **Test determinism** | Cassette replay + mock server. No test requires a live network. |
| P5 | **One journal writer** | Event writing is serialized; readers use a broadcast subscription. |
| P6 | **Small crates, explicit dependencies** | Dependencies point only downward: `ui/server → agent → tools/session/llm → core` (the arrow means "depends on"). |
| P7 | **Extensibility without patching the core** | A new tool/provider/command is registration, not editing the loop. |
| P8 | **Secure by default** | Read-only start, writes only in the workspace, network/secrets by explicit policy. |
| P9 | **Observability** | `tracing` + OTLP, session/step/call identifiers in all logs. |
| P10 | **Compatibility by capabilities, not bytes** | Import/export of DSH sessions is optional, via an adapter, not as the primary format. |

---

## 3. Architectural strategy (brief)

Full diagram — in [ARCHITECTURE.md](../ARCHITECTURE.en.md). Here are three decisions that determine everything else.

### 3.1. Event sourcing instead of a "message array"

DSH stores a session as a typed append-only log (`SessionEvent`), from which the model history is derived. We do the same:

- events: `turn/start`, `user/message`, `assistant/message`, `tool/call`, `tool/result`, `turn/end`, `compaction/*`, `permission/*`;
- projections: `messages`, `timeline`, `usage`, `todo`, `jobs`;
- resume/fork/replay come for free from the journal.

### 3.2. Four levels of extensibility

| Level | Mechanism | Example |
|---|---|---|
| Compiled | Crate + registration in composition | Built-in tools, providers |
| Dynamic | WASM component (wasmtime), capability-grants | Third-party tools/hooks without rebuild |
| Compatible | Cordis runtime (JS): real `cordis` + npm packages, builtins via capability bus | Existing DSH plugins, TS development, HMR |
| External | MCP (stdio/HTTP), sidecar JSON-RPC | Third-party tool servers, plugins in any language |

All four tiers live under one seam `PluginRuntime`: a single manifest, capability model, lifecycle (health-check, hot replacement, rollback), one contribution registry and one audit. A tool or command of any tier is visible to the others through the host mediator. Compatibility decision — [ADR-013](../adr/013-cordis-compat.en.md).

### 3.3. One engine — several surfaces

TUI, headless and the HTTP API use the same `AgentHandle` and event subscription. The UI does not affect logic; the server is a thin adapter.

---

## 4. Scope: feature matrix

Legend: **T1** — MVP (4–6 months), **T2** — v1 (7–11 months, including M5b), **T3** — parity + improvements (13–21 months). `—` — not planned. DSH column: ✓ — confirmed by 0.2.2-rc.2 documentation, "partial" — support is limited or unconfirmed.

T1/T2 columns are the original plan; **T3 is the actual state as of 15.11.2026**: ✅ closed and verified,
⚠️ partially closed (the limitation is stated in the row), ⏸ deliberately deferred/blocked by an external condition.

| Capability | DSH | T1 | T2 | T3 (actual) |
|---|---|---|---|---|
| LLM: DeepSeek Messages, OpenAI-compatible | ✓ | ✓ | ✓ | ✅ DeepSeek (Anthropic wire) + OpenAI-compatible |
| LLM: Anthropic, Gemini, local | partial | — | ✓ | ⚠️ separate Anthropic/Gemini adapters and local runtimes are not set up; the Anthropic-compatible wire is used by DeepSeek |
| Streaming, reasoning content, usage | ✓ | ✓ | ✓ | ✅ |
| Agent loop turn/step, cancellation | ✓ | ✓ | ✓ | ✅ |
| Tools: fs (read/write/edit), glob, grep | ✓ | ✓ | ✓ | ✅ + `apply_patch` (DSH format) |
| Tools: bash (incl. persistent), jobs | ✓ | bash, jobs | ✓ | ✅ persistent bash on Unix, durable jobs |
| Tools: web_search / web_fetch | ✓ | ✓ | ✓ | ✅ (SSRF guard) |
| Tools: todo, ask_user, present | ✓ | ✓ | ✓ | ✅ `ask_user` in TUI/Web/ACP |
| Tools: subagent, workflow | ✓ | subagent | ✓ | ✅ + teams |
| Tools: schedule, goal, skill, terminal | ✓ | skill | — | ⚠️ schedule/skill/terminal shims exist, no separate `goal` tool |
| Session journal, resume, list, export | ✓ | ✓ | ✓ | ✅ |
| Fork, rewind, session search (FTS) | ✓ | ✓ | ✓ | ✅ FTS5 |
| Compaction (context compression) | ✓ | ✓ | ✓ | ✅ live gate 100k |
| Approvals + permission policies | ✓ | ✓ | ✓ | ✅ |
| OS sandbox (Seatbelt / bwrap+Landlock / ACL) | ✓ | — | macOS/Linux | ⏸ macOS Seatbelt, Linux Landlock+seccomp — ✅; Windows AppContainer — enabled by default |
| MCP client (tools/resources) | ✓ | ✓ | ✓ | ✅ stdio/HTTP, resources, prompts, sampling, elicitation, OAuth refresh |
| MCP server | — (client) | — | ✓ | ✅ |
| Subagents (spawn/fork, tree, messages) | ✓ | ✓ | ✓ | ✅ |
| Background jobs (jobs) | ✓ | ✓ | ✓ | ✅ durable |
| Skills (`SKILL.md`) | ✓ | ✓ | ✓ | ✅ |
| Plugins: WASM + Cordis compatibility + sidecar | Cordis/TS | — | ✓ (host half) | ⚠️ WASM + Cordis sidecar + host half ✅; the client half is an eager registry frame + iframe per slot, the DSH 0.2.2-rc.2 catalog (since round 91 — 122 slots with `kind`/`scope`/standard-kit; plus legacy `panel`/`message.action`, 124 keys in total) is spread across 17 shell regions, an unknown name falls back to a panel (round 76); since round 77 — experimental `dsh.client.runtime` (the half brings its own module table/React), since round 78 — tier B PoC `dsh.client.host_modules` (React 19.3.1 and a module table from the host); C-lite (rounds 79–85): with host React, `ctx.slots.register(entry, Component)` — a React component with host-hooks (`useTheme`/`useSession`/`useSessions`/`useHostState`/`wide`) and `ctx.get('sessions')`, services `ctx.get('slots')`/`ctx.get('locale')`/`ctx.inject`, diagnostics `__DSHR_LAST_ERROR__`, design-system primitives `@deepseek-ai/dsh-client-ui-primitives` (since round 93, C2.1 — reference port: atoms and all 204 icons from `deepseek-ai/deepseek-harness` @ `39163dd`; since round 94, C2.2 — full `Tooltip`; since round 95, C2.3 — the core of `Menu`/`MenuItemButton`; since round 96, C2.4 — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`; since round 97, C2.5 — reference `JsonBlock` and an API-compatible dependency-free `MarkdownText` subset; rounds 98–101 — C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback routes and ownerProps plumbing; total runtime artifact 430 139 bytes), the bridge React contract (types `React.memo`/`forwardRef`, keyed-ids `<slot>:<key>`, `locale.register`/`t()`, `ctx.interval`/`ctx.timeout`) and eleven real DSH plugins in conformance (n=11, the ADR-013 §6 goal exceeded); since round 84 — **C1**: host HTTP plugin routes work (sidecar server + allowlist proxy, `connect-src` origin for opt-in frames), the real host half of `@kt11/dsh-deepseek-balance` answers with its own JSON, and round 86 (C1 hardening) added prefix routes (exact wins), `routes` in `GET /v1/plugins/status`, an MCP pseudo-tool filter and a loopback-only policy with opt-in `--allow-lan-plugin-routes`; round 87 — **C1.1**: `sessions`/`sessionProjections` services from the server's internal snapshot (usage routes of real plugins compute statistics over dshr sessions; delay ≤ 5 s, projections simplified); leftovers — streaming, no authentication on plugin routes; since round 85 — **C2**: the design-system shim grew from 7 to 30+ exports (components, named `Icon*` with Proxy-fallback, `writeClipboard`, hooks), conformance n=11 — `dsh-plugin-debugging`/`dsh-plugin-studio` activate without errors, their settings UI was inert without the host services `pluginManager`/settings, but since round 89 (C1.2) it renders via seat `inject` and `configForms` and degrades honestly; round 91 (C1.3) — slot contract per the reference DSH catalog (122 slots, `SlotCore` rules, children/deferred inject, winners, standard-kit + ownerProps), round 92 (C1.4) — host services `webServer`/`ctx.baseUrl`/`configForms` per the reference contract (route rules and origin accessors, `file://` baseUrl, snapshot with numeric revision and `set`/`unset`; `registerFallback`/`registerUpgrade` not supported), round 93 (C2.1) — design-system atoms and all 204 icons ported from the reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`), total runtime artifact at the end of the round 375 894 bytes, and round 94 (C2.2) — full reference port of `Tooltip` (placement-engine, `ShortcutKeys`, `input-modality`; artifact 387 613 bytes), and round 95 (C2.3) — the core of `Menu`/`MenuItemButton` (artifact 405 323 bytes), and round 96 (C2.4) — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (artifact 415 972 bytes), and round 97 (C2.5) — reference `JsonBlock` and an API-compatible dependency-free GFM subset `MarkdownText` (artifact 424 801 bytes), and rounds 98–101 (C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback routes and ownerProps plumbing) — 430 139 bytes, and round 102 (C4.1) added the shell chat/turn model (turn ordinal in `data-turn` and owner share), owner shares of three real render sites (`sidebar.session.action`, `message.action` for user, `composer.actions`) and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`); what remains is the upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming), renderer semantics, `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions (no callback bridge), per-frame chain filtering (multiple `select === true` render multiple frames) and the full chat-view for `conversation.chat.node`; full React compatibility (full design-system, React context, SlotMap leftovers: `hoc` nesting, renderer semantics; chain election and owner shares of three real sites are scheduled in C4.1 (round 102); store seats closed in C3.1) — C-full ADR-040 |
| Profiles/bundles/config patches | ✓ | basic | ✓ | ✅ |
| TUI | ✓ | ✓ | ✓ | ✅ |
| Headless / one-shot | ✓ | ✓ | ✓ | ✅ |
| HTTP/WS API | ✓ | — | ✓ | ✅ |
| Web UI (chat, diff, approvals) | ✓ | — | ✓ | ✅ chat/stream/cards/approvals (e2e), diff preview (`-old`/`+new`) and provider settings dialog (route/model/base_url, no keys) |
| Desktop (Tauri) | Electron | — | — | ⚠️ macOS `.app`+DMG ✅; Linux deb/tar.gz and Windows zip + NSIS installer build |
| SDK (JSON-RPC, Python/TS) | ✓ | — | ✓ | ✅ |
| ACP | ✓ | — | — | ✅ v1 (sessions, permissions, fs, terminal, MCP, elicitation) |
| Workflows (scripted multi-agent scenarios) | ✓ | — | — | ✅ |
| Schedules (cron) | ✓ | — | — | ✅ durable queue |
| Agent Teams, worktrees | ✓ | — | — | ✅ |
| LSP, Office, CUA/browser | ✓ | — | — | ✅ |
| OTel/telemetry | ✓ | — | — | ✅ OTLP/HTTP |
| i18n (ru/en) | ✓ | ru | ru/en | ✅ TUI/CLI, help and runtime messages ru/en; error texts are intentionally en, `--json` is language-independent |
| Plugin market | ✓ | — | — | ⚠️ catalog with categories/search/card, installation, reviews in home; no shared server-side reviews database |
| Eval suite and perf gates (M7 DoD) | — | — | — | ✅ 10 tasks + token budget, §20 perf budgets in CI |
| Reproducible builds/distributions | ✓ | — | — | ✅ archives and binary are reproducible, brew formula/bottles exist, GHCR index `0.1.0` with all platforms and the `homebrew-dshr` tap verified on the release; notarization (Developer ID) not required (owner decision 2026-12-17) |

---

## 5. Phases

General rule: **a phase does not start until the exit criteria of the previous one are met**, except for research running in parallel. Estimates are in ideal days (ID); calendar = ID / 3.5 per week + 15% buffer (see [README §5](README-full-2026-12-19.en.md#5-top-level-estimates)).

### M0 — Foundation (3–5 days)

**Status:** completed 12.11.2026.

**Content**
- Cargo workspace, `rust-toolchain.toml` (stable, edition 2024), linters: `clippy -D warnings`, `rustfmt`, `cargo-deny`.
- CI: GitHub Actions (macOS/Ubuntu/Windows), cache, `cargo nextest`, coverage.
- CLI skeleton (`clap`): `dshr --version`, `dshr doctor`, `dshr config show`.
- Config: YAML + JSON Schema (`schemars`), layers `defaults < profile < user < --patch`, paths `~/.dshr/`.
- Logs `tracing` (JSON), error codes (`thiserror`), `Result` alias.
- `docs/adr/` + ADR template, `CONTRIBUTING.md`, `LICENSE` (MIT/Apache-2.0 dual).

**Exit criteria**
- `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` green in CI on three OSes.
- `dshr doctor` prints version, paths, provider availability and sandbox backend (backend name and availability: `seatbelt`/`landlock`/`appcontainer`, since round 342).
- `dshr config show` assembles the config from four layers; golden test for precedence.

### M1 — LLM + journal + headless (10–16 days)

**Status:** completed 12.11.2026.

**Content**
- `dshr-llm`: `Message`, `ContentBlock` (text/thinking/tool_use/tool_result/image), `StreamChunk`, `Request`, `Usage`, `Capabilities`.
- Adapters: DeepSeek **Anthropic Messages** (`/anthropic/v1/messages`, auth `x-dsh-auth-token` for account mode and API-key), OpenAI-compatible (RouterAI/gateways); retry/backoff, timeouts, cancellation, error classification.
- Model catalog `GET /models` with the same auth, TTL cache and fallback; SSE parser with `ping`, `content_block_*`, `message_delta/stop`.
- Mock server + cassette record/replay (recording SSE to JSON, stripping auth headers, playback without network).
- `dshr-session`: events, `derive_messages()`, JSONL storage (append, fsync, tail repair), `SessionHeader`.
- CLI: `dshr run "…"` (one-shot, stream to stdout), `--session`, `--model`, `--json`.
- `dshr sessions list|show|export`.

**Exit criteria**
- 20+ tests: SSE parser, retries, cancellation, event round-trip (proptest), corrupted tail repair.
- `dshr run` on a cassette produces an identical journal on a repeat run.
- An unfinished session after `kill -9` opens and continues.
- Live smoke (optional, `DSH_DEEPSEEK_TOKEN`): `/models` + Messages + streaming + tool round-trip — see [PROVIDER-VERIFICATION.md](../PROVIDER-VERIFICATION.en.md).

### M2 — Tools + loop + TUI (15–20 days)

**Status:** closed. Core — 12.11.2026; `apply_patch`, `ask_user`, persistent bash, diff-view and the eval suite (10 tasks + token budgets, CI job `evals`) were moved.

**Content**
- `dshr-tools`: registry with scoped registration, JSON Schema (`schemars` + `jsonschema`), pipeline `pre → execute → post`, output limits, spill to file, concurrency with a semaphore.
- Tools: `read`, `write`, `edit` (unique replacement), `apply_patch`, `glob`, `grep` (`ignore`), `bash`, `todo`, `ask_user`, `present`.
- `dshr-agent`: turn/step state, tool-call batches, repeated requests, max steps, cancellation, tool errors as results.
- Approvals: modes `read-only | workspace-write | danger`, rules by tool/command pattern, audit events, "remember choice".
- TUI (`ratatui`): streaming, call cards, diff, approval modal, session selection, cancel with `Esc`, jobs panel.
- Demo scenario: "find a bug → fix → run tests → show diff".

**Exit criteria**
- Approval matrix: 12+ tests, no write outside the workspace without confirmation.
- The TUI scenario passes in an `expectrl` test.
- Cancellation during streaming and during a tool leaves the journal consistent (`turn/end` with a reason).

### M3 — Prompt, sessions, compaction, skills (10–15 days)

**Status:** core completed 12.11.2026; SQLite FTS5, auto-titles via LLM, DSH import and schema allowlist were moved.

**Content**
- `dshr-prompt`: system prompt sections, environment (cwd, git, OS), `AGENTS.md` discovery, tool schema admission, cache-stable boundaries.
- Sessions: `resume`, `fork` at a turn boundary, `rewind`, titles, `SQLite` index + FTS5, search.
- Compaction: token counting, thresholds, summarization via LLM, pruning tool results, events `compaction/*`.
- Skills: discovery (`~/.dshr/skills`, `.dshr/skills`, plugins), catalog in the prompt, the `skill` tool, resource loading.
- Export: Markdown/JSON; DSH session import — behind a feature flag.

**Exit criteria**
- A session > 100k tokens continues after compaction without losing the last N messages.
- `fork` and `rewind` pass round-trip: the journal is valid, the model sees what is expected.
- The skills catalog does not bloat the prompt: only name+description before the call.

### M4 — MCP, web, jobs, subagents (10–15 days)

**Status:** core completed 12.11.2026; MCP HTTP/resources, subagent budgets and durable jobs were moved.

**Content**
- MCP client: stdio + Streamable HTTP, discovery of tools/resources/prompts, namespacing, timeouts, reconnect, scoped access.
- `web_search`/`web_fetch`: providers, readability extraction, SSRF guard, size limits.
- Jobs: background processes, ring logs, `job_output/job_kill/job_list`, persistence across runs.
- Subagents: spawn (new context) and fork (inheritance), tree, messages, waiting, cancellation, result aggregation.
- Concurrency and token budget limits per tree.

**Exit criteria**
- Integration with a test MCP server (echo + fs) in CI.
- A subagent performs a subtask and returns the result; the parent sees the tree and cost.
- A job survives a TUI restart and is killed correctly.

### M5 — Sandbox + plugins + composition (15–25 days)

**Status:** core completed 12.11.2026; Linux/Windows backends, WASM/sidecar and hot reload were moved.

**Content**
- `dshr-sandbox`: policy model (fs modes, network, exec), providers: macOS seatbelt (`sandbox-exec` / profile), Linux landlock+seccomp (via `landlock`/`seccompiler`), Windows — Job Objects + restricted token (best effort).
- argv wrapper (`ConfinedArgv`), fail-closed when the backend is unavailable, diagnostics.
- `dshr-plugin`: unified `PluginRuntime` seam (native / wasm / external), WASM components (wasmtime, component model, WIT, one dispatcher import `host.call`), manifest with `api_version`, capability grants and grant cache, limits (fuel/epoch/memory), integrity-check, hot replacement; sidecar plugins over JSON-RPC.
- Composition: profiles/bundles/patches, `dshr --dump-config`, `dshr plugin add|remove|list`, lockfile.
- Escape tests: attempts to write outside the workspace, read `~/.ssh`, network, fork bombs.

**Exit criteria**
- Sandbox escape suite: all attempts are blocked at the documented enforcement level; partial cases are listed in the report, errors are typed.
- A sample plugin builds from the documentation in ≤ 15 minutes.
- A tool from each tier (native/wasm/external) is visible in the common registry and callable by the agent.
- Golden composition tests: 4 layers, a patch replaces a line by id.

### M5b — npm/Cordis compatibility (12–18 days)

Decision — [ADR-013](../adr/013-cordis-compat.en.md). A separate phase so that the WASM tier and sandbox do not wait for the JS runtime.

**Status:** partially. Done: Cordis runtime as a sidecar process (system Node, real `cordis` when the package is present), hot reload (watcher + endpoint), capability grants (`ctx.fs`, `ctx.exec`/`ctx.net` disabled), client half — eager registry + iframe per slot (17 regions, full DSH name dictionary), experimental `dsh.client.runtime` (the half brings its own module table/UI stack, including React), tier B PoC `dsh.client.host_modules` (React 19.3.1 and a module table from the host) and C-lite (rounds 79–85): React slot components with host-hooks/`ctx.get('sessions')`, services `ctx.get('slots')`/`locale`/`ctx.inject` and diagnostics `__DSHR_LAST_ERROR__`, design-system primitives `@deepseek-ai/dsh-client-ui-primitives` (since round 93, C2.1 — reference port: atoms and all 204 icons from `deepseek-ai/deepseek-harness` @ `39163dd`; since round 94, C2.2 — full `Tooltip`; since round 95, C2.3 — the core of `Menu`/`MenuItemButton`; since round 96, C2.4 — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`; since round 97, C2.5 — reference `JsonBlock` and an API-compatible dependency-free `MarkdownText` subset; rounds 98–101 — C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback routes and ownerProps plumbing; total runtime artifact 430 139 bytes), the bridge React contract (types `React.memo`/`forwardRef`, keyed-ids, `locale.register`/`t()`, `ctx.interval`/`ctx.timeout`), eleven real DSH plugins in conformance (n=11: `@kt11/dsh-deepseek-balance`, `dsh-remote`, `@ruoyang/dsh-plugin-deepseek-balance`, `dsh-genui`, `dsh-session-superagent`, `dsh-mnemon`, `dsh-plugin-market`, `dsh-plugin-codegraph-panel`, `dsh-plugin-notify`, `dsh-plugin-debugging`, `dsh-plugin-studio`) — the 8–12 goal from ADR-013 §6 by plugin count exceeded; outside the suite remain `@michengai/dsh-archive-manager` (`'unsafe-eval'` in CSP) and `@michengai/dsh-skills-manager` (crash at initialization). Runtime pack done in round 117 (`dshr runtime install|list|use|remove`: sha256 + optional Ed25519 signature, offline install, atomic extraction of `.tar.gz`, the sidecar takes `node` from the pack after `DSHR_NODE` and before PATH). npm resolver/CAS done in round 118, `peerDependencies` and the first part of the shim — in 119: the sidecar serves `effect`/`on`/`provide`/`tools.register`/`systemPrompt.section`/`sandbox.confine`/`config` and resolves the named `Config`, so `dsh-remote@1.2.0` loads and executes its 21 tools. Services `subagents` (registry, round 120), `agents` (bridge to the host's agent tree) and `commands` (registry) added in round 121 — under the sidecar work `dsh-remote` (21 tools) and `dsh-mnemon` (3). The `settings` service (layered resolution + persistence) added in round 122. The shim was finished in rounds 123–126: plugin commands are available to the agent (`cmd__*`), over HTTP (`/v1/commands`) and in the TUI (`/name`), services `settings`/`agents`/`subagents`/`commands` implemented, the service matrix and conformance report written ([CONFORMANCE](../CONFORMANCE.en.md), [PLUGINS §Service matrix](../PLUGINS.en.md)). Remaining: client halves (C-full, [ADR-040](../adr/040-react-client-half.en.md)) and services requiring a host runtime (`llm`, `conversation`, `attachments`, `inputTriggers`, `spillStore`, `sandboxPolicy`). Host HTTP routes of DSH plugins since round 84 — a separate C1 track ([ADR-040](../adr/040-react-client-half.en.md) §C1): sidecar server + allowlist proxy + `connect-src` origin for opt-in frames work end-to-end (the real host half of `@kt11/dsh-deepseek-balance`), round 86 (C1 hardening) added prefix routes, a `routes` table in `GET /v1/plugins/status`, an MCP pseudo-tool filter and a loopback-only policy with opt-in `--allow-lan-plugin-routes`; round 87 (C1.1) added the `sessions`/`sessionProjections` services from the server's internal snapshot (usage routes of real plugins compute statistics over dshr sessions; delay ≤ 5 s, projections simplified, session content not bridged); leftovers — SSE/WebSocket/streaming, no authentication on plugin routes (risk reduced by the loopback-only policy). Round 85 (C2) expanded the design-system shim from 7 to 30+ exports based on actual imports (components, named `Icon*` with Proxy-fallback, `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`) and brought conformance to **n=11** (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI was inert without the host services `pluginManager`/settings, but since round 89 (C1.2) it renders via seat `inject` and `configForms`; round 85 smoke — 79/79, round 87 — 80/80 with a C1.1 bridge check, round 89 — 82/82 with rendering of real settings tab and card; round 91 (C1.3) moved the slot contract to the generated DSH catalog (122 slots with kind/scope/standard-kit) and the reference `SlotCore` rules — undeclared/keyed/chain/duplicate, winners, children/deferred inject, standard-kit + ownerProps, `ctx.slots.spec(key)`; bridge harness 98 (+8); round 92 (C1.4) aligned the host services `webServer`/`ctx.baseUrl`/`configForms` with the reference contract (route rules and origin accessors, `file://` baseUrl, snapshot with numeric revision and `set`/`unset`; `registerFallback`/`registerUpgrade` not supported) — bridge harness 102 (+4), and round 93 (C2.1) ported the design-system atoms and all 204 icons from the reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`) — artifact at the end of the round 375 894 bytes; round 94 (C2.2) — full reference port of `Tooltip` (placement-engine, `ShortcutKeys`, `input-modality`; artifact 387 613 bytes), and round 95 (C2.3) — the core of `Menu`/`MenuItemButton` (artifact 405 323 bytes), and round 96 (C2.4) — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (artifact 415 972 bytes), and round 97 (C2.5) — reference `JsonBlock` and a dependency-free GFM subset `MarkdownText` (artifact 424 801 bytes), and rounds 98–101 (C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback routes and ownerProps plumbing) — 430 139 bytes, and round 102 (C4.1) added the shell chat/turn model (turn ordinal in `data-turn` and owner share), owner shares of three real render sites (`sidebar.session.action`, `message.action` for user, `composer.actions`) and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`); what remains is the upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming), renderer semantics, `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions (no callback bridge), per-frame chain filtering (multiple `select === true` render multiple frames) and the full chat-view for `conversation.chat.node`). C-full (full design-system/React context/SlotMap leftovers/triage of rejected plugins) — a separate owner decision per [ADR-040](../adr/040-react-client-half.en.md) (Proposed), not a C-lite leftover; [ADR-041](../adr/041-c-full-decision.en.md) recorded deferral and pointed increments.

**Content**
- Runtime pack: vendored Node-compatible engine, hash and signature, `dshr runtime install|list|remove`, offline mode; modes `cordis-sidecar` (default) and `cordis-embedded` (option).
- Registration of the Cordis runtime under the same `PluginRuntime`: single manifest, capability model, health-check, rollback.
- Shim `@dshr/cordis-compat@1`: `ctx.*` services (`tools`, `fs`, `shell`, `llm`, `session`, `settings`, `commands`, `approval`, `jobs`, `subagents`) over host-RPC; support matrix.
- Capability bus for builtins: `path`/`url`/`events`/`util`/`buffer` — pure JS; `fs` → `ctx.fs` (sandbox, read-before-edit); `child_process` → exec + approvals; `net` → deny by default; `process` → env filter; `crypto` → host.
- npm resolver: registry v2, tarballs in a content-addressed store, lock, transitive dependencies; no pnpm and no `postinstall` by default.
- HMR for the JS tier: watch → module reload → dispose/rebuild fiber.
- Conformance suite: 8–12 real DSH plugins in CI + matrix report. The numeric part is closed with margin (n=11, rounds 83–85, `web-e2e` smoke gate in CI); the matrix report and a separate nightly run are not.

**Exit criteria**
- 8+ DSH plugins load without code changes; for each there is a "tools/hooks work" report.
- A plugin that reaches for `~/.ssh` or the network without a capability gets a typed refusal, and it is visible in the audit.
- A plugin with a native addon fails with clear diagnostics and a hint about sidecar mode.
- `dshr plugin add <npm-name>` installs a plugin with dependencies; the lock is reproducible on a clean machine.
- The base distribution without JS plugins does not download the runtime pack and keeps the previous size and startup budgets.

### M6 — Server + Web UI + SDK (15–25 days)

**Status:** core completed 12.11.2026; Leptos, full SDK, rate-limit and distributions were moved.

**Content**
- `dshr-server` (`axum`): REST + WS/SSE, bearer token authentication, CORS, static files, OpenAPI.
- Web UI: chat with streaming, tool cards, diff, approvals, session list, settings. Stack: Leptos (ADR-003).
- SDK: JSON-RPC over stdio + HTTP client; Python/TS examples.
- E2E: Playwright against a running server.

**Exit criteria**
- Browser e2e: chat → approval → execution → diff.
- The SDK example starts a session and streams events.
- The API contract is fixed by OpenAPI and verified in CI.

### M7 — Parity (84–145 days, iterative)

**Status:** slice 14.11.2026 — workflows, agent teams, worktrees, schedules, LSP, guardrails; DoD gates (eval suite and §20 perf budgets as a CI gate) closed, see ROADMAP "DoD gates M7".

Workflows (script engine + multi-agent scenarios), schedules, agent teams, worktrees/forge, LSP, Office, CUA/browser, OTel, i18n, packaging (cargo-dist, brew, Docker), desktop (Tauri), ACP, plugin market.

**Phase exit criterion** — every epic has a DoD: an eval suite (tasks + success metrics) and §20 ARCHITECTURE perf budgets as a CI gate (both gates in CI: `evals`, `perf`); the §4 matrix is filled for T3.

---

## 6. Sprint plan (2 weeks)

| Sprint | Phase | Goal | Demo |
|---|---|---|---|
| S0 | M0 | Skeleton, CI, config | `dshr doctor`, CI green |
| S1 | M1 | LLM adapter + stream | `dshr run` answers from a cassette |
| S2 | M1 | Journal + resume | `kill -9` and continuation |
| S3 | M2 | Registry + fs tools | agent edits a file |
| S4 | M2 | bash + approvals | agent runs tests with confirmation |
| S5 | M2 | TUI + demo scenario | a full session in the terminal |
| S6 | M3 | Prompt + skills | agent reads `AGENTS.md` and a skill |
| S7 | M3 | Compaction + search + fork | long session, FTS, branching |
| S8 | M4 | MCP + web | external MCP server in a session |
| S9 | M4 | Subagents + jobs → **T1 demo** | parallel subtask |
| S10 | M5 | macOS sandbox + fail-closed | escape suite on macOS |
| S11 | M5 | Linux sandbox + WASM plugins | third-party WASM tool |
| S12 | M5 | Config composition + sidecar | profiles/bundles, a Python plugin |
| S12b | M5b | Cordis runtime + `ctx.*` shim | a DSH plugin from npm installs and provides a tool |
| S12c | M5b | Capability bus for builtins + conformance | an attempt to write outside the workspace is denied and audited |
| S13 | M6 | Server API | OpenAPI + curl scenario |
| S14 | M6 | Web UI | chat + approval in the browser |
| S15 | M6 | SDK + packaging → **T2 demo** | SDK example, install from scratch |
| S16+ | M7 | Parity by epics | by ROADMAP epics |

Sprint = 2 weeks ≈ 7 ideal days. The table is the base plan without buffer; the 15% buffer per sprint (bugs, review, surprises) is accounted for in the README calendar estimates.

---

## 7. Development process

- **Branches:** trunk-based, short-lived branches, squash-merge.
- **Commit:** conventional commits, mandatory description of risk and how to verify.
- **Review:** every PR — a self-review checklist + CI run; for dangerous areas (sandbox, approvals, secrets) — a separate review pass.
- **ADR:** a decision is recorded before code if it affects > 1 crate or a public contract.
- **Definition of Done:** code + tests + documentation + observability (logs/metrics) + no `TODO` without an issue.
- **Demo every 2 weeks** per the scenario from the sprint table.

---

## 8. Quality and testing

| Level | Tool | What it covers |
|---|---|---|
| Unit | `cargo test`, `rstest` | Parsers, serialization, policies |
| Property | `proptest` | Event round-trip, compaction boundaries |
| Contract | cassettes + mock | LLM adapters, MCP |
| Integration | `testcontainers`/local binaries | Storage, sandbox, server |
| Golden | `insta` | Prompt assembly, journals, config |
| E2E TUI | `expectrl` | Terminal scenarios |
| E2E Web | Playwright | Browser scenarios |
| Fuzz | `cargo-fuzz` | JSONL/SSE/parsers |
| Bench | `criterion` | Prompt assembly, stream, search |

Target coverage: **70%** for `core/session/agent/tools`, **50%** for UI; coverage is not an end in itself — scenarios are mandatory.

CI gates: fmt, clippy, test, deny, docs (rustdoc without warnings), coverage threshold, license check.

---

## 9. Security

- Secrets only in the OS keyring; in the config — references (`CredentialRef`), not values.
- Log redaction: keys, tokens, private paths.
- Sandbox: fail-closed; policy per session; writes only in the workspace; network by rule.
- Approvals: audit events, "remember" — with scope restriction (session/project/command).
- Web: SSRF guard, size limits, timeouts, file:// prohibition.
- Plugins: capabilities, resource limits, no ambient authority; for the Cordis tier the same principle — builtins are mediated by the capability bus rather than handed out as in Node ([ADR-013](../adr/013-cordis-compat.en.md)).
- Supply chain: `cargo-deny`, lockfile, minimal features, dependency audit.

---

## 10. Risks

| ID | Risk | Probability | Impact | Mitigation |
|---|---|---|---|---|
| R1 | Scope creep | High | High | Tiers, exit criteria, M7 separately |
| R2 | Chasing a changing DSH (0.2.x) | High | Medium | Fix the reference, map by capabilities, not by API |
| R3 | Drift of Cordis/Node API and incomplete compatibility of DSH plugins | High | Medium | Pinning to API 0.2.x, conformance suite in nightly CI, explicit matrix; incompatible — via WASM/sidecar/MCP |
| R13 | JS runtime undermines size/startup budgets | Medium | Medium | Runtime pack on demand, lazy init, §3 IMPROVEMENTS budgets and a CI gate |
| R4 | Sandbox escape / OS differences | Medium | Critical | Fail-closed, escape suite, Windows later |
| R5 | LLM nondeterminism breaks tests | High | Medium | Cassettes, mock, golden |
| R6 | Poor compaction quality | Medium | Medium | Evals on long sessions, configurable thresholds |
| R7 | Prompt assembly performance | Low | Medium | Benchmarks, section cache |
| R8 | Token cost of development | Medium | Medium | Mock-first, cassettes, small models for tests |
| R9 | Legal/brand claims | Low | High | Own name, own texts, MIT compatibility |
| R10 | Bus factor = 1 | Medium | High | ADRs, documentation, CI, reproducibility |
| R11 | Unix/Windows divergence (paths, shell) | High | Medium | `Shell` abstraction, test matrix, Windows — T2+ |
| R12 | Provider API drift | Medium | Medium | Adapter versioning, contract tests |

---

## 11. Metrics

**Product**
- Time-to-first-token (p50/p95) over the provider.
- Harness overhead per turn (without LLM), p95.
- Share of sessions without manual journal fixes.
- Average token spend per typical task; compaction ratio.
- Number of approval events per task (UX friction metric).

**Engineering**
- Coverage of core crates; mutation score (optional).
- CI time < 15 min.
- Sandbox escape suite: 0 escapes in the documented suite; partial cases listed.
- Number of `unsafe` blocks (goal: 0 outside FFI).

---

## 12. Budget

- **Time:** see §5 and README.
- **Development tokens:** with mock-first — tens of millions of tokens per M0–M4 cycle; money — on the order of $200–$2000 depending on the model and intensity. Refined after M1 based on actuals.
- **Infrastructure:** GitHub Actions (macOS runner is more expensive), 3 OSes in the matrix; local runs on macOS.

---

## 13. Questions resolved by ADR in M0

1. **ADR-001:** own session format or DSH JSONL compatibility? *Recommendation: own, versioned; DSH import — an adapter.*
2. **ADR-002 + ADR-013:** plugin ABI — WASM, proc-macro, sidecar, Cordis compatibility? *Decision: WASM + sidecar + Cordis runtime; no native `libloading`. Compatibility — [ADR-013](../adr/013-cordis-compat.en.md).*
3. **ADR-003:** Web UI — Leptos or React? *Decision: Leptos ([ARCHITECTURE §19](../ARCHITECTURE.en.md#19-adrs-default-decisions)); confirm in M0 that the ecosystem is sufficient.*
4. **ADR-004:** storage — JSONL + SQLite or an embedded DB? *Recommendation: JSONL as truth, SQLite as index.*
5. **ADR-005:** concurrency model — tokio tasks + mpsc journal actor. *Recommendation: yes.*
6. **ADR-006:** tool schema — `schemars` + `jsonschema`. *Recommendation: yes, with manual validation of critical fields.*
7. **ADR-007:** project name and license. *Recommendation: MIT/Apache-2.0 dual, a name outside the DeepSeek brand.*
8. **ADR-008:** token counter source — provider `usage` and/or a local tokenizer. *Recommendation: usage after the response + a local estimate before the request.*
9. **ADR-009:** `network`/`exec` in the sandbox policy — a dshr extension beyond DSH's file `SandboxMode`. *Recommendation: yes, with explicit documentation.*
10. **ADR-010:** DeepSeek official — Anthropic Messages wire, two auth modes. *Decision confirmed by a live check on 12.11.2026.*
11. **ADR-011:** desktop shell — Tauri over `dshr serve` (loopback HTTP/WS), no Electron. *Recommendation: yes, T3.*
12. **ADR-012:** YAML parser — `serde-saphyr` (safe Rust) instead of `serde_yaml_ng`/`unsafe-libyaml`. *Decision made per RUSTSEC-2024-0449.*

---

## 14. Plan revision criteria

The plan is revised if:
- M1 took > 25 days (estimates are wrong — cut scope);
- the macOS sandbox cannot be made fail-closed within 10 days (change the isolation model: container/VM);
- agent quality on real tasks < 60% success (a prompt/model problem, not code);
- DSH changes a key architecture (revise the mapping, not the code).
