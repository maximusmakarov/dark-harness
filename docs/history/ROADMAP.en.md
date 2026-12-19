[Русский](ROADMAP.md) | English

# Roadmap `dshr` — tasks, estimates, Definition of Done

Decomposition of [PLAN.md](PLAN.en.md). Estimates are ideal days (ID). Statuses: `[ ]` not started, `[~]` in progress, `[x]` done.

---

## Maintenance rules

- One task = one PR (or a series of atomic PRs), ≤ 3 ID.
- A task is closed only when the DoD is met: code + test + documentation + observability.
- Estimate > 3 ID → decompose.
- Estimate change > 50% → sprint log entry and plan revision.

---

## C-full — status

C-full was accepted by the owner on **13.12.2026** within the scope of local owner-scope parity
([acceptance](../C-FULL-ACCEPTANCE.en.md)). A separate track is not opened:
the native OS folder dialog is P3/optional backlog (only on product
requirement, criteria Tauri 2 + macOS/Windows/Linux + fallback to the server
browser + security review), config/thread parity is not planned until
ADR-042 is revised, pixel parity is a non-blocking manual review.
The next phase is outside C-full.

---

## M0 — Foundation (3–5 ID)

**Status:** completed 12.11.2026 — Rust 1.100, 28 tests, CI config, ADR-001…013.

| № | Task | ID | DoD |
|---|---|---|---|
| 0.1 | `cargo new` workspace, `rust-toolchain.toml`, edition 2024 | 0.5 | `cargo build --workspace` |
| 0.2 | Linters: rustfmt, clippy (pedantic subset), `cargo-deny` | 0.5 | `cargo clippy -D warnings` green |
| 0.3 | CI: macOS/Ubuntu/Windows, cache, nextest, coverage | 0.5 | Matrix green on an empty project |
| 0.4 | `dshr-core`: ids, errors with codes, time, redaction | 0.5 | Unit tests, serde round-trip |
| 0.5 | `dshr-config`: YAML layers + JSON Schema | 0.5 | Golden tests for layer priority |
| 0.6 | CLI skeleton: `--version`, `doctor`, `config show` | 1 | Binary runs, output stable |
| 0.7 | `tracing`: JSON logs, levels, fields | 0.5 | Logs parse, redaction works |
| 0.8 | ADR-001…007, CONTRIBUTING, LICENSE, README | 0.5 | Files in place, links valid |

**Exit:** CI green, `dshr doctor` informative, config assembled from layers.

---

## M1 — LLM + journal + headless (10–16 ID)

**Status:** completed 12.11.2026 — 70 tests, live DeepSeek smoke, cassette replay.

| № | Task | ID | DoD |
|---|---|---|---|
| 1.1 | `dshr-llm`: Message/ContentBlock/Request/Usage/Capabilities | 1 | Serde round-trip, proptest |
| 1.2 | `StreamChunk` + `BlockAssembler` (text, thinking, tool_use, tool_result) | 1.5 | Tests for incomplete JSON fragments |
| 1.3 | Anthropic SSE parser (`ping`, `content_block_*`, `message_delta/stop`) | 1 | 1M-iteration fuzz without panics |
| 1.4 | DeepSeek Messages adapter (Anthropic wire; account `x-dsh-auth-token` + API-key) | 1.5 | Contract tests on a cassette; live smoke |
| 1.5 | OpenAI-compatible adapter (RouterAI/gateways) | 1 | The same test set |
| 1.6 | Retries, timeouts, cancellation, error classification | 1 | 12+ tests, including cancellation |
| 1.7 | Mock server + cassette record/replay | 2 | Run without network, byte-identical journal |
| 1.8 | `dshr-session`: events, `derive_messages()`, projections | 2 | Golden derive tests |
| 1.9 | `dshr-session-jsonl`: append, fsync, tail repair | 2 | `kill -9` → reopen → continue |
| 1.10 | CLI `run` (stream, `--json`, `--model`, `--session`) | 1 | E2E on a cassette |
| 1.11 | `sessions list/show/export` | 1 | Formats documented |
| 1.12 | Live smoke: `/models` + Messages + stream + tool round-trip | 0.5 | `#[ignore]` test, run with `DSH_DEEPSEEK_TOKEN` |

**Exit:** one-shot chat with session save and continuation; everything reproducible offline.

---

## M2 — Tools + loop + TUI (15–20 ID)

**Status:** closed. Core — 12.11.2026 (112 tests, live tool loop, TUI PTY test); `apply_patch`, `ask_user`, persistent bash, diff view and the eval suite were added later.

| № | Task | ID | DoD |
|---|---|---|---|
| 2.1 | Tool registry, scoped registration, schemas | 1.5 | Registration/hiding tested |
| 2.2 | Pipeline: validate → approval → execute → spill | 1.5 | Tests for each stage |
| 2.3 | `read`/`write`/`edit`/`apply_patch` | 1.5 | Edge cases: CRLF, BOM, binary |
| 2.4 | `glob`/`grep` (`ignore`), limits, binary files | 1.5 | Tests for .gitignore, sizes |
| 2.5 | `bash`: timeout, cancellation, persistent session | 2 | The process group is killed entirely |
| 2.6 | `todo`, `ask_user`, `present` | 1 | TUI integration |
| 2.7 | Agent loop: turn/step, batches, max steps | 2.5 | 20+ scenarios, including errors |
| 2.8 | Cancellation, panics, journal consistency | 1.5 | Property: journal is valid after cancellation |
| 2.9 | Approval policy (3 modes, rules, remember) | 1.5 | Matrix of 12+ tests |
| 2.10 | TUI: stream, cards, diff, modals, status | 2.5 | `expectrl` scenario |
| 2.11 | Demo scenario "bug → fix → tests → diff" | 1 | Recorded demo, README |
| 2.12 | Eval suite: 10 tasks + success metrics | 2 | ✅ `evals/tasks/*.json` + `crates/cli/tests/evals.rs`; success 10/10, token budget per task, report `target/evals/report.json`, `evals` job in CI |

**Exit:** a full interactive session; not a single write without a policy.

---

## M3 — Prompt, sessions, compaction, skills (10–15 ID)

**Status:** core completed 12.11.2026 — 127 tests; prompt/AGENTS, skills, fork/rewind/title/search, compaction, FTS5 ([ADR-016](../adr/016-search-backend.en.md)). Deferred: schema allowlist, 100k live gate; auto-titles (run) and DSH v4 import were added later.

| № | Task | ID | DoD |
|---|---|---|---|
| 3.1 | Prompt sections + environment + `AGENTS.md` | 2 | Golden snapshots, stable prefix |
| 3.2 | Tool schema admission by policy | 1 | No "leaked" tools |
| 3.3 | Resume/fork/rewind | 2 | Round-trip, turn boundaries |
| 3.4 | Session titles (async provider) | 1 | Does not block the turn |
| 3.5 | SQLite index + FTS5 + rebuild | 2 | Search < 100 ms on 10k events |
| 3.6 | Compaction: tokens, thresholds, summarization | 3 | ✅ `crates/compaction/tests/live_gate_100k.rs`: a session > 100k tokens is compacted, the last 2 turns are kept verbatim, reopen and continuation of the session |
| 3.7 | Tool result pruning + spill links | 1 | Context shrinks, links are readable |
| 3.8 | Skills: discovery, catalog, `skill` tool | 2 | 3 sources, lazy loading |
| 3.9 | Markdown/JSON export, DSH import (flag) | 1 | Import does not break the journal |

**Exit:** long sessions, branching, search, skills.

---

## M4 — MCP, web, jobs, subagents (10–15 ID)

**Status:** core completed; MCP HTTP, resources, prompts, sampling and OAuth refresh. Deferred: MCP elicitation.

| № | Task | ID | DoD |
|---|---|---|---|
| 4.1 | MCP client stdio + HTTP (`rmcp`) | 2.5 | Test with an echo server |
| 4.2 | Namespacing, scoping, timeouts, reconnect | 2 | Degradation without a crash |
| 4.3 | MCP resources and instructions into the prompt | 1 | Contract tests |
| 4.4 | `web_search` + provider | 1.5 | Mock provider in CI |
| 4.5 | `web_fetch` + readability + SSRF guard | 2 | Set of SSRF cases |
| 4.6 | Jobs: spawn, logs, kill, persistence | 2 | Survives restart |
| 4.7 | Subagents: spawn/fork, tree, messages | 2.5 | Demo with a parallel subtask |
| 4.8 | Tree budgets (tokens/time) | 1 | Exceeded → correct stop |

**Exit:** external tools, background tasks, delegation.

---

## M5 — Sandbox + plugins + composition (15–25 ID)

**Status:** closed. Linux Landlock + seccomp; Windows AppContainer is the default, fail-closed when unavailable; WASM hot reload, capability grants, audit and the Cordis runtime (sidecar + client half) are done.

| № | Task | ID | DoD |
|---|---|---|---|
| 5.1 | Policy model + `ConfinedArgv` | 1.5 | Typed refusals |
| 5.2 | macOS Seatbelt backend | 3 | Escape suite: write/read/network |
| 5.3 | Linux Landlock (file effects) | 2 | Suite on a runner with Landlock; otherwise a typed skip + self-hosted/VM |
| 5.4 | Linux seccomp-bpf (syscalls) | 2 | Filter + tests; marked as a dshr extension |
| 5.5 | Windows ACL + Job Objects (best effort) | 3 | Basic restrictions |
| 5.6 | Fail-closed when the backend is unavailable | 1 | Test: broken backend → refusal |
| 5.7 | WASM host: wasmtime + WIT, one dispatch import `host.call` | 2 | Example plugin from docs; a new capability = a new operation, not a new import |
| 5.8 | Limits, manifest (`api_version`), integrity check, hot replacement | 2 | Memory 64 MiB/fuel/epoch by default; bad signature → plugin does not activate; version rollback |
| 5.9 | Capability model, grant cache, audit | 2 | No ambient authority; every grant use is an audit event; built-in plugins are no exception |
| 5.10 | Sidecar plugins (JSON-RPC) | 2 | Example in Python |
| 5.11 | Profiles/bundles/patches + `--dump-config` | 2 | Golden tests for 4 layers |
| 5.12 | `plugin add/remove/list`, lock file; `oci://` and local path | 2 | Installation from a local path and via an `oci://` link |

**Exit:** process isolation and extensibility without rebuilding.

---

## M5b — npm/Cordis compatibility (12–18 ID)

The decision — [ADR-013](../adr/013-cordis-compat.en.md). A separate phase: the WASM tier and the sandbox do not wait for the JS runtime.

**Status (13.12.2026): closed within the scope of the current ecosystem.** Runtime pack
(`dshr runtime`), npm resolver/CAS (`dshr-npm`), sidecar HMR, capability grants
(`fs` works, `exec`/`net` fail-closed), conformance n=11 and unified
inventory/status (MCP + Cordis + WASM) are implemented. Boundary: host packages `@deepseek-ai/dsh-*` are shimmed partially
(`dsh-tools`/`dsh-llm`/`dsh-error`/`dsh-brand`), the rest return an explicit error;
`sessionPersistence`/`sessionQuery`/`jobs`/`agentPresets`/
`agentDefaultModel`/`pluginPackages`/`workspaceRegistry` work;
`llm` (NDJSON; text/thinking/image/tool input) and read-only `conversation`
were added. `attachments`/`inputTriggers`/`directoryPicker`/`connection` —
client-side DSH services, the sidecar does not provide them; `sandboxPolicy`/
`spillStore`/`configEditor` gained a host contract (t5: `configEditor` is a mutating
profile engine). No plugin in the conformance set requires the client-only services.
This is a separate layer when demand appears, not a return to M5b.

**Historical slice (before closure):** sidecar runtime (system Node, real `cordis` if the package is present), hot reload, capability grants and the client half (eager registry + iframe per slot, 31 regions, full DSH 0.2.2-rc.2 vocabulary, experimental `dsh.client.runtime` — the half brings its own module table/React, tier B PoC `dsh.client.host_modules` — React 19.3.1 and a module table from the host, C-lite — React slot components with host hooks/`ctx.get('sessions')`, design-system primitives (since round 93, C2.1 — reference port: atoms and all 204 icons; since round 94, C2.2 — full `Tooltip`; since round 95, C2.3 — `Menu`/`MenuItemButton` core; since round 96, C2.4 — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`), bridge services (`ctx.get('slots')`/`locale`, `ctx.inject`, `__DSHR_LAST_ERROR__` diagnostics), React contract (types `React.memo`/`forwardRef`, keyed ids, `locale.register`/`t()`, `ctx.interval`/`ctx.timeout`) and conformance n=4 (round 82 — n=6: `dsh-session-superagent@0.10.12`, `dsh-mnemon@0.5.46`; round 83 — **n=9**, the ADR-013 §6 goal of 8–12 was reached: `dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`); since round 84 — **C1**: plugin host HTTP routes (sidecar loopback server, dshr server allowlist proxy, `connect-src` to the server origin for frames with `host_modules`; the real host half `@kt11/dsh-deepseek-balance` responds with its JSON), remaining — SSE/WebSocket/streaming, lack of authentication; round 85 — **C2**: the design-system shim grew from 7 to 30+ exports based on actual imports (components, named `Icon*` with Proxy fallback, `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`), conformance n=11 (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI was inert without the host services `pluginManager`/settings — since round 89 (C1.2) it renders via seat-`inject` and `configForms`), round 85 smoke — 79/79; round 86 — C1 hardening: prefix routes, `routes` in `GET /v1/plugins/status`, MCP pseudo-tool filtering and loopback-only policy with opt-in `--allow-lan-plugin-routes`; round 87 — **C1.1**: `sessions`/`sessionProjections` services in the sidecar from an internal server snapshot (usage routes of real plugins compute statistics over dshr sessions; latency ≤ 5 s, projections are simplified, session content is not bridged), round 89 — **C1.2**: seat-`inject`, Cordis generators (`slots.inject`/`ctx.inject`/`ctx.effect`) and the host service `configForms` (in-memory writable form in the frame, file-based for host halves), so the settings UI of `dsh-plugin-studio`/`dsh-plugin-debugging` actually renders; round 89 smoke — 82/82; round 92 — **C1.4**: host services `webServer` (exact/prefix route rules, duplicate-throw, origin accessors), `ctx.baseUrl` (`file://` of the package root) and `configForms` (reference-shape snapshot, numeric revision, `set`/`unset`) are aligned with the reference contract, `registerFallback`/`registerUpgrade` are not supported; bridge harness 102 (+4), and round 93 — C2.1: design-system atoms and all 204 icons were ported from the reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`), shared runtime artifact at the end of the round 375 894 bytes, and round 94 — C2.2: full reference port of `Tooltip` (placement engine, `ShortcutKeys`, `input-modality`; artifact 387 613 bytes), and round 95 — C2.3: `Menu`/`MenuItemButton` core per the reference (rows/selection/aria, keyboard walk, one-level submenu, dismissal; artifact 405 323 bytes), and round 96 — C2.4: reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (artifact 415 972 bytes), and round 97 — C2.5: reference `JsonBlock` and an API-compatible dependency-free GFM subset `MarkdownText` (artifact 424 801 bytes), and rounds 98–101 — C2.6: submenu mechanics (side-card/single-page by measured width, `fixed` positioning with flip/clamp, `activeList` keyboard routing, Escape/ArrowLeft to the parent, 200-ms hover grace, `data-menu-back`), C3.1: store-seats (`@deepseek-ai/dsh-client-store` in the module table: `createSnapshotStore`/`defineStore`/`shallowEqual`; `store: handle|factory`, framework-owned instance per scope key, `useStore(selector, eq)` + baked `actions`, inject arguments `(sessionId, actions)`), C1.5: fallback routes (`webServer.registerFallback`, one seat, proxying of unreserved unmatched paths) and ownerProps-plumbing (`?ownerProps={...}` → `frame.ownerProps` → props after store/seat share; artifact 430 139 bytes), and round 102 (C4.1) — the shell chat/turn model, owner shares of three real render sites and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`), and `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions, a single owner-renderer chain and the full chat-view were closed in C4.2 (round 104; the upstream markdown stack — C2.7, round 103: a separate `markdown.js` of 814 222 bytes, shared artifact 1 244 361 bytes), therefore renderer semantics of the core remain; full React compatibility — C-full [ADR-040](../adr/040-react-client-half.en.md), owner's decision) — are done; the runtime pack (`dshr runtime`), npm resolver/CAS (`dshr-npm`), nightly conformance (`.github/workflows/conformance.yml`) and unified `plugin list --all` (MCP + Cordis + WASM) are implemented; remaining — `@dshr/cordis-compat@1`/capability bus as a separate layer.

| № | Task | ID | DoD |
|---|---|---|---|
| 5.13 | Runtime pack: engine, hash and signature, `dshr runtime install/remove/list`, offline mode | 3 | On a clean machine install → plugin loads; without the pack — a clear error |
| 5.14 | Registration of the Cordis runtime in `PluginRuntime`: unified manifest, capabilities, health-check | 2.5 | A Cordis plugin in `dshr plugin list` on par with WASM |
| 5.15 | Shim `@dshr/cordis-compat@1`: `ctx.*` services on top of host-RPC | 3 | An example DSH plugin provides a tool and fires on a hook |
| 5.16 | Capability bus for builtins: `fs`/`exec`/`net`/`process`/`crypto` | 3 | An attempt to escape the workspace → typed refusal visible in the audit |
| 5.17 | npm resolver + CAS + lock (registry v2), without `postinstall` | 2.5 | Installation with transitive dependencies; lock reproducible |
| 5.18 | JS tier HMR: watch → reload → dispose/rebuild fiber | 1.5 | Edit a plugin without restarting the host |
| 5.19 | Conformance set of 8–12 real plugins + nightly CI | 2 | ⚠️ the numeric goal is closed with margin (C-lite/C2, rounds 79–85): 11 real plugins in smoke — `@kt11/dsh-deepseek-balance@0.2.1` (render, CSS, click), `dsh-remote@1.1.2` (React slots in `conversation.session.header.*`/`sidebar.workspaces.directoryFlow`, graceful degradation without optional services), `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (floating badge in `shell.overlay`, `ctx.effect`/`ctx.interval`/`ctx.locale`), `dsh-genui@0.3.3` (toggle in `conversation.input.left`, `React.memo` and keyed `conversation.chat.node`), `dsh-session-superagent@0.10.12` (composer dock `conversation.composer.dock`), `dsh-mnemon@0.5.46` (large multi-region: activation, slot publication and verification of shadow registrations via `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`), `dsh-plugin-market@1.2.2` (sidebar), `dsh-plugin-codegraph-panel@0.6.5` (`settings.section` panel) and `dsh-plugin-notify@0.4.9` (`plugins.*` rows), `dsh-plugin-debugging@0.8.1` and `dsh-plugin-studio@0.3.1` (round 85, C2: primitives-heavy halves activate; since round 89, C1.2, their settings UI renders via seat-`inject`/`configForms` and degrades honestly without host routes); sources — MIT, vendored fixtures, smoke gate in CI (`web-e2e`). Goal 8–12 reached; the nightly run and matrix report remain. `@michengai/dsh-archive-manager` requires `'unsafe-eval'` in CSP, `@michengai/dsh-skills-manager` fails on initialization — not in the set (TECH-DEBT) |
| 5.20 | Plugin host HTTP routes (C1): sidecar loopback server, allowlist proxy, `connect-src` for opt-in frames | 2 | ⚠️ rounds 84–86: exact/prefix routes are proxied (exact wins, among prefix — the longest one), the real host half `@kt11/dsh-deepseek-balance` responds with its JSON (500 `not-configured` without a key, 200 for the usage route); round 86 added per-plugin `routes` to `GET /v1/plugins/status`, MCP pseudo-tool filtering and loopback-only policy (403 without `--allow-lan-plugin-routes`), and round 87 (C1.1) — `sessions`/`sessionProjections` services from the internal server snapshot (usage routes of real plugins compute statistics over dshr sessions; latency ≤ 5 s, projections simplified); there is no SSE/WebSocket/streaming, no authentication on routes |
| 5.21 | Slot contracts for settings UI (C1.2): seat-`inject`, Cordis generators, host service `configForms` | 1.5 | ✅ round 89: a slot registration can supply props via the factory `inject: () => ({...})` (an error degrades the component, not the plugin); `ctx.slots.inject`/`ctx.inject`/`ctx.effect` accept `function*` (the body runs, `yield` disposers are removed in reverse order); `configForms.get(entryId)` gives a form `{getSnapshot, subscribe, mutate(ops, revision)}` with a stable snapshot and revision contract — writable in-memory in the frame, file-based for host halves (`<home>/cordis/config-forms/<entry>.json`). Effect: `dsh-plugin-studio` renders tabs in Settings, `dsh-plugin-debugging` — a card in Plugins with a toggle and Save; smoke 82/82 (+2), bridge harness 90 (+3). Boundaries: the browser form is in-memory (no reload persistence), DSH configuration engine semantics are not reproduced, seat-inject failures are only logged |
| 5.22 | Slot contract per the reference catalog (C1.3): generated `slot-catalog.json` and `SlotCore` rules | 2 | ✅ round 91: the slot catalog is generated from `deepseek-ai/deepseek-harness` (`packages/extensions/cordis-client-runner/src/client/slot-catalog.ts`, commit `39163dd`) — 122 slots with `kind` (single 45 / list 48 / keyed 22 / chain 4 / hoc 3), `scope` (root 57 / session 60 / session-maybe 5), framework standard-kit and an `inject` flag (`crates/cordis/src/slot-catalog.json`, the host page publishes it as `window.__DSHR_SLOT_META__`); registration repeats reference `SlotCore`: undeclared throws (except dshr extension namespaces `panel`/`message.action`/`custom.*`/`x-*`/`dshr.*`), `keyed`/`list`/`hoc`/`chain` require `key`/`id`/`id`/`select`, re-registration into a cell at the same `priority` throws, a different `priority` shadows (lowest renders), `children` declarations live/are cascade-removed with the entry, `ctx.slots.inject` waits for the slot declaration, the shell receives only shadowing winners, props = standard-kit → seat `inject` → `ownerProps` → `t`, `ctx.slots.spec(key)` was added. Effect: `dsh-mnemon`'s own slots (`mnemon.component.*`) work by reference rules; bridge harness 98 (+8), smoke 82/82. Boundaries: chain select dispatch, hoc nesting, store seats and ownerProps from real shell sites — the remainder of C-full (TECH-DEBT) |
| 5.23 | Host services per the reference contract (C1.4): `webServer` rules and origin accessors, `ctx.baseUrl`, reference-shape `configForms` | 1.5 | ✅ round 92: `webServer` is brought to `packages/host/webserver/src/index.ts` — exact/prefix — independent tables, duplicate `(kind, path)` throws `webserver: duplicate <kind> route`, path — absolute pathname without trailing slash/query/hash and outside dshr API reserved prefixes, `getOrigin()`/`port`/`protocol` return the dshr server origin from `<home>/cordis/host.json` (host-bridge), `registerFallback`/`registerUpgrade` throw an explicit error (debt); `ctx.baseUrl` — `file://` URL of the package root (loader-context of the reference Cordis); `configForms` is brought to `config-form-types.ts`: snapshot `{status, value, base, user, revision: number, writable}` with stable identity, `mutate(ops, expectedRevision?)` with atomic `set`/`unset` and a numeric revision fence, `set`/`unset` helpers; the form is in-memory in the frame, for host halves — file-based `<home>/cordis/config-forms/<entry>.json`. Checks: bridge harness 102 (+4), `plugins_live` 16 (proxy test extended with duplicate-route/trailing-slash), smoke 82/82, workspace 365+3. Boundaries: `registerFallback`/`registerUpgrade` are not supported, browser `configForms` does not persist across reload, there is no live RPC settings mirror; the remainder of the reference work — a real port of ui-primitives from `packages/client/ui-primitives`, store seats/renderer, chain dispatch/hoc nesting, ownerProps from real shell sites |
| 5.24 | Port of reference `ui-primitives` (C2.1): design-system atoms and all icons from the reference sources | 2 | ✅ round 93: `primitives.js` is rewritten per `deepseek-ai/deepseek-harness` @ `39163dd` (`packages/client/ui-primitives/src`) — `Button` (variants primary/ghost/outline/toolbar, sizes md/sm, leading icon, forwardRef), `Input`, `Switch` (role switch, aria-label), `Checkbox` (native input + label, data-modal-autofocus), `Tag` (`data-tone`), `Pill`, `SegmentedControl` (tablist+indicator, roving tabindex, walk-keys, id-value/-panel), `SegmentedTabs`, `DisclosureRow` (expandOnRowClick/previewChevron/collapsedContent/headerAccessory/running shimmer), `TextShimmer`, `StateDot` (done/warning/ongoing/error/idle, SVG spinner, appearance step), `PathLabel`, `Toast` (portal, role=alert, holdMs+fade), `Modal` (portal, mask, Escape, focus), `Menu`, `MenuSurface` (forwardRef, data-menu-material/phase), `Tooltip` (cloneElement anchor); all **204** `Icon*` are generated from upstream `icons/artwork.ts` (exact SVG paths, stroke regular 1 / medium 1.3, inline instead of a sprite, Proxy fallback for future names); styles — `--dsw-alias-*` tokens with fallbacks; synthetic fixtures follow the reference contracts (`StateDot state:"done"`, `Tooltip` element-child), the C2 probe checks structural markers (role=switch/aria-label, data-tone, tablist, svg, label.dshr-checkbox, path-label textContent); smoke 82/82 (two consecutive runs), bridge harness 102, cordis 26, server 16, workspace 365+3 (desktop 21 — 386 total), web-e2e 16/16; shared runtime artifact 375 894 bytes (was 176 725; after C2.2 — 387 613 bytes, after C2.3 — 405 323 bytes). Remainder at the end of round 93: full `Menu` (submenu/focus) and `Tooltip` (placement; completed in C2.2, 5.25), simplified `MarkdownText`/`JsonBlock` (upstream requires shiki/katex/mdast), `Spinner`/`useAnchoredPosition` — dshr extensions; store seats/renderer, chain dispatch/hoc nesting, ownerProps from shell sites |
| 5.25 | Full `Tooltip` (C2.2): placement engine, `ShortcutKeys` and input-modality | 1 | ✅ round 94: `Tooltip` is ported from `packages/client/ui-primitives/src/Tooltip.tsx` — label resolver (evaluated on show), independent hover/focus triggers (`delayMs`/`focusDelayMs`), `openOnClick` pinning with outside-pointer/Escape/Tab dismiss, `onlyWhenClipped`, `maxWidth`, `portal`, `data-side`/`data-pinned`, nested suppression through context, `aria-describedby` when pinned, pointer-modality (focus after the pointer does not raise the bubble), touch hover excluded, forward ref through the anchor clone; `tooltip-placement.ts` ported as is — requested side → opposite → perpendicular, viewport clamp, overflow fallback; `input-modality.ts` (`data-input-modality`, `pointerModality`) and `ShortcutKeys` (keycaps with `+` separators) ported and exported. Checks: smoke 82/82 (C2-probe + `Tooltip`/`ShortcutKeys` nodes), bridge harness 102, cordis 26, server 16, workspace 365+3 (desktop 21 — 386 total), web-e2e 16/16; runtime artifact 387 613 bytes at the end of C2.2 (after C2.3 — 405 323 bytes). Remainder: full submenu machinery of `Menu` + `MenuGroup` (core ported in C2.3 — 5.26), `MarkdownText`/`JsonBlock`, store seats/renderer, chain dispatch/hoc nesting, ownerProps from shell sites |
| 5.26 | `Menu` per the reference core (C2.3): rows/selection/aria, keyboard walk, one-level submenu, dismissal | 1.5 | ✅ round 95: `Menu`/`MenuItemButton` are rewritten per `packages/client/ui-primitives/src/Menu.tsx`/`MenuRow.tsx` — data and component rows, separators/labels, `reserveIcon` columns (contextual), selection `check`/`fill`, `danger`/`current`, disabled-reason through the reference `Tooltip`, `shortcut` + `ShortcutKeys`, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/`describedby`/`keyshortcuts`/`current`), `children` rows and a `footer` group, `dense`/`compact`, portal positioning by anchor rect (`minWidthFromAnchor`/`anchorPoint`/`align`/`side`), contextual attribute; keyboard walk (Arrow/Home/End with roving focus, Escape closes and returns focus via `focusWithoutRing`, Tab "settles" the row / Shift+Tab leaves, `autoFocus`), one-level submenu on hover/ArrowRight with closing on ArrowLeft/Escape/selection, outside-pointer dismissal + closing on iframe blur, `closeOnPointerLeave` with 200-ms grace (`usePointerGrace`); exported: `MenuItemButton`, `MENU_TRANSITION_MS`, `usePointerGrace`, `focusWithoutRing`, `isMobileDevice`. Checks: smoke 82/82, bridge harness 102, cordis 26, server 16, workspace 365+3 (desktop 21 — total 386), web-e2e 16/16; runtime artifact 405 323 bytes. Remainder at the end of round 95: full submenu machinery (`useMenuSubmenu`: single-panel back-page, cross-level hover grace) and `MenuGroup`/`observeStickyMenuGroups` are not ported — closed in C2.4 (round 96, 5.27); `MarkdownText`/`JsonBlock`, store seats/renderer, chain dispatch/hoc nesting, ownerProps from shell sites |
| 5.27 | Reference submenu page-layout and `MenuGroup` (C2.4): single-page back-row, 200-ms hover grace, sticky groups | 1 | ✅ round 96: `Menu` is brought to the reference per `menu-submenu-position.ts`/`MenuGroup.tsx` — if the child card does not fit on either side of the parent card, the single-page layout is enabled: child rows replace the parent page, on top a non-selecting back-row (`data-menu-back`, chevron-left, `submenuBackLabel` or the parent label) + separator, Escape/ArrowLeft return to the parent page with focus on the parent row; hover opens the submenu without stealing focus, ArrowRight/click — with focus on the first child row; 200-ms hover grace between the parent and child cards (moving into the child cancels closing, `cancelSubmenuClose`); `MenuGroup` + `observeStickyMenuGroups` — `section[role=group]` with `aria-labelledby`, `data-menu-group`/`data-menu-group-start`/`data-menu-group-heading` and a sticky heading (`data-stuck`) via IntersectionObserver/ResizeObserver. Checks: smoke 82/82 (the C2 probe renders `MenuGroup` and a submenu parent, requires `menuRows >= 3`), bridge harness 102, cordis 26, server 16, workspace 365+3 (desktop 21 — total 386), web-e2e 16/16; runtime artifact grew from 405 323 to 415 972 bytes. Remainder: the detailed `useMenuSubmenu` mechanics of focus-transition/page-anchor (we have CSS/JS positioning), `MarkdownText`/`JsonBlock` (upstream requires shiki/katex/mdast; closed in C2.5 — 5.28), store seats/renderer, chain dispatch/hoc nesting, ownerProps from shell sites |
| 5.28 | Reference `JsonBlock` and API-compatible `MarkdownText` subset (C2.5) | 1 | ✅ round 97: `JsonBlock` is ported from `packages/client/ui-primitives/src/markdown/JsonBlock.tsx` — collapsible (▾/▸), props `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20 000 characters with a "truncated" tail, safe `JSON.stringify` with fallback to `String`; `MarkdownText` received the reference prop surface (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/`textInteractionSource`) and a dependency-free GFM subset renderer: headings 1–6, paragraphs, ul/ol, fenced code, blockquote, hr, inline `code`/`**bold**`/`*italic*`/`~~strike~~`, links and images only `http(s)`/`mailto` (unsafe protocols `javascript:`/`data:` are dropped; relative images are not rendered), raw HTML is not rendered, `variant="compact"` yields `data-markdown-variant`/`data-text-interaction-source`. The C2 probe renders `MarkdownText` (heading, bold, fenced code, link) and `JsonBlock` (expanded JSON) and checks DOM/text. Checks: smoke 82/82, bridge harness 102, cordis 26, server 16, workspace 365+3 (desktop 21 — total 386), web-e2e 16/16; runtime artifact grew from 415 972 to 424 801 bytes. Remainder: the upstream markdown stack (micromark/mdast, shiki, KaTeX, footnotes, incremental streaming) was not included — closed in C2.7 (round 103: `markdown.js` of 814 222 bytes, shared artifact 1 244 361 bytes); the detailed `useMenuSubmenu` focus-transition/page-anchor mechanics, store seats/renderer, chain dispatch/hoc nesting, ownerProps from shell sites |
| 5.29 | Submenu mechanics per the reference (C2.6): side-card/single-page, `activeList`, Escape/ArrowLeft, hover grace | 1 | ✅ rounds 98–101: side-card vs single-page is chosen by the measured child card width (`menu-submenu-position.ts`), the submenu is positioned `fixed` with flip/clamp relative to the parent card, the keyboard is routed through `activeList` (parent list/child page), Escape/ArrowLeft from the child page return focus to the parent row and close the submenu, 200-ms hover grace between levels, hovering another row collapses the submenu, `data-menu-back`/`submenuBackLabel`; hover — via `menuHoverAllowed` (no touch, `any-hover: hover`). Checks: smoke 82/82 (C2-probe), bridge harness 105, `plugins_live` 17, workspace 366+3 (desktop 21 — total 387), web-e2e 16/16; artifact 430 139 bytes |
| 5.30 | Store-seats per the reference `packages/client/store` (C3.1): module, `store: handle\|factory`, `useStore`/`actions`, inject arguments | 1.5 | ✅ rounds 98–101: `@deepseek-ai/dsh-client-store` was added to the shared module table (`createSnapshotStore`/`defineStore`/`shallowEqual`; `zustand`/`immer` semantics — a plain deep-copied draft, `persist` is accepted but not persisted); a slot registration may declare `store: handle\|factory`, the frame owns one instance per scope-key (`session`/`session-maybe` → session id, otherwise root), the component receives `useStore(selector, eq)` and baked `actions`, the `inject` factory for session scope receives the reference arguments `(sessionId, actions)`. Checks: bridge harness 105 (+3 store-seat), smoke 82/82 (+store-engine check). `persist` is implemented in round 220 (C3.2) — the store state lives in the shell's `localStorage` under the key `dshr.store.<plugin>.<key>`, hydration is asynchronous; remainder — draft without `immer` patches |
| 5.31 | Fallback routes and ownerProps plumbing (C1.5) | 1 | ✅ rounds 98–101: `webServer.registerFallback(handler)` as in the reference (one fallback seat, a second owner throws `webserver: fallback already registered`; the sidecar reports the `fallback` flag, `CordisManager::http_fallback()` finds the owner), dshr proxies to the fallback only unreserved unmatched paths; `registerUpgrade` (WebSocket) remains explicitly unsupported. ownerProps: `?ownerProps={...}` is validated as a JSON object, embedded into `window.__DSHR_FRAME__.ownerProps` and merged into props after store/seat share (reference `PropsRuntime` order); real shell sites do not supply data yet — the Leptos shell's chat/turn model is needed (TECH-DEBT). Checks: `plugins_live` 17 (+`proxies_the_plugin_fallback_seat`, ownerProps embed/non-object rejection), bridge harness 105, smoke 82/82 |
| 5.32 | Chat/turn model of the shell and chain election by owner props (C4.1) | 1.5 | ✅ round 102: the Leptos shell opens a new turn for each user message, the ordinal is written to `data-turn` and the owner share; `SlotFrame`/`SlotRegion` received `owner_props` (`&ownerProps=` goes to the frame); real owner shares — `sidebar.session.action` → `{wide:true}`, `message.action` for user → `{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`), `composer.actions` → `ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`. The bridge elects the chain slot: the frame calls `select(ownerProps)` of a registration, on `false` → `clear()`, empty DOM and reports `chain-unselected`, on `true` the selected entry renders (owner-specific dispatch without server JS). Checks: bridge harness **107** (+2 chain-select `false`/`true`), web-e2e **18** (+2: turn ordinal on messages, mounted `composer.actions`/`message.action` regions), `plugins_live` 17, smoke 82/82, workspace 366+3 (desktop 21 — total 387); artifact 430 139 bytes (no shared runtime changes). Boundaries: owner props with functions (e.g. `settings.section.close`) are not passed — no callback bridge; several `select === true` render several frames (per-frame filtering, not a single owner renderer); `conversation.chat.node` and the remaining conversation slots await a full chat view |
| 5.34 | SlotMap remainder (C4.2): callback bridge for owner props, single owner-renderer chain, `hoc` nesting of children, full chat view, `registerUpgrade` (WebSocket) | 3 | ✅ round 104: (1) **owner props with functions** — the shell encodes a callback with the marker `{"$callback":"<name>"}`, the server still validates `ownerProps` as a JSON object, and `crates/cordis/src/bridge.js` materializes markers into functions that send `ctx.action("callback", {name, args})` to the shell and are resolved by its `action-result` (reference promise contract `openFile(path).then(...)`); `settings.section.close` closes the settings dialog, `openFile` opens the new `/v1/workspace/file` inspector (workspace-confined after canonicalization, cap 64 KiB, `truncated` flag), `inspectCall` — a tool-call inspector, `forkAt`/`loadImage` answer honestly; materialized callbacks keep the marker, so a parent that passes owner props to a child slot re-serializes them, and large owner shares (a whole chat node) travel outside the URL — as an `owner-props` message after `ready`. (2) **chain** — `select(ownerProps)` per the reference: the first registration whose selector did not reject wins, the component receives `{...ownerProps, matched}`; `SlotRegion` gives each chain slot to a single `ChainHost` owner renderer, which mounts one candidate frame at a time and advances on `chain-unselected` (or a candidate's `error`), so several `select === true` no longer render several frames. (3) **hoc** — an entry with `children` receives `renderSlot`/`renderSlotChain`; the frame reports the placeholder box (`anchor`), the shell mounts the declared child slot frames absolutely above it inside the parent wrapper and returns the measured height (`anchor-size`), so child slots nest into the parent's layout instead of flatly into the region. (4) **full chat view** — the transcript is projected into the reference turn/node model (`user`/`assistant-step` with text/thinking/images/tool calls, the tool result is bound to its call), and conversation slots mount on the node: `conversation.chat.node` (keyed by node kind; two core kinds remain built-in — a frame cannot host the shell's render, and reference plugins fall back to a builtin that dshr does not have; kind-specific plugins replace the builtin), `assistant-actions`, `message.images`/`user.images`, `reasoning.body`, `text-interaction`, `turnTail`, `user.before` (chain), `flow`, `markdown.fence` (hoc) and the chain seat `conversation.composer`. (5) **`webServer.registerUpgrade`** — the sidecar keeps an exact-path table of upgrade routes (a duplicate path throws, path rules as for HTTP routes), publishes it in `__dshr_routes` and in the per-plugin `upgrades` array of `GET /v1/plugins/status`; dshr tunnels the upgraded connection (replay request-head, replay upstream handshake, bidirectional copy) under the same loopback/exact-route policy as HTTP routes. Checks: bridge harness **119** (+12: callback materialization/resolution, deferred owner props, chain `matched`, hoc anchors/`anchor-size`/refusal for an undeclared key, wire metadata), `crates/server/tests/plugins_live.rs` **18** (+`proxies_plugin_websocket_upgrade`: real socket, 101 handshake with `Sec-WebSocket-Accept`, byte tunnel, duplicate/trailing rejection, `upgrades` in status), web-e2e **18/18**, smoke **88/88** (+owner callback closes the settings dialog; +3 hoc probes: a child frame mounts inside the parent wrapper, receives the measured height and renders a declared child slot), cordis 26, workspace 367+3 (desktop 21 — total 388); shared runtime artifact unchanged (1 244 361 bytes). Boundaries: owner callbacks are executed by the shell (the name set is fixed), core chat nodes are rendered by the shell, the chat-node owner share is a snapshot at row creation time (streaming does not rebuild props), `inspectCall`/`openFile` are shell inspectors, not a file editor |
| 5.33 | Upstream markdown stack in the shared runtime (C2.7): mdast/micromark + GFM + math/KaTeX + shiki + footnotes + incremental streaming | 2 | ✅ round 103: client halves of plugins receive the real upstream `MarkdownText` renderer (not the dependency-free subset): `scripts/build-markdown-runtime.mjs` builds from pinned npm packages (`scripts/markdown-runtime/pins.json` — exact versions of all 135 packages via `overrides`) a classic-script IIFE `crates/server/assets/runtime/markdown.js` (814 222 bytes, esbuild 0.25.12, no ESM import and `eval`) from `@deepseek-ai/dsh-client-ui-primitives@0.0.1-rc.1`, shiki 4.3.1 (JS-regex engine; boot grammars TypeScript/shellscript/JSON, lazy read-card grammars are stubbed as empty so as not to pull ~1.6 MB) and KaTeX 0.16.47, with mdast/micromark (GFM tables/task list/strikethrough/autolink/footnotes + math) and the reference incremental streaming parser (frozen blocks + tail re-parse); React/ReactDOM/jsx-runtime — external through alias shims to `window.React`/`window.ReactDOM`/`window.__DSHR_MODULES__['react/jsx-runtime']`, there is no second React in the bundle; the artifact comes after `primitives.js` and overrides `MarkdownText` in the module object (+ additive `extractMarkdownPlainText`), keeping the other exports of the port; `JsonBlock` remains the reference port of the port (DOM/behavior match, the `.dshr-json-block-*` hooks are kept). The C2 probe checks `$x^2$` → `.katex`/MathML, a TS fence → `pre.shiki` with `--shiki-*` spans and a computed color, `[^1]` + definition → `section[data-footnotes] li#user-content-fn-1` with a backref, and that incomplete markdown in `streaming` does not crash. Checks: smoke **84/84**, `cargo test -p dshr-server` — 47 (5 unit + 1 ask_user + 16 http + 4 model_config + 17 plugins_live + 4 plugins_market), `scripts/check-runtime-assets.sh` OK (5 files), `node scripts/build-markdown-runtime.mjs --check` OK; shared runtime artifact 1 244 361 bytes (was 430 139). Remainder: KaTeX fonts are not included in the artifact (`@font-face` cut; glyphs come from the host theme), lazy shiki grammars render as plain code |
| 5.35 | Desktop hardening per the official `apps/desktop` (S2): single-instance, login-shell env, CLI-launcher | 1 | ✅ round 105: `instance.rs` — exclusive `<home>/desktop.lock` (std `File::try_lock`), wait up to 3 s on restart, forwarding of the second launch's folder via `<home>/desktop-pending-folder`; `login_env.rs` — one run of the login shell `<shell> -ilc 'env -0'` between delimiters, `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` (1–2 147 483 647 ms, default 10 000), filter of shell-bookkeeping and owned names, the environment goes to `dshr serve` before `desktop.env`; `cli.rs` — `<home>/bin/dshr` (+`.cmd`) to the bundle binary with `--home`/`--profile`, overwritten on start, the "Install CLI command…" tray links to `~/.local/bin`, does not touch a foreign command. Checks: desktop 38 (was 21; +17), `--check` live (`login shell environment: 54 variables from /bin/zsh`), fmt/clippy clean. Deferred by the owner: NSIS/signing/mandatory updates of the official shell. |



**Exit:** existing DSH plugins install and work, their access to the OS is restricted and audited; native `.node` plugins get diagnostics and a sidecar path.

### C5 — C-full as a separate phase (16.11.2026+, ADR-042)

| № | Task | ID | DoD |
|---|---|---|---|
| C5.1 | Renderer registry: builtin as an entry with priority 0, shadowing of core nodes with negative `priority`, `renderer_winner()` instead of hard-coded core | 1.5 | ✅ round 106: `chat_node_replaced_by_plugin` (`CORE_RENDERER_PRIORITY = 0`), core nodes are no longer hard-coded; 6 unit tests of the web crate; e2e probe — in C5.2 together with fallback |
| C5.2 | Renderer fallback: winning frame error → builtin + `data-renderer-state/token` diagnostics | 1.5 | ✅ round 107: `renderer_errors` by token, 8 unit tests, smoke 88/88; browser probe with a failing chat-node — in C5.3 |
| C5.3 | Live session stream: `GET /v1/internal/session-events` (SSE), `resync`, sidecar subscription, cache without polling | 2 | ✅ round 108: feed + `publish_session` (create/title/turn), 3 server tests (401/404/200, creation, usage after turn), the sidecar hydrates from a snapshot and lives on events, smoke 88/88 |
| C5.4a | Mounted model in the shell: public `GET /v1/sessions/events`, live sidebar without reload | 1 | ✅ round 109: `connect_session_feed` (SSE `session`, merge newest-first, `resync`→snapshot), web 11 unit, server 20, smoke 88/88 |
| C5.4b | Projections: `sessionStats.llmMs` from step latency, turn history | 1.5 | ✅ round 110: `latency_ms` in the journal (optional), `llm_ms` + `turns_detail` in the record, sidecar `llmMs`; there is no thread model — recorded in LIMITATIONS/PLUGINS |
| C5.5 | Host service `pluginManager`: registry + enable/disable/install/remove via RPC | 1.5 | ✅ round 111: service in the sidecar, internal token on plugin endpoints, conformance fixture probe, server test, smoke 88/88 |
| C5.6a | Settings store: `/v1/config-forms/{entry}` (GET/POST, ops, revision-fence, atomic write, internal-token) | 1.5 | ✅ round 112: 2 server tests (409 stale, unset, bad entry, internal-token), smoke 88/88 |
| C5.6b | Browser `configForms` via host-relay (frame → shell → store) | 1.5 | ✅ round 113: relay in bridge + shell, harness 121, smoke 89/89 (the settings file is created) |
| C5.7 | Phase closure: direction reconciliation, matrix, report | 1 | ✅ round 114: 376+3 ignored / desktop 38 / web 11 / harness 121 / smoke 89; documents updated; out-of-scope boundaries recorded |

**Status:** closed 16.11.2026 (C5.1–C5.7, rounds 106–114); 13.12.2026 C-full was accepted again as local owner-scope parity (official shell/chat view) with boundaries recorded in [C-FULL-ACCEPTANCE](../C-FULL-ACCEPTANCE.en.md).

**Phase exit:** core renderer semantics reproduce reference shadowing (builtin-capture is implemented by track t3 on 2026-12-17: built-in SlotMap entries and capture via `slots.entries()`), sessions live on the event model, `pluginManager`/`settings` exist as host services; C-full is removed from the agenda as an uncertainty.

---

## M6 — Server + Web UI + SDK (15–25 ID)

**Status:** closed. REST/SSE, auth, approvals, JSON-RPC, Leptos CSR Web UI, Dockerfile; browser e2e (`scripts/web-e2e.py`) in CI; reproducible binary verified; bottles in the GHCR channel require external credentials.

| № | Task | ID | DoD |
|---|---|---|---|
| 6.1 | `axum` server: sessions, turns, events (SSE) | 3 | OpenAPI, contract tests |
| 6.2 | Auth, CORS, rate-limit, static files | 1.5 | Negative tests |
| 6.3 | Approvals via API + cancellation | 1.5 | E2E |
| 6.4 | Web UI: chat + stream | 3 | ✅ `scripts/web-e2e.py` (headless Chrome/CDP, no npm): chat → stream → tool card |
| 6.5 | Web UI: cards, diff, approvals | 3 | ✅ tool_start/tool_end cards with diff preview (`-old`/`+new`) and the approval modal verified by e2e (Allow → execution) |
| 6.6 | Web UI: sessions, provider settings | 2 | ✅ sessions: "New session" selects a session and updates the sidebar; the Settings dialog — route/model/`base_url`, writes the user layer of `config.yaml` (0600); keys — from the environment |
| 6.7 | SDK: JSON-RPC server/client | 2.5 | Python example |
| 6.8 | E2E scenario of the full cycle | 2 | ✅ `web-e2e` job in CI: chat → approval → Allow → execution → file write → journal, second turn with diff and provider settings (since round 102 — 18 checks: turn ordinal on messages and mounting of `composer.actions`/`message.action` regions added) |
| 6.9 | Packaging: cargo-dist, brew, Docker | 2 | Installation from scratch |
| 6.10 | LLM: Anthropic + Gemini adapters | 2.5 | Cassettes, tool-calls, reasoning |
| 6.11 | MCP server (stdio, tools/resources) | 2 | Server example + integration test |

**Exit:** browser interface and embeddable SDK.

---

> **C-full ([ADR-040](../adr/040-react-client-half.en.md), [ADR-041](../adr/041-c-full-decision.en.md)):** the full design-system, React context — deferred; primitive atoms and all 204 icons were ported from the reference in C2.1 (round 93: shared artifact at the end of the round 375 894 bytes), in C2.2 — full `Tooltip` (round 94: artifact 387 613 bytes), in C2.3 — `Menu`/`MenuItemButton` core (round 95: artifact 405 323 bytes), and in C2.4 — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (round 96: artifact 415 972 bytes), and in C2.5 — reference `JsonBlock` and the API-compatible dependency-free GFM subset `MarkdownText` (round 97: artifact 424 801 bytes), and rounds 98–101 — C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback routes and ownerProps plumbing (artifact 430 139 bytes), and round 102 (C4.1) — the shell chat/turn model, owner shares of three real render sites and chain election in the bridge (`select(ownerProps)`), the upstream markdown stack was closed in C2.7 (round 103: a separate `markdown.js` of 814 222 bytes), renderer semantics of the core remain, and `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions, a single owner-renderer chain and the full chat-view were closed in C4.2 (round 104); the slot contract per the reference catalog was closed in C1.3 (round 91: 122 slots, `SlotCore` rules, children/deferred inject, winners, standard-kit + `ownerProps`), host services `webServer`/`ctx.baseUrl`/`configForms` were aligned with the reference contract in C1.4 (round 92), the SlotMap remainder — `hoc` nesting, renderer semantics, owner props with functions and the full chat-view (chain election and owner shares of three real sites closed in C4.1, round 102; store seats closed in C3.1, rounds 98–101; `registerFallback` closed in C1.5). Reopening by the criterion of ≥3 real plugins missing these capabilities (currently there are none). Point candidates: host services `pluginManager`/`settings`, chain/hoc rendering, store/renderer semantics, streaming proxy.

## M7 — Parity (epics, 84–145 ID)

**Status:** slice 16.11.2026 — M0–M7 closed (366 tests, +3 ignored; with desktop 38 — total 404; round 105 added desktop hardening: single-instance lock, login-shell env, CLI-launcher); Leptos + Tauri + PWA + WIT; P2 Cordis — sidecar + hot reload + client half with regional slot mounting, experimental `dsh.client.runtime`, tier B PoC `dsh.client.host_modules` (React from the host) and C-lite (React slot components with host hooks/`ctx.get('sessions')`, services `ctx.get('slots')`/`locale`/`ctx.inject`, `__DSHR_LAST_ERROR__` diagnostics, React contract: types `React.memo`/`forwardRef`, keyed ids, `locale.register`/`t()`, `ctx.interval`/`ctx.timeout`, design-system primitives (since round 93, C2.1 — reference port: atoms and all 204 icons from `deepseek-ai/deepseek-harness` @ `39163dd`; since round 94, C2.2 — full `Tooltip`; since round 95, C2.3 — `Menu`/`MenuItemButton` core; since round 96, C2.4 — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`), conformance n=4 (round 82 — n=6, round 83 — **n=9**: the ADR-013 §6 goal of 8–12 real plugins was reached); round 84 — C1 plugin host HTTP routes (sidecar + allowlist proxy + `connect-src`, the real host half of the balance plugin), remaining — streaming, lack of authentication; round 85 — C2: design-system shim with 30+ exports and conformance n=11 (`dsh-plugin-debugging`/`dsh-plugin-studio` activate, their settings UI was inert without the host services `pluginManager`/settings — since round 89 (C1.2) it renders via seat-`inject`/`configForms`), round 85 smoke — 79/79; round 86 — C1 hardening: prefix routes, `routes` in `GET /v1/plugins/status`, MCP pseudo-tool filter, loopback-only policy (403 without `--allow-lan-plugin-routes`); round 87 — C1.1: `sessions`/`sessionProjections` services from the internal server snapshot (usage routes of real plugins compute statistics over dshr sessions; latency ≤ 5 s, projections simplified), round 89 — C1.2: seat-`inject`, Cordis generators and `configForms` (in-memory form in the frame, file-based for host halves), so the settings UI of studio/debugging actually renders; round 89 smoke — 82/82; round 91 — C1.3: slot contract per the generated DSH catalog (122 slots with kind/scope/standard-kit, `SlotCore` rules: undeclared/keyed/chain/duplicate, winners, children/deferred inject, standard-kit + ownerProps, `ctx.slots.spec(key)`); round 93 — C2.1: design-system atoms and all 204 icons were ported from the reference (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`; artifact at the end of the round 375 894 bytes), round 94 — C2.2: full reference port of `Tooltip` (placement engine, `ShortcutKeys`, `input-modality`; artifact 387 613 bytes), round 95 — C2.3: `Menu`/`MenuItemButton` core (rows/selection/aria, keyboard walk, one-level submenu, dismissal; artifact 405 323 bytes), round 96 — C2.4: reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (artifact 415 972 bytes), round 97 — C2.5: reference `JsonBlock` and API-compatible GFM subset `MarkdownText` (artifact 424 801 bytes), and rounds 98–101 — C2.6 submenu mechanics (side-card/single-page, `activeList`, Escape/ArrowLeft, 200-ms hover grace), C3.1 store-seats (`@deepseek-ai/dsh-client-store` in the module table, `useStore`/`actions`, inject arguments), C1.5 fallback routes (`webServer.registerFallback`) and ownerProps plumbing (artifact 430 139 bytes), and round 102 (C4.1) — the shell chat/turn model (turn ordinal in `data-turn` and owner share), owner shares of three real render sites and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`), so renderer semantics of the core remain, and `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions, a single owner-renderer chain and the full chat-view were closed in C4.2 (round 104; the upstream markdown stack — C2.7, round 103: a separate `markdown.js` of 814 222 bytes, shared artifact 1 244 361 bytes); bridge harness 119, web-e2e 18/18); Replica 98.1/100, must 13/13; full React compatibility — the C-full decision per ADR-040, not a C-lite remainder); Windows is deferred. M7 DoD gates — see below.

| Epic | Content | ID |
|---|---|---|
| Workflows | scripting engine (Rhai/WASM), phases, nested agents | 12–20 |
| Schedules | cron parser, durable queue, delivery to a session | 6–10 |
| Agent Teams | shared task board, ownership, DAG | 10–16 |
| Worktrees/Forge | git branches, PR statuses | 6–10 |
| LSP | 4 operations, providers | 6–10 |
| Office | docx/xlsx/pptx rendering and conversion | 10–20 |
| CUA/browser | Playwright/CDP provider | 10–20 |
| OTel | traces/metrics, OTLP | 4–8 |
| Desktop | Tauri wrapper, auto-update | 10–15 |
| ACP | protocol, compatibility | 6–10 |
| i18n | ru/en, string extraction — ✅ rounds 149–151: CLI/TUI and the Models section of the web UI (103 labels + 27 messages in `dshr-i18n`, language from `ui.language`); the remaining web UI screens remain en by decision | 4–6 |

**DoD gates of M7** (exit criterion: eval suite + perf budgets as a CI gate):

| № | Gate | Status |
|---|---|---|
| 7.1 | Shared eval suite: 10 tasks, success rate 100%, token budget per task | ✅ `crates/cli/tests/evals.rs`, `evals` job |
| 7.2 | §20 perf budgets as a CI gate: prompt, append+fsync, 10k search, 100k turn-context, 100k memory | ✅ `crates/perf/tests/budgets.rs`, `perf` job, regression > 20% — blocker |
| 7.3 | §4 matrix filled for T3 | ⏳ being filled, see PLAN §4 |

---

### Performance: speeding up measured hot paths (current priority)

Reference clone updated to `deepseek-harness@da0d984` (`0.2.3-alpha.4`); audit
and plan — [PERF-PLAN](PERF-PLAN.en.md).

| Stage | Content | Status |
|---|---|---|
| P0 | WIP Models in `models-port-wip`, upstream pin `da0d984`, docs | ✅ |
| P1 | Sidecar summary, metadata-only list, publishing a single session, server cache | ✅ round 160 |
| P2 | `grep`/`glob`/`apply_patch` in `spawn_blocking` | ✅ round 160 |
| P3 | `append_batch`/group commit by steps, ADR-045 | ✅ round 160 |
| P4 | Perf budgets list/open/batch, docs, gates | ✅ round 160 |

---

### UI: visual parity with DeepSeek Harness — option A (Leptos)

Plan: [UI-PARITY-PLAN](UI-PARITY-PLAN.en.md). Keep the Leptos shell and the `dshr` API,
port the official design tokens, layout and chat/settings screens; without a
React rewrite and C-full.

| Stage | Content | Status |
|---|---|---|
| 0 | Reference, screenshots, screen map | 🟡 matrix ✅; reference DSH screenshots — manually |
| 1 | Tokens, typography, light/dark, icons | ✅ official `--dsw-*`, AppFrame base, `ui/*`; view split — tech debt |
| 2 | Shell: layout, sidebar, header | ✅ grid/sidebar/header/collapse/mobile drawer/width drag/date grouping |
| 3 | Chat: transcript, markdown, streaming | ✅ markdown, tool diff, reasoning, hero, turn jump; usage — outside the API |
| 4 | Tool cards, approvals, composer | ✅ composer card, Enter, model picker, approval/question; context meter — outside the API |
| 5 | Settings shell and sections | ✅ overlay/nav/cards + Connection/Appearance/Models/Web search/Plugins |
| 6 | Polish, visual regression, `dist` | ✅ e2e `--screenshots`, final gates, `dist` |

---

### Models: port of `ui-settings-models` — ✅ completed in `models-port-wip`

Round 161 closed live apply and R12/R14/R15/R28–R30; round 162 — onboarding
(R5/R26/R27) and stage 7: `dist` rebuilt, browser-e2e covers onboarding,
live refresh and `409`, all gates passed. Details and deliberate differences —
[MODELS-PORT](../MODELS-PORT.en.md).

| Stage | Content | Status |
|---|---|---|
| 1 | Provider catalog, profiles in `models.yaml`, model list, API and serve resolution | ✅ round 140 |
| 2 | Custom provider in the UI, model discovery | ✅ rounds 141, 143 |
| 3 | Reasoning levels and retry policy | ✅ rounds 141, 142, 148 |
| 4 | Modal dialogs, onboarding, section slots, i18n | ✅ round 151 |
| 5 | Key storage — ✅ round 146; onboarding, `credential_onboarding`, desktop marker, slots — ✅ round 162 | ✅ |
| 6 | Full behavioral parity R1–R30 from [MODELS-PORT](../MODELS-PORT.en.md#full-port-remaining-work-audit-39163dd) | ✅ rounds 161–162 |
| 7 | Closure: exceptions recorded, `dist` rebuilt, gates green | ✅ round 162 |

## Checkpoints

| Point | When | Check |
|---|---|---|
| G0 | end of M0 | ✅ passed 12.11.2026: `doctor`, config, tests |
| G1 | end of M1 | ✅ passed 12.11.2026: cassette replay, live DeepSeek smoke |
| G2 | end of M2 | ✅ core: tool-loop + approvals + TUI e2e; eval suite deferred |
| G3 | end of M3 | ✅ 100k live gate: `crates/compaction/tests/live_gate_100k.rs` (compaction + reopen + continuation) |
| G4 | end of M4 | ✅ MCP mock server + subagent from a cassette; HTTP/resources deferred |
| G5 | end of M5 | ✅ Seatbelt, Landlock+seccomp and AppContainer: escape + workspace-write + Linux network |
| G6 | end of M6 | ✅ HTTP/SSE + embedded UI; browser e2e `scripts/web-e2e.py` in CI (CDP, no Playwright package) |
| G7 | M7 | capability matrix filled |

---

## Plan change log

| Date | Change | Reason |
|---|---|---|
| 12.11.2026 | v1.0 — initial plan | Project start |
| 12.11.2026 | v1.1 — improved Rust implementation; M0 done | Positioning refinement; skeleton built |
| 12.11.2026 | M1 done: LLM, sessions, headless | 70 tests; DeepSeek verified by a live run |
| 12.11.2026 | M2 core: tools, agent, approvals, TUI | 112 tests; live tool loop |
