[Русский](C-FULL-SPEC.md) | English

# C-full: current-state specification and acceptance questions

**Date:** 12.12.2026. **Status:** draft for owner answers.
**File to fill in:** answer by number anywhere (you can reply right in this file, in the `Answer:` block), or send the answers as a list — I will move them into the spec and ADR.

---

## 0. In brief: what already works and what we are taking on

C-lite, C1, C1.1, C2 and phase C5 (C5.1–C5.7) are closed. Currently:

- The Leptos shell of dshr (`crates/web`) renders chat, composer, sidebar, queue, settings.
- Plugin client halves live in a sandboxed iframe; the bridge
  (`crates/cordis/src/client/bridge.js`, `page.rs`) provides `ctx.slots`, `ctx.get`,
  `ctx.effect`, host-state, sessions, configForms, `locale`.
- The module table (`crates/server/assets/runtime/bootstrap.js`) serves plugins
  `react`, `react-dom`, `react/jsx-runtime`, `@deepseek-ai/dsh-client-store`
  (a subset) and the hand-written design-system shim
  (`crates/server/assets/runtime/primitives.js`, 2,823 lines).
- C5.1 renderer semantics: the built-in renderer is a slot entry with
  `CORE_RENDERER_PRIORITY = 0`; a plugin shadows only `priority < 0`; on
  frame error it falls back to builtin.
- C5.5/C5.6 host services: `pluginManager`, settings store, browser
  `configForms`; live sessions over SSE.
- Conformance: 11 real MIT plugins; slot catalog — 122 slots
  (`crates/cordis/src/client/slot-catalog.json`).

**Main finding of 12.12.2026:** the official package
`@deepseek-ai/dsh-client-ui-primitives` **is published on npm under MIT**
(versions up to `0.3.0-alpha.1`; reference pin — `0.2.3-alpha.4`). Its built
`lib/client.js` is not ordinary ESM but a DSH module for `__ModuleLoader__.load`
with lazy chunks (`deps`), `react`/`react-dom`/`react/jsx-runtime` and
`@deepseek-ai/dsh-client-store`. This allows us to **not reverse-engineer the
design system** but to vendor the official MIT package and implement a real
module loader (also needed by real DSH bundles). The hand-written shim remains a
fallback until the loader is proven.

Alternative products (jcode, etc.) were checked: jcode is a Rust TUI on ratatui
and provides no web design system of its own; there is no useful source there
for `@deepseek-ai/dsh-client-ui-*`.

**Progress (rounds 360–361):** the official `client.js` and `assets` are vendored into
`crates/server/assets/vendor/ui-primitives` (MIT, `LICENSE`, checksums);
`vendor-ui-loader.js`/`vendor-ui-activate.js` materialize the entry, install its
stylesheets and publish the module as the default
`@deepseek-ai/dsh-client-ui-primitives` (plus a `/vendor` alias). Node smoke:
349 exports; `plugin-smoke` **99/99** already with the official package by default,
including C2/C2.7 (KaTeX, Shiki, footnotes, streaming) and the official `Button`.
The hand-written `primitives.js`/`markdown.js` remains only as a fallback in case
activation fails; the C2 checks were rewritten for the official DOM and
viewport-gated highlighting.

**Lazy grammars (round 362):** `require.async` loads missing
Shiki chunks via `/v1/runtime/ui-primitives/client.<lang>.js`, registers
them in the vendor registry and waits for `deps`; `rust`/`python` are vendored. A browser
probe with ```rust``` confirms `pre.shiki` (lazy grammar), C2.7
passes.

Round 365: `html`/`css`/`yaml`/`diff`/`markdown`/`javascript` were added
(html pulls css+javascript via `deps`); a probe with ```html``` confirms
`pre.shiki`, C2.7 is green. Round 370: **all 59** lazy grammars of the
package are vendored (3.1 MB), the route serves any `client.<lang>.js`; rust/html
probes pass, `plugin-smoke` 98/98.

**Host-state and std hooks (round 363):** frames now receive `cwd`/`model`/
`turns` of each session and of the current session; `useWorkspaces` (unique
`cwd` from the snapshot) and `usePanelInfo` (honest `{activePanelId: null}` — there is no panel
dialog in the frame) are implemented. Hooks-probe renders both values; `plugin-smoke` 99/99.

**Current session status (round 364, fixed in 367):** host-state carries
`status: idle|busy` for the current session (`unknown` for the others).
`useSessionStatus` is aligned to the reference contract
`SnapshotSelectorHook<ReadonlyMap<SessionId, SessionStatus>>` (not a string):
a Map with `running/pendingInteraction/completionUnread/completionFailed`, the current
session knows `running`, the others — `undefined`. Hooks-probe prints
`status: idle`, `plugin-smoke` 98/98.

**Chain owner-renderer (round 366):** e2e check: two `conversation.composer`
candidates with `select: () => true` (priority -100/-99) mount exactly one frame
— `chain-a`; `chain-b` is not mounted. The fixture requires `host_modules: ["react"]`
(without it the registry frame does not get React and fails before registration).

**Access hooks (round 368):** `useRemoteAccess(action)` and
`useSessionAccess(sessionId, action)` are aligned to the reference contracts
(`(action) => boolean` / `(sessionId, action) => boolean`). dshr is the local
sole owner, so remote access is `true`, session access is `true` for a
known session and `false` for an unknown one. Hooks-probe prints
`remote: true | access: true`; `plugin-smoke` 98/98.

**Resource/retain hooks (round 369):** `useResource(address)` returns the
reference state `{status:"none", value, failure, reload}` (there is no client
resource protocol in dshr yet), `useSessionRetainInfo` returns `undefined` for the
id and supports selector overloads (there is no local retain source).
Hooks-probe prints `resource: none | retain: undefined`; `plugin-smoke`
98/98.

**Official runtime instead of the shim (round 371):** `shared_runtime_body` no longer
includes the hand-written `primitives.js`/`markdown.js` — the frame has only the official
package (React UMD + bootstrap + vendor loader/client/activate). The files are
kept in the tree as reference/tooling but are not served. `plugin-smoke`
98/98 without the shim.

**Design tokens in the frame (round 372):** `--dsw-*` tokens from
`crates/web/dist/tokens.css` are inlined into the plugin host page, `<body>` gets
`data-ds-dark-theme` for the dark theme; official components no longer
render with undefined custom properties. `plugin-smoke` checks
`getComputedStyle(body).getPropertyValue('--dsw-alias-bg-base')`, 98/98.

**KaTeX assets (round 373):** the official package CSS references fonts
via `context.asset`; activation rewrites them to
`/v1/runtime/ui-primitives/assets/…`, the route serves 20 woff2 files, the frame CSP
allows `font-src origin`. The ui-kit probe checks an absolute `url()` and
`fetch(font).status === 200`; `plugin-smoke` 98/98.

**useContextMenu (round 374):** the reference shape `{getTriggerProps}` was added;
dshr has no context menu/popup registry for plugin frames, so
`getTriggerProps` returns the passed handlers (native behavior) rather than
failing with `undefined`. Hooks-probe prints `menu: bound/handlers`;
`plugin-smoke` 98/98. A real menu requires a shell service — this is a separate
host-service, not a hidden stub.

**`useTurnData` (round 375):** the real `dsh-genui` reads
`useTurnData("turn-tail")` from props; dshr has no per-Turn location-data store yet,
so the hook returns `undefined` (reference consumers treat this as
absence of data). The visible error `dsh-genui: useTurnData is not a function`
is gone; `plugin-smoke` 99/99 with an explicit status-bar check.

**`inputActions` (round 376):** the reference shape `inputActions` was added:
`setDraft`/`submit` go to the shell (`set-draft`/`submit` actions), `insertText`/
`insertQuote` go to the compose area, the rest are honest no-ops/values. The real
`dsh-genui` uses `setDraft`+`submit` in its tool; e2e checks that
`setDraft` writes the draft into the prompt. `plugin-smoke` 100/100.

---

## 1. Product specification "as is" (for acceptance)

### 1.1. What C-full means in this product

C-full is not "one more screen" but three things that must work
simultaneously:

1. **Official design system** for plugin client halves:
   `@deepseek-ai/dsh-client-ui-primitives` (controls, icons, Menu/Tooltip/Modal,
   MarkdownText/JsonBlock, terminal/read/diff/search/web cards) with `--dsw-*`
   tokens, without losing behavior and accessibility.
2. **SlotMap/React contract**: a plugin registers a React component into a slot,
   receives owner props, std hooks, inject/hooks compartments, shadows
   the built-in renderer by priority, and safely falls back on error.
3. **Host services and data**: `sessions` (live), `pluginManager`, `settings`,
   `llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/
   `sandboxPolicy`/`directoryPicker`/`configEditor`/`connection` — exactly to the
   extent real plugins need.

### 1.2. Architecture (facts)

| Layer | Where | State |
|---|---|---|
| Leptos shell | `crates/web/src` | chat, composer, sidebar, queue, settings, themes; DSH React context is not passed through |
| Plugin frame | `crates/server/src/plugin_web.rs` | sandboxed iframe, CSP, single-file/asset bundles, host capability |
| Bridge | `crates/cordis/src/client/bridge.js`, `page.rs` | `ctx.slots`, `ctx.get`, `ctx.effect`, host-state, sessions, configForms, locale, module table |
| Module table | `bootstrap.js` | React 18.3.1 UMD, ReactDOM, jsx-runtime shim, store subset, hand-written primitives |
| Primitives | `primitives.js` | port of the reference: Tooltip, Menu core, 30+ components/icons; **partially** submenu, MarkdownText, JsonBlock |
| Slot catalog | `slot-catalog.json` | 122 slots, 11 conformance plugins |
| Host services | `bridge.js`, `crates/server` | `pluginManager`, settings, configForms, sessions SSE, renderer fallback |
| Data | `crates/session*`, `crates/server` | JSONL journal, usage, turn history; dshr has no thread model |

### 1.3. What counts as "works" (current boundary)

- 11 real plugins activate; simple UI plugins render slots.
- Plugins that need the full design system (MarkdownText, Menu submenu,
  tool cards) or host services `llm`/`conversation`/`attachments`
  degrade gracefully (builtin/stub) rather than crash.
- C5 metrics: session latency ≤ 1 s (p95) over SSE; settings UI works in
  `dsh-plugin-studio`/`dsh-plugin-debugging`; conformance n=11 does not regress.

### 1.4. What is missing (work candidates)

| # | Gap | Type |
|---|---|---|
| G1 | Official `ui-primitives` is not loaded: `__ModuleLoader__` is a stub, chunks/deps are not supported | **debt, we are doing it** |
| G2 | MarkdownText/JsonBlock and full Menu submenu are partial | **debt, we are doing it** |
| G3 | `dsh-client-store` is a subset, not the full package | debt, we do it as needed |
| G4 | React 18.3.1, while upstream 0.2.3-alpha.4 is already on React 19 (see upgrade-guide) | decision + debt |
| G5 | SlotMap: ownerProps/cardinality/scope/chain/hoc/framework-hooks are partial | **debt, we are doing it** |
| G6 | Host services `llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/`sandboxPolicy`/`directoryPicker`/`configEditor`/`connection` are absent | debt, priority by plugin |
| G7 | Plugin host HTTP routes are partial (C1) | debt, we are doing it |
| G8 | `dsh.client.runtime`/`host_modules` contracts are experimental | debt/stabilization |
| G9 | React version is pinned to the server | decision |
| G10 | DSH configuration engine (schemas/layers/migrations) | parity, ADR-042 "not debt" |
| G11 | DSH thread model/`sessionProjections` | parity, ADR-042 "not debt" |
| G12 | Shell module table (React + design-system primitives) | internal refactoring |

---

## 2. Questions for the acceptance criterion

Answer by number; for each there is a recommended default — if you agree,
write "default".

**Q1. Design system scope.** What exactly should be available to plugins:
(a) only `ui-primitives` (recommended), (b) `ui-primitives` + `ui-theme`
(tokens/fonts), (c) all `packages/client/ui-*` (dozens of feature packages,
including sidebar/preview/terminal etc.)?
`Answer:`

**Q2. "Works" criterion.** Is the following enough: all 11 conformance plugins
activate, use official primitives without degradation, settings panels
render, builtin fallback is preserved? Or is **visual parity** with
DSH Desktop (pixels/animations/tokens) required on selected screens?
`Answer:`

**Q3. Vendoring the official package.** May we put into the repository
`lib/client.js` + chunks + assets from npm (MIT), without source maps, and load them
locally? The package is ~18 MB with maps, ~9 MB without maps; we can keep only the needed
chunks (controls/markdown/katex) and lazily load Shiki grammars.
(a) vendor everything (recommended), (b) only a minimal set, (c) download at
build/startup.
`Answer:`

**Q4. A real module loader.** Implement a DSH-compatible
`__ModuleLoader__` (lazy-CJS, `deps`, chunks, `require.async`, `provides`,
relative requires) — this is needed both for the official package and for real
DSH bundles. Do you confirm? (recommended: yes).
`Answer:`

**Q5. React 18 or 19.** The official package 0.2.3-alpha.4 is built for React 19
(there is an upgrade-guide upstream). Options: (a) upgrade the runtime to React 19
(recommended if the package requires it), (b) stay on 18 and check compatibility,
(c) two runtimes (complex, not recommended).
`Answer:`

**Q6. Host services: priority.** Which of
`llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/`sandboxPolicy`/
`directoryPicker`/`configEditor`/`connection` are mandatory in the first iteration and
for which plugins? (recommended: first those needed by the 11 plugins in the set;
the rest — as consumers appear).
`Answer:`

**Q7. Config engine and thread model.** ADR-042 marks them as "not debt".
Do we keep the current document with a revision and independent subagent sessions
(default), or is a parity port needed (schemas/layers/migrations; turnOutline/thread
history)?
`Answer:`

**Q8. Platforms and browser.** Web shell on macOS/Linux/Windows + Electron desktop?
Are Safari/Firefox needed or only Chromium/WebKit (Tauri/Electron)?
Affects CSP, module loader, fonts.
`Answer:`

**Q9. Security.** Do we allow: `'unsafe-eval'` in plugin frames (for
some bundles), external CDNs for fonts/grammar chunks, loading
untrusted HTML in MarkdownText (currently sanitized)? Are there prohibitions that
must not be violated?
`Answer:`

**Q10. Performance.** Budget for a plugin's first frame: time to
`data-dshr-ready`, size of JS/CSS, memory. Are there hard numbers (e.g.,
≤ 300 ms on M1, ≤ 5 MB per frame)?
`Answer:`

**Q11. Acceptance and blocking tests.** Which list of plugins/scenarios
is mandatory (n=11? add specific ones)? Which tests block
release: unit/harness/e2e/browser-probe? Is a visual smoke (screenshots) needed?
`Answer:`

**Q12. Licenses/attribution.** Is it OK to vendor MIT packages while preserving
LICENSE/notices in `dist`/`docs`? Are third-party design-system
components (e.g., from jcode/other Rust products) needed, or only the official
DSH package?
`Answer:`

**Q13. i18n and themes.** Are full ru/en dictionaries and light/dark tokens for
plugin components needed in the first iteration, or is the current English
and shell themes enough?
`Answer:`

**Q14. Timeline/priority.** What is more important in the first iteration: (a) official
primitives + loader, (b) host services for specific plugins, (c) SlotMap
ownerProps/hooks, (d) config/thread parity? Is there a deadline?
`Answer:`

---

## 3. Work plan (after answers; can start without them)

1. **Increment A — loader + official primitives.** Implement
   `__ModuleLoader__` (lazy-CJS, deps, chunks, relative, `require.async`,
   `provides`), vendor `ui-primitives` (MIT), connect as
   `@deepseek-ai/dsh-client-ui-primitives`, keep the hand-written shim as a fallback.
   DoD: the conformance fixture imports the official `Button`/`Menu`/
   `MarkdownText` and gets the expected DOM; n=11 does not regress.
2. **Increment B — SlotMap completeness.** ownerProps, cardinality/scope/chain/hoc,
   framework-hooks, inject/hooks compartments; tests on real plugins.
3. **Increment C — host services** by Q6 priority; each with a test and
   a fallback.
4. **Increment D — React 19** (if Q5=yes): update the runtime, run
   conformance/e2e, record compatibility.
5. **Increment E — parity leftovers** (config/thread) only per Q7.

Each increment: tests, conformance n=11, a report in ROUNDS/TECH-DEBT, no
CSP/security regressions.

---

## 4. What can be left undecided for now

- Full visual parity of all DSH screens — only after Q2.
- All `ui-*` feature packages — only after Q1.
- Config engine/thread model — only if Q7 says "parity is needed".
- External Rust products (jcode, etc.) as a design-system source — not needed:
  the official MIT package has been found and is the source of truth.

---

## 5. Status at round 17 (before acceptance)

### Implemented and verified

- **Node smoke under React 19:** `vendor-ui-smoke.mjs` loads the ui-react pack,
  registers inert slots/renderer (the unit smoke does not render), checks the
  official primitives (349 exports) and exits explicitly (the React 19 scheduler
  holds timers). The CI regression is closed.
- **React 19:** official `@deepseek-ai/dsh-client-ui-react@0.2.3-alpha.4`
  (MIT) is vendored and provides `react`/`jsx-runtime`/`react-dom`/
  `react-dom/client`; the frame no longer uses React 18 UMD. The ui-kit probe
  checks `react.version` 19.x. `HOST_RUNTIME_VERSION` — `19.3.1`.
- **Official ui-theme:** `design-platform.css` + `base.css`
  (`@deepseek-ai/dsh-client-ui-theme@0.2.3-alpha.4`, MIT) are vendored and
  inlined into plugin frames instead of the hand-written token port; the Leptos shell
  keeps its own `tokens.css`. The ui-kit probe checks `--dsw-alias-bg-base`.
- **Official slot stack:** Cordis (`@deepseek-ai/cordis@4.2.0-alpha.3`,
  browser bundle), `ui-slots` (`SlotCore`) and `ui-renderer` (`SlotRegistry`) from
  `0.2.3-alpha.4` (MIT) are vendored and available in `window.__DSHR_MODULES__`
  (id and `/client`); the ui-kit probe checks all three APIs.
- **ui-layout / ui-session:** `ui-layout` and `ui-session` (both
  `0.2.3-alpha.4`) are vendored; layout is **mounted** at `/next` on
  Cordis + official `ui-slots`/`ui-renderer`/`ui-session` with the official
  locale face and minimal services `sessions`/`remoteAccess`/`theme`/
  `locale`/`shortcuts`/`modules`. For this, `notifySubscribers` was added to the store-subset,
  and session-binding returns `{sessionId, session, ctx}`.
  Suite: **103/103** (mount + a real dshr session in `document.title`).
  The `sessions` service for layout is built from the real `/v1/sessions`
  (retainedBy.mainView on the first session). Official `ui-sidebar` is also
  connected: layout renders a sidebar with real sessions; the
  `remoteAccess` standard hook was added. Suite: **105/105**, including the new
  `inputActions.submit` e2e (a button in the hooks fixture sets the draft and posts
  submit; the shell sends a turn). Next step — `ui-chat`: the package injects 12
  services (`slots`,`sessions`,`uiWorkspace`,`uiSession`,`uiConversation`,
  `locale`,`configForms`,`connection`,`remote`,`remote.session`,
  `sidebarRight`,`fileDrag`), so this is the next large host-service
  port.
- **uiWorkspace:** the `uiWorkspace.openSession(id)` service was added to the bridge →
  shell action `open-session` (`crates/web/src/main.rs`); the `bridge_harness` unit test
  checks the exposed service and the posted action. A
  compatibility alias `sessions.activate`/`sessions.open` → `openSession`
  was added (the real fallback of dsh-plugin-notify), also covered by a harness test;
  `openSession` now returns an action-promise so the caller can wait for the
  shell ack. In the browser probe the `open-session` action-result does not reach the frame, and the active
  session does not switch; the shell now posts the result **before** `open_session`
  so this does not block the ack. e2e is deferred; bridge unit tests are green.
- **Shell + sidebar/workspace (attempt 411):** workspace requires
  `recentViewLimit` as an observable and access to `contextMenus` via inject;
  a direct apply runs into `contextMenus`, and as a plugin the chain does not return
  `uiWorkspace` (sidebar/conversation pending). Rolled back; the official shell
  remains layout+conversation, workspace is a separate probe. Suite:
  **114/114**.
- **Found the cause of the empty main (419):** `specDynamic('main')` = false —
  the layout frame renders `data-slot="main"`, but **the `main` spec is absent** from
  SlotRegistry, so the conversation injector `slots.inject('main')` is waiting
  and does not register `main`/view. The chat fiber is ACTIVE, layout/root
  entries exist. Next — why layout-root children do not provide the `main`
  spec (or re-declare it before conversation), then the chat view.
- **Chat is active, view is not yet (418):** the official shell renders the layout frame
  (root 1, sidebar/main/rightbar/shell.bottom/shell.overlay), but
  `slots.inject('main', generator)` conversation engine does not materialize —
  `main`, `main.conversation`, `conversation.session`, `conversation.view` = 0.
  Chat fiber ACTIVE; diagnostics captured in the test. Next — sort out the
  inject API/renderer for `main` (slot registry) and finish the chat view.
- **Official `ui-chat` activates (417):** the cause of the apply failure is
  unstable `sessions.binding` (a new owner on every call) → "inactive
  session"; after caching the binding, the chat fiber in the isolated probe and in the
  **official shell** is state 2 (ACTIVE). Separately: the config-namespace split
  (`ui-chat` → chat state, the rest → theme state `{values:{}}`) restored the
  layout root. Suite: **116/116**. Next — registration/render of the chat view,
  sidebar/workspace, session-status, config/thread parity.
- **Attempt at `ui-chat` in an isolated probe (415):** all 12 injects are
  satisfied, but the chat fiber fails (state 3) with no console errors and no
  `conversation.view` registration; the apply error does not surface (Cordis/factory).
  Rolled back; the conversation probe is green, suite **114/114**.
- **Attempt at `ui-chat` in the shell (414):** with realistic configForms
  (`value`+`values`) and stubs connection/remote/sidebarRight/fileDrag,
  the chat fiber fails (state 3), and layout loses the root registration
  (`'root' has no registration`) — theme/config/chat interaction;
  rolled back, the shell is layout+conversation again, suite **114/114**.
- **Official shell (round 410):** the probe page mounts official
  `ui-layout` together with the `ui-conversation` engine (`/conversation-probe?demo=shell`);
  layout + conversation work on the probe runtime. Suite: **114/114**.
  Next step — add the official sidebar/workspace and `ui-chat`.
- **Official `ui-conversation` works (round 409):** with config
  `{busyEnter:"queue", maxConcurrentFileUploads:2}` and the full set of services
  (`sessions`, `fileUpload`, `uiSession` + nested `sessionStatus`,
  `uiWorkspace`, `locale`, `configForms`, `uiResponsive`), apply passes and
  provides `ctx.uiConversation`. The dedicated probe runtime `/probe-runtime.js`
  (zod+conversation) does not load the frames and `/next`; suite **113/113**.
  Next step — integrate into layout (replace/extend the chat) and
  connect `ui-chat` (12 services).
- **`ui-conversation` attempt (rounds 402/404, historical):** `zod@4.6.6` and
  `ui-conversation@0.2.3-alpha.4` are vendored; with the correct nested
  `uiSession.sessionStatus` (provide after `uiSession`) the conversation fiber
  reaches **FAILED** (state 3) rather than pending — so injects are
  satisfied, apply itself fails. The apply error was not caught; heavy
  zod+conversation in the shell runtime destabilizes `/next` (early
  ui-kit timeouts). Everything rolled back, suite **111/111**. Next attempt:
  a separate probe page/runtime with only zod+conversation, log the apply
  error (console/logger), then fix and integrate.
  **Clue found (round 404):** apply reads
  `ctx.configForms.developerTools.enabled.getSnapshot()`; in the probe stub
  `configForms` only has `get`, so apply fails on
  `developerTools` — add `developerTools.enabled` (observable) and
  retry. Also needed are `ctx.slots.inject/registerFactory` and
  `ctx.uiSession.provide` (official UiSession has it).
- **Runtime split (Q10):** plugin frames get the **base tier** (React 19
  + primitives + official slots/renderer), while the React shell `/next` gets the same base
  plus feature `ui-*` via `/next-runtime.js`. Frames no longer parse
  ~1 MB `ui-theme` and the other shell packages; this removes flakes and lowers the
  frame budget. Suite: **111/111**.
- **Official `ui-workspace`:** vendored; an isolated probe applies
  it with config `{recentViewLimit: 10}` (the plugin reads `config.recentViewLimit`)
  and gets `ctx.uiWorkspace`. Suite: **112/112**. An attempt to apply it in the
  layout context before the sidebar did not yield `uiWorkspace` in session-scope (sidebar
  UI not confirmed); rolled back. Next step — capture the layout workspace
  fiber/state and align the scope, then replace the stub.
- **Official `ui-responsive`:** vendored/applied in the React shell
  (inject: `slots`), provides `ctx.uiResponsive` — the breakpoint service
  needed by `ui-conversation`/`ui-chat`. Suite: **111/111**.
- **Official `ui-shortcuts`:** vendored/applied in the React shell;
  registers `shell.overlay` (shortcut modal) and
  `settings.general.group.interaction.item`; the shortcuts service is extended
  (`catalog/fixedCatalog/config/registerFixed/describeBinding/open/...`).
  Suite: **110/110**.
- **Official `ui-theme` runtime:** not only CSS but also `ThemeRuntime` from
  `ui-theme@0.2.3-alpha.4` is applied in the React shell: it provides `ctx.theme`
  (`getTheme`/subscribe/icon sprite), config via `configForms`; layout/
  sidebar use the official service. Suite: **109/109**.
- **Official `ui-context-menu`:** vendored and applied in the React shell;
  provides `ctx.contextMenus` (inject: slots/locale/shortcuts), a real
  context service instead of the hand-written bridge shim hook. Suite check:
  **109/109**.
- **Official tokens in the React shell:** `/next` no longer uses the
  shell port of `tokens.css`, but gets the official `design-platform.css` +
  `base.css` via `/next-tokens.css`; `<body data-ds-dark-theme>`; the check
  switches light/dark and sees different `--dsw-alias-bg-base` values. Suite:
  **108/108**.
- **Working React shell:** official `ui-layout` + `ui-sidebar` + a real
  dshr chat-pane (our component in the `main` slot) on real sessions and
  transcript, with a **composer**: sending a turn via
  `POST /v1/sessions/{id}/turns`, polling the transcript; suite **107/107**.
  Next step — replace the pane with official `ui-chat` (after
  conversation/remote/configForms/sidebarRight/fileDrag).
- **React shell prototype (`/next`):** a separate page on React 19 +
  official `ui-primitives` renders the session list, transcript and tool cards:
  bash → official `TerminalBlock`, other tools → `CodeBlock`;
  official `Button`/`MarkdownText`/`TerminalBlock` and tokens. The Leptos shell
  remains the default until visual parity; the prototype is checked by
  `plugin-smoke` (101/101).
- Official `@deepseek-ai/dsh-client-ui-primitives@0.2.3-alpha.4` (MIT)
  is vendored and is the **default**; hand-written `primitives.js`/`markdown.js` are
  not served in the runtime and remain reference files.
- DSH-compatible loader: `__ModuleLoader__`, lazy-CJS chunks, `deps`,
  `require.async`; all 59 grammars are vendored; KaTeX fonts and `--dsw-*`
  tokens reach the frame.
- SlotMap: the chain owner-renderer is confirmed e2e; std hooks — `useTheme`,
  `useSession`, `useSessions`, `useHostState`, `useWorkspaces`,
  `usePanelInfo`, `useSessionStatus` (reference Map), `useSessionAccess`,
  `useRemoteAccess`, `useResource` (none-state), `useSessionRetainInfo`,
  `useContextMenu` (native handlers), `useTurnData` (absence), `inputActions`
  (`setDraft`/`submit`/`compose`).
- The real `dsh-genui` no longer fails on `useTurnData`; `inputActions.setDraft`
  is verified e2e.
- `plugin-smoke`: **100/100**; conformance n=11; audit/hygiene/clippy are green.

### Awaiting owner decision

- **Q1** — design-system scope (only `ui-primitives` / +`ui-theme` / all `ui-*`).
- **Q2** — "works" criterion (n=11 + official primitives vs visual parity).
- **Q3** — keep the shim reference files or delete them.
- **Q5** — React 18 or 19 (package 0.2.3-alpha.4 is built for 19).
- **Q6** — which host services are mandatory (`llm`/`conversation`/`attachments`/
  `inputActions` attachments/…); without this we do not start conversation/turn-data and attachments,
  so as not to invent semantics.
- **Q7** — config engine / thread model parity, or leave as is.
- **Q8–Q14** — platforms, CSP/security, budget, blocking tests,
  licenses, i18n/themes, order/timeline.

### Candidates after the answers

1. Real context menus (shell popup + contributions) instead of native
   handlers.
2. `conversation`/turn-data store and `attachments` (per Q6).
3. `submit` e2e and attachments for `inputActions`.
4. React 19 (per Q5), final acceptance (per Q1/Q2).

---

## 6. Owner answers (12.12.2026) and the adopted scope

- **Q1:** all `@deepseek-ai/dsh-client-ui-*` (not only `ui-primitives`).
- **Q2:** visual parity with DSH Desktop — desired criterion.
- **Q5:** **React 19**.
- **Q6:** host services — as in DSH Desktop (full set).
- **Q7:** config engine / thread model — **parity** (a port, not "leave as is").

### Adopted plan

1. **React 19 foundation.** Take the official `@deepseek-ai/dsh-client-ui-react`
   (public npm, MIT) — it provides `react`, `react/jsx-runtime`,
   `react-dom`, `react-dom/client`, `@tanstack/react-virtual` — replace
   React 18 UMD in the frame.
2. **Official ui-* layers.** `ui-theme` (tokens/fonts), `ui-slots`/
   `ui-renderer` (contract), then feature packages `ui-*` as needed
   for visual parity.
3. **Host services as in DSH Desktop:** `llm`, `conversation` (turn-data),
   `attachments`, `inputTriggers`, `spillStore`, `sandboxPolicy`,
   `directoryPicker`, `configEditor`, `connection`.
4. **Config engine / thread model parity.**
5. **Acceptance:** visual parity on the agreed screens + conformance
   n=11 without regressions; security (CSP, sandbox, MIT attribution).

This is a large parity scope; work proceeds in increments with tests at every step.

---

## 7. Reviewer answers Q8–Q14 (12.12.2026)

- **Q8 (platforms):** Tauri 2: WebView2 (Chromium) on Windows,
  WKWebView (macOS), WebKitGTK (Linux); Safari/Firefox are not separately required
  in the first iteration. CSP/module loader must not require APIs absent in
  WebKitGTK/WKWebView.
- **Q9 (security):** `'unsafe-eval'` — only an explicit fallback with audit and
  warning; no external CDNs — all fonts/grammar chunks from the same
  origin; untrusted HTML in `MarkdownText` — only with sanitization, it cannot
  be disabled; `frame-ancestors 'none'` and `X-Frame-Options: DENY` for the Host, except
  explicit plugin iframe routes.
- **Q10 (performance):** guardrail budgets: ≤400 ms to
  `data-dshr-ready` (warm runtime), ≤5 MB JS/CSS per frame (without lazy
  Shiki grammars), ≤25 MB RSS per plugin iframe; exceeding them is a CI warning,
  not a failure.
- **Q11 (acceptance):** mandatory: 11 conformance + dsh-genui +
  dsh-plugin-studio/dsh-plugin-debugging; release blockers: plugin-smoke
  (100/100), loader unit tests, chain owner-renderer e2e,
  `inputActions.setDraft`, Shiki/KaTeX browser probes; visual smoke is
  desirable but not blocking.
- **Q12 (licenses):** vendor MIT with `LICENSE` and
  `THIRD_PARTY_NOTICES.md`; jcode is not needed — the official `ui-primitives`
  is the source of truth; own components — MIT or Apache-2.0.
- **Q13 (i18n/themes):** English and shell themes are enough; full ru/en does not
  block C-full; light/dark `--dsw-*` are mandatory already now.
- **Q14 (order):** A (loader + official primitives) → B (SlotMap
  ownerProps/hooks) → C (host services for consumers from the 11 plugins) →
  E (config/thread parity); no hard deadline; cut parity, not the
  loader/SlotMap.

### Current conformance and actions

- **Q8:** the loader uses only script tags/`__ModuleLoader__`, without
  Chromium-only `import()`; CSP restricts sources.
- **Q9:** `X-Frame-Options: DENY` was added on Host pages; plugin frames
  keep `frame-ancestors 'self'`; `'unsafe-eval'` only via the
  `--allow-unsafe-eval` flag; KaTeX/Shiki/grammars are served from the same origin;
  sanitization — the official `MarkdownText`.
- **Q10:** budgets are recorded as a guardrail (no blocking CI).
- **Q11:** `plugin-smoke` — 101/101 (the prototype check was restored);
  chain/inputActions/Shiki/KaTeX are already in the suite.
- **Q12:** `THIRD_PARTY_NOTICES.md` was added with all vendored
  MIT packages and links to LICENSE.
- **Q13:** light/dark tokens are already inlined; the locale is English.
- **Q14:** the next order is C (host services for consumers), then E;
  we do not cut the loader and SlotMap.


---

## 8. Status at round 32 (acceptance checkpoint)

### Achieved (verified)

- **Loader:** DSH-compatible `__ModuleLoader__`, `require.async`, `deps`,
  lazy Shiki grammars, official `ui-react` (React 19),
  `ui-primitives`, `ui-theme`, Cordis + `ui-slots`/`ui-renderer`/`ui-session`/
  `ui-layout`/`ui-sidebar` — vendored (MIT) with checksums and
  `THIRD_PARTY_NOTICES.md`.
- **Slot components receive `ctx`:** the bridge passes the plugin-context into
  slot-props (`props.ctx`) — this is the contract used by real
  plugins (dsh-remote: `props.ctx.get('sidebarRight')`); previously `ctx` was
  available only in the registry frame, not in the slot-iframe.
- **SlotMap/host services:** owner-renderer chain, `inputActions.setDraft` and
  `inputActions.submit` e2e, `use*` hooks (theme/session/status/workspace/
  panel/access/turn/menu/resource/retain/inputActions), `uiWorkspace`
  (bridge unit test), sessions/locale/configForms/store.
- **React shell:** `/next?demo=layout` — official layout + sidebar +
  working dshr chat with composer (real sessions/turns);
  `/conversation-probe?demo=shell` — the full official stack
  (`ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat`):
  the official chat view and composer render, the sidebar pages through real
  sessions from `/v1/sessions`, the real durable transcript (text/reasoning/
  tool-call/tool-result, user/assistant images), live text/tool deltas from
  SSE, `system/message`/`request/context`, approval/question card.
- **Security:** `X-Frame-Options: DENY` for the Host, `frame-ancestors` for
  plugin iframes, `unsafe-eval` only by flag, same-origin assets,
  sanitization of the official MarkdownText.
- **Acceptance:** `plugin-smoke` **148/148**; conformance n=11; chain/inputActions/
  Shiki/KaTeX/security and official chat view without regressions; audit
  `production=0`, hygiene clean.

### Closed items and boundaries (13.12.2026)

C-full is accepted in the scope of local owner-scope parity; a separate track is not opened.

1. **Live transcript — closed:** durable transcript, `assistant/live-chunk`,
   live `tool/call`/`tool/result`, user/assistant images, `system/message`,
   `request/context`; pagination is not needed — history is loaded in full.
2. **Frame-level `uiWorkspace.openSession` — closed:** the shell action
   switches the active session, e2e in `plugin-smoke`.
3. **Host services — closed in local scope:** all four SessionStatus fields,
   `remote.$host`, `connection`, `sidebarRight`, `fileDrag`,
   `directoryPicker.list/pick`, workspace CRUD/persistence.
   The native OS folder dialog is P3/optional backlog (Tauri 2, macOS/Windows/Linux
   matrix, fallback to server browser, security review).
4. **Config engine / thread model parity:** do not plan until ADR-042 is revisited;
   there is no separate debt.
5. **Visual parity:** non-blank 1280/mobile gate in smoke; reference
   comparison is manual review.

### Next order

C-full is closed; the next phase is outside C-full (per ROADMAP/PLAN), a separate
track for the native dialog is not opened. We do not cut the loader/SlotMap.
