[Русский](test-cases.md) | English

# Test-case catalog and coverage

This document describes how all `dshr` code is verified: formal models →
test cases → automated tests → coverage. It also serves as a regression checklist:
every case has an ID, a level and a status.

## Method

1. **Formalization.** Protocols with races and lifecycle are formalized in TLA+
   ([formal/](../formal/README.en.md)); TLC proves invariants and liveness.
2. **Derivation.** Test cases are written for every action/invariant of the model: happy
   path, negative, boundary and "after a failure". The case ID is tied to the model.
3. **Execution.** Rust: `#[test]` / `#[tokio::test]`; end-to-end scenarios —
   headless Chrome (`scripts/plugin-smoke.py`); release — CI (`release.yml`, `ci.yml`).
4. **Measurement.** `cargo llvm-cov` over the workspace; the goal is not "100%", but the absence of
   untested lifecycle and security branches.

Levels: **U** unit, **I** integration, **E** end-to-end (browser/process),
**T** formal model (TLC).

Statuses: ✅ automated · ⚠️ partial/manual · 📋 planned (priority
S1 — blocker, S2 — functional gap, S3 — cosmetic/rare case).

## Formal models → test cases

| Model / action | Invariant or property | Test cases |
|---|---|---|
| `CordisSupervisor!Start/Connect/Register` | `RegisteredImpliesStarted` | SUP-01, SUP-02, REG-01 |
| `CordisSupervisor!Stop` | `StoppedHasNoTools` | SUP-03, REG-02 |
| `CordisSupervisor!Reload/ConnectReload/FailReload` | `RunningGenerationMatches`, `GenerationSound`, `ReloadPreservesService` | SUP-04, SUP-05, SUP-13 |
| `CordisSupervisor!Call/FinishCall` | `InflightSound` | REG-03, REG-04 |
| `CordisSupervisor!Crash` | `InflightSound` (stale-tools window) | SUP-06, REG-03 |
| `CordisSupervisor!Disable/Enable` | liveness `<>[] disabled ~> <>[] stopped` | SUP-07, SUP-08 |
| `ClientAssets!Issue` | `OneTicketPerCapability`, `IssuedExactness` | CLI-10, CLI-11 |
| `ClientAssets!Attempt` | `ServedIssued`, `ServedConfined`, `OutsideNeverAllowed` | CLI-12, CLI-13, SRV-11 |
| `ClientAssets!Tick` | `ServedWithinTTL`, `LateNeverAllowed` | CLI-11, CLI-14 |
| `ApprovalGate!Execute` | `NoUnapprovedExecution` | AGT-05, AGT-06 |
| `ApprovalGate!Deny` | `ExecutedNotDenied` | AGT-07 |
| `ApprovalGate!Cancel` | `FinishedTurnClean` | AGT-08 |
| `ApprovalGate` liveness | `PendingEventuallyDecided` | AGT-09 |
| `TurnDelivery!UserSend/QueueAdd/DrainNext` | `BusyExclusive`, `QueueFIFO`, `AssistantOnlyAfterStart` | TD-01, TD-06, TD-07 |
| `TurnDelivery!ModelStart/StreamTimeout/RetryStart/CompactionFail` | `TerminalRecorded`, liveness `AcceptedTurnTerminal` | TD-02, TD-03, TD-09 |
| `TurnDelivery!ModelToolUse/ApproveTool/DenyTool/ToolResult/AskUser/Answer/QuestionTimeout` | `ToolUseMatched`, `TerminalClean` | TD-04, TD-05 |
| `TurnDelivery!CancelRequestedAction/CancelCommit/Release` | `CancelMonotonic`, `TerminalClean`, `NoLostTurnRecord` | TD-04, TD-08 |
| `MarketInstall!ReadCached/FetchFresh/Refresh` | `ErrorNotSticky`, `OriginTruthful` | MKT-01, MKT-02 |
| `MarketInstall!Preview/Confirm/Select` | `PreviewFromSelected`, `InstallRequiresConfirm`, `InstallTargetExact` | MKT-03, MKT-04, MKT-05 |
| `MarketInstall!InstallRun/InstallOk/InstallFail` | `CapabilityBlockRequiresForce` (a capability block only with an explicit `force`; advisory/unknown without force; witnesses `ReachAdvisoryRunning`/`ReachBlockedForced`, negative control `MarketInstallBlockedNoForce`), `ScriptsOnlyWithOptIn`, `NoFalseInstalled`; liveness `InstallEventuallyDecided` | MKT-05, MKT-06, MKT-07 |
| `SettingsWrite!Read/Edit/AcceptStart/RejectStale` | `StaleRejected`, `ConflictReturnsCurrent` | SET-01, SET-04 |
| `SettingsWrite!WriteConfig/BumpRevision/CrashAfterConfig/Recover` | `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `RevisionNeverDecreases` | SET-02, SET-03, SET-04 |
| `SettingsWrite!SyncMirror` | `MirrorConsistent` | SET-06 |

## config / core

| ID | Case | Lvl. | Status |
|---|---|---|---|
| CFG-01 | Config layers: defaults → bundles → bundle patches → profile → user → profile patches → CLI patches | U | ✅ `crates/config` |
| CFG-02 | Bundle `requires`: semver ranges, missing dependency, cycle | U | ✅ `crates/config` |
| CFG-03 | `deny_unknown_fields`: an unknown key is an error, not ignored | U | ✅ |
| CFG-04 | Validation: empty names, invalid paths, negative limits | U | ✅ |
| CFG-05 | Broken YAML/JSON during hot-reload is not applied and does not crash the process | I | ✅ `crates/cordis/tests/manager.rs` (`a_broken_config_keeps_running_plugins`) |
| CFG-06 | Environment variables and `--home/--profile/DSH_HOME` priority | I | ✅ `crates/cli` |
| CORE-01 | `DshrError` error codes → exit code and text | U | ✅ `crates/core` |
| CORE-02 | `SessionId` is unique and serializes stably | U | ✅ |

## LLM providers

| ID | Case | Lvl. | Status |
|---|---|---|---|
| LLM-01 | Provider route (deepseek/openai/routerai) and model selection | U | ✅ |
| LLM-02 | Streaming: `text_delta`, tool calls in parts, `done`/`stop_reason` | U | ✅ `crates/llm*` |
| LLM-03 | Tool arguments: empty, broken JSON, nested objects | U | ✅ |
| LLM-04 | Usage/cache tokens accumulate, `max_tokens` is respected | U | ✅ |
| LLM-05 | HTTP 4xx/5xx, timeout, stream interruption — typed errors | U | ✅ |
| LLM-06 | Mock provider is deterministic for e2e | U | ✅ |
| LLM-07 | OpenAI-compatible wire format (tools, reasoning) | I | ⚠️ S2: no contract test against a real provider |

## session / compaction

| ID | Case | Lvl. | Status |
|---|---|---|---|
| SES-01 | Append/read JSONL, resilience to the last incomplete line | U | ✅ `crates/session*` |
| SES-02 | resume/fork/rewind preserve/truncate history correctly | I | ✅ |
| SES-03 | Import DSH v4 (zstd JSONL, tool calls, title) | I | ✅ `crates/cli` |
| SES-04 | Bulk import `--all`, broken files are skipped | I | ✅ |
| SES-05 | Compaction: threshold, preserving system/tool pairs, repeated summarization reuses the previous summary, idempotency | U | ✅ `crates/compaction` |
| SES-06 | Session title: provider, fallback to the first line | I | ✅ |
| SES-07 | Concurrent writes by two processes | I | 📋 S2 |

## tools / registry

| ID | Case | Lvl. | Status |
|---|---|---|---|
| TOOL-01 | `read`: binary file rejected, limits, paths outside the workspace | U | ✅ `crates/tools` |
| TOOL-02 | `write`: creating parents, refusal outside the workspace | U | ✅ |
| TOOL-03 | `edit`: match uniqueness, no-op, no match | U | ✅ |
| TOOL-04 | `apply_patch`: add/update/delete/move, line counters | U | ✅ |
| TOOL-05 | `bash`: cwd/env between calls, timeout, cancellation, exit code | U | ✅ |
| TOOL-06 | `glob`/`grep`: glob semantics, regex errors, result limits | U | ✅ |
| TOOL-07 | `web`: deny localhost/private addresses, HTML→text, size limit | U | ✅ |
| TOOL-08 | Argument schema: unknown/missing fields | U | ✅ |
| TOOL-09 | Output over the limit: spill file and tail with a link | U | ✅ |
| TOOL-10 | Tool registry: allow/deny filters, independence of `filtered` | U | ✅ |
| REG-01 | `register_all` atomicity: a reader sees 0 or all 3 tools, not a part | U | ✅ new (TLA `RegisteredImpliesStarted`) |
| REG-02 | `remove_prefix` removes exactly the plugin's tools, `unregister` returns the flag | U | ✅ |
| REG-03 | Generation grows on every mutation, never decreases | U | ✅ |
| REG-04 | Race of `execute` with `remove_prefix`: the call finishes on the old Arc | I | 📋 S3 |
| REG-05 | MCP/Cordis/WASM names after registration match `^[a-zA-Z0-9_-]+$`, including the scoped package `@scope/name`; lookup/reload/stop use the safe name | I | ✅ `scoped_plugin_tool_names_are_provider_safe`, `scoped_package_names_register_provider_safe_tools` |
| REG-06 | DSH `defineTool` recursively converts boolean `required: true` into nested `required` arrays; no boolean node remains in the JSON Schema | I | ✅ `dsh_define_tool_compiles_nested_required_flags` |

## agent / approvals

| ID | Case | Lvl. | Status |
|---|---|---|---|
| AGT-01 | Tool loop: sequential calls, max_steps, final text | I | ✅ `crates/agent` |
| AGT-02 | Tool error is delivered to the model, the loop does not crash | I | ✅ |
| AGT-03 | Cancellation mid-step: stream closed, state consistent | I | ✅ |
| AGT-04 | `ask_user` in headless — fail-closed | U | ✅ |
| AGT-05 | `ask` policy: tool is not executed before approval | I | ✅ (TLA `NoUnapprovedExecution`) |
| AGT-06 | `never` policy: executed without waiting | I | ✅ |
| AGT-07 | Denial is final: no retry, the model receives the denial | I | ✅ |
| AGT-08 | Cancellation during a pending approval clears waiters | I | ✅ `crates/agent` (`cancellation_clears_a_pending_approval`, `cancellation_wins_a_race_with_a_ready_approval`), `crates/server` (`cancel_denies_every_pending_approval`, `dropping_a_pending_http_approval_removes_its_slot`) (TLA `FinishedTurnClean`) |
| AGT-09 | Every pending decision is eventually accepted (UI alive) | T | ✅ `ApprovalGateLive.cfg` |
| AGT-10 | Subagent tree budget, recursive tool calls | I | ✅ |
| AGT-11 | Prompt injection via a tool result does not change the approvals policy | I | 📋 S2 |
| AGT-12 | Cancellation during `ask_user` releases the turn and the question | I | ✅ `crates/agent` (`cancellation_clears_a_pending_question`), `crates/server` (`cancel_clears_every_pending_question`) |

## mcp

| ID | Case | Lvl. | Status |
|---|---|---|---|
| MCP-01 | stdio: initialize, tools/list, tools/call, server errors | I | ✅ `crates/mcp/tests` |
| MCP-02 | resources/prompts: list and read | I | ✅ |
| MCP-03 | HTTP POST-SSE and background GET-SSE | I | ✅ |
| MCP-04 | Elicitation: stdio, POST-SSE, GET-SSE; refusal/timeout | I | ✅ |
| MCP-05 | OAuth refresh, expired token | I | ✅ |
| MCP-06 | Server crashes/closes stdout: calls end with an error | I | ✅ |
| MCP-07 | Sampling: a model request from the server | I | 📋 S3 |

## Cordis: supervisor (TLA `CordisSupervisor`)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| SUP-01 | `start` registers the plugin's tools, status running/gen=1 | I | ✅ `crates/cordis/tests/manager.rs` |
| SUP-02 | Repeated `start` replaces the tools, the old generation does not remain | I | ✅ |
| SUP-03 | `stop` removes the tools and terminates the sidecar; status running=false | I | ✅ |
| SUP-04 | `reload` picks up an entry edit (v1→v2), the registry handle is the same | I | ✅ |
| SUP-05 | `sync`: add/remove/changed-spec, a removed plugin disappears from the registry | I | ✅ |
| SUP-06 | Sidecar crash (a tool calls `process.exit`): the call fails, reload recovers | I | ✅ new (`reload_recovers_after_the_sidecar_crashes`) |
| SUP-07 | Watcher: a plugin file change reloads only that plugin | I | ✅ |
| SUP-08 | Watcher: `profile.yaml` adds/removes plugins without a restart | I | ✅ |
| SUP-09 | A broken config does not stop running plugins (retry on the next tick) | I | ✅ |
| SUP-10 | A startup error is remembered in the status and repeated on reload | I | ✅ |
| SUP-11 | Watcher cost: a package with > 4000 files is not scanned in full | U | 📋 S3 |
| SUP-12 | Concurrent `reload` and `sync` do not interleave (ops-mutex) | I | 📋 S2 |
| SUP-13 | A failed reload keeps the old generation and its tools (zero-downtime) | I | ✅ `crates/cordis/tests/manager.rs` (`a_failed_reload_keeps_the_old_generation_serving`) |

## Client half (TLA `ClientAssets`)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| CLI-01 | `dsh.client` discovery: entry, exports map, platform=web | U | ✅ `crates/cordis/src/client.rs` |
| CLI-02 | Rejection when the manifest/half is absent and for a non-web platform | U | ✅ |
| CLI-03 | Bundle path is canonicalized and does not escape the package | U | ✅ |
| CLI-04 | Delivery mode: one file → inline, relative imports → assets, override | U | ✅ |
| CLI-05 | Inline host page: base64 bundle, `<` escaping, ready/error markers | U | ✅ |
| CLI-06 | Bridge: slot order, `inject` groups, `effect`-dispose, `deactivate` | I | ✅ `tests/bridge_harness.mjs` |
| CLI-07 | Bridge: theme, resize, `ctx.action` round-trip and refusal | I | ✅ |
| CLI-08 | Module-table bundle activates via `apply(ctx)` | E | ✅ smoke |
| CLI-09 | The eager half mounts in `inject` order and survives close | E | ✅ smoke |
| CLI-10 | Capability is issued for one plugin: another plugin gets 403 | I | ✅ new |
| CLI-11 | Capability expires (TTL) and is not accepted afterwards | U | ✅ new |
| CLI-12 | Traversal `%2e%2e` and an absolute path in assets → 404 | I | ✅ |
| CLI-13 | A symlink inside the package pointing outside is rejected | U | ✅ new |
| CLI-14 | Unknown/invalid capability → refusal, without leaking details | I | ✅ |
| CLI-15 | CSP of the asset page contains only the server origin | I | ✅ |
| CLI-16 | A hostile `Host` is not injected into the CSP (loopback fallback) | I | ✅ new |
| CLI-17 | An open panel picks up a new bundle after reload | E | ✅ smoke |
| CLI-18 | Slots: multiple, switching, `deactivate` on close | E | ✅ smoke |
| CLI-19 | Bundle error is shown in the panel, not an "empty screen" | E | ✅ smoke |
| CLI-20 | `compose`/`notify` actions reach the shell | E | ✅ smoke |
| CLI-21 | 82 end-to-end checks in headless Chrome | E | ✅ `scripts/plugin-smoke.py` |
| CLI-22 | Eager registry: a hidden `mode=registry` frame per half, `inject`/`immediately` order | E | ✅ smoke |
| CLI-23 | Regional mounting: registration is mounted into a region by the `slot key → region` table (17 shell regions) | E | ✅ smoke |
| CLI-24 | Full dictionary: DSH 0.2.2-rc.2 catalog (122 slots with `kind`/`scope`/standard-kit after round 91) + legacy `panel`/`message.action` (124 keys in total) are covered by the region table | U | ✅ `crates/cordis/tests/bridge_harness.mjs` + `crates/cordis/src/slot-catalog.json` |
| CLI-25 | Unknown slot name → fallback to the plugin panel (`panel`) | E | ✅ smoke |
| CLI-26 | `context` of repeated regions: message `{index, role}`, tool card, session row | E | ✅ smoke |
| CLI-27 | Targeted `resize`: height of a specific slot frame, clamp 24–640 px | E | ✅ smoke |
| CLI-28 | `reload`: the version bumps for all plugin frames, the open panel stays | E | ✅ smoke |
| CLI-29 | `dsh.client.runtime`: discovery (`runtime` field in `/v1/plugins/clients`), the host page executes the runtime before the bundle, a module-table bundle resolves `require` from `window.__DSHR_MODULES__` | I | ✅ `crates/cordis/src/client.rs` + `plugins_live.rs` + smoke (React 18.3.1 PoC — manually) |
| CLI-30 | `dsh.client.host_modules` (tier B): discovery (allowlist id, `host_modules` field in `/v1/plugins/clients`, unknown id → refusal), the host page references `/v1/runtime/react-18.3.1.js` and does not embed React, order shared → plugin runtime → bundle, without opt-in there is no shared script | I | ✅ `crates/cordis/src/client.rs` + `plugins_live.rs` + smoke (`hosted`: React from the shared runtime + `useState`) |
| CLI-31 | React slot components (C-lite): with host React, `ctx.slots.register(entry, Component)` renders as a React component in one root per frame; `host-state` (`theme`/`wide`/`session`/`sessions`) updates props/hooks (`useTheme`/`useSession`/`useSessions`/`useHostState`); a render error is caught by an error boundary and reaches the shell; `ctx.get('sessions')` returns a subset of the reference service; React object types are accepted (`React.memo`/`forwardRef` with `$$typeof`); a registration with `key` but without `id` gets a unique id `<slot>:<key>`; a component with `locale` gets a `t()` seat (dictionary from `ctx.locale.register`); `ctx.interval`/`ctx.timeout` are cleared together with the frame; `ctx.get('slots').entries(key)` returns `component`/`options` | I | ✅ `crates/cordis/src/bridge.js` + `tests/bridge_harness.mjs` (102 checks) + smoke (fixtures `hooks`, `hosted`, real plugins); `wide` is still always true — a limitation |
| CLI-32 | Conformance: real MIT plugin `@kt11/dsh-deepseek-balance@0.2.1` (vendored fixture, upstream client half unchanged, sha256 in `package.json`) renders a React card in `sidebar.footer.action`, injects its own CSS and opens a popup on click; since round 84 the host half is also real (upstream verbatim, host sha256 `8771ae90…`) and its routes respond through the C1 proxy (without a key — 500 `not-configured`) | E | ✅ smoke |
| CLI-33 | design-system primitives `@deepseek-ai/dsh-client-ui-primitives`: the id is accepted by `HOST_MODULES`, the shared runtime publishes the atoms (since round 93, C2.1 — ported from the reference sources `deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`) and all **204** `Icon*` (exact SVG paths, inline instead of a sprite, Proxy fallback), the bundle resolves them via `require` | U/E | ✅ `crates/cordis/src/client.rs` (allowlist) + `crates/server/assets/runtime/primitives.js` + smoke (fixture `ui-kit`, C2-probe) |
| CLI-34 | Conformance n=2: a second real MIT plugin `dsh-remote@1.1.2` (vendored fixture, upstream client half unchanged, sha256 `5016e5d3…` in `package.json`, the host half is a stub) is discovered with the primitives in `host_modules`, its registry frame activates without errors when optional services (`betterSidebar`/`sidebarRight`/`webTerminals`) are absent, and the React slot `conversation.session.header.actions` mounts into the `conversation.header` region | E | ✅ smoke (fixture `crates/cordis/tests/fixtures/dsh-remote/`) |
| CLI-35 | Bridge services for reference plugins: `ctx.get('slots')` — an alias of the slot registry with `entries(key)`, `register` through it publishes a slot; `ctx.get('locale')` returns `{active: "en", locale: "en"}` and `subscribe` (since round 81 — also `register(ns, dicts)`); `ctx.inject(deps, callback)` calls the callback only when all dependencies resolve (an unknown service — the callback is not called); the last frame error is available as `window.__DSHR_LAST_ERROR__` (`{message, stack}`) | I | ✅ `crates/cordis/src/bridge.js` + `tests/bridge_harness.mjs` (102 checks) |
| CLI-36 | Bridge React contract (round 81): `React.memo`/`forwardRef` types are accepted as a slot component in host-React mode; the component receives reference host props (`wide`, `useTheme`, `useSession`) and a working `t()` seat for its locale (`{name}` substitutions); keyed registrations without `id` get distinct ids `<slot>:<key>`; `ctx.get('slots').entries(key)` returns `component` and `options` | I | ✅ `crates/cordis/src/bridge.js` + `tests/bridge_harness.mjs` (`reactScenario`, 5 checks; 102 in total) |
| CLI-37 | Conformance n=4: `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (MIT, vendored fixture, upstream client half unchanged, sha256 `ca700695…`) renders a floating badge in `shell.overlay` via `ctx.effect`/`ctx.interval`/`ctx.locale`; `dsh-genui@0.3.3` (MIT, sha256 `8f0500ad…`) — a GenUI toggle in `conversation.input.left` and a keyed registration of `conversation.chat.node`; both frames activate without errors, the two new plugins are visible in discovery and the registry | E | ✅ smoke (fixtures `crates/cordis/tests/fixtures/{ruoyang-balance,dsh-genui}/`) |
| CLI-38 | Conformance n=6: `dsh-session-superagent@0.10.12` (MIT, vendored fixture, upstream client half unchanged, sha256 `d58f0fa2…`, host half a stub) commits the composer dock (`conversation.composer.dock`) and activates without errors; `dsh-mnemon@0.5.46` (MIT, sha256 `d967402b…`) — a large multi-region plugin: activates, publishes slots and reconciles its own shadow registrations through the reference surface `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`; both plugins are visible in discovery, their registry frames come up without errors | E | ✅ smoke (fixtures `crates/cordis/tests/fixtures/{dsh-session-superagent,dsh-mnemon}/`, 69 checks in total) |
| CLI-39 | Conformance n=9 (ADR-013 §6 target of 8–12 reached): three new real MIT plugins with upstream client half unchanged (sha256 in `package.json`, host halves are stubs): `@99galaxy/dsh-plugin-market@1.2.2` (`sidebar.panellist` → region `sidebar.footer`, `react` only) — activates, publishes slots, its sidebar frame mounts; `dsh-plugin-codegraph-panel@0.6.5` (panel `settings.section`; upstream `immediately: true`; `react` only) — activates and publishes a slot; `@goodandready/dsh-plugin-notify@0.4.9` (`plugins.item`/`plugins.row.config` → region `plugins.detail`, primitives + react) — activates and publishes a slot; all three are visible in discovery, their registry frames come up without errors | E | ✅ smoke (fixtures `crates/cordis/tests/fixtures/{dsh-plugin-market,dsh-plugin-codegraph-panel,dsh-plugin-notify}/`, 75 checks in total) |
| CLI-40 | **C1 plugin host HTTP routes**: the host half registers a route (`kind: "exact"`/`kind: "prefix"`) via `ctx.inject(['webServer'])`/`webServer.register`; the sidecar starts a loopback-only server (per-process token), `__dshr_routes` returns the port/token/table; the dshr server proxies only allowlisted paths (GET/query/POST, request ≤ 1 MiB, response ≤ 8 MiB, timeout 15 s, permissive CORS for opaque-origin frames; reserved prefixes `/v1`/`/dshr`/`/openapi`/UI assets and unknown paths → dshr 404; reload/stop removes routes); frames with `host_modules` get `connect-src <origin>`, frames without it — `connect-src 'none'`; the real host half of `@kt11/dsh-deepseek-balance` responds through the plugin frame (`/dsh-balance/deepseek` → 500 JSON `{ok:false, code:"not-configured"}`, `/dsh-usage/sessions?tz=UTC` → 200 JSON with `sessions`, unknown → 404) | I/E | ✅ `plugins_live.rs` (`proxies_plugin_host_routes`, `plain_frames_stay_network_free`) + smoke 79/79 |
| CLI-41 | **C2: expanded design-system shim and primitives-heavy conformance**: the shim grew from 7 to 30+ exports based on the actual imports of real plugins — components `Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`Menu`/`MenuSurface`/`Modal`/`Toast`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`PathLabel`/`TextShimmer`, named `Icon*` with SVG glyphs and Proxy fallback for unknown names, `writeClipboard` and hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`; smoke renders a tree of all modeled primitives in a host-React frame (12 text markers, portal Menu/Modal/Toast) and verifies that the real contributions of `dsh-plugin-notify`/`dsh-mnemon` mount in the Plugins dialog without `__DSHR_LAST_ERROR__`; conformance n=11 — `dsh-plugin-debugging@0.8.1` (client sha256 `9b828160…`) and `dsh-plugin-studio@0.3.1` (client sha256 `1194c18b…`) activate without errors; at C2 time their UI on the missing host services `pluginManager`/settings remained unmounted, and round 89 (C1.2) revived it — studio renders tabs in Settings, debugging — a card in Plugins (see CLI-44) | U/E | ✅ `crates/server/assets/runtime/primitives.js` + smoke 79/79 at C2 time (after C1.2 — 82/82; fixtures `crates/cordis/tests/fixtures/{dsh-plugin-debugging,dsh-plugin-studio}/`) |
| CLI-42 | **C1 hardening**: prefix routes are matched identically in the sidecar, `CordisManager::http_route` and the fallback proxy (`/probe-prefix` and `/probe-prefix/a/b` → 200, exact wins over prefix, among prefixes — the longest); `GET /v1/plugins/status` returns per-plugin `routes` (a live table of host routes) next to `tools`; MCP pseudo-tools `list_resources`/`read_resource`/`list_prompts`/`get_prompt` do not enter the Cordis plugin's tool registry (real tools, e.g. `cordis__demo__probe`, remain); when bound outside loopback (`0.0.0.0:0`) the plugin route responds 403, and with `ServerConfig.allow_plugin_routes_lan`/`--allow-lan-plugin-routes` — 200; reserved and unknown paths still 404 | I | ✅ `plugins_live.rs` 16 checks (round 86: `proxies_plugin_host_routes` extended with prefix/status/meta-tools, `plugin_routes_are_loopback_only_unless_opted_in`; round 87 added `internal_session_snapshot_feeds_the_host_bridge`) + `crates/cordis/src/bootstrap.mjs`/`manager.rs`/`lib.rs` + `crates/cli/src/serve_cmd.rs` |
| CLI-43 | **C1.1: `sessions`/`sessionProjections` bridge**: the server writes `<home>/cordis/host.json` (`{url, token}`) and publishes `GET /v1/internal/session-snapshot` (recent ≤50 sessions: id/title/created_at/model/turns/steps and assistant usage events; message contents and prompts do not leave the server; 404 without a configured token, 401 on a wrong `x-dshr-internal-token`); the sidecar gets the path via `DSHR_HOST_BRIDGE`, refreshes the snapshot every 5 s and builds a DSH-shaped `ctx.get('sessions')` (`list()`/`get(id)`, `header.createdAt` in epoch ms, `log` with `request/context`, `session/title`, `assistant/message` usage) and `ctx.get('sessionProjections')` (`snapshot(session).values`: `sessionStats` turns/steps/`llmMs`=0 and `tokenUsage`; data may lag up to 5 s); the usage route of the real `@kt11/dsh-deepseek-balance` (`/dsh-usage/sessions?tz=UTC`) returns `sessions` ≥ 1 and totals | I/E | ✅ `plugins_live.rs` (`internal_session_snapshot_feeds_the_host_bridge`: usage fields, 401, 404) + `crates/cordis/src/bootstrap.mjs` (`refreshHostSessions`/`dshSessionFromSnapshot`) + smoke 80/80 (C1.1 bridge) |
| CLI-44 | **C1.2: `inject` seat, Cordis generators and `configForms`** — contracts without which the settings UI of real plugins remained inert: (1) a slot registration can give the component extra props via an `inject: () => ({...})` factory; they are merged on mount in React mode (together with host props) and in the imperative callback, while a throwing factory (no host service) degrades the component, writes an event to the frame log and **does not** mark the plugin as failed; (2) `ctx.slots.inject`, `ctx.inject` and `ctx.effect` accept `function*` — the body runs, all `yield` disposers are collected and called on teardown in reverse order; (3) `ctx.get('configForms')`/`ctx.configForms.get(entryId)` returns a form `{getSnapshot, subscribe, mutate(ops, revision)}`: the snapshot object is stable between notifications (a `useSyncExternalStore` requirement), `mutate` follows the revision contract (stale revision → `false`), the form in a frame is in-memory writable (edits do not survive a frame reload), and for host halves bootstrap writes a file variant `<home>/cordis/config-forms/<entry>.json`. Effect: the real plugin `dsh-plugin-studio@0.3.1` renders real tabs in Settings (`settings.plugins.tab`, own CSS, honest error states for stub host routes), and `dsh-plugin-debugging@0.8.1` — a settings card in Plugins (`plugins.bundle.config`), the toggle and Save round-trip through `configForms` | I/E | ✅ `crates/cordis/src/bridge.js` (`injectedProps`, `cordisDisposer`, `browserConfigForm`, `configFormsService`), `crates/cordis/src/bootstrap.mjs` (file `configForms`), `tests/bridge_harness.mjs` 102 (+3 in C1.2: seat-props, generator `slots.inject`, generator `effect`; +8 in C1.3 — see CLI-45; +4 in C1.4 — see CLI-46) + smoke 82/82 (+2: studio settings tab and debugging card) |
| CLI-45 | **C1.3: slot contract per the reference catalog (`SlotCore` semantics)** — registrations are validated against the generated DSH catalog (`deepseek-ai/deepseek-harness` @ `39163dd`, `cordis-client-runner/src/client/slot-catalog.ts`): 122 slots with `kind` (single 45 / list 48 / keyed 22 / chain 4 / hoc 3), `scope` (root 57 / session 60 / session-maybe 5), framework standard-kit and an `inject` flag (`crates/cordis/src/slot-catalog.json`, the host page publishes it as `window.__DSHR_SLOT_META__`). (1) unknown slot → `slot "<name>" is not declared` (the exception is the dshr extension spaces `panel`/`message.action`/`custom.*`/`x-*`/`dshr.*`); (2) `keyed` requires `key`, `list`/`hoc` — `id`, `chain` — `select`; (3) registering again into a cell (`single` — slot, `keyed` — key, otherwise id) at the same `priority` throws, a different `priority` shadows (the lower one renders); (4) a registration can declare child slots `children: {key: {kind, scope}}`, which live and are cascaded away together with the entry — this unblocked `dsh-mnemon` and its `mnemon.component.*`; (5) `ctx.slots.inject(key, factory)` waits for the slot declaration and restarts when it appears (reference registry semantics); (6) the shell receives only shadowing-winners (`single` — one, `keyed` — one per key, `list`/`chain`/`hoc` — all layers in priority → order → registration order); (7) component props = the catalog standard-kit (unimplemented hooks remain callable and return `undefined`, `sessionId` — from host-state) → `inject` seat → `ownerProps` from `window.__DSHR_FRAME__.ownerProps` → `t`; (8) `ctx.slots.spec(key)` returns `{key, kind, scope, standardProps, inject}`. Boundaries: `chain` is not dispatched by `select` (mounted in layers), `hoc` does not nest `children` between frames, store seats (`PropsStore`/`BoundActions`) and ownerProps from real shell render sites — the rest of C-full | I/E | ✅ `crates/cordis/src/bridge.js` (`SLOT_META`/`declaredSlots`, `declareChildSlots`/`undeclareChildSlots`, `normalize`, `winners`, `slotStandardProps`, `frameOwnerProps`, `slots.inject`/`spec`) + `tests/bridge_harness.mjs` 102 (+8: undeclared/keyed/chain/duplicate throws, single shadowing, catalog standard kit, ownerProps, plain values) + smoke 82/82 (real plugins register by the same rules; synthetic fixtures are augmented with a mandatory `key`, the dictionary — 124 keys) |
| CLI-46 | **C1.4: host services per the reference contract (`webServer`/`ctx.baseUrl`/`configForms`)** — cross-check with the `deepseek-ai/deepseek-harness` sources: (1) `webServer` (`packages/host/webserver/src/index.ts`) — exact and prefix tables are independent, a duplicate `(kind, path)` throws `webserver: duplicate <kind> route`, the path must be an absolute pathname without a trailing `/`, `?` and `#` and outside the reserved dshr API prefixes, `getOrigin()`/`port`/`protocol` return the origin of the dshr server from `<home>/cordis/host.json` (host-bridge), not the sidecar proxy's loopback port, `registerFallback`/`registerUpgrade` are unsupported in the sidecar and throw an explicit error; (2) `ctx.baseUrl` — a reference Cordis loader-context property: the `file://` URL of the plugin package root (host halves like `dsh-plugin-studio` resolve paths from it); (3) `configForms` (`packages/client/ui-settings/src/client/config-form-types.ts`) — a snapshot exactly `{status, value, base, user, revision: number, writable}` with stable identity between reads, `mutate(ops, expectedRevision?)` with atomic `set`/`unset` and a numeric revision-fence, helpers `set(field, value)`/`unset(field)`; the form in a frame is in-memory (edits do not survive reload), for host halves it is the file `<home>/cordis/config-forms/<entry>.json`. Checks: bridge harness 102 (+4: form contract, stable snapshot, set with numeric revision, unset), server `plugins_live` 16 (the proxy test is extended with duplicate-route and trailing-slash rules), smoke 82/82, cordis lib 26, workspace 365 passed + 3 ignored (desktop 21, 386 in total), web-e2e 16/16; the runtime artifact at C1.4 time did not change — 176 725 bytes (after C2.1, round 93, — 375 894 bytes; after C2.2, round 94, — 387 613 bytes). Boundaries: `registerFallback`/`registerUpgrade` are unsupported (needed by third-party SPA/WS plugins), browser `configForms` does not persist across reload, there is no live RPC mirror of settings; the rest of the reference work is a real port of `ui-primitives` from `packages/client/ui-primitives` (the next candidate), store seats/renderer, chain dispatch/hoc-nesting, ownerProps from real shell sites | I/E | ✅ `crates/cordis/src/bootstrap.mjs` (`validRoutePath`, `webRoutes`, `unsupportedWebServerFeature`, `ctx.baseUrl`, reference `configForms`), `crates/cordis/src/bridge.js` (`browserConfigForm`/`configFormsService` reference-shape), `crates/cordis/tests/bridge_harness.mjs` 102 (+4), `crates/server/tests/plugins_live.rs` (`proxies_plugin_host_routes`: duplicate-route/trailing-slash), smoke 82/82 |
| CLI-47 | **C2.1: design-system atoms and all icons ported from the reference** — `primitives.js` was rewritten based on `deepseek-ai/deepseek-harness` @ `39163dd` (`packages/client/ui-primitives/src`), not an independent shim: `Button` (variants primary/ghost/outline/toolbar, sizes md/sm, leading icon, forwardRef), `Input` (wrapper + leading icon), `Switch` (role switch, `aria-label`, thumb without visible text), `Checkbox` (native input + label, `data-modal-autofocus`), `Tag` (`data-tone`: outline/solid/neutral/quiet/success/info/warning/danger), `Pill` (span/button depending on the presence of `onClick`, `active`), `SegmentedControl` (tablist + indicator, roving tabindex, walk keys, `<id>-<value>`/`-panel`), `SegmentedTabs` (Pill tabs, grid indicator, Left/Right/Home/End with focus movement), `DisclosureRow` (header/row, `expandOnRowClick`, `previewChevron`, `collapsedContent`, `headerAccessory`, running-shimmer), `TextShimmer` (nested-context + decoration/sweep), `StateDot` (done/warning/ongoing/error/idle, SVG spinner, `appearance: "step"`), `PathLabel` (directory/name split, clipped mask, `title`), `Toast` (portal, `role=alert`, success check-circle, `holdMs`+fade, actions, anchor), `Modal` (portal, mask, Escape, focus, warning tone, headless, footer), `Menu` (data-rows/separators/labels, fixed list, outside/Escape, `selectedId`/`selectedIds`, portal; the full submenu/focus engine is **not** ported), `MenuSurface` (`forwardRef`, `data-menu-material`/`phase`), `Tooltip` (label-based anchor clone, hover/focus bubble; the placement engine is **not** ported); all **204** `Icon*` are generated from upstream `icons/artwork.ts` (exact SVG paths, stroke regular 1 / medium 1.3, inline instead of a document sprite, Proxy fallback for future names); styles — reference `--dsw-alias-*` tokens with fallbacks; synthetic fixtures are brought to the reference contracts (`StateDot state:"done"`, `Tooltip` with an element child). Checks: smoke 82/82 (two green runs in a row) — C2-probe checks structural features, not just text (`role=switch` with `aria-label`, `data-tone`, `tablist` tabs, the number of `svg`, `label.dshr-checkbox`, `textContent` of `[data-path-label]`); bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, 386 in total), web-e2e 16/16; the shared runtime artifact at the end of C2.1 — **375 894 bytes** (after C2.2, round 94, — 387 613 bytes; was 176 725; cached immutable once per page). Boundaries of C2.1 (full `Tooltip` closed in C2.2, see CLI-48; `Menu` core ported in C2.3, see CLI-49): the full `Menu` (submenu/focus) is not ported, `MarkdownText`/`JsonBlock` remain simplified dshr extensions (upstream requires shiki/katex/mdast), `Spinner`/`useAnchoredPosition` are also dshr extensions; store seats/renderer, chain dispatch/hoc-nesting and ownerProps from shell sites remain C-full | I/E | ✅ `crates/server/assets/runtime/primitives.js` (port of reference atoms + generation of 204 icons) + `scripts/plugin-smoke.py` (C2-probe: structural checks) + `scripts/check-runtime-assets.sh` (375 894 bytes at the end of C2.1; 387 613 bytes — CLI-48; 405 323 bytes — CLI-49; 415 972 bytes — CLI-50) + smoke (fixture `ui-kit`) |
| CLI-48 | **C2.2: full `Tooltip`** — the last simplified C2.1 atom brought to the reference port `packages/client/ui-primitives/src/Tooltip.tsx`: the label resolver is computed only on show; independent hover/focus triggers with `delayMs`/`focusDelayMs`; `openOnClick` pinning (a click opens and pins the bubble) with outside-pointer/Escape/Tab dismiss; `onlyWhenClipped`, `maxWidth`, `portal`, `data-side`/`data-pinned`, nested suppression via context, `aria-describedby` on pinning, pointer modality (focus after a pointer does not raise the bubble), touch hover excluded, forward ref through the anchor clone. `tooltip-placement.ts` is ported as is: requested side → opposite → perpendicular, viewport clamp and overflow fallback; `input-modality.ts` (`data-input-modality`, `pointerModality`) and `ShortcutKeys` (keycaps with `+` separators) are ported and exported; C2-probe is augmented with a `Tooltip` node in the synthetic fixture (`ShortcutKeys` is exported and drawn inside Tooltip) | U/E | ✅ `crates/server/assets/runtime/primitives.js` (`Tooltip`/`placeTooltip`/`ShortcutKeys`/input-modality) + `scripts/plugin-smoke.py` (C2-probe) + `scripts/check-runtime-assets.sh` (387 613 bytes at the end of C2.2; after C2.3 — 405 323 bytes; after C2.4 — 415 972 bytes), smoke 82/82 |
| CLI-49 | **C2.3: `Menu`/`MenuItemButton` per the reference core** — `Menu` was rewritten based on `packages/client/ui-primitives/src/Menu.tsx`/`MenuRow.tsx`: data `items` and component `MenuItemButton`, separators/labels, `reserveIcon` columns (contextual), selection `check`/`fill`, `danger`/`current`, disabled-reason via reference `Tooltip`, `shortcut` + `ShortcutKeys`, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/`describedby`/`keyshortcuts`/`current`), `children` rows and the `footer` group, `dense`/`compact`, portal positioning by anchor rect (`minWidthFromAnchor`/`anchorPoint`/`align`/`side`), contextual attribute; keyboard: Arrow/Home/End walk with roving focus, Escape closes and returns focus (`focusWithoutRing`), Tab "settles" the row / Shift+Tab leaves, ArrowRight/Left enters/exits a submenu, `autoFocus`; a one-level submenu opens on hover/ArrowRight and closes on ArrowLeft/Escape/selection; outside-pointer dismissal + closing on blur in an iframe, `closeOnPointerLeave` with 200 ms grace (`usePointerGrace`); exported `MenuItemButton`, `MENU_TRANSITION_MS`, `usePointerGrace`, `focusWithoutRing`, `isMobileDevice`. Boundaries at the end of C2.3: the full submenu machinery (`useMenuSubmenu`: single-panel back-page, cross-level hover grace) and `MenuGroup`/`observeStickyMenuGroups` are not ported — closed in C2.4 (CLI-50) | U/E | ✅ `crates/server/assets/runtime/primitives.js` (`Menu`/`MenuItemButton`/`usePointerGrace`/`focusWithoutRing`/`MENU_TRANSITION_MS`/`isMobileDevice`) + `scripts/plugin-smoke.py` (C2-probe) + `scripts/check-runtime-assets.sh` (405 323 bytes; after C2.4 — 415 972 bytes), smoke 82/82 |
| CLI-50 | **C2.4: reference submenu page-layout, focus contract, 200 ms hover grace and `MenuGroup`** — cross-check with `packages/client/ui-primitives/src/{Menu.tsx,MenuGroup.tsx,menu-submenu-position.ts}`: (1) submenu placement per `menu-submenu-position.ts` — if the child card fits next to the parent (right or left), it is a side-card; otherwise single-page layout: child rows replace the parent page, at the top a non-selecting back-row (`data-menu-back`, chevron-left, `submenuBackLabel` or the parent's label) + separator, and Escape/ArrowLeft return to the parent page with focus on the parent row; (2) focus contract — hover opens the submenu without stealing focus, ArrowRight/click focuses the first child row; (3) 200 ms hover grace between parent and child cards — moving the cursor into the child cancels the scheduled close (`cancelSubmenuClose`); (4) `MenuGroup` + `observeStickyMenuGroups` ported from `MenuGroup.tsx` — `section[role=group]` with `aria-labelledby`, `data-menu-group`/`data-menu-group-start`/`data-menu-group-heading`, sticky heading (`data-stuck`) on IntersectionObserver/ResizeObserver; C2-probe renders `MenuGroup`, a submenu parent and checks `menuRows >= 3` | U/E | ✅ `crates/server/assets/runtime/primitives.js` (`submenuNeedsPage`/`cancelSubmenuClose`/`data-menu-back`/`MenuGroup`/`observeStickyMenuGroups`/`data-stuck`) + `scripts/plugin-smoke.py` (C2-probe: `MenuGroup`, submenu parent, `menuRows >= 3`) + `scripts/check-runtime-assets.sh` (415 972 bytes at the end of C2.4; after C2.5 — 424 801 bytes), smoke 82/82 |
| CLI-51 | **C2.5: reference `JsonBlock` and API-compatible `MarkdownText` subset** — cross-check with `packages/client/ui-primitives/src/markdown/JsonBlock.tsx`: (1) `JsonBlock` — collapsible (▾/▸), props `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20 000 characters with a "truncated" tail, safe `JSON.stringify` with a fallback to `String` (cyclic payload, `undefined`); (2) `MarkdownText` — reference props surface (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/`textInteractionSource`) and a dependency-free GFM subset renderer: headings 1–6, paragraphs, ul/ol, fenced code, blockquote, hr, inline `code`/`**bold**`/`*italic*`/`~~strike~~`, links and images only `http(s)`/`mailto` (unsafe protocols `javascript:`/`data:` are dropped; relative images are not rendered), raw HTML is not rendered, `variant="compact"` gives `data-markdown-variant`/`data-text-interaction-source`; (3) C2-probe renders `MarkdownText` (heading, bold, fenced code, link) and `JsonBlock` (expanded JSON) and checks `.dshr-markdown h1`, `.dshr-markdown pre code`, `.dshr-json-block-body` and the text `"answer": 42`. Boundaries: the upstream markdown stack (micromark/mdast, shiki, KaTeX, footnotes, incremental streaming) is **not** ported — `MarkdownText` remains an API-compatible subset | I/E | ✅ `crates/server/assets/runtime/primitives.js` (`JsonBlock`/`MarkdownText`/`sanitizeHref`/`markdownBlocks`) + `scripts/plugin-smoke.py` (C2-probe: `MarkdownText`/`JsonBlock`) + `scripts/check-runtime-assets.sh` (424 801 bytes after C2.5), smoke 82/82 |
| CLI-52 | **C2.6: submenu mechanics per the reference** — cross-check with `packages/client/ui-primitives/src/{Menu.tsx,menu-submenu-position.ts}`: (1) side-card vs single-page is chosen by the measured width of the child card (the panel is measured hidden, as in reference `menu-submenu-position.ts`); (2) the side-card is positioned `fixed` and flipped/clamped against the parent card (right when there is not enough space on the right, left otherwise; top clamp against the viewport with `SUBMENU_MARGIN`), `minWidth` from the parent row width; (3) keyboard input is routed via `activeList` — navigation goes over the parent list or the child page depending on focus; (4) Escape/ArrowLeft from a child page close the submenu and return focus to the parent row (Escape at the root closes the menu and returns focus to the trigger); (5) 200 ms hover grace between parent and child cards, hovering another row collapses the open submenu, hover is allowed only for non-touch and `any-hover: hover` (`menuHoverAllowed`); (6) `data-menu-back`/`submenuBackLabel` non-selecting back-row in single-page layout. Checks: smoke 82/82 (C2-probe), bridge harness 105, `plugins_live` 17, workspace 366 passed + 3 ignored (desktop 21, 387 in total), web-e2e 16/16; runtime artifact 430 139 bytes | I/E | ✅ `crates/server/assets/runtime/primitives.js` (`menuHoverAllowed`, width measurement and `fixed` flip/clamp, `activeList`, Escape/ArrowLeft, `cancelSubmenuClose`, `data-menu-back`) + `scripts/plugin-smoke.py` (C2-probe) |
| CLI-53 | **C3.1: store-seats per reference `packages/client/store`** — (1) the shared module table publishes `@deepseek-ai/dsh-client-store` (`createSnapshotStore`/`subscribe`/`getSnapshot`/`set`/`update`, `defineStore` with init+actions and baked callbacks, `shallowEqual`); `zustand`/`immer` semantics are reproduced with a plain deep-copied draft, the `persist` key is accepted, and since round 220 (CLI-57) it is actually persisted through the shell; (2) a slot registration can declare `store: handle\|factory`; the frame owns one instance per scope-key (`session`/`session-maybe` → session id, otherwise root), the instance is reused by `(id, scopeKey)`; (3) the component receives `useStore(selector, equality?)` (a React subscription to `subscribe`, selector + custom `eq`) and baked `actions`; (4) the `inject` factory receives reference arguments: for session-scope — `(sessionId, actions)` with a store and `(sessionId)` without a store, for root — `(actions)`; a store factory error is reported and degrades the seat, not the plugin. Checks: bridge harness 105 (+3: `useStore`/`actions` in props, baked action mutates a framework-owned instance, inject receives `(sessionId, actions)`), smoke 82/82 (+store-engine check `defineStore` → `create` → `actions.inc` → snapshot `n === 1`), workspace 366 passed + 3 ignored (387 in total); artifact 430 139 bytes | I/E | ✅ `crates/server/assets/runtime/bootstrap.js` (`shallowEqual`/`createSnapshotStore`/`defineStore` in `window.__DSHR_MODULES__`) + `crates/cordis/src/bridge.js` (`resolveStoreInstance`/`storeProps`/`storeInstances`/`injectArguments`) + `crates/cordis/src/client.rs` (`HOST_MODULES` 7 ids) + `tests/bridge_harness.mjs` 105 (+3) + smoke (store-engine check) |
| CLI-54 | **C1.5: fallback routes + ownerProps plumbing** — (1) `webServer.registerFallback(handler)` as in reference `packages/host/webserver/src/index.ts`: one fallback slot, a second owner throws `webserver: fallback already registered`, the handler receives Node `(req, res)`, `unregister` frees the slot; the sidecar exposes a `fallback` flag in `__dshr_routes`, `CordisManager::http_fallback()` finds the single owner (walk in name order), and dshr proxies to the fallback only non-reserved unmatched paths (reserved `/v1`/`/dshr`/UI and explicit `/v1/fallback-probe` — 404, the fallback does not receive them); `registerUpgrade` (WebSocket) remains explicitly unsupported and throws `webServer.<name> is not supported by the dshr Cordis sidecar`; (2) ownerProps: the shell can pass render-site owner props in `/v1/plugins/{name}/host?ownerProps={...}`; the server validates a JSON object (non-object → 400 `ownerProps must be a JSON object`, length limit like `context`), embeds them in `window.__DSHR_FRAME__.ownerProps`, and the bridge merges them into props after store/seat share (reference `PropsRuntime` order: standard-kit → seat inject → store → ownerProps → `t`); real shell sites do not provide data yet — the Leptos shell's chat/turn model is needed (TECH-DEBT). Checks: `plugins_live` 17 (+`proxies_the_plugin_fallback_seat`, ownerProps embed/non-object rejection in the frame-config test), bridge harness 105, smoke 82/82, workspace 366 passed + 3 ignored (387 in total); artifact 430 139 bytes | I/E | ✅ `crates/cordis/src/bootstrap.mjs` (`fallbackHandler`/`registerFallback`/`fallback` flag), `crates/cordis/src/lib.rs` (`SidecarHttp.fallback`), `crates/cordis/src/manager.rs` (`http_fallback`), `crates/server/src/lib.rs` (`plugin_http_proxy` fallback, `ownerProps` in `frame_spec`/`FrameConfig`), `crates/cordis/src/client.rs` (`FrameSpec.owner_props`), `crates/cordis/src/bridge.js` (`frameOwnerProps`), `crates/server/tests/plugins_live.rs` (`proxies_the_plugin_fallback_seat`, `slot_host_page_embeds_the_frame_config`), bridge harness 105 |
| CLI-55 | **C4.1: shell chat/turn model, real owner shares and chain election** — (1) **chat/turn model** (`crates/web/src/main.rs`): each user message opens a new turn, the ordinal is written into `data-turn` of every message and into the owner share; `SlotFrame`/`SlotRegion` gained `owner_props`, which travels into the frame as `&ownerProps=...` (URL-encoded JSON); (2) **real owner shares**: `sidebar.session.action` → `{wide:true}`; `message.action` for user messages → `{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`); `composer.actions` → `ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`; (3) **chain election** (`crates/cordis/src/bridge.js`): a frame of a chain slot calls `select(ownerProps)` of its registration; `false` → `clear()`, empty DOM and a `chain-unselected` report, `true` → the selected entry renders (owner-specific dispatch without server-side JS); the server still validates `ownerProps` as a JSON object. Checks: bridge harness **107** (+2: chain-select `false`/`true`), web-e2e **18** (+2: turn ordinal on messages, mounted `composer.actions`/`message.action` regions), `plugins_live` 17 (ownerProps embed + non-object rejection), smoke 82/82, cordis 26, workspace 366 passed + 3 ignored (387 in total); the runtime artifact did not change — 430 139 bytes. Boundaries: owner props with functions (for example `settings.section.close`) are not passed — there is no callback bridge; several `select === true` render several frames (per-frame filtering, not a single owner-renderer); `conversation.chat.node` and the other conversation slots await the full chat-view | I/E | ✅ `crates/web/src/main.rs` (`owner_props` in `SlotFrame`/`SlotRegion`, turn node/`data-turn`, owner shares `sidebar.session.action`/`message.action`/`composer.actions`), `crates/cordis/src/bridge.js` (`chainElected` → `select(frameOwnerProps)`, `chain-unselected`, `clear()`), `crates/cordis/tests/bridge_harness.mjs` 107 (+2), `scripts/web-e2e.py` 18 (+2), `crates/server/src/lib.rs`/`crates/server/tests/plugins_live.rs` (ownerProps validation) |
| CLI-56 | **C4.2: owner props callback bridge, single chain owner-renderer, `hoc` nesting, full chat-view, `registerUpgrade`** — (1) **callback bridge** (`crates/cordis/src/bridge.js` + `crates/web/src/main.rs`): the shell encodes a function in owner props with the marker `{"$callback":"<name>"}`, the server as before requires a JSON object, and the bridge materializes the marker into a function that sends `ctx.action("callback", {name, args})` and resolves via `action-result` (the promise form of reference `openFile(path).then(...)`); the shell dispatcher: `settings.section.close` → close settings, `openFile` → inspector of the new `GET /v1/workspace/file?path=…` (workspace-confined after canonicalization, cap 64 KiB, `truncated`), `inspectCall` → inspector of a tool-call from chat-view, `forkAt`/`loadImage` — honest answers; the materialized callback keeps the marker, so forwarding owner props to a child slot re-serializes it, and an owner share larger than ~3000 characters (chat node) travels not in the URL but as an `owner-props` message after `ready` (the frame re-renders); (2) **chain** — reference election: the first registration (order priority → order → seq) whose `select(ownerProps)` did not return `null`/`false`/`undefined` wins, the component receives `{...ownerProps, matched}`; `SlotRegion` gives each chain slot to a single `ChainHost` owner-renderer, which mounts one candidate frame and advances on `chain-unselected` (and on a candidate's `error`), i.e. several `select === true` do not render several frames; the `slots` message carries `kind`/`priority`/`key`/`children` so the shell sorts candidates itself; (3) **`hoc` nesting** — an entry with `children` receives `renderSlot`/`renderSlotChain` (only declared keys, otherwise throw, like reference `boundRenderSlot`); the frame reports a placeholder (`anchor`: id/host/slot/ownerProps/rect — callbacks are re-serialized into markers), the shell mounts child slot frames absolutely over the anchor inside the parent's wrapper and returns the measured height (`anchor-size`) → the parent reserves space in its layout; child slots are excluded from flat mounting into regions; (4) **chat-view** — the transcript (`Message`/`ContentBlock`) is projected into the turn/node model (`user`/`assistant-step` with text/thinking/images/tool_use, `tool_result` is bound to a call by id), SSE events append the running node; conversation slots mount on a node: `conversation.chat.node` (keyed by kind; `user`/`assistant-step` — the shell's built-in render, kind-specific plugins replace it), `assistant-actions`, `message.images`/`user.images`, `reasoning.body`, `text-interaction`, `turnTail`, `user.before` (chain), `flow`, `markdown.fence` (hoc), `conversation.composer` (chain); new regions `chat.*`/`composer.chain`; (5) **`registerUpgrade`** — sidecar: an exact-path table of upgrade routes, a duplicate path throws `webserver: duplicate upgrade route`, path validation like HTTP routes, an `upgrade` listener with `x-dshr-sidecar-token` validation, the table in `__dshr_routes.upgrades`; `CordisManager::http_upgrade(path)`; dshr (`plugin_upgrade_proxy`) overrides the reserved/loopback policy, tunnels: replay of request-head with the token, reading the upstream handshake, a 101 response with its headers, `copy_bidirectional` via `hyper::upgrade`/`TokioIo`. Checks: bridge harness **119** (+12), `plugins_live` **18** (+`proxies_plugin_websocket_upgrade`: 101 + `Sec-WebSocket-Accept` + byte tunnel through a real socket, duplicate/trailing rejection, `upgrades` in status), web-e2e **18/18**, smoke **88/88** (+owner callback closes the settings dialog; +3 hoc probes: the child frame mounts inside the parent's wrapper, receives the measured height and renders the declared child slot), cordis 26, workspace 367 passed + 3 ignored (desktop 21, 388 in total); artifact 1 244 361 bytes (unchanged). Boundaries: the set of owner callbacks is fixed by the shell, core chat nodes are rendered by the shell, the node owner share is a row snapshot, `openFile`/`inspectCall` are inspectors, not an editor | I/E | ✅ `crates/cordis/src/bridge.js` (`materializeOwnerProps`/`serializeOwnerProps`/`ownerCallback`, `chainElection`, `boundRenderSlot`/anchors, `anchor-size`, `owner-props`), `crates/cordis/tests/bridge_harness.mjs` 119 (+12), `crates/web/src/main.rs` (`ChainHost`/`ChainInstance`, `NestedSeat`/`SlotAnchor`/`nested`, `ChatNode`/`build_chat_nodes`/`ChatNodeRow`, `Callback` dispatcher, `openFile`/`inspectCall` inspectors, `/v1/workspace/file` client), `crates/server/src/lib.rs` (`workspace_file`, `plugin_upgrade_proxy`/`parse_upgrade_head`), `crates/cordis/src/{bootstrap.mjs,lib.rs,manager.rs}` (`upgradeRoutes`, `SidecarHttp.upgrades`, `http_upgrade`, `PluginStatus.upgrades`), `crates/server/tests/plugins_live.rs` (+1) |
| CLI-57 | **C3.2: slot-store `persist` through the shell** — (1) `defineStore({persist:{key}})` keeps the snapshot in page-storage: key `dshr.store.<plugin>.<key>` (the scope-key becomes the `<key>:<scope>` suffix), hydration is asynchronous (the frame has an opaque origin and no storage of its own), a local mutation before the snapshot arrives wins, writes are debounced 120 ms, `clearPersisted()` removes the key and cancels the pending write; (2) the bridge publishes the adapter `window.__DSHR_STORAGE__` (`read`/`write`/`remove`) and sends a `store` message with `op`/`store_key`/`value`/`id`, the shell writes to `localStorage` and answers `store-result` addressed to the frame (several frames of one plugin are alive at once); (3) shell validation — empty, too long or control-character names are rejected, the value is ≤ 64 KiB, a storage error is returned to the reading plugin and does not crash the frame; (4) without `persist` or without the adapter, behavior is unchanged (`clearPersisted` — no-op). Checks: web 61 (+3: namespace and name limits, value cap), bridge harness 125 (+3: adapter, write→read, remove), smoke 99/99 (C2-probe: two mutations → a fresh handle hydrates `n === 2` → `clearPersisted()` → a new handle is empty), web-e2e 100/100, fmt/clippy | I/E | ✅ `crates/server/assets/runtime/bootstrap.js` (`persistKeyOf`/`storeStorage`/`hydrate`/`flush`/`clearPersisted`), `crates/cordis/src/bridge.js` (`window.__DSHR_STORAGE__`, `requestStore`, `store-result` branch), `crates/web/src/main.rs` (`store_storage_key`/`store_read`/`store_write`/`store_remove`/`post_store_result`, `store` arm), `scripts/plugin-smoke.py` (C2-probe persist) |
| CLI-58 | **C5.1: shadowing of the core built-in renderer** — `conversation.chat.node` is resolved by priority, like reference SlotMap: the built-in view = an entry with `CORE_RENDERER_PRIORITY = 0`, a plugin shadows only with `priority < 0` (the real `dsh-genui@0.3.3` registers `assistant-step` with `-1`), the default priority leaves the built-in view; only `keyed` cells are shadowed, `single` remain shell-owned; builtin-capture is implemented by track t3 (2026-12-17): built-in SlotMap entries of the frame and capture via `slots.entries()` (PLUGINS/ADR-042). Checks: 6 host-target unit tests of the web crate (`core_kinds_keep_the_builtin_renderer_without_a_registration`, `a_default_priority_registration_does_not_take_the_builtin`, `a_negative_priority_shadows_a_core_kind`, `a_shadowed_other_key_does_not_replace_this_node`, `plugin_specific_kinds_render_their_keyed_registration`, `non_keyed_registrations_never_replace_a_node`), `trunk build --release`, smoke 88/88 | U/E | ✅ `crates/web/src/main.rs` (`CORE_RENDERER_PRIORITY`, `chat_node_replaced_by_plugin`, `renderer_tests`), `crates/web/dist/*` |
| CLI-59 | **C5.2: fallback of a crashed renderer** — an error of the winning frame (`error` from the iframe) is recorded in `renderer_errors` by token and resolves the keyed cell to builtin, so the node does not remain empty; the row gets `data-renderer-state="builtin|plugin"` and `data-renderer-token`; an empty (null) render is respected and not replaced. Checks: web tests 8 (`a_crashed_winner_falls_back_to_the_builtin_view`, `an_unrelated_crash_does_not_remove_the_winner` and the C5.1 matrix), smoke 88/88; browser-probe merged with C5.3 | U/E | ✅ `crates/web/src/main.rs` (`renderer_errors`, `chat_node_renderer`, `renderer_tests`) |
| CLI-60 | **C5.3: live session stream instead of 5 s polling** — `GET /v1/internal/session-events` (SSE, `x-dshr-internal-token`) returns `event: session` with the same entry as the snapshot; the server publishes it after session creation, title generation and turn completion; when a subscriber lags — `event: resync`; the sidecar is hydrated from the snapshot, applies deltas (`mergeHostSession`), on resync/disconnect re-hydrates and reconnects with backoff (0.5→10 s), there is no permanent 5 s timer. Checks: server +3 (401/404/200 and the SSE header, session creation in the stream, usage after a turn), cordis 26+1+8+2, smoke 88/88 (the C1.1 usage route of the balance plugin sees sessions) | I/E | ✅ `crates/server/src/lib.rs` (`feed`, `publish_session`, `internal_session_events`, `session_summary_entry`), `crates/cordis/src/bootstrap.mjs` (`runHostFeed`/`streamHostSessions`/`mergeHostSession`), `crates/server/tests/http.rs` (+3) |
| CLI-61 | **C5.4a: live session sidebar** — public `GET /v1/sessions/events` (bearer/query token) returns the same stream as the internal feed; the shell keeps one `EventSource`, `merge_session_summary` replaces a known id and inserts a new one newest-first by `created_at`, `resync` re-reads `/v1/sessions`, unknown frame types are ignored. Checks: web 11 (+3: newest-first, replace-in-place, parser), server 20 (+1: 401 without a token, a creation event in the public feed), smoke 88/88 | I/E | ✅ `crates/server/src/lib.rs` (`session_feed`, `session_feed_stream`), `crates/web/src/main.rs` (`connect_session_feed`, `merge_session_summary`, `parse_session_feed`, `session_feed_tests`), `crates/server/tests/http.rs` (+1) |
| CLI-62 | **C5.4b: real `llmMs` and turn history** — `SessionEvent::AssistantMessage.latency_ms` (optional, `serde(default, skip_serializing_if)`; old journals replay), the agent measures the provider call, the session record carries `llm_ms`, `turns_detail` and `latency_ms` on the usage event, the sidecar returns `sessionStats.llmMs`; there is no thread model in dshr — the absence is recorded. Checks: session 6 (+1), server 20 (+fields in the feed), smoke 88/88 | U/I | ✅ `crates/session/src/events.rs`, `crates/agent/src/lib.rs`, `crates/server/src/lib.rs` (`session_summary_entry`), `crates/cordis/src/bootstrap.mjs` |
| CLI-63 | **C5.5: host service `pluginManager`** — `ctx.get('pluginManager')` with `list`/`listBundles`/`status`/`setPluginEnabled`/`installBundle`/`removeBundle`; requests go to `/v1/plugins/*` with `x-dshr-internal-token`, server plugin endpoints accept the internal-token on par with bearer (`authorize_service`). Checks: fixture `plugin-manager-probe` + stub server (`manager.rs`: list and toggle go over HTTP and return data), server 21 (+1 internal-token), cordis 26+1+9+2, smoke 88/88. Boundary: a facade over CLI operations, not the upstream pnpm manager | I/E | ✅ `crates/cordis/src/bootstrap.mjs` (`pluginManagerService`), `crates/server/src/lib.rs` (`authorize_service`), `crates/cordis/tests/fixtures/plugin-manager-probe`, `crates/cordis/tests/manager.rs` (+1) |
| CLI-64 | **C5.6a: settings store** — `GET/POST /v1/config-forms/{entry}` over `<home>/cordis/config-forms/*.json`: snapshot `{status,value,base,user,revision,writable}`, `ops` set/unset (path as a string with `.` or an array), numeric `expected_revision` → 409 on stale, atomic write `.json.tmp`+rename, `authorize_service` (bearer or internal-token), entry name `[A-Za-z0-9._:-]{1,128}`. Checks: server 23 (+2: round-trip + 409 + unset + persistence between requests; bad entry + internal-token), smoke 88/88 | U/I | ✅ `crates/server/src/lib.rs` (`config_form_*`, `authorize_service`), `crates/server/tests/http.rs` (+2) |
| CLI-65 | **C5.6b: browser `configForms` via host-relay** — a frame without a token/network sends `config-form-read`/`config-form-mutate` (with `expected_revision`) to the shell, the shell calls `/v1/config-forms/{entry}` and answers `config-form-snapshot`; the local snapshot is updated only from the response, a stale revision is rejected, the numeric revision is converted f64→u64. Checks: bridge harness 121 (+2: relay contract, stale revision), client-half smoke 89/89 (+1: after Save `<home>/cordis/config-forms/*.json` exists with `revision >= 1`) | I/E | ✅ `crates/cordis/src/bridge.js` (relay), `crates/web/src/main.rs` (`config-form-read`/`-mutate`/`post_config_snapshot`), `crates/cordis/tests/bridge_harness.mjs`, `scripts/plugin-smoke.py` (+1) |
| CLI-66 | **C5.7: closing the C-full phase** — cross-check of three directions: renderer semantics (shadowing + builtin-fallback), mounted-model sessions (stream, deltas, `llmMs`, per-turn history), host services (`pluginManager`, settings store + relay). Evidence: workspace 376+3 ignored (CI equivalent), desktop 38, web 11, harness 121, smoke 89; out-of-scope boundaries are recorded in LIMITATIONS/TECH-DEBT | I/E | ✅ [ADR-042](../adr/042-c-full-phase.en.md) §"Phase summary", PARITY/TECH-DEBT/ROADMAP updated |


## Turn delivery (TLA `TurnDelivery`)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| TD-01 | An accepted turn reaches terminal and writes turn_end; assistant/tool events only after turn_start+user_message; terminal clears pending | I/E | ✅ `crates/server/tests/turn_delivery.rs` (`a_stalled_turn...`, `a_provider_failure...`), e2e I3-04/I3-08 |
| TD-02 | Attempt/retry/retry_started/heartbeat arrive live before terminal; waiting is never silent | I/E | ✅ `turn_delivery.rs`, `crates/agent/src/tests.rs::a_tool_result_is_followed_by_visible_attempt_progress_before_a_stalled_error`, e2e I3-01/I3-05 |
| TD-03 | An attempt timeout goes to retry, then terminal error with `assistant_attempt`; idle timeout closes the turn; a long stream is not cut | U/I/E | ✅ `crates/llm-deepseek` (`a_hung_provider_is_bounded...`, `a_stalled_stream_fails...`, `a_long_stream_is_not_cut...`), e2e I3-02/I3-06 |
| TD-04 | Cancel in send/backoff/stream/approval/question frees the turn ≤1 s: synthetic `tool_result`, `turn_end(Cancelled)`, pending cleared | I/E | ✅ `crates/llm-deepseek` (`cancel_interrupts_an_inflight_send_immediately`, `cancel_during_backoff_returns_promptly`), `turn_delivery.rs`, agent `cancellation_*`, e2e I3-03 |
| TD-05 | `ask_user`: an HTTP answer resumes the turn; cancel clears the pending question; a 300 s timeout → error `tool_result` | I/T | ✅ `ask_user.rs::answers_an_ask_user_question_over_http`, `cancel_clears_every_pending_question`, `cancellation_clears_a_pending_question`; the 300 s timeout itself is model-only (`QuestionTimeout`), real seconds are not tested |
| TD-06 | The follow-up queue persists, drain takes exactly the FIFO head without duplicates/loss; cancel A leaves the queue alone | I/E | ✅ `http.rs::session_queue_persists_and_validates`, `a_drain_starts_the_queued_turn_through_the_self_endpoint`, e2e I3-07; model `QueueFIFO` + `DrainJump` control |
| TD-07 | While a turn is busy a second POST → 409; after terminal busy=false and the next turn is accepted | I/E | ✅ `turn_delivery.rs`, e2e I3-08 |
| TD-08 | Startup reconciliation closes an interrupted turn (`assistant_attempt("interrupted:…")`+`turn_end(Error)`), idempotently | U/E | ✅ `crates/server/src/reconcile.rs` unit, e2e I3-10 |
| TD-09 | A compaction/policy/budget error closes the turn via `end_with_attempt` (turn_end Error) | U/I | ✅ `agent::tests::compaction_failure_closes_the_turn_with_attempt_and_turn_end`, `request_progress_reaches_the_observer_and_a_provider_error_is_terminal`; negative counterexample `TurnDeliveryCompactionDropEnd` |

## Market install (TLA `MarketInstall`)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| MKT-01 | Only the configured index; plain http requires an explicit opt-in; switching the index resets preview/confirm | I/E | ✅ `plugin_index.rs::http_market_indexes_require_explicit_config_opt_in`, `manages_sources_and_searches_a_format_one_index`, e2e I2 |
| MKT-02 | A successful index is cached within TTL; a failure is not sticky (negative TTL), `refresh=true`/Retry forces a fetch; preview/install never accept a cached error | U/I/E | ✅ `plugin_index.rs::transient_index_failure_is_not_sticky_and_retry_forces_a_fetch`, `index_listing_reports_the_error_and_refresh_recovers`, unit `failed_fetch_is_not_cached_for_the_full_ttl`, `negative_cache_window_is_bounded`; negative `MarketInstallStickyCache` |
| MKT-03 | Preview shows the exact target (version/spec/npm_spec/commit) and compatibility; lifecycle warning; the list marks an `engines.dsh` mismatch as an advisory warning and a capability block as blocked (not compatible) | U/I | ✅ `plugin_index.rs` unit `preview_describes_the_target_and_warns_about_lifecycle_scripts`, `sorts_filters_pages_and_reports_engines_advisory`, `capability_blocked_preview_install_and_force_bypass` |
| MKT-04 | Install without `confirm:true` is rejected before the installer starts | I/T | ✅ `plugin_index.rs::install_requires_confirmation_and_treats_incompatible_versions_as_advisory`; negative `MarketInstallUnconfirmed` |
| MKT-05 | An `engines.dsh` mismatch is advisory and not blocking; only a capability block without `force:true` refuses (with `force:true` the install reaches the installer); a running/done install is exactly the previewed target | I/U/T | ✅ `sorts_filters_pages_and_reports_engines_advisory`, `capability_blocked_preview_install_and_force_bypass`, `unknown_without_engines_is_not_compatible`, `official_block_is_capability_blocked_in_market`; unit `evaluates_engines_dsh_against_supported_api_profiles`, `install_gate_blocks_only_capability_blocks`; counterexample `MarketInstallStaleTarget` |
| MKT-06 | Lifecycle scripts are blocked by default (`npm_config_ignore_scripts=1`) and run only with an explicit `allow_lifecycle_scripts` in the confirmed request | U/T | ✅ unit `install_command_blocks_lifecycle_scripts_by_default`, `preview_describes...`; counterexample `MarketInstallScriptsAlways` |
| MKT-07 | Install failure is honest: HTTP 500 `{ok:false, code, message, output}` (+504 on timeout), the UI never says "Installed" | U/I/E | ✅ `plugin_index.rs::failed_install_returns_an_honest_error_with_output`, unit `install_failure_message_is_localized_and_keeps_the_exit_code`, `installer_timeout_kills_the_child_process`; counterexample `MarketInstallFalseOk`, e2e I2-05 |
| MKT-08 | Structured failure log: route, redacted url, reason, cache=hit/miss, duration_ms, upstream_attempt | U | ✅ unit `market_failure_log_names_route_url_reason_cache_duration_and_attempt` |
| MKT-09 | `installed` reflects the live `CordisManager` after installing | I/E | ✅ `plugins_live.rs`, e2e I2 |
| MKT-10 | `dsh-api-profiles.json` is schema 1 with non-empty `profiles`, unique id/version, and its primary profile matches the vendor reference (`reference.version`/`repository`/`tag`/`commit` in `decisions.json`); the rule for adding a profile is documented in COMPATIBILITY | U | ✅ `api_profiles.rs::dsh_api_profiles_document_is_schema_1_and_matches_vendor_reference`, unit `plugin_index.rs::dsh_api_profiles_come_from_vendor_reference` |
| MKT-11 | Host capability contract v1: a plugin declares `dsh.capabilities` (`schema:1`, `requires:[{id,range}]`) in `versions[].capabilities`; the host advertises the closed `provided` set (`host.http-routes`, `host.config-forms`, `host.sessions-snapshot`, `host.session-projections`, `host.plugin-manager` @ `1.0.0`); a valid unadvertised/range-mismatched requirement → `capability-blocked` with reason/missing/owner; a satisfied requirement → the normal `engines.dsh` verdict (including unknown, not compatible); malformed/future declarations and invalid ranges are ignored and never block; the legacy overlay uses the same evaluate and the official catalog stays curated; `force:true` bypasses only a capability block | U/I/E | ✅ `host_capabilities` unit (`manifest_advertises_versioned_host_capabilities`, `satisfied_requirement_does_not_block`, `unsatisfied_range_blocks_with_provided_version_in_reason`, `unadvertised_capability_blocks_with_owner`, `malformed_or_future_declaration_does_not_block`, `official_catalog_missing_ids_are_not_advertised`), `plugin_index::tests::declared_capability_requirements_drive_compatibility`, `malformed_capability_declaration_preserves_engines_verdict`, `legacy_overlay_flows_through_declared_capability_evaluation`; integration `declared_capability_block_preview_install_and_force_bypass`, `malformed_capability_declaration_is_not_a_market_block` |
| MKT-12 | Handshake/advertisement: top-level `hostCapabilities` in `/market/index`, `/market/preview`, `/internal/host-info`; sidecar `hostCapabilities` service (`snapshot()`/`inject`, empty `provided` without a bridge) | I/E | ✅ `market_exposes_host_capabilities_advertisement`, `internal_host_info_lists_presets_defaults_and_workspaces`, cordis `sidecar_exposes_host_capabilities_service`; unit `capability_requirement_version_is_independent_of_product_and_api_profile` |

## Settings write (TLA `SettingsWrite`)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| SET-01 | A stale `expected_revision` → 409 with the actual revision, `config.yaml` untouched; `ui`/`quality` share the fence | I | ✅ `quality_settings.rs::quality_and_ui_writes_share_a_revision_fence`, `ui_config.rs::ui_writes_are_revision_fenced`, `provider_settings.rs::writes_a_profile_and_fences_the_revision` |
| SET-02 | A crash between `config.yaml` and `config.revision`: the pending marker completes the bump before any read/write; a stale client gets 409 | I | ✅ `quality_settings.rs::a_pending_revision_marker_closes_the_config_revision_crash_window`; counterexample `SettingsWriteCrashWindow` |
| SET-03 | Model/search/UI/quality write one `config.yaml` under the shared lock+fence: fields are not lost, revision is monotone | I | ✅ `quality_settings.rs::model_and_search_writes_share_the_revision_fence`; counterexamples `SettingsWriteStaleWrite`, `SettingsWriteNoFence` |
| SET-04 | Host settings document (`settings.json`): per-namespace revision, 409 `settings/conflict`, readonly, runtime projections | I/E | ✅ `http.rs::host_settings_describe_mutate_and_revision_conflict`, `host_settings_project_runtime_knobs_into_config_yaml`, `host_settings_read_only_home_refuses_writes`, e2e I1 |
| SET-05 | `configForms` persist with a revision fence | I | ✅ `http.rs::config_forms_persist_with_a_revision_fence` |
| SET-06 | The client mirror is updated by the response/`settings/document-updated`/reload; a conflict returns the current pair | E/I | ⚠ no dedicated test for the SSE event: the UI subscribes (`next.js:4263`), e2e I1 passes; model `MirrorConsistent` + counterexample `SettingsWriteMirrorWrong` |

## WASM

| ID | Case | Lvl. | Status |
|---|---|---|---|
| WASM-01 | Core-ABI module: load, call, guest error | U | ✅ `crates/wasm` |
| WASM-02 | Component model/WIT: types, call | U | ✅ |
| WASM-03 | Ed25519 signature: valid/broken/foreign key | U | ✅ |
| WASM-04 | Limits: fuel, memory cap, timeout | U | ✅ |
| WASM-05 | Directory hot reload: new/modified/removed plugin | I | ✅ |
| WASM-06 | Stale tools of a removed plugin do not remain in the registry | I | ✅ |
| WASM-07 | Negative: a module without capabilities gets no fs/net | I | ⚠️ S2 |

## server

| ID | Case | Lvl. | Status |
|---|---|---|---|
| SRV-01 | Auth: header/query token, absent/invalid → 401 | I | ✅ `crates/server/tests` |
| SRV-02 | Rate limit: N requests, then 429 + Retry-After | I | ✅ |
| SRV-03 | Sessions: create/list/get, SSE events, cancel | I | ✅ |
| SRV-04 | Approvals/questions endpoints: resolve, unknown id | I | ✅ |
| SRV-05 | `/v1/tools`, `/v1/rpc`, OpenAPI, PWA manifest | I | ✅ |
| SRV-06 | Plugins: install/toggle/remove — name validation, CLI call | I | ✅ |
| SRV-07 | `status`/`reload`: 200/404/502, without a supervisor — 501 | I | ✅ `plugins_live.rs` |
| SRV-08 | `/v1/plugins/installed` follows the supervisor | I | ✅ |
| SRV-09 | `/v1/plugins/clients` and delivery modes | I | ✅ |
| SRV-10 | `/host` inline: CSP without network, the bundle does not reference outside | I | ✅ |
| SRV-11 | `/asset/{cap}/{path}`: scope, TTL, traversal, size | I | ✅ |
| SRV-12 | A hostile Host does not enter the CSP | I | ✅ new |
| SRV-13 | SSE keep-alive and client reconnect | I | 📋 S3 |
| SRV-14 | Request body over the limit → 413 | I | 📋 S3 |
| SRV-15 | `/host`: validation of `frame`/`mode`/`slot`/`id`/`context`, 400 on garbage; slot mode requires `slot`+`id` | I | ✅ `plugins_live.rs` |
| SRV-16 | `/host` with `dsh.client.runtime`: `</script>` in the runtime → 400; runtime larger than 8 MiB → 413 | I | ✅ `plugins_live.rs` (`rejects_a_runtime_that_closes_the_script_tag`, `rejects_an_oversized_plugin_runtime`) |
| SRV-17 | `GET /v1/runtime/react-18.3.1.js`: immutable cache and `nosniff`, unknown file/version → 404; the opt-in host page references the runtime and does not embed React; a hostile `Host` does not enter the CSP of the opt-in frame | I | ✅ `plugins_live.rs` (route, headers, 404, CSP with origin) |
| SRV-18 | Fallback proxy of plugin host routes: allowlist from `CordisManager` (exact and prefix, exact wins, among prefixes — the longest), method/query/body are passed through, reserved and unknown paths → 404, internal `__dshr_*` tools and MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) do not enter the registry, `GET /v1/plugins/status` returns live `routes`; routes are removed when the plugin stops; when bound outside loopback without `allow_plugin_routes_lan`, the proxy responds 403 | I | ✅ `plugins_live.rs` (`proxies_plugin_host_routes`, `plugin_routes_are_loopback_only_unless_opted_in`, `plain_frames_stay_network_free`) |

## Web UI

| ID | Case | Lvl. | Status |
|---|---|---|---|
| WEB-01 | Theme light/dark, persistence in localStorage, `?theme=` | E | ✅ headless |
| WEB-02 | Token connection, session list, response stream | E | ✅ |
| WEB-03 | Approval/question dialogs | E | ✅ |
| WEB-04 | Plugins panel: catalog, ratings/reviews, install | E | ✅ |
| WEB-05 | Client halves: regional mounting of slots (17 regions), eager registry, resize, theme | E | ✅ smoke |
| WEB-06 | Deep link `?token=&plugin=` connects automatically | E | ✅ smoke |
| WEB-07 | No console error/5xx during the scenario | E | ✅ smoke (fails on errors) |
| WEB-08 | Keyboard accessibility of panels | E | 📋 S3 |
| WEB-09 | Agent Stop: visible only while running, square glyph, localized aria-label/tooltip (ru/en), focus, `POST /v1/sessions/{id}/cancel`, double Escape; idle → hidden; partial answer and draft preserved; the partial is journaled before `TurnEnd(Cancelled)` and after a full page reload remains together with the localized stopped marker; a new turn after cancel and after reload works; React `/` and Leptos `/legacy` | E | ✅ `web-e2e.py` (E/F sections: primary + separate Stop, en/ru, legacy, full reload) |
| WEB-10 | Official React shell: a finished tool call shows a human-readable action row via the vendored `ui-tool`, not `Unknown surface event: tool-call`; the read row has `Read · notes.txt` and `state=ok`, and no fallback is present | E | ✅ `web-e2e.py --only-tool-call` |

## sandbox

| ID | Case | Lvl. | Status |
|---|---|---|---|
| SBOX-01 | macOS Seatbelt: writing inside is allowed, outside — denied | I | ✅ `crates/sandbox` + CLI tests |
| SBOX-02 | Linux Landlock: paths and network | I | ⚠️ CI-only |
| SBOX-03 | Linux seccomp: network calls are forbidden | I | ⚠️ CI-only |
| SBOX-04 | Windows AppContainer: writing inside/outside (real runner) | I | ✅ CI (`ci.yml`) |
| SBOX-05 | Fail-closed: unknown platform → deny | U | ✅ |
| SBOX-06 | `DangerFull` disables restrictions only with an explicit flag | I | ✅ |

## jobs / team / workflow / schedule

| ID | Case | Lvl. | Status |
|---|---|---|---|
| JOB-01 | Durable job: start, status, resume after restart | I | ✅ `crates/jobs` |
| JOB-02 | Job cancellation and timeout | I | ✅ |
| TEAM-01 | Retries, budget, subagent tree | I | ✅ `crates/team` |
| WF-01 | Workflow: steps, branches, step error | I | ✅ `crates/workflow` |
| SCHED-01 | Cron parsing, DST/timezones, concurrent-run lock | I | ✅ `crates/schedule` |

## extensions (LSP / office / browser / search)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| EXT-01 | LSP: hover/definition/references/diagnostics | I | ✅ `crates/lsp/tests` |
| EXT-02 | Office: docx/xlsx/pptx creation and reading | I | ✅ `crates/office` |
| EXT-03 | Browser CUA: open/click/type/screenshot/close | I | ⚠️ requires a browser |
| EXT-04 | Search: FTS5 index, reindexing | I | ✅ `crates/search/tests` |

## interfaces (ACP / SDK / TUI / i18n)

| ID | Case | Lvl. | Status |
|---|---|---|---|
| IFACE-01 | ACP: initialize, sessions, permission, fs/terminal | I | ✅ `crates/acp/tests` |
| IFACE-02 | ACP: `session/list`, `set_mode`, `close`, `resume` | I | ✅ |
| IFACE-03 | ACP elicitation for `ask_user` | I | ✅ |
| IFACE-04 | SDK client: sessions, stream, errors | I | ✅ `crates/sdk/tests` |
| IFACE-05 | TUI: rendering, diff details, i18n ru/en | U | ✅ `crates/tui`, `crates/i18n` |

## desktop / release

| ID | Case | Lvl. | Status |
|---|---|---|---|
| DESK-01 | Tray: show/hide, profiles, exit; close-to-tray | I | ✅ `crates/desktop` |
| DESK-02 | Recovery window: retry/safe mode/diagnostics/plugins | I | ✅ |
| DESK-03 | Provider wizard → `desktop.env` 0600, restart | I | ✅ |
| DESK-04 | Updates: channel, download, SHA256, installation | I | ✅ |
| DESK-05 | Window modes and materials | E | ⚠️ manual check |
| DESK-06 | Single-instance: `<home>/desktop.lock` is exclusive, a second launch forwards the folder and exits, restart hands over the lock within ≤ 3 s | U/E | ✅ desktop `instance::tests` + `tests/single_instance.rs` |
| DESK-07 | Login-shell env: parser of delimited `env -0`, probe/owned filter, `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` timeout, live capture | U/E | ✅ desktop `login_env::tests`, `--check` → `54 variables from /bin/zsh` |
| DESK-08 | CLI launcher: `<home>/bin/dshr` with `--home`/`--profile`, permissions 0755, `~/.local/bin` link without overwriting someone else's command | U | ✅ desktop `cli::tests` |
| REL-01 | Deterministic archives and a reproducible binary | I | ✅ `scripts/check-reproducible.sh` |
| REL-02 | 5 targets, SHA256SUMS, Ed25519, provenance | I | ✅ CI |
| REL-03 | Bottles/formula/ghcr publication (mock registry) | I | ✅ CI |
| REL-04 | DMG/`.app`, `codesign --verify` | I | ✅ |
| REL-05 | Notarization + staple + `spctl` | I | ❌ not required (owner's decision); ad-hoc signing |

## Coverage

Tool: `cargo-llvm-cov` (llvm-tools-preview installed).

```sh
cargo llvm-cov --workspace --summary-only          # таблица по крейтам
cargo llvm-cov --workspace --html --open           # отчёт с ветвями
cargo llvm-cov --workspace --fail-under-lines 80   # гейт для CI
```

Thresholds worth fixing in CI:

| Area | Line target | Rationale |
|---|---|---|
| `tools`, `config`, `session*`, `llm*` | ≥ 90% | pure functions, cheap tests |
| `cordis`, `server`, `agent` | ≥ 80% | there is I/O and processes, some branches are defensive |
| `desktop`, `tui`, `cli` | ≥ 60% | GUI/interactive, covered by e2e |
| whole workspace | ≥ 80% | base gate |

The current measurement (this run) — see the table below; uncovered lines are
looked for first in: I/O error handlers, branches of platform sandbox backends,
rare SSE/streaming states and in release packaging code.

### Baseline measurement (2026-11-14, `cargo llvm-cov --workspace --summary-only`)

| Metric | Covered | Total | % |
|---|---|---|---|
| Lines | 15 303 | 20 984 | **72.9%** |
| Functions | 1 626 | 2 429 | 66.9% |
| Regions | 13 980 | 18 601 | 75.2% |

Weakest spots (by lines):

| File | Lines |
|---|---|
| `cli/src/tui_cmd.rs` | 0% (not executed in tests) |
| `tui/src/lib.rs` | 39.4% |
| `lsp/src/lib.rs` | 52.0% |
| `wasm/src/manager.rs` | 53.9% |
| `llm-openai/src/lib.rs` | 58.6% |
| `llm-deepseek/src/lib.rs` | 62.8% |
| `sdk/src/lib.rs` | 64.6% |
| `server/src/lib.rs` | 70.0% |
| `cordis/src/manager.rs` | 75.8% |

Priorities for closing gaps:

| Priority | Area | What to cover | Cases |
|---|---|---|---|
| S2 | LLM wire | provider errors/redirects/timeouts, reasoning blocks | LLM-02, LLM-05, LLM-07 |
| S2 | server | SSE reconnect, body limits, stream errors | SRV-13, SRV-14 |
| S2 | cordis manager | `sync`/`reload` error branches, concurrent operations | SUP-10, SUP-12 |
| S2 | wasm manager | load/signature errors in the hot-reload path | WASM-05, WASM-06 |
| S2 | lsp | server start errors, timeouts, restart | EXT-01 |
| S3 | tui | render snapshots of states | IFACE-05 |
| S3 | CLI commands | `tui`/`prompt`/`doctor` happy path | — |

CI gate (after closing S2): `--fail-under-lines 80` for the workspace and
`--fail-under-lines 90` for `tools`, `config`, `session*`, `llm`,
`cordis/src/client.rs`.
