[Русский](C-FULL-ACCEPTANCE.md) | English

> **Updated 2026-12-21 (t10 INT):** the vendor inventory is refreshed to 0.3.0-rc.4
> (74 reference packages; 38 vendored `ui-*` 0.3.0-rc.4; cordis 4.2.1; decisions:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). The 67-package / 0.2.3-alpha.4 numbers below describe
> the state before t10; the current state is `crates/server/assets/vendor/decisions.json`
> and the [t10 report](plans/2026-12-20-parity-integration.en.md).

# C-full acceptance

Status: **C-full accepted by the owner on 13.12.2026 within the scope of local owner-scope
parity; full parity was closed by t15 (2026-12-18).** The official chat view
ui-chat/ui-conversation renders in the official shell with real sessions,
transcript and live streaming; `request/context` and `system/message`
are projected; all four SessionStatus fields are live. The official React shell
is the stock shell on `/` and in desktop; plugin frames/slots and full SlotCore
semantics (chain/anchor/builtin capture) work there (t4/t16/t18); all 24 feature
`ui-*` packages are vendored (t2). Current boundaries: the native OS folder
picker (AB-2; replaced by a server-side directory browser) and pixel parity
(the non-blank gate exists, manual review remains); config/thread parity was
closed by t5/t6, the free-standing matrix is [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md).

## Confirmed evidence

- `vendor-ui-smoke.mjs`: 349 exports of official primitives under React 19.
- `plugin-smoke`: **148/148** (conformance n=11, chain owner-renderer,
  official ui-chat **renders the chat view** in the shell, real session list and
  **transcript**, host facts, `inputActions.setDraft`/`submit`, Shiki/KaTeX,
  security checks).
- `approval-e2e.py`: a real `write` outside the workspace → approval → tool →
  final answer; then `ask_user` → question event →
  `POST /questions/{id}` → answer in the transcript.
- `shell-approval-e2e.py`: the same tool turn through the official composer in
  `/conversation-probe?demo=shell`, Allow clicked in the browser, final answer
  in the chat snapshot.
- `audit-unwraps.py`: production=0; `repo-hygiene.py`: clean;
  `check-runtime-assets.sh`: OK.
- Loader: DSH-compatible `__ModuleLoader__`, `require.async`, `deps`,
  lazy Shiki grammars; there is no manual primitive shim in the runtime.
- Runtime: official `@deepseek-ai/dsh-client-ui-react` (React 19),
  `ui-primitives`, `ui-theme` (CSS + runtime), `ui-slots`, `ui-renderer`,
  `ui-session`, `ui-layout`, `ui-sidebar`, `ui-context-menu`, `ui-shortcuts`,
  `ui-responsive`, `ui-workspace` (probe), `ui-conversation` (probe) — all
  vendored with LICENSE/checksums and `THIRD_PARTY_NOTICES.md`.
- Runtime separation: plugin frames get the base tier; `/next` — the shell tier;
  the conversation probe has its own `/probe-runtime.js`.
- The official shell (`/conversation-probe?demo=shell`) mounts
  `ui-layout` + `ui-context-menu` + `ui-workspace` + `ui-sidebar` +
  `ui-conversation` + `ui-chat`: `main`/`main.conversation`/
  `conversation.session`/`conversation.view` are registered, the official
  composer and header render, the sidebar takes real sessions from
  `/v1/sessions`, `remote.$host` from `/v1/health`, `plugin-smoke` verifies
  this without slot crashes. Screenshot — `docs/screenshots/ui/official-shell-1280-dark.png`.
- Security: Host `X-Frame-Options: DENY`, plugin `frame-ancestors 'self'`,
  `'unsafe-eval'` only behind the `--allow-unsafe-eval` flag, same-origin assets,
  official MarkdownText sanitization.

## Owner answer status (Q1–Q14)

| Q | Answer | Status |
|---|---|---|
| Q1 | all `ui-*` | **partially**: design-system/ui packages vendored and applied; `ui-conversation`+`ui-chat` active, the official chat view (`main` → `conversation.view` → `chat.flow` → composer) **renders**; `ui-session-status` updates `running` from `/v1/sessions` by polling (all four SessionStatus fields: `running`/`pendingInteraction`/`completionUnread`/`completionFailed`), `remote.$host` is taken from `/v1/health`, `sidebarRight` opens a workspace file in the rightbar-viewer, `fileDrag` — prepare/start with File for drag-out, `connection.state` live, `ui-sidebar`/`ui-workspace` mounted, the sidebar shows real sessions, the official chat view renders the real transcript, live text/tool deltas and the approval/question card from SSE with resolution via the API, switches between sessions, sends/cancels turns and attachments through the composer (`POST /v1/sessions/{id}/turns`) (text/reasoning/tool-call/tool-result + user images; `request/context` and `system/message` are projected), `workspaces.list` contains the real workspace (session cwd), grouping works |
| Q2 | visual parity | **partially**: official layout/sidebar/theme/conversation/composer at `/conversation-probe?demo=shell`, screenshot in `docs/screenshots/ui/`; sidebar/header — real sessions, chat view — real transcript, live streaming (text + tools) and approval/question card with Allow/Deny/option resolution, switching, sending turns and attachments, no screenshot regression gate |
| Q5 | React 19 | **done** (official `ui-react`) |
| Q6 | host services as in DSH | **partially**: sessions/theme/locale/shortcuts/contextMenus/responsive/workspace/conversation/sessionStatus (`running` from `/v1/sessions`, polling 5 s; `completionUnread` from turns; `pendingInteraction` from `pending`), `remote.$host` — home/workspace from `/v1/health`; `connection.state` (`connected`/`disconnected`), `sidebarRight` and `fileDrag` live |
| Q7 | config/thread parity | not planned until ADR-042 is revisited |
| Q8 | Tauri 2 platforms | fixed; the loader does not use Chromium-only APIs |
| Q9 | security | done: XFO/frame-ancestors, opt-in unsafe-eval, same-origin, sanitization |
| Q10 | budgets | guardrail fixed; runtime separation implemented |
| Q11 | acceptance | plugin-smoke 148/148 + conformance; visual smoke: non-blank 1280px + mobile frames |
| Q12 | licenses | `THIRD_PARTY_NOTICES.md`; MIT licenses vendored |
| Q13 | i18n/themes | light/dark tokens ready; English locale |
| Q14 | order | A/B done; C local owner-scope implemented (chat view, sessions, transcript, live, approval/question, workspace, system/request); E outside the phase (ADR-042) |

## Remaining items and boundaries

1. **Transcript edge cases — closed.** The durable transcript is projected
   (`turn/start`/`step/start`/`user/message`/`assistant/message`/`tool/call`/
   `tool/result`/`turn/end`; text/reasoning/tool cards), live deltas come
   from SSE `/v1/sessions/{id}/events` as `assistant/live-chunk`.
   `request/context` and `system/message` are projected; pagination is not needed
   because history is loaded in full. Switching, sending turns,
   attachments and streaming work (rounds 424/426/427/429/448).
2. **`ui-session-status` and host services.** closed: all SessionStatus fields,
   `connection`, `pendingInteraction`, `fileDrag`; host reading records
   (`read`) are a property of the shared Host and do not apply to a standalone CLI.
3. **Workspace operations.** Sessions are grouped by the real workspace;
   add/create/rename/pin/archive work, persist on the server and survive reload; the session cwd is canonicalized.
4. **Config engine / thread model parity (E).** Not planned until
   ADR-042 is revisited; no separate debt in TECH-DEBT.
5. **Pixel parity.** A non-blank 1280/mobile gate exists in smoke;
   comparison with the reference remains manual review.

## Fixed C-full boundaries

C-full is **closed**; no separate track is opened. Owner's decision
13.12.2026:

- **Native OS folder picker** — P3/optional backlog. Open
  only on a product requirement; criteria: Tauri 2, macOS/Windows/Linux matrix,
  fallback to the server-side directory browser,
  security review. If the requirement appears, it is a separate UX task,
  not a return to C-full.
- **Config/thread parity** — do not plan until ADR-042 is revisited.
- **Pixel parity** — non-blocking; the non-blank gate is already in smoke,
  the rest is manual review.
- **History pagination** — not needed: history is loaded in full.

### Final run (round 451)

- `plugin-smoke` — **148/148** (desktop/mobile frames, chat/transcript/live,
  approval/question, workspace + reload, directory browser, drag-out).
- `web-e2e` — **107/107**; `approval-e2e` and `shell-approval-e2e` — OK.
- `cargo test -p dshr-server --test http` — 52 passed;
  `dshr-cordis --test bridge` — 1 passed; session packages — ok.
- `fmt`/`clippy -D warnings`, `check-runtime-assets`, `audit-unwraps`,
  `repo-hygiene` — clean.

Closed in round 421: `ui-chat` apply and chat view registration (item 1
of the previous list). The cause of past failures was not `SlotMap`: the `main` spec
existed (`s.spec('main')` = `keyed/root`), but `conversation.apply`
failed before `slots.inject('main')` on the synthetic session shape
(`uiSession.provide` synchronously resolves the current binding → `InputHub.shellFor`
→ `session.projections.faceOf`). A DSH-shaped session (snapshot, projections,
eventSource-window, binding, retainInfo-facets, `sessions.scope`) +
`uiSession.sessionStatus` + the real `uiWorkspace` from `ui-workspace` +
`useContextMenu` + locale/tokens carried apply to completion; sidebar/workspace
are mounted in the same shell.

## How to check

```bash
cargo test -p dshr-cordis --test bridge
python3 scripts/plugin-smoke.py --binary target/debug/dshr
bash scripts/check-runtime-assets.sh
python3 scripts/audit-unwraps.py --check
python3 scripts/repo-hygiene.py --check
python3 scripts/approval-e2e.py
python3 scripts/shell-approval-e2e.py
```

## Final verification (round 58)

```
plugin-smoke                    114/114
cargo test -p dshr-cordis --test bridge   ok
vendor-ui-smoke.mjs             349 exports, exit 0
test-web-fetch-distill-gate.py  OK
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

The original C-full core is verified. Local owner-scope parity is implemented:
the official chat view renders, the session list, host facts,
durable transcript, live streaming, approval/question, workspace operations and
system/request events are real; `ui-session-status` provides all four fields.
Config/thread parity (Q7) — outside the phase per ADR-042.

On the Q14 reviewer's point: parity must not be cut at the expense of the loader or SlotMap —
they remain the verified foundation above.


## Session outcome (final round 64)

Verified: **148/148** (at round 64 it was 116/116), bridge test,
vendor-ui-smoke 349, web-fetch gate, assets,
audit production=0, hygiene clean.

Official chat: **active and rendering** — the diagnosis of round 64 ("the engine
`slots.inject('main')` does not materialize main") turned out to be a consequence of
`conversation.apply` failing on the synthetic session shape; after a DSH-shaped session
`main`/view are registered and composer/header render (round 421).

Remaining boundaries: native OS folder picker (a server-side
directory browser exists), config/thread parity (Q7, ADR-042) and pixel
parity (non-blank gate exists). Loader and SlotMap have not degraded.

## Round 421 — official chat view

```
official shell (probe runtime):
  main=1, main.conversation=1, conversation.session=1,
  conversation.view=1, conversation.chat.flow=1,
  composer.bar nodes=33, root=1
  slots crashes: none; chat fiber state=2
  real sessions in sidebar: 2; header title from session displayTitle
  transcript: user/assistant/tool events projected; no live streaming
plugin-smoke                    148/148
cargo test -p dshr-cordis --test bridge   ok
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

Closed in round 423: the durable transcript `/v1/sessions/{id}` is projected into
the DSH-shaped event log, the official chat view shows real
user/assistant/tool nodes.

Screenshot: [official-shell-1280-dark.png](screenshots/ui/official-shell-1280-dark.png).
The shell still uses the probe runtime (the shell tier does not carry
conversation/chat bundles); this is a deliberate boundary, not a regression.

## Compat-hardening t8 (16.12.2026): closing the C-full gaps

The register is [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md) (CF-1…CF-6,
AB-3); the change summary is in [ADR-042](adr/042-c-full-phase.en.md) and
[ADR-040](adr/040-react-client-half.en.md).

- **Owner boundaries.** The 13.12.2026 acceptance recorded local owner-scope
  parity and the C-full boundaries. It explicitly confirms that the accepted
  scope includes: builtin-capture was recorded as a boundary on 2026-12-13 (the
  built-in renderer is not a SlotMap entry and `slots.entries()` does not expose
  it; shadowing only at `priority < 0`); track t3 (2026-12-17) lifted that
  boundary — built-in SlotMap entries and capture are implemented (see the
  "C-full t3" section below), pixel parity is non-blocking with a manual checklist
  ([UI-PARITY-MATRIX](UI-PARITY-MATRIX.en.md) §3) and the non-blank 1280/mobile
  gate in smoke; the official React shell was served at `/next` and
  `/conversation-probe?demo=shell` per the ADR-040 route map, and track t4
  (2026-12-17, FP-2) made it the stock shell on `/` and in desktop (Leptos
  remains the `/legacy` fallback).
- **CF-1.** The reference `packages/client/ui-*` list (67 packages at
  `da0d984`), decisions for the 53 missing packages
  (`crates/server/assets/vendor/decisions.json`: 28 equivalent-in-shell,
  24 accepted-gap, 1 external boundary AB-2) and the
  `scripts/check-vendor-inventory.py` gate (LICENSE/checksums/notices/decisions)
  were added; `plugin-smoke` checks a live surface for every one of the 14
  vendored ui packages.
- **CF-2.** A single shell context (`shell-context`, read-only
  `ctx.get('shellContext')`, `useShellContext`) with one state source in the
  shell; `plugin-smoke` confirms that two plugins observe one update.
  Cross-realm iframe isolation remains a boundary (React Context object
  identity is not shared); composition is slots/chain/ownerProps.
- **CF-3.** Probe tests: core-node shadowing, builtin-capture (implemented by
  t3), and event-driven mounted-model updates; a live session reaches the
  sidebar via `/v1/sessions/events` without a reload.
- **CF-4.** The `dsh.client.runtime`/`host_modules` contract version `1.2` is
  published in `/v1/health.client_contract`; the host artifact and the plugin
  runtime carry checksums, and the runtime is limited to 8 MiB already at
  discovery; `dsh.client.external` is rejected with an explicit error (AB-3).
- **Checks (t8).** `cargo test -p dshr-cordis --lib` (53 passed),
  `cargo test -p dshr-cordis --test bridge` (1 passed, harness), the web crate
  (66 passed), `scripts/check-vendor-inventory.py` (clean),
  `cargo test -p dshr-server --test http` (52 passed),
  `cargo test -p dshr-server --test plugins_live` (27 passed), `plugin-smoke` —
  **155/155**, `web-e2e` — **107/107**, `cargo clippy -p dshr-cordis -p
  dshr-server --all-targets -- -D warnings` — clean, `check-runtime-assets.sh`
  (including the inventory gate) — OK.


## C-full t2 (2026-12-17): 24 feature ui packages vendored

Closes FP-1 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md): the design system now
covers the full pinned reference list of `@deepseek-ai/dsh-client-ui-*`.

- **All 24 feature packages are vendored** at version `0.2.3-alpha.4` from the
  npm tarballs of the reference pin (`reference-ui-packages.txt`, `da0d984`);
  provenance (tarball sha256 + npm integrity) is in
  `crates/server/assets/vendor/decisions.json` (`schema: 2`, `vendored`). Each
  package ships `client.js` (source-map comment removed), `LICENSE` (MIT),
  `checksums.txt` and a `README.dshr.md` with version and source;
  `ui-brand-official` also ships its `breach-atlas-*.webp` asset. The list:
  `ui-account-notifications`, `ui-action-cards`, `ui-agent-preset`,
  `ui-agent-team`, `ui-brand-official`, `ui-connector-account`,
  `ui-creation-recommendations`, `ui-deliverables`,
  `ui-entry-customization`, `ui-goal`, `ui-jobs`, `ui-message-feedback`,
  `ui-model-selection`, `ui-open-in-app`, `ui-permission-presets`, `ui-plan`,
  `ui-reference`, `ui-schedule`, `ui-secret-mask`, `ui-session-panel`,
  `ui-skill`, `ui-subagent`, `ui-trajectory`, `ui-workflow-run`.
- **Inventory.** 38 of the 67 reference packages are vendored (14 core + 24
  feature); the remaining 29 carry recorded owner decisions: 28
  `equivalent-in-shell`, 1 external boundary AB-2. `decisions.json` records
  provenance for all 40 vendored packages (38 ui + `cordis`/`zod`).
- **Runtime.** All 24 feature packages are part of the shell/probe runtime
  (`runtime_body` in `crates/server/src/plugin_web.rs`); they register lazily in
  the vendor registry and an entry is materialized when its plugin is mounted.
- **Gates.** `scripts/check-vendor-inventory.py` checks LICENSE, checksums,
  `README.dshr.md`/version, entries in both `THIRD_PARTY_NOTICES`, reference
  membership and provenance; `scripts/check-runtime-assets.sh` checks the
  checksums of every `crates/server/assets/vendor/*/` directory;
  `scripts/vendor-ui-smoke.mjs` loads the runtime (bootstrap + cordis + zod +
  loader + all 38 ui packages + activate), materializes every package entry and
  for the 24 feature packages checks `apply`/`inject` and stylesheet generation
  through `meta()`; `plugin-smoke` verifies in the browser that all 24 feature
  packages are present and materialize in the official shell.
- **Boundaries.** Vendoring is closed by t2; mounting the feature packages in
  the default official React shell is closed by t4/t16/t18 (FP-2). The 29 owner decisions remain
  (shell equivalents and AB-2).

Checks (2026-12-17): `python3 scripts/check-vendor-inventory.py` — clean
(40 vendored, 38 of 67 reference ui packages, 29 decisions, 40 provenance);
`bash scripts/check-runtime-assets.sh` — OK; `node scripts/vendor-ui-smoke.mjs`
— 38 packages materialized (24 feature), 33 stylesheets, 48 module
registrations; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` —
155/155; `cargo test --manifest-path crates/web/Cargo.toml` — 74 passed.

## C-full t3 (2026-12-17): SlotCore semantics and builtin capture

Closes FP-3 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md): the SlotMap leftover
(CF-3) is closed, including capturing the built-in renderer.

- **Built-in SlotMap entries in the frame.** `crates/cordis/src/client/bridge.js`
  publishes the built-in views as registry entries: 16 `conversation.chat.node`
  kinds at `priority: 0` and `conversation.chat.reasoning.body` at
  `priority: 100`. They are never reported to the shell as plugin slots (the
  shell renders its own Leptos builtin while the cell is not shadowed), but they
  are visible in `slots.entries()` and `entriesOfSlot()`.
- **`slots.entries()` is reference-shaped and live.** It returns `component`,
  `options` (`key`/`priority`/`id`/...), `inject`, `children`, `select`,
  `store`; mutating `entry.children` persists in the registry (this is how
  `dsh-genui` borrows `conversation.chat.reasoning.body` onto its shadow entry).
  `entriesOfSlot()` returns the shadowing head per cell (`keyed` by key, `list`
  by id, `hoc` by key+id, `single` one) and all candidates for `chain`.
- **Shadowing and conflicts.** Registering into an occupied built-in cell at the
  same priority (`0`) is a SlotCore error, as in the reference; a plugin shadows
  a core node only with `priority < 0`. The shadowed builtin stays reachable via
  `entries()`; `entriesOfSlot()` returns the winner.
- **Capture and render.** The captured builtin component is a React component of
  the frame; it renders node data (`text`, `reasoning`, `tool-call`) from the
  owner props (the shell's own builtin stays a Leptos view). `dsh-genui`
  captures the built-in `assistant-step`, borrows the reasoning body and renders
  the captured component; `plugin-smoke` checks the capture and the reasoning
  render in the browser.

Checks (2026-12-17): `cargo test -p dshr-cordis --test bridge` — 1 passed
(bridge harness: builtin entries/entriesOfSlot/live children/shadowing);
`python3 scripts/plugin-smoke.py --binary target/debug/dshr` — 158/158 (genui
builtin capture + render, core-node shadowing, mounted-model);
`cargo test --manifest-path crates/web/Cargo.toml` — 74 passed (renderer_tests
shadowing/fallback + probe mounted-model); `python3 scripts/conformance.py --dshr
./target/debug/dshr --node-pack ~/.dshr/runtimes` — 11/11: install=0, mount=0,
tool/command sets match the baseline matrix (dsh-remote 29/3, session-superagent
16, mnemon 3/1, notify 2/1, debugging 8) — no regressions.

## C-full t4 (2026-12-17): official React shell by default

Closes FP-2 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md): `/` and desktop
serve the official React shell; Leptos remains the fallback/compatibility shell.

- **Routes.** `/` is the official React shell (`next_shell::page`,
  `/next-runtime.js` + `/next.js`): official `ui-layout`, `ui-sidebar`,
  `ui-workspace`, `ui-conversation`, `ui-chat` on real sessions, sidebar,
  composer, approval/question, file viewer. `/legacy` is the Leptos shell
  (`web_assets::index`) with all previous flows and the plugin bridge
  (`owner-renderer`, `ownerProps`, store seats, hoc); `/next` is an alias of the
  official shell with probe modes; `/conversation-probe` is the acceptance
  probe. Desktop opens `/` (the same URL with the token); `#settings` opens the
  Settings panel.
- **Flows on the official shell.** Chat/sessions/sidebar/workspace use the
  official packages with real `/v1/sessions` and the live feed; Settings
  (General/Models/Quality/Search, writing `ui.language` and the model through
  the API), Plugins (installed + status + client halves, toggle via
  `/v1/plugins/toggle`), Market (indexes, search, preview/confirm install via
  `/v1/plugins/market/*`) are dshr panels over the official shell
  (`#dshr-official-toolbar`, `#dshr-official-panel`). Desktop `#settings` opens
  Settings.
- **Fallback.** The Leptos `/legacy` route keeps plugin frames, the slot
  bridge, owner-renderer/chain, ownerProps callbacks, store seats, hardening
  flows and all previous e2e/plugin-smoke checks; regressions there are not
  allowed.
- **Checks.** `plugin-smoke`: the official-shell section moved from
  `/conversation-probe?demo=shell` to the default `/`, with checks for the
  Settings/Plugins panels on `/`; legacy flows run on `/legacy`. `web-e2e`:
  legacy flows run on `/legacy`, and a default `/` section exercises the
  official shell, sessions/sidebar/composer, Settings, Plugins, Market with the
  local index and preview, and `/#settings`; `cargo test -p dshr-server --test
  http` checks that `/` serves the official shell and `/legacy` the Leptos one.

Run results: `python3 scripts/plugin-smoke.py --binary target/debug/dshr` —
163/163; `python3 scripts/web-e2e.py` — 138/138;
`cargo test --manifest-path crates/desktop/Cargo.toml` — 58 passed (55 unit + 3 integration);
`cargo test -p dshr-server --test http` — 53 passed.

## t12 (2026-12-17): plugin-frame locale and native window language

Closes FP-8 and FP-13 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md).

- **Plugin frames.** The Leptos shell adds the active `ui.language` to
  `host-state`/`shell-context` (`language`, ru/en) and re-broadcasts it when
  Settings changes the language (an `Effect` on `lang`).
  `crates/cordis/src/client/bridge.js` derives `ctx.locale`/`ctx.get('locale')`
  from `host-state.language`: `getSnapshot()` → `{active, locale}`, a real
  `subscribe()` notified on change, and `register`/`bind`/`t()` switching
  without a reload; keys missing in the active language fall back to English,
  and before the first `shell-context` the fallback is `en`.
- **Native desktop surfaces.** `crates/desktop/src/i18n.rs`:
  `ui_lang()` = `DSHR_DESKTOP_LANG` (explicit override) → `ui.language` from
  `<home>/config.yaml` → the system locale. A watcher rebuilds the tray within
  ~1 s after a `ui.language` change; new Settings/recovery windows open in the
  new language (an already-open Settings window picks it up on reopen/restart).
- **Checks.** Bridge harness — locale snapshot/subscribe/register/bind, ru↔en
  switching, English fallback; plugin-smoke — changing `ui.language` en→ru→en in
  the legacy Settings switches `ctx.locale` in the live `regions` plugin frame;
  desktop — unit tests for the language priority and `config.yaml` reading;
  web-e2e — the existing live shell language switch en→ru→en (and the
  `ui.language=ru` home).

Results: `cargo test -p dshr-cordis --test bridge` — 1 passed;
`python3 scripts/plugin-smoke.py --binary target/debug/dshr` — 166/166;
`python3 scripts/web-e2e.py --binary target/debug/dshr` — 138/138;
`cargo test --manifest-path crates/desktop/Cargo.toml` — 60 passed (57 unit + 3 integration);
`cargo test --manifest-path crates/web/Cargo.toml` — 74 passed.

## t16 (2026-12-17): plugin frames and slots in the official React shell

The t4 remainder is closed: external Cordis client halves, plugin slots,
ownerProps, store seats and the callback bridge work in the official shell on
`/` and in desktop; Leptos `/legacy` remains the fallback.

- **Plugin host.** After the official packages load,
  `crates/server/assets/next/next.js` starts registry frames for all
  `/v1/plugins/clients` (URLs with `shell=official`) and handles bridge messages
  `ready`/`slots`/`resize`/`error`/`action`/`store`/`config-form-*`; every
  registration enters the official SlotCore via `scope.slots.inject`/`register`
  as a React iframe wrapper (`iframe.dshr-plugin-slot-frame`, sandbox
  `allow-scripts`). `shell-context` carries sessions/theme/`language`, `theme`
  carries the theme, and Settings language changes are broadcast to frames.
- **ownerProps/store/callbacks.** Non-standard render-site props are serialized
  (functions → `$callback`): small shares go in the URL `ownerProps`, large ones
  in a message after `ready`. The store reads/writes/removes
  `dshr.store.<plugin>.<key>`, an owner callback runs in the shell and returns
  the result, and config-forms are proxied to `/v1/config-forms/{entry}`.
- **Bridge.** `crates/cordis/src/client/bridge.js` remounts the boundary when
  `owner-props` arrives — a late owner share does not leave the slot in error.
- **Routes/policy.** `GET /slot-catalog.json` was added
  (`next_shell::slot_catalog`, the slot catalog); `/legacy`, `/next`,
  `/conversation-probe`, CSP/cookie and the Settings/Plugins/Market panels are
  unchanged.
- **Checks.** `plugin-smoke` — 172/172: the external `@smoke/official-probe`
  in `shell.overlay` (theme, store seat persisted to localStorage), ownerProps
  in `sidebar.session.action`, and an owner callback (`openFile`) in
  `conversation.chat.turnTail`; real plugins (`dsh-genui`, `dsh-remote`,
  `deepseek-balance`, `dsh-session-superagent`, `regions`) mount in official
  slots. `web-e2e` — 139/139: the external `@web-e2e/official-probe` in
  `shell.overlay` on default `/`. `cargo test -p dshr-cordis --test bridge` — 1
  passed.
- **Narrowed/remaining.** The t16 remainder is closed by t18 (2026-12-17):
  chain election, nested `children`/anchor slots and builtin capture work in
  the official plugin host (see the "t18" section); `panel` and dshr slots
  without an official region still do not render there.

## t18 (2026-12-17): full SlotCore semantics of the plugin host in the official shell

The t16 remainder is closed: chain election, nested child/anchor slots and
builtin capture work in the plugin host on default `/` and in desktop; `/legacy`
remains the fallback.

- Chain: one owner-renderer per chain slot with plugin candidates (order
  `priority` → `order` → `plugin` → `id`), one candidate frame at a time; the
  selector runs in the frame bridge; `chain-unselected`/error/ownerProps change
  advances or restarts the election; with two `select === true` candidates only
  the first renders.
- Anchors: `anchor`/`anchor-clear` from a frame, child frames in
  `.dshr-plugin-nested-slot` by rect, ownerProps (with `$callback` markers), a
  child `resize` → `anchor-size` to the parent; a nested chain uses the same
  owner-renderer; hoc keeps `props.children`.
- Builtin capture: a frame captures a built-in entry of its SlotMap and renders
  its component; `dsh-genui`'s `assistant-step` shadow and the synthetic
  `official-probe` capture are verified in the official shell; unshadowed cells
  render the official builtin.
- Checks: plugin-smoke — 177/177; web-e2e — 142/142; conformance — 11/11, install=0/mount=0;
  `cargo test -p dshr-cordis --test bridge` — 1 passed; `cargo test -p dshr-server --test http` — 53 passed;
  `/legacy` and the Settings/Plugins/Market panels show no regressions.
- Remaining: a chain slot with plugin candidates does not use a stock fallback
  when every candidate declines; `panel`/dshr slots without an official region
  do not render.

## Final t15 refresh (2026-12-18)

Full parity is confirmed: every row of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md)
is closed or recorded as an owner decision/permanent boundary; the final report
is [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md),
the machine-readable t14 report is [reports/full-parity-2026-12-18.json](reports/full-parity-2026-12-18.json)
(36 gates, 35 green, 1 external stand blocker B8). Current checks:
`plugin-smoke` 177/177, `web-e2e` 142/142, conformance 11/11 (install=0/mount=0),
`cargo test --workspace` 841 passed, `web` 74, `desktop` 63+3, `dshr-cli` 96,
`dshr-sandbox` 20, Seatbelt live 19/19, Windows GUI smoke 7/7, Linux/Windows
live checks. Residual boundaries (not open code): AB-2 (native OS picker),
pixel parity (manual golden diff), 29 official bundles with `owner`, plugin-host
t18 residuals and external stand B8; the full list is in
[COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md) and [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) §8.
