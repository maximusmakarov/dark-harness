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
2. **Builtin-capture is not supported.** The built-in renderer is a Leptos component
   in the shell; it cannot be exposed to a sandboxed iframe as a React component.
   `slots.entries()` still does not include built-in entries. A plugin that
   relies on capturing a builtin (like `dsh-genui` for reasoning and
   fileMentions) degrades to its own rendering; this is a documented
   divergence, not a bug.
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
revision; builtin-capture (the built-in Leptos view cannot be exposed to an iframe as a
React component); DSH thread model — subagent sessions are independent.

## Alternatives

- **Point increments (ADR-041 option 3)** — cheaper, but does not close
  renderer semantics and mounted-model as a contract; rejected by the owner.
- **Close as "not planned"** — rejected.
- **Full React shell (option D of ADR-040)** — against ADR-003 and not required
  for the three named directions.

## Consequences

- PLUGINS.md gets the shadowing contract (negative priority) and a note about
  the absence of builtin-capture.
- TECH-DEBT: the rows "renderer semantics", "bridge sessions — snapshot", "host
  services pluginManager/settings" move into the phase with explicit slices.
- PARITY: full React compatibility is no longer "deferred" and becomes a
  phase with a plan; C-full no longer holds up an owner decision.
