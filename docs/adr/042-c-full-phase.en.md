[Русский](042-c-full-phase.md) | English

# 042. C-full as a separate phase: core renderer semantics, mounted session model, host services

- **Status:** Accepted; **phase C5 closed 16.11.2026** (rounds 106–114) with documented boundaries
- **Date:** 2026-11-16
- **Clarifies:** [041](041-c-full-decision.en.md) (where C-full was deferred), [040](040-react-client-half.en.md), [013](013-cordis-compat.en.md) §5
- **Affects:** PLUGINS.md, PARITY.md, TECH-DEBT.md, ROADMAP.md, ROUNDS.md

## Context

[ADR-041](041-c-full-decision.en.md) closed C-lite/C1/C2 and deferred C-full as a
separate phase: the remaining items were core renderer semantics (a plugin
cannot replace the built-in rendering of core nodes), the mounted session model
(the bridge serves a snapshot with ≤ 5 s latency and simplified projections),
and host services `pluginManager`/`settings` (they do not exist, so part of
plugins' settings UI runs on a `configForms` stub).

The owner chose a **separate phase** (16.11.2026): the three named directions
are built as C5.1–C5.7 rather than as point increments.

The reference is `deepseek-harness@39163dd` (0.2.2-rc.3): `packages/client/ui-*`,
`packages/client/store`, `packages/client/modules`, `packages/host/webserver`,
`packages/boot/plugin-manager`, `apps/desktop`. The real plugin
`dsh-genui@0.3.3` confirms the contract: the built-in renderer is a **SlotMap
entry**, a plugin registers the same cell with a lower `priority` (`-1`),
shadows it, and can "capture" the built-in component via
`slots.entries("conversation.chat.node")`.

## Decision

### Boundaries adopted for dshr

1. **The built-in renderer is a registry entry with priority `CORE_RENDERER_PRIORITY =
   0`.** A plugin shadows the built-in renderer only with an explicit `priority < 0`; with
   `priority >= 0` the built-in renderer wins. This is faithful shadowing from the
   reference and at the same time a safeguard: a plugin that merely
   registered a cell does not take the built-in view away from the user.
2. **Builtin-capture (the C5 boundary was lifted by track t3, 2026-12-17).** In
   C5 the built-in renderer was a Leptos component and `slots.entries()` did
   not include built-in entries. The frame now publishes built-in SlotMap
   entries (`conversation.chat.node` — 16 kinds at priority 0,
   `conversation.chat.reasoning.body` — priority 100) with a React built-in
   view over the owner props; a plugin can shadow the cell (negative priority)
   and capture the builtin through `entries()` (`component`, `inject`,
   `children`), as `dsh-genui` does for reasoning. See the t3 section below.
3. **Replacement is possible only for `keyed` cells** (`conversation.chat.node` by
   node key). Shell `single` cells (composer, sidebar) remain
   shell-owned: they cannot be replaced, only augmented via
   `list`/`chain`/`hoc`.
4. **Renderer failure returns the built-in view.** If the winning frame fails
   (`__DSHR_LAST_ERROR__`/`error` report) or is empty, the shell shows the builtin;
   this makes shadowing safe.
5. **Mounted-model is event-driven, without polling.** Sessions are updated by the server
   event stream; the snapshot remains only as initial hydration.

### Phase slices

| Slice | What | DoD |
|---|---|---|
| **C5.1** | Renderer registry: builtin as a priority-0 entry, shadowing core nodes with negative priority, dropping hard-coded `user`/`assistant-step` | shell builds the view via `renderer_winner()`; bridge harness checks ordering; e2e-probe: a plugin with `priority:-1` replaces `assistant-step`, with `priority:0` it does not |
| **C5.2** | Fallback on winning frame error: the shell remembers `error` per frame token, returns builtin and marks the row with `data-renderer-state`; an empty render is respected as the plugin's decision (the reference does not substitute a null render) | ✅ round 107: 8 unit tests (including "failed winner → builtin" and "a foreign error does not remove the winner"), smoke 88/88; browser-probe with a failing chat-node renderer — together with C5.3 (needs chat+plugin in one scenario) |
| **C5.3** | Live session stream: `GET /v1/internal/session-events` (SSE, same token), the `session` event = the same record as in the snapshot; `resync` on lag; the sidecar is hydrated by the snapshot and applies deltas | ✅ round 108: 3 server tests (401/404/200, session creation, usage after turn), sidecar without 5-s polling (reconnect with backoff + snapshot), smoke 88/88 |
| **C5.4a** | Mounted-model in the shell: public `GET /v1/sessions/events` (bearer), the sidebar lives on `session` events without reload | ✅ round 109: server feed + `connect_session_feed` (merge/replace, newest-first), `resync` → snapshot; web 11 unit, server 20, smoke 88/88 |
| **C5.4b** | Projections: real `sessionStats.llmMs` (step latency in the journal) and turn history instead of `llmMs=0`; dshr has no thread model — recorded as absent | ✅ round 110: `latency_ms` in `AssistantMessage` (optional, backward-compatible), `llm_ms`/`turns_detail` in the session record, sidecar `llmMs`; session backward-compat test, server field test, smoke 88/88 |
| **C5.5** | Host service `pluginManager`: a facade over server plugin endpoints (`list`/`status`/`setPluginEnabled`/`installBundle`/`removeBundle`), internal token as an alternative to bearer | ✅ round 111: service in the sidecar + conformance fixture `plugin-manager-probe` (list/toggle through a stub server), server internal-token test, smoke 88/88. The upstream pnpm manager (bundle patches, registry plans, build-approvals) is not ported — those are dshr CLI operations |
| **C5.6a** | Settings store: server `/v1/config-forms/{entry}` (GET/POST, `ops` set/unset, numeric revision-fence, atomic write, internal-token) over `<home>/cordis/config-forms/*.json` | ✅ round 112: 2 server tests (round-trip with 409 on stale revision, unset, bad entry, internal-token), smoke 88/88 |
| **C5.6b** | Browser `configForms` via host relay to this store: frame → shell → `/v1/config-forms`, synchronous snapshot for `useSyncExternalStore` | ✅ round 113: bridge relay (`config-form-read/mutate` → `config-form-snapshot`), shell handlers, harness 121 (+2: relay + stale revision), smoke **89/89** (+1: the edit is actually in `<home>/cordis/config-forms/*.json`) |
| **C5.7** | Closure: reconciliation of the three directions, PARITY/TECH-DEBT matrix, report | ✅ round 114: the direction is closed with the boundaries below; workspace 376+3 ignored, desktop 38, web 11, harness 121, smoke 89; docs updated |

### Invariants

- **I1.** The built-in renderer cannot be *removed*: when a plugin is absent or fails,
  the cell is always rendered by the shell.
- **I2.** Priorities are deterministic: `(priority, order, plugin, id)`;
  a duplicate `(name, key, priority)` in the bridge throws (as in SlotCore).
- **I3.** The winning frame is mounted once: `SlotRegion` for a keyed cell
  filters by winner, not by all entries.
- **I4.** The event model does not lose events: SSE reconnect with `Last-Event-ID`,
  a gap → full rehydration from snapshot.
- **I5.** `pluginManager`/`settings` grant no ambient authority: only
  operations already permitted by CLI/HTTP, with the same checks.

### Phase metrics

- Session update latency in the UI: was ≤ 5 s, target ≤ 1 s (p95).
- Plugins whose settings UI works without error states: ≥ 2
  (`dsh-plugin-studio`, `dsh-plugin-debugging`).
- Conformance regressions: 0 (n=11 upheld at every slice).
- Coverage: new server paths — integration tests; bridge — harness; shell —
  e2e-probe for each slice.

## Phase results (16.11.2026)

| Direction | Slice | Commit | How it is proven |
|---|---|---|---|
| Core renderer semantics | C5.1 shadowing by `priority` | `3e563b1` | 6 unit tests of the web crate; the built-in view is a cell entry with `CORE_RENDERER_PRIORITY`, a plugin shadows only `priority < 0` |
| | C5.2 fallback of a failed frame | `c3e24f6` | web 8 unit (failed winner → builtin), `data-renderer-state/token`, smoke |
| Mounted session model | C5.3 live stream | `7408db2` | server +3 (SSE, creation, usage after turn), sidecar without 5-s polling, smoke |
| | C5.4a live sidebar | `2d0bf02` | web 11 unit (+3), server +1, smoke |
| | C5.4b `llmMs` and turn history | `ab79227` | session +1 (backward-compat), server fields, smoke |
| Host services | C5.5 `pluginManager` | `8c8b276` | cordis +1 (probe fixture through stub server), server +1 |
| | C5.6a settings store | `338df29` | server +2 (revision-fence, unset, bad entry, internal-token) |
| | C5.6b relay and persistence | `ee78493` | harness 121, smoke 89 (settings file is created after Save) |

**Final gates (clean environment, 16.11.2026):** root **376 passed +
3 ignored, 0 failed**, desktop **38** (35 unit + 3 integration), web **11**,
bridge harness **121**, client-half smoke **89/89**, browser e2e **18/18**;
fmt/clippy/deny clean. Earlier in the agent sandbox a run produced 373 passed and
17/18 e2e — this is a limitation of nested `sandbox-exec`/PTY, not of the code: a
clean run confirmed it.

**Closed "in scope":** a plugin can replace the built-in rendering of a
core node and safely roll back; sessions live on an event model with a real
`llmMs` and per-turn history; `pluginManager` and the settings store are available
to host halves, browser forms are persistent.

**Consciously out of C5 scope (recorded in LIMITATIONS/TECH-DEBT, not debt):**
porting the upstream pnpm `PluginManager` engine (bundle patches, registry plans,
`allowBuilds`, version-exemptions) — those are CLI operations in dshr;
DSH configuration engine semantics (schemas, layers, migrations) — dshr stores a document with a
revision; DSH thread model — subagent sessions are independent.
Builtin-capture was lifted by track t3 (2026-12-17, see the t3 section).

## Alternatives

- **Point increments (ADR-041 option 3)** — cheaper, but does not close
  renderer semantics and mounted-model as a contract; rejected by the owner.
- **Close as "not planned"** — rejected.
- **Full React shell (option D of ADR-040)** — against ADR-003 and not required
  for the three named directions.

## Consequences

- PLUGINS.md gets the shadowing contract (negative priority) and a note about
  builtin-capture (implemented by t3, see below).
- TECH-DEBT: the rows "renderer semantics", "bridge sessions — snapshot", "host
  services pluginManager/settings" move into the phase with explicit slices.
- PARITY: full React compatibility is no longer "deferred" and becomes a
  phase with a plan; C-full no longer holds up an owner decision.

## Compat-hardening t8: closing the C-full gaps (16.12.2026)

The gap register is [COMPATIBILITY-GAPS](../COMPATIBILITY-GAPS.en.md), rows
CF-1…CF-6 and AB-3. The status below follows the verifiable criterion of each
row.

| ID | What was done | Evidence | Remaining |
|---|---|---|---|
| CF-1 | The pinned reference `packages/client/ui-*` list is recorded (67 packages, `da0d984`, 0.2.3-alpha.4) with a decision for every missing package; `THIRD_PARTY_NOTICES` covers all 16 vendored packages; an inventory gate was added | `crates/server/assets/vendor/reference-ui-packages.txt`, `crates/server/assets/vendor/decisions.json` (53 entries: 28 equivalent-in-shell, 24 accepted-gap, 1 external boundary AB-2; owner/date 13.12.2026), `scripts/check-vendor-inventory.py` (called by `scripts/check-runtime-assets.sh`), `plugin-smoke` checks a live surface for every one of the 14 vendored ui packages | 24 upstream-only feature packages are not vendored — this is the owner's local owner-scope parity decision, not a UI promise |
| CF-2 | Single shell context: the shell is the single state owner, frames receive `shell-context` (`version: 1`, `source: "shell"`), the bridge provides read-only `ctx.get('shellContext')` and `useShellContext`; `host-state` stays an alias; the route map and deadline are in ADR-040 | bridge harness (one update → one subscriber call, version/source/contract), `plugin-smoke` (two plugins — `hooks` and `regions` — observe one update from one source); conformance n=11 unchanged | Iframe realms cannot share React Context object identity; the shared context is a shell-owned observable. Moving `/` to the official React shell follows the ADR-040 route map (Q1 2027) |
| CF-3 | Probe tests for the remaining items: core-node shadowing (`priority < 0` replaces `assistant-step`, `priority: 0` does not), builtin-capture (t3: built-in SlotMap entries, capture via `entries()`; see the t3 section), event-driven mounted-model update (a `session` event updates the sidebar without reload) | `crates/web/src/ui/chat_node.rs` (`renderer_tests`), `crates/cordis/tests/bridge_harness.mjs` (builtin-capture probe), `crates/web/src/main_tests.rs` (`probe_mounted_model_updates_from_session_events`), `plugin-smoke` (live-event-session and the official shell live update), server SSE tests | t3 (2026-12-17) lifted the builtin-capture boundary; the residual list in this ADR is empty apart from accepted boundaries |
| CF-4 | The `dsh.client.runtime`/`host_modules` contract is versioned (`CLIENT_CONTRACT_VERSION = "1.2"`), published in `/v1/health.client_contract` (`branches`, `host_runtime_version`, `host_modules`, `runtime_max_bytes`, `signature`); the host artifact returns `x-dshr-runtime-sha256`; discovery records `runtime_bytes`/`runtime_sha256` and rejects a runtime > 8 MiB early; `dsh.client.external` is rejected explicitly | `crates/cordis/src/client/mod.rs` (unit tests for the contract, size, `external`), `crates/server/src/plugin_web.rs`/`lib.rs`, `plugin-smoke` (both branches, checksum health/header/body, discovery size+checksum); the bridge publishes `__DSHR_CLIENT_CONTRACT__` | There is no separate JS-runtime signature: integrity is npm/package plus checksum; the boundary is recorded in PLUGINS. Both branches are active; the deprecation plan is a major contract bump only |
| CF-5 | The owner decision of 13.12.2026 and the route map; track t4 (2026-12-17) moved `/` and desktop to the official React shell, Leptos remains the fallback at `/legacy` | ADR-040 section "Route map and owner decision"; `plugin-smoke`/`web-e2e` verify the official shell on `/` (default) and the legacy flows on `/legacy`; dshr Settings/Plugins/Market are panels of the official shell | Feature packages vendored by t2, SlotMap/builtin capture closed by t3; the plugin bridge/owner-renderer stay on the `/legacy` fallback |
| CF-6 | Owner decision of 13.12.2026: pixel parity is non-blocking; the manual checklist is in `docs/UI-PARITY-MATRIX.md` §3; the automatic non-blank 1280/mobile gate stays in smoke | `plugin-smoke` (non-blank desktop/mobile), `docs/UI-PARITY-MATRIX.md` §3, `docs/C-FULL-ACCEPTANCE.md` | There is no automatic golden diff — per the owner decision; comparison with the reference remains manual |
| AB-3 | `dsh.client.external` is no longer ignored: discovery returns an explicit "not supported … self-contained" error | unit test `rejects_the_unsupported_external_modules_contract`; a note in PLUGINS/TECH-DEBT | — |

## t3: SlotCore semantics and builtin capture (2026-12-17)

Boundary C5 no. 2 is lifted. `crates/cordis/src/client/bridge.js`:

- **Built-in SlotMap entries.** The frame publishes 16 `conversation.chat.node`
  kinds (`priority: 0`) and `conversation.chat.reasoning.body`
  (`priority: 100`) as registry entries. They are never reported to the shell as
  plugin slots; the shell renders its own Leptos builtin while the cell is not
  shadowed.
- **`slots.entries()`** returns the reference shape (`component`, `options`,
  `inject`, `children`, `select`, `store`) and live objects: mutating
  `entry.children` persists (dsh-genui borrows the reasoning body onto its
  shadow entry). `entriesOfSlot()` returns the shadowing heads per cell and all
  candidates for `chain`.
- **Shadowing.** A plugin shadows a core node only with `priority < 0`;
  registering at priority 0 into an occupied built-in cell is a SlotCore error.
  The shadowed builtin stays in `entries()`; `entriesOfSlot()` returns the
  winner.
- **Capture.** The captured builtin component renders the node data from the
  owner props (React 19 host runtime); the shell still renders its own Leptos
  builtin for unshadowed cells. `dsh-genui` captures the built-in
  `assistant-step` and renders it for reasoning.

Checks: bridge harness (builtin entries/entriesOfSlot/live children/shadowing);
`plugin-smoke` (genui capture, captured builtin render, core-node shadowing,
mounted-model); web `renderer_tests` (shadowing/fallback) and
`probe_mounted_model_updates_from_session_events`; conformance n=11 without
regressions. The CF-3/FP-3 residual is closed.

## t4: official React shell by default (2026-12-17)

FP-2/CF-5 are closed: `/` and desktop serve the official React shell (stock
route); Leptos remains the fallback/compatibility shell at `/legacy`.

- `crates/server/src/lib.rs`: `/` -> `next_shell::page` (official shell, CSP +
  loopback session cookie), `/legacy` -> `web_assets::index` (Leptos), `/next`
  stays an alias/probe, `/conversation-probe` is the probe.
- `crates/server/assets/next/next.js`: default `/` starts the official shell
  (`ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat` on real
  sessions) plus dshr Settings/Plugins/Market panels layered on top
  (`#dshr-official-toolbar`/`#dshr-official-panel`; `#settings` opens Settings,
  including the desktop settings window). Settings reads/writes
  `/v1/config/ui` and `/v1/config/model`; Plugins uses `/v1/plugins/{installed,
  status,clients,toggle}`; Market uses `/v1/plugins/market/{indexes,index,
  preview,install}`.
- `crates/server/src/plugin_web.rs`: the official conversation/chat stack is
  part of the shell tier (required by the default route); plugin frames keep
  the base tier.
- The `/legacy` fallback keeps the Leptos shell, plugin frames, owner-renderer/
  chain, ownerProps callbacks, store seats and hoc; regressions are not allowed.
- Checks: `plugin-smoke` (163/163) moved the official-shell checks to `/` and
  added the Settings/Plugins panels; legacy flows run on `/legacy`. `web-e2e`
  checks legacy on `/legacy` and the default `/` official shell,
  sessions/sidebar/composer, Settings, Plugins, Market (local index + preview)
  and `/#settings`. `cargo test -p dshr-server --test http` checks both routes.

## t16: plugin frames and slots in the official React shell (2026-12-17)

The t4 remainder is closed: `/` and desktop (the official React shell) mount
external Cordis client halves and their slots, while Leptos `/legacy` remains
the fallback.

- `crates/server/assets/next/next.js`: registry frames for all
  `/v1/plugins/clients` (`shell=official`) and slot frames in the official
  SlotCore; the bridge host handles `ready`/`slots`/`resize`/`error`/`action`/
  `store`/config-forms, broadcasts `shell-context` (sessions, theme,
  `language`), `theme` and ownerProps; owner callbacks and store seats work
  through the shell.
- `crates/server/src/next_shell.rs` + `lib.rs`: `GET /slot-catalog.json` (the
  slot catalog for separating standard and owner props); CSP, cookie and the
  other routes are unchanged.
- `crates/cordis/src/client/bridge.js`: the boundary remounts when
  `owner-props` arrives, so a late owner share does not leave the slot in an
  error state.
- Checks: `plugin-smoke` — 172/172 (the external `@smoke/official-probe`:
  shell.overlay, ownerProps in sidebar.session.action, a store seat, an
  owner callback in conversation.chat.turnTail; real plugins in official
  slots); `web-e2e` — 139/139 (the external `@web-e2e/official-probe` in
  shell.overlay on default `/`); `/legacy`, `/next`, `/conversation-probe` and
  the Settings/Plugins/Market panels are preserved.
- The t16 remainder is closed by t18 (2026-12-17): chain election, nested
  children/anchor slots and builtin capture work in the official plugin host;
  see the "t18" section.

## t18: full SlotCore semantics of the plugin host (2026-12-17)

The t16 remainder is closed: chain election, nested child/anchor slots and
builtin capture work in the official React shell; `/legacy` remains the
fallback.

- `crates/server/assets/next/next.js`: a chain slot gets one owner-renderer
  (`select: () => ({})`) with ordered plugin candidates; a candidate frame runs
  `select` in its bridge and sends `chain-unselected` on decline/error; the
  wrapper mounts child anchor frames by rect, forwards ownerProps and
  `anchor-size`, and builtin capture uses the frame's built-in SlotMap entries
  (`dsh-genui`, `official-probe`).
- `crates/cordis/src/client/bridge.js`: unchanged (chain/anchor/capture are
  already supported by the bridge since t3/t8; t18 uses them from the official
  shell).
- Checks: `plugin-smoke` — 177/177 (chain decline→winner, `x-official.child`/
  `x-regions.child` anchor frames with ownerProps, builtin capture,
  `dsh-genui`); `web-e2e` — 142/142 (chain, anchor child, capture on default
  `/`); `conformance` — 11/11, install=0/mount=0; `/legacy` has no regressions.
- Remaining: a chain slot with plugin candidates does not use a stock fallback
  when every candidate declines; `panel`/dshr slots without an official region
  do not render.

## t15 (2026-12-18): final refresh

Full parity is closed by t15: every row of [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.en.md)
is closed or recorded as an owner decision/permanent boundary; the final report
is [reports/full-parity-final-2026-12-18.en.md](../reports/full-parity-final-2026-12-18.en.md).
