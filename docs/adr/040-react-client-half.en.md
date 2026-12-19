[Русский](040-react-client-half.md) | English

# 040. React compatibility for the client half: plugin-shipped runtime and path B → C

- **Status:** Proposed (tiers A, B-PoC, C-lite, C1, C1.1, C2 implemented; the C-full decision is [ADR-041](041-c-full-decision.en.md): deferred, targeted increments)
- **Date:** 2026-11-14
- **Refines:** [ADR-013](013-cordis-compat.en.md) §5 (React components and SlotMap semantics remain out of scope there; this ADR proposes a path to close them)
- **Affects:** PLUGINS.md (client half), LIMITATIONS §2.4, COMPATIBILITY, TECH-DEBT, ROADMAP M5b

## Context

The client half of a plugin executes in a sandboxed iframe behind a `postMessage` bridge. The shell is Leptos (ADR-003), so React components of DSH plugins do not render, and `ownerProps`/framework-hooks/design-system packages (`@deepseek-ai/dsh-client-ui-*`) are unavailable. In ADR-013 §5 this is recorded as deliberately out of scope, but the question "what to use instead of React" remains: existing DSH React plugins do not work "as is", and authors of new plugins need a clear contract.

Round 76 closed regional slot mounting: the full dictionary of DSH names (116 keys) is laid out across 17 regions, with a separate iframe per slot. Only the UI stack inside the slot was missing.

The key distinction:

- **React as a rendering library** — can be bundled into the plugin bundle; the bridge does not care how the plugin builds the DOM.
- **React as a host contract** — a shared module table, React context, design system, SlotMap semantics (`ownerProps`, `useSession`/`useChat`, cardinality/scope) — requires a separate decision and costs an order of magnitude more.

## Decision

### 1. Enabler (implemented in round 77): `dsh.client.runtime`

The plugin's `package.json` can declare one package-relative classic script:

```json
{ "dsh": { "client": {
  "platform": "web",
  "entry": "client.js",
  "runtime": "runtime.js"
} } }
```

Rules:

- the path is package-relative, is canonicalized, and must stay inside the package (the same checks as for the bundle);
- size ≤ 8 MiB; content containing `</script>` is rejected (400) — the runtime is inserted into the host page as a regular `<script>` and must not be able to close the tag;
- it runs **before** the bundle in the same sandboxed document; CSP remains network-free (`default-src 'none'`), with no new network permissions;
- the half itself publishes `window.__DSHR_MODULES__`; `require(specifier)` in module-table bundles (`__ModuleLoader__.load({id, factory})`) resolves the id from that table, and an unknown id fails with a clear error (a hint about `dsh.client.runtime`);
- the runtime is not separately signature-verified: it is part of the plugin package and is trusted by the same rules as the bundle.

This makes **React inside a slot** possible: the plugin puts a built React + ReactDOM in `runtime.js` and assigns them into `__DSHR_MODULES__`; its bundle calls `require("react")` / `require("react-dom/client")` and renders the component into the slot container. Verified manually (round 77) on React 18.3.1 UMD: rendering, `useState` interactivity, and `ctx.onTheme` work in the slot iframe.

### 2. What the enabler **does not** give

- no shared shell module table: each plugin brings its own copy of React (duplication in every frame, its own size and version);
- no design-system packages `@deepseek-ai/dsh-client-ui-*`, no shell React context, and no composition between plugins;
- no SlotMap semantics: `ownerProps`, framework hooks, cardinality/scope/chain/hoc/priority, `children` render-prop, `t()` — the component receives only `{theme, slot, id, plugin, context}`;
- the ESM runtime (`react/jsx-runtime` as a module) does not load: the runtime is a classic script, and `jsx-runtime` has to be shimmed onto `React.createElement` (the PoC does this shim).

### 3. Next tiers (for decision)

| Tier | What | Pros | Cost |
|---|---|---|---|
| **A. Enabler (done, round 77)** | plugin brings its own runtime/React | cheap, isolation, we don't touch Leptos; covers "own" plugins | no host composition or design-system |
| **B. React table from the host (PoC ready, round 78)** | the host page provides a shared module table + React (one version, immutable artifact), plugins don't need to embed React | one React load per page, closer to the DSH module contract | only the React runtime so far: no design-system/context/SlotMap semantics (that's C); the React version is pinned by the server; CSP for opt-in frames opens the origin for scripts |
| **C-lite (PoC ready, round 79)** | React slot components on top of host React, host-state/hooks in props, `ctx.get('sessions')`, a partial shim of `@deepseek-ai/dsh-client-ui-primitives`, 1 real plugin | works for simple UI plugins without rewriting the shell | partial design-system (5 components), no shell React context or SlotMap semantics |
| **C. React island in Leptos** | a React runtime is added to the shell, regions render React roots, the bridge implements a SlotMap subset | real composition, design-system, hooks | a large phase: SlotMap semantics cost more than React itself; revisits the ADR-003 boundary |
| **D. Full React shell** | rewrite the UI in React | literal parity | against ADR-003, rewriting the whole UI |

Recommended order: A (done) → B as a PoC with real npm plugins → a decision on C only when DSH UI ecosystem demand appears. D is not recommended.

## Consequences

**Pros**

- plugin authors get a legitimate "bring your own UI stack" path, including React, without breaking isolation;
- the shell is not rewritten, CSP stays network-free;
- a foundation for tier B (shared module table) appears without breaking the protocol.

**Cons and cost**

- runtime duplication in every frame (in the PoC the host page grew by ~143 KB; this is the price of isolation; for B, the shared module can be cached on the origin);
- classic-script limitation, no ESM and no separate runtime signature;
- the `dsh.client.runtime` contract is experimental (may change before tier B).

## Alternatives

- **Leave only `render(element, props)`** — rejected as the only path: React plugin authors are forced to rewrite the UI.
- **Embed React in the core and serve it to all frames** — this is tier B in full; a separate decision, not an enabler.
- **React island (tier C) immediately** — rejected at this step: expensive and not validated on real plugins; B-PoC first.

## Open questions

1. Who provides the module table in tier B: the server (a route with shared modules) or the host page with vendored React (CSP and size)?
2. How to combine React versions between the shell and plugins in tier C (one React per page)?
3. Does `runtime` need a separate signature/hash in the CAS distribution model (ADR-013 §6)?

## Implementation of tier B (15.11.2026, round 78)

PoC of the shared host runtime:

- **Manifest.** `dsh.client.host_modules: ["react", "react-dom/client", ...]` —
  an array of ids from the allowlist (`react`, `react/jsx-runtime`, `react/jsx-dev-runtime`,
  `react-dom`, `react-dom/client`); an unknown id is rejected at discovery.
- **Route.** `GET /v1/runtime/react-18.3.1.js` — one versioned
  immutable artifact (React 18.3.1 UMD + ReactDOM UMD + our `bootstrap.js`,
  ~143 KB), public (no secrets, the sandboxed frame cannot
  authenticate anyway), `Cache-Control: public, max-age=31536000, immutable`.
  Sources, license, and checksums — `crates/server/assets/runtime/`,
  verification — `scripts/check-runtime-assets.sh`.
- **Host page.** For a frame with `host_modules`,
  `<script src="/v1/runtime/react-18.3.1.js" data-dshr-shared-runtime="1">` is added before
  the plugin-shipped runtime and bundle; the runtime publishes the same ids in
  `window.__DSHR_MODULES__` as `dsh.client.runtime`, so bundles do not
  change. A plugin-shipped runtime (if declared) comes after and can
  override entries.
- **CSP.** For such frames `script-src 'unsafe-inline' blob: <origin>` (exactly
  the server origin), `connect-src 'none'` and the other directives as before; frames without
  `host_modules` remain fully network-free. Host-header injection into CSP is
  closed by the same `request_origin` with validation as for assets.
- **What this gives.** The browser downloads React once per page and caches it;
  each half no longer embeds ~140 KB into its host page. Each iframe has its own
  JS realm (isolation is not broken), so "one version" means one
  artifact/one load, not a shared JS context.
- **Verification.** `plugins_live`: the route and headers, the host page references the
  runtime and does not embed React, a hostile Host does not get into CSP; smoke:
  the `hosted` fixture does not contain React in its bundle, renders an interactive
  React component (`useState`) from the shared runtime; cordis: the manifest/allowlist and
  the "shared → plugin runtime → bundle" order.

The remaining cost of tier B: still no design-system, shell React context, or
SlotMap semantics; CSP for opt-in frames opens the origin for scripts (not for
connect) — this is a recorded trade-off; the React version is pinned by the server,
plugins have no version choice. These limitations are the subject of tier C.

## Implementation of C-lite (15.11.2026, round 79)

The goal of this step is "the ecosystem works for simple UI plugins without rewriting the
shell". Built on top of tier B:

- **React bridge mode.** If a frame has host React (`host_modules` contains
  `react`), `ctx.slots.register(entry, Component)` is treated as a
  React component (reference contract), not an imperative callback. The bridge keeps
  one React root per frame, re-renders it when theme/host-state/context change,
  wraps it in an error boundary, and reports render errors to the shell.
- **Host-state and services.** The shell broadcasts `host-state` (`theme`, `wide`,
  `session`, `sessions`) on `ready` and on session/list/theme changes. Component
  props get `useTheme()`, `useSession()`, `useSessions(selector?)`,
  `useHostState(selector?)` (+ `wide`); `ctx.get('sessions')` returns a subset of the
  reference service (`currentProvideInfo`, `get`, `list`, `subscribe`).
- **Design system.** The shared runtime publishes
  `@deepseek-ai/dsh-client-ui-primitives` — an independent partial shim
  (`Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner`) on host React and CSS
  variables; the `HOST_MODULES` allowlist is extended with this id.
- **Conformance.** The real MIT plugin `@kt11/dsh-deepseek-balance@0.2.1`
  is added as a fixture with its upstream client half unchanged (sha256 in
  `package.json`); the manifest only enables `host_modules`. In smoke it renders a
  React card in `sidebar.footer.action`, injects its own CSS, and opens a popup
  on click. The plugin's DSH host routes are absent in dshr, so the data
  shows the "查询失败" branch — this does not break rendering or interactivity.
- **Verification.** Bridge harness 73 checks (host-state/`ctx.get`), cordis lib 26,
  server plugins_live 12, smoke 60/60 (including the hooks fixture,
  the design-system shim, and the real plugin), workspace 361 passed + 3 ignored,
  web-e2e 16/16.

What remains until full tier C: the full design-system
`@deepseek-ai/dsh-client-ui-*` and SlotMap semantics (`ownerProps`, framework hooks,
cardinality/scope/chain/hoc), shell React context/state, and composition between
plugins; DSH plugin host routes; React versions; publishing a real
`@dshr/cordis-compat` shim. This is a separate owner decision.

## Conformance and bridge services expansion (15.11.2026, round 80)

The second real plugin and the missing degradation points:

- **`ctx.get('slots')`** — reference plugins get the slot service via
  `ctx.get('slots')`, not `ctx.slots`; the bridge returns the same registry
  (`inject`/`register`/`remove`/`list`) plus `entries(key)`.
- **`ctx.get('locale')`** — a minimal service (`{active: "en"}`, subscribe),
  so it does not crash on `Object.assign`/locale reads.
- **`ctx.inject(deps, callback)`** — a fiber helper: the callback is called only
  when all dependencies are available. Optional integrations
  (`betterSidebar`/`sidebarRight`/`webTerminals`) are absent in dshr, so they
  do not mount — normal degradation that DSH plugins expect.
- **Diagnostics** — the last frame error is available as
  `window.__DSHR_LAST_ERROR__` (`{message, stack}`) without a round trip to the shell.
- **Conformance n=2.** `dsh-remote@1.1.2` is added to `@kt11/dsh-deepseek-balance@0.2.1`
  (MIT; upstream client half unchanged, sha256 in
  `package.json`): React slots in `conversation.session.header.*` and
  `sidebar.workspaces.directoryFlow` mount without errors when optional
  services are absent.
- **Limitations found in the conformance set.** `@michengai/dsh-archive-manager`
  uses `new Function`/eval → requires `'unsafe-eval'` in CSP (deliberately not
  enabled); `@michengai/dsh-skills-manager` fails at bundle initialization
  (`Object.assign` over undefined) — requires source triage of the plugin. Both
  are recorded in TECH-DEBT; the set remains n=2.
- **Verification:** bridge harness 79 checks, smoke 63/63 (+3: second plugin,
  its regions and absence of errors), cordis lib 26, server plugins_live 12,
  workspace 361 passed + 3 ignored, web-e2e 16/16.

## Conformance n=4 and React contract improvements (15.11.2026, round 81)

Two more real plugins revealed specific bridge gaps — all closed:

- **Component type.** `React.memo`/`forwardRef` return an object with `$$typeof`,
  not a function; `normalize` now accepts such types in host-React mode
  (previously it failed with `slot: render is required`).
- **Keyed registrations.** A registration with `key` but no `id` gets a unique id
  `<slot>:<key>`; otherwise the second key of the same slot silently replaced the first.
  `ctx.get('slots').entries(key)` returns the reference shape with `component` and
  `options` for code that looks up its own entries.
- **Locales.** `ctx.locale.register(ns, dicts)` + `t()` in component props
  (English dictionary; `{name}` substitutions).
- **Timers.** `ctx.interval`/`ctx.timeout` are removed together with the frame.
- **Reference slot surface.** `ctx.slots.subscribe(region, listener)`,
  `getVersion(region)`, `entries(key)`/`entriesOfSlot(region)` (entries carry
  `component` and `options`) — needed by plugins that keep their own
  shadow registrations; `ctx.locale.bind(ns)` returns `t(key, params)`.
- **Primitives.** The shim is extended with `JsonBlock`/`MarkdownText` (needed by genui).
- **Conformance n=4:** `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (floating badge in
  `shell.overlay`, `ctx.interval`/`ctx.locale`) and `dsh-genui@0.3.3` (toggle in
  `conversation.input.left`, `React.memo`, keyed `conversation.chat.node`) are added
  to `@kt11/dsh-deepseek-balance` and `dsh-remote`.
  All MIT, upstream client halves unchanged, sha256 in `package.json`.
- **Verification:** bridge harness 87 checks (+8: React mode with memo/props/t and the reference slots surface — subscribe/getVersion/entriesOfSlot, locale.bind),
  smoke 66/66 (+3), cordis 26, server plugins_live 12, workspace 361 passed +
  3 ignored, web-e2e 16/16.

## Conformance n=6 (15.11.2026, round 82)

Two more real MIT plugins, with upstream client halves unchanged:

- `dsh-session-superagent@0.10.12` — commits the composer dock
  (`conversation.composer.dock`), activates without errors;
- `dsh-mnemon@0.5.46` — a large multi-region plugin (chat header, composer,
  panel, settings, plugins.*); activates, publishes slots, and checks its
  shadow registrations via `ctx.slots.subscribe/getVersion/entriesOfSlot` —
  the reference slot surface added in round 81 held up against a real
  plugin.

Conformance set: 6 MIT plugins (4 + 2), all fixtures with sha256 in
`package.json`; `@michengai/dsh-archive-manager` (needs `unsafe-eval`) and
`@michengai/dsh-skills-manager` (bundle initialization crash) remain outside
the set and are recorded in TECH-DEBT.

Verification: smoke 69/69 (+3), bridge harness 87, cordis 26, server plugins_live 12,
workspace 361 passed + 3 ignored, web-e2e 16/16.

## Conformance n=9 (15.11.2026, round 83)

Three more real MIT plugins, all with upstream client halves unchanged:

- `@99galaxy/dsh-plugin-market@1.2.2` — an entry in the sidebar
  (`sidebar.panellist` → region `sidebar.footer`), requires only `react`;
- `dsh-plugin-codegraph-panel@0.6.5` — a panel in `settings.section`
  (`immediately: true`), requires only `react`;
- `@goodandready/dsh-plugin-notify@0.4.9` — rows in `plugins.item` /
  `plugins.row.config` (region `plugins.detail`), requires primitives + react.

All three activate, publish slots, and leave no errors; the market frame
mounts in the sidebar. The conformance set reached **n=9** (the ADR-013 §6 goal is
8–12 real plugins); `@michengai/dsh-archive-manager`
(`unsafe-eval`) and `@michengai/dsh-skills-manager` (initialization crash) remain outside the set.

Verification: smoke 72/72 (+3), bridge harness 87, cordis 26, server plugins_live 12,
workspace 361 passed + 3 ignored, web-e2e 16/16.

## C1: plugin host HTTP routes (15.11.2026, round 84)

Real DSH host halves register routes via
`ctx.inject(['webServer'], scope => scope.webServer.register({ name, kind, path, handler }))`
with Node `(req, res)`. dshr now serves this:

- **Sidecar.** Loopback-only HTTP server (`127.0.0.1`, random port,
  per-process token), `webServer.register` with path validation (package/reserved
  prefixes), `credentials.resolve(name)` from the environment (keys never leave
  the sidecar), routes are removed with the process.
- **Host.** After the sidecar starts, the manager reads the internal tool
  `__dshr_routes` (port, token, path table), stores it in `Running`, and exposes
  `http_route(path)`; internal `__dshr_*` tools do not get into the agent's tool
  registry.
- **Proxy.** The dshr server fallback proxies only exact paths from the allowlist
  (`127.0.0.1:port`, token header), limits requests to 1 MiB / responses to
  8 MiB, timeout 15 s; reserved prefixes (`/v1`, `/dshr`, `/openapi`,
  UI assets) and unknown paths → normal 404; CORS/permissive for
  opaque-origin frames; preflight is answered by the global CorsLayer before the proxy.
- **CSP.** Frames with `host_modules` now get `connect-src <server origin>` —
  otherwise the plugin's browser fetch to its own route would be blocked
  (the real cause of "Failed to fetch" in C-lite). External network is still
  forbidden, frames without `host_modules` remain network-free.
- **Verification.** The real host half of `@kt11/dsh-deepseek-balance` is no longer
  stubbed: in smoke its route `/dsh-balance/deepseek` returns its own JSON
  (`500`, `{ok:false, code:"not-configured"}` without a key), `/dsh-usage/sessions`
  returns `200` with JSON and a query string, an unknown path is a dshr 404; a server
  integration test checks GET/POST/OPTIONS/404 and route removal when
  the plugin stops.

Remaining from C1: `sessions`/`sessionProjections` services (session statistics
in usage routes), SSE/WebSocket/streaming, LAN policy for plugin routes,
authentication (currently as in DSH — public loopback). Full C-full (design-system,
SlotMap semantics, React context) remains an owner decision.

## C2: design-system shim expansion (15.11.2026, round 85)

Real plugins in the conformance set use far more than the previous 7
components. The shim is expanded by actual imports (not guesses):

- **Components:** `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`, `Menu`,
  `MenuSurface`, `Modal`, `Toast`, `SegmentedControl`, `SegmentedTabs`,
  `DisclosureRow`, `PathLabel`, `TextShimmer` (plus the previous `Button`,
  `StateDot`, `Tooltip`, `Icon`, `Spinner`, `JsonBlock`, `MarkdownText`) —
  semantics and props are taken from `dsh-mnemon`/`dsh-session-superagent` calls
  (`Menu` with `items/onSelect/anchor`, `Modal` with `title/description/footer`,
  `Segmented*` with `options/items/value/onChange`, `DisclosureRow` with
  `title/open/expandable/collapsedContent/headerAccessory`, etc.);
- **Icons:** named `Icon*` components with SVG glyphs for actually used names;
  for unknown `Icon*` names — a Proxy fallback to a generic, so imports don't
  yield `undefined` (a frequent cause of bundle crashes);
- **Hooks:** `useAnchoredPosition` (fixed position from anchor/panel refs with
  clamping to the viewport) and `useDismissOnOutsidePointer` — the super-agent probes for them
  via `typeof === "function"` before using the host popup;
- **`writeClipboard`** (navigator.clipboard + execCommand fallback).

Verification: smoke renders a tree of all new primitives in a host-React frame
(including portal Menu/Modal/Toast) and checks 12 text markers;
the real `dsh-plugin-notify`/`dsh-mnemon` mount their contributions in the Plugins dialog
without errors (`__DSHR_LAST_ERROR__` is empty).

Conformance **n=11**: `dsh-plugin-debugging@0.8.1` and
`dsh-plugin-studio@0.3.1` are added (MIT, client halves unchanged). At the time of
C2 they activate without errors, but their UI stays unmounted (needs
seat-`inject`/generators/`configForms`); round 89 (C1.2) taught them to render —
see the C1.2 section below.

Remaining from C2: full design-system (tier C-full), more components as the
set grows, exact upstream visual tokens.

## C1 hardening (15.11.2026, round 86)

- **Prefix routes:** `webServer.register` accepts `kind: "exact"` and
  `kind: "prefix"`; the sidecar matches exact before prefix, and among prefixes — the longest;
  the manager and proxy behave the same.
- **Diagnostics:** `GET /v1/plugins/status` now returns per-plugin `routes`
  (the live host route table), next to `tools`.
- **MCP noise:** bridge pseudo-tools (`list_resources`, `read_resource`,
  `list_prompts`, `get_prompt`) are no longer registered for Cordis plugins;
  only the plugin's real tools remain in the registry (and `__dshr_*` is still hidden).
- **LAN policy:** plugin routes are authenticated per ADR-052 (route policy plus a per-frame capability),
  so when binding outside loopback the proxy returns 403; the explicit opt-in is
  `--allow-lan-plugin-routes` (ServerConfig.allow_plugin_routes_lan). This
  closes the TECH-DEBT item "routes public as DSH / LAN".

Verification: server integration tests 15 (proxy: exact/prefix/query/POST/preflight/
404/reserved/route-removal/status/meta-tools; loopback-only policy), smoke 79/79
unchanged, workspace tests 364 + 3 ignored.

## C1.1: sessions/sessionProjections services in the sidecar (15.11.2026, round 87)

Real plugin host halves read statistics via
`ctx.get('sessions')` and `ctx.get('sessionProjections')`. dshr closes this
with a snapshot, not a live RPC:

- **Server.** `serve()` generates a per-run internal token, writes
  `<home>/cordis/host.json` (`{url, token}`), and publishes
  `GET /v1/internal/session-snapshot` — recent ≤50 sessions (id/title/created_at/
  model/turns/steps and assistant/turn/step/tokens usage events; **message
  contents and prompts are not sent**). Without a configured token the endpoint
  returns 404, with a wrong one — 401.
- **Sidecar.** Bootstrap reads the bridge file, refreshes the snapshot every 5 s
  (unref timer), and translates it into DSH-shaped data: `sessions.list()/get(id)` with
  `header.createdAt` (epoch ms) and `log` (`request/context`,
  `session/title`, `assistant/message` with `usage`), as well as
  `sessionProjections.snapshot(session).values` with `sessionStats` and
  `tokenUsage`. Methods are synchronous (snapshot), so data can lag by up to
  5 s — recorded as a limitation.
- **Effect.** The usage routes of the real `@kt11/dsh-deepseek-balance`
  (`/dsh-usage/sessions`) now list dshr sessions and compute totals;
  smoke confirms this from the browser (sessions ≥ 1, totals present).

Remaining: projections are simplified (`llmMs`=0, no thread history), session contents
deliberately never leave the server, streaming/SSE is still absent. Full C-full
(design-system, SlotMap, React context) remains an owner decision.

## C1.2: seat inject, generators, and configForms (15.11.2026, round 89)

Two more DSH slot contracts, without which settings plugins remained inert:

- **seat `inject`** in slot registration: `inject: () => ({...})` gives the
  component additional props (framework seat). A factory error (no
  host service) degrades the component but does not mark the plugin as failed;
- **Cordis generators**: `slots.inject`, `ctx.inject`, and `ctx.effect` accept
  `function*`; the body executes, `yield` disposers are collected and called on
  teardown in reverse order. This is what `dsh-plugin-studio` expects
  (it registers tabs with a generator);
- **`configForms`**: the browser bridge returns `get(entryId)` with a form
  (`getSnapshot`/`subscribe`/`mutate`), a stable snapshot object for
  `useSyncExternalStore`, and a revision contract; the host-side bootstrap is the file
  variant under `<home>/cordis/config-forms/`.

Verification: smoke 82/82 (+2) renders real studio tabs in Settings and
performs the debugging card's toggle+Save; harness 90 (+3) covers
seat props, generator `slots.inject`, and generator `effect`.

Boundaries: browser `configForms` are in-memory (edits do not survive a frame reload),
DSH configuration semantics are not reproduced; seat-inject failures are only
logged. Full C-full is deferred per [ADR-041](041-c-full-decision.en.md).

## C1.3: slot contract from the reference catalog (15.11.2026, round 91)

SlotMap semantics are no longer "by eye": the slot catalog is generated from
`deepseek-ai/deepseek-harness` (the same generated `slot-catalog.ts` that is given to
models as `cordis_inspect what:"client"`), and `bridge.js` checks registrations against
the reference `SlotCore`:

- **catalog** (`crates/cordis/src/slot-catalog.json`): 122 slots,
  `kind`/`scope`/framework standard-kit/`inject` flag; the host page exposes
  it as `window.__DSHR_SLOT_META__`;
- **validation**: an undeclared slot throws, `keyed`/`list`/`hoc`/`chain` require
  `key`/`id`/`id`/`select`, a conflict in a cell at the same `priority` throws,
  a different priority shadows (lowest renders);
- **children declarations**: an entry can declare child slots
  (`children: {key: {kind, scope}}`), and the declaration lives/dies cascading with
  the entry — this is what `dsh-mnemon` uses for its
  `mnemon.component.*`;
- **deferred inject**: `ctx.slots.inject(key, factory)` waits for the slot declaration and
  re-runs when it appears, like the reference registry;
- **winners**: the shell mounts only shadowing-winners (`single` — one,
  `keyed` — per key, `list`/`chain`/`hoc` — all layers);
- **props**: standard-kit (from the catalog; unimplemented hooks remain
  callable) → seat `inject` → ownerProps from frame config → `t`.

Verification: bridge harness **98** (+8: undeclared/keyed/chain/duplicate throws,
single shadowing, standard kit, ownerProps, plain values), smoke 82/82
(real plugins register by the same rules; synthetic fixtures are extended
with `key`), workspace 365 + 3 ignored.

Boundaries: `chain` select dispatch, `hoc` nesting, store-seats, and the
mounted session model remain debt; ownerProps from the shell is only a seam so far.
Full C-full (design-system, store/renderer) — per [ADR-041](041-c-full-decision.en.md).

## C1.4: webServer, baseUrl, and configForms per the reference contract (15.11.2026, round 92)

Cross-checking against upstream sources (a clone of `deepseek-ai/deepseek-harness`) revealed
discrepancies in host services, which are now closed:

- **webServer** (`packages/host/webserver/src/index.ts`): exact/prefix —
  independent tables; a duplicate `(kind, path)` throws; the path is an absolute
  pathname without a trailing slash/query/hash; `getOrigin()/port/protocol` return the
  dshr server origin (from host-bridge), not the sidecar proxy's loopback port;
  `registerFallback`/`registerUpgrade` are not supported in the sidecar and explicitly throw;
- **ctx.baseUrl** — a loader-context property (`file://` URL of the package root), as in
  reference Cordis; needed by host halves that resolve paths from `baseUrl`;
- **configForms** (`config-form-types.ts`): snapshot
  `{status, value, base, user, revision: number, writable}` with stable
  identity, `mutate` with `set`/`unset` operations and a numeric
  revision-fence, `set`/`unset` helpers; both implementations (browser in-memory and
  host-side file-backed) conform to the contract.

Verification: bridge harness **102** (+4: form contract, stable snapshot,
set/unset and numeric revision), server proxy test extended with duplicate
route / trailing-slash checks; smoke 82/82, workspace 365+3, web-e2e 16/16.

Remaining: `registerFallback`/`registerUpgrade` (needed for third-party SPA/WS plugins),
browser configForms persistence, then full design-system — per
[ADR-041](041-c-full-decision.en.md).

## C2.1: design-system atoms from reference sources (15.11.2026, round 93)

Previously `primitives.js` was an independent "similar" shim. Now it is ported from
`deepseek-ai/deepseek-harness @ 39163dd`,
`packages/client/ui-primitives/src`:

- **atoms** — `Button`, `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`,
  `SegmentedControl`, `SegmentedTabs`, `DisclosureRow`, `TextShimmer`,
  `StateDot`, `PathLabel`, `Toast`, `Modal`, `Menu`, `MenuSurface`,
  `Tooltip` reproduce the reference DOM/ARIA/props/behavior (see PLUGINS C2.1);
- **icons** — all 204 `Icon*` exports are generated from upstream
  `icons/artwork.ts` (exact SVG paths, regular/medium stroke), inline instead of
  a sprite; the Proxy fallback is kept for future names;
- **styles** — the same `--dsw-alias-*` tokens the reference uses
  (with fallbacks), so the dshr theme controls the look;
- **compatibility** — synthetic fixtures are aligned with reference contracts
  (`StateDot state:"done"`, `Tooltip` with element-child), C2-probe checks
  structural features (role switch, data-tone, tablist, svg, path-label).

Verification: smoke 82/82 (two runs in a row), harness 102, workspace 365+3,
web-e2e 16/16; the shared runtime artifact grew to 375,894 bytes (cached immutable
once per page).

Remaining: full `Menu` (submenu/focus engine) and `Tooltip` (placement engine),
`MarkdownText`/`JsonBlock` (heavy markdown dependencies), `store`-seats/
renderer semantics, `chain` dispatch/`hoc` nesting.

## C2.2: full Tooltip (15.11.2026, round 94)

The only simplified atom from C2.1 is brought to reference:

- `Tooltip` is ported from `ui-primitives/src/Tooltip.tsx`: a label resolver
  (computed only on show), independent hover/focus triggers with
  `delayMs`/`focusDelayMs`, `openOnClick` pinning with outside/Escape/Tab dismiss,
  `onlyWhenClipped`, `maxWidth`, `portal`, `data-side`/`data-pinned`,
  nested suppression via context, `aria-describedby` when pinned,
  pointer modality (focus after a pointer does not raise the bubble), touch-hover
  excluded, forward ref through the anchor clone;
- `tooltip-placement.ts` is ported as is: side → opposite → perpendicular,
  viewport-clamp, fallback with `overflow`;
- `ShortcutKeys` (keycaps with `+` separators) and `input-modality.ts`
  (`data-input-modality`, pointerModality) are ported and exported.

Verification: smoke 82/82 (C2-probe + a ui-kit fixture with `Tooltip`; `ShortcutKeys`
is exported and rendered inside the bubble),
bridge harness 102, workspace 365+3, web-e2e 16/16; the shared runtime artifact —
387,613 bytes. Remaining: full `Menu` (submenu/focus machinery; the Menu core is closed in C2.3),
the markdown stack, store/renderer, chain/hoc.

## C2.3: Menu from the reference core (15.11.2026, round 95)

The last simplified component — `Menu` — is rewritten from
`ui-primitives/src/Menu.tsx`/`MenuRow.tsx`:

- **rows**: data `items` and component `MenuItemButton`, separators/labels,
  `reserveIcon` columns (contextual), selection `check`/`fill`, `danger`,
  `current`, disabled-reason via reference `Tooltip`, `shortcut` +
  `ShortcutKeys`, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/
  `describedby`/`keyshortcuts`/`current`);
- **structure**: `children` rows, a `footer` group, `dense`/`compact`,
  portal positioning by anchor-rect (`minWidthFromAnchor`, `anchorPoint`,
  `align`/`side`), contextual attribute;
- **keyboard**: Arrow/Home/End walk with roving focus, Escape closes and
  returns focus (focusWithoutRing), Tab "settles" the row / Shift+Tab leaves,
  ArrowRight/Left enter/leave a submenu, autoFocus;
- **submenu**: one-level panel, opens on hover/ArrowRight and closes on
  ArrowLeft/Escape/selection; the full `useMenuSubmenu` machinery
  (single-panel back-page, cross-level grace) and `MenuGroup` are **not** ported;
- **behavior**: outside-pointer dismissal, close on blur in the iframe,
  `closeOnPointerLeave` with 200 ms grace, focus returning to the trigger after
  selection/Escape; `MenuItemButton`, `MENU_TRANSITION_MS`,
  `usePointerGrace`, `focusWithoutRing`, `isMobileDevice` are exported.

Verification: smoke 82/82 (menu rendering in C2-probe and real plugins), harness 102,
workspace 365+3, web-e2e 16/16; the shared runtime artifact — 405,323 bytes.

Remaining per reference: full submenu machinery + `MenuGroup`/sticky-groups,
markdown stack (`MarkdownText`/`JsonBlock`), store/seats/renderer, chain/hoc.

## C2.4: submenu page-layout and MenuGroup (15.11.2026, round 96)

The remaining parts of the reference Menu are closed:

- **submenu placement** (`menu-submenu-position.ts`): if the child card does not fit to the side of
  the parent card — neither right nor left — the **single-page** layout kicks in: child rows
  replace the parent page, with a non-selecting back-row on top (`data-menu-back`, chevron-left,
  `submenuBackLabel` or the parent label) + separator; Escape/ArrowLeft
  return to the parent page with focus on the parent row;
- **focus**: hover opens the submenu without taking focus, while
  ArrowRight/click — with focus on the first child row (reference);
- **hover grace**: a 200 ms window between the parent and child cards
  (moving into the child cancels the close, `cancelSubmenuClose`);
- **MenuGroup + observeStickyMenuGroups**: `section[role=group]` with
  `aria-labelledby`, `data-menu-group*` attributes, and a sticky header
  (`data-stuck`) via IntersectionObserver/ResizeObserver — ported
  verbatim from reference.

Verification: smoke 82/82 (C2-probe now renders MenuGroup, a submenu parent, and
a back-row-compatible structure; menuRows≥3), harness 102, workspace 365+3,
web-e2e 16/16; the shared runtime artifact — 415,972 bytes.

Remaining per reference: the `useMenuSubmenu` focus-transition/page-anchor mechanics
in detail (we have simplified CSS positioning), the markdown stack, store/seats/renderer,
chain/hoc.

## C2.5: JsonBlock from reference and MarkdownText subset (15.11.2026, round 97)

- **`JsonBlock`** is ported from `markdown/JsonBlock.tsx`: collapsible
  (▾/▸), `label`/`payload`/`defaultOpen`/`truncatedLabel`, a 20,000-character cap
  with a "truncated" tail, safe `JSON.stringify` with a `String` fallback.
- **`MarkdownText`** got the reference surface
  (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/
  `omitHtml`/`textInteractionSource`) and a dependency-free renderer of a
  GFM subset: headings 1–6, paragraphs, ul/ol, fenced code, blockquote,
  hr, inline `code`/`**bold**`/`*italic*`/`~~strike~~`, links and images
  (only http(s)/mailto, `javascript:`/`data:`/relative are dropped),
  raw HTML is not rendered; `variant="compact"` and
  `data-markdown-variant`/`data-text-interaction-source` are supported.
  The upstream stack (micromark/mdast/shiki/KaTeX/footnotes/incremental streaming) is **not** ported — recorded as a limitation.

Verification: the C2 smoke-probe renders `MarkdownText` (heading, bold, fenced
code, link) and `JsonBlock` (expanded JSON) and checks DOM/text; smoke 82/82,
harness 102, workspace 365+3, web-e2e 16/16. Runtime artifact — 424,801 bytes.

Remaining: upstream markdown stack, store/seats/renderer, chain/hoc,
ownerProps from shell sites, registerFallback/registerUpgrade.

## C2.6/C3.1/C1.5: submenu mechanics, store-seats, fallback, ownerProps (rounds 98–101)

- **C2.6 submenu**: side-card vs single-page decision by measured width,
  `--dsh-submenu` positioning with flip/clamp, `activeList` for keyboard
  (parent/child page), Escape/ArrowLeft return focus to the parent row (and close
  the submenu), 200 ms hover grace between levels, collapse on hovering another
  row, `data-menu-back`, `submenuBackLabel`.
- **C3.1 store-seats** (`packages/client/store`): `@deepseek-ai/dsh-client-store`
  (`createSnapshotStore`, `defineStore`, `shallowEqual`) is published in the module table;
  a slot registration with `store: handle|factory` gets a framework-owned instance
  per scope-key, the component gets `useStore(selector, eq)` and `actions`, and
  `inject` gets reference arguments `(sessionId, actions)`.
- **C1.5 fallback routes**: `webServer.registerFallback` (a single place, a second
  owner is an error) and proxying of non-reserved paths; `registerUpgrade`
  remains explicitly unsupported.
- **ownerProps**: `?ownerProps={...}` plumbing → `frame.ownerProps` with
  JSON object validation and merging into props after store/seat share; real
  shell sites await the Leptos shell chat/turn model.

Verification: smoke 82/82 (store-engine check), harness **105** (+3 store-seat:
`useStore`/`actions`, instance mutation, inject arguments), server
plugins_live **17** (+1 fallback), workspace **366** passed + 3 ignored.

## C4.1: chat/turn model in the shell and chain election (15.11.2026, round 102)

- **Shell (Leptos)**: a user message opens a new turn; the ordinal is written to
  `data-turn` of each message and to the owner share. `SlotFrame`/`SlotRegion`
  got `owner_props` (URL `&ownerProps=`), real sites:
  `sidebar.session.action` → `{wide:true}`; `message.action` for user →
  `{source:{role,index}, kind:"user"}` (`UserBeforeOwnerProps`);
  `composer.actions` → `ComposerChainProps`
  `{sessionId, session:{id,model,turns}, pendingInteraction:null}`.
- **Bridge chain election**: a chain slot's frame calls `select(ownerProps)` of
  its registration; `false` → `clear()`, empty DOM, and a
  `chain-unselected` report (owner-specific dispatch without server-side logic).
- **Checks**: bridge harness **107** (+2 chain-select false/true), web-e2e
  **18** (+2: turn ordinal on messages, mounted `composer.actions` /
  `message.action` regions), server ownerProps validation — in
  `plugins_live` 17.
- **Limitations**: owner props with functions (e.g.
  `settings.section.close`) are not passed (no callback bridge); with multiple
  `select === true` all render (per-frame filtering, not a single
  owner-renderer); `conversation.chat.node` and the other conversation slots
  await the full chat-view.

## Compat-hardening t8: client runtime (16.12.2026)

### Single shell context

- The shell is the single owner of the shell-context state (theme, `wide`,
  current session, session list). It broadcasts it to every frame with a
  `shell-context` message (`version: 1`, `source: "shell"`); the legacy
  `host-state` name is accepted by the bridge as an alias.
- The bridge publishes a read-only service `ctx.get('shellContext')`
  (`getSnapshot`, `subscribe`, no `mutate`) and the `useShellContext(selector)`
  hook; `ctx.get('sessions')`, `useHostState` and the other host hooks read the
  same store. Mutations go through `ctx.action` (compose/submit/…) only; there
  is no independent frame-local copy of the state.
- Checks: the bridge harness (one `shell-context` update notifies the service
  and `sessions` exactly once; `version`/`source` and
  `__DSHR_CLIENT_CONTRACT__` are asserted); `plugin-smoke` — two plugins (the
  `hooks` React hook and the `regions` service) observe one update from a
  single source; the official React shell checks its own slots and theme
  separately.
- Boundary: iframe isolation cannot share React Context object identity across
  realms. The shared context is one shell-owned observable delivered over
  `postMessage`; plugin composition is slots, the chain owner-renderer and
  ownerProps.

### Route map and owner decision

| Route | What it serves | Status |
|---|---|---|
| `/` | Official React shell: `ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat` on real sessions plus dshr Settings/Plugins/Market panels (including `#settings`), plugin frames and slots through the official SlotCore (t16); desktop opens the same route | stock (web and desktop, t4 2026-12-17) |
| `/legacy` | Leptos shell: fallback/compatibility — sessions, chat, composer, approval/question, settings, models, plugins/market, onboarding, plugin frames and the slot bridge (`owner-renderer`, `ownerProps`, store seats, hoc) | fallback |
| `/next` | the same official shell; `?demo=workspace|tool|layout` are research probe modes | alias/probe |
| `/conversation-probe?demo=shell` | the full official stack on real sessions (acceptance probe) | acceptance/research route |

- The owner decision of 13.12.2026 (C-full accepted within local owner-scope
  parity) is recorded in [C-FULL-ACCEPTANCE](../C-FULL-ACCEPTANCE.en.md). t8
  recorded the route map and review deadline (Q1 2027). Track t4 (2026-12-17,
  FP-2) moved `/` and desktop to the official React shell: after vendoring the
  24 feature packages (t2) and closing SlotMap/builtin capture (t3), the stock
  route mounts the official layout/sidebar/workspace/conversation/chat and the
  dshr Settings/Plugins/Market panels; Leptos remains the fallback at `/legacy`
  with its plugin bridge. Regressions in the stock `/` are not allowed.

## t3: SlotMap and builtin capture (2026-12-17)

The client bridge (`crates/cordis/src/client/bridge.js`) publishes the built-in
chat views as SlotMap entries of the frame (16 `conversation.chat.node` kinds at
priority 0 and `conversation.chat.reasoning.body` at priority 100), returns them
from `slots.entries()` in reference shape (`component`/`inject`/`children`,
live) and lets a plugin shadow the cell with `priority < 0` and capture the
builtin (proven with `dsh-genui`). `entriesOfSlot()` returns the shadowing heads.
The shell still renders its own Leptos builtin for unshadowed cells. Details and
checks — [ADR-042](042-c-full-phase.en.md), section "t3".

## t4: official shell by default (2026-12-17)

`/` and desktop now serve the official React shell; the Leptos shell remains the
fallback at `/legacy` (see the route map above and [ADR-042](042-c-full-phase.en.md),
section "t4"). The dshr Settings/Plugins/Market panels are embedded in the
official shell as its extensions; `#settings` opens Settings. Checks:
`plugin-smoke` 163/163, `web-e2e` (default `/` section + legacy `/legacy`),
server HTTP route test.

## t16: plugin frames in the official shell (2026-12-17)

The t4 remainder is closed: external Cordis client halves mount and work in
the official React shell on `/` and in desktop, not only in the Leptos fallback.

- `crates/server/assets/next/next.js` starts a plugin host after the official
  packages load: registry frames (`/v1/plugins/{name}/host?...&mode=registry&shell=official`)
  report slots through the bridge; every registration enters the official
  SlotCore via `scope.slots.inject`/`register` as a React iframe wrapper
  (`iframe.dshr-plugin-slot-frame`, sandbox `allow-scripts`).
- The shell bridge handles `ready`, `slots`, `resize`, `error`, `action`
  (including owner callbacks), `store` (read/write/remove in
  `dshr.store.<plugin>.<key>`), `config-form-read`/`config-form-mutate`,
  `theme` and `shell-context`; host-state carries sessions/theme/`language`,
  and Settings language changes are broadcast to frames.
- ownerProps: non-standard render-site props are serialized (functions →
  `$callback`), small shares travel in the URL `ownerProps`, large ones via a
  message after `ready`; the bridge remounts its boundary when owner-props
  arrive so a first render without the share does not stay latched in error.
  Store seats and the callback bridge work in the official shell.
- `/slot-catalog.json` serves the generated slot catalog; the shell separates
  standard props from owner props. Routes `/legacy`, `/next`,
  `/conversation-probe` and the Settings/Plugins/Market panels are preserved;
  CSP and the capability policy are unchanged.
- Checks: `plugin-smoke` — 172/172, including the live external
  `@smoke/official-probe` (shell.overlay, sidebar.session.action ownerProps,
  persistent store seat, conversation.chat.turnTail owner callback) and real
  plugins in official slots; `web-e2e` — 139/139 with the external
  `@web-e2e/official-probe` in `shell.overlay` on default `/`.
- The t16 remainder is closed by t18 (2026-12-17): chain election, nested
  children/anchor slots and builtin capture work in the official shell's plugin
  host (see the "t18" section); `panel` and dshr-specific slots without an
  official layout region still do not render there.

## t18: full SlotCore semantics of the plugin host (2026-12-17)

The t16 remainder is closed: chain election, nested child/anchor slots and
builtin capture work in the official React shell on `/` and in desktop;
Leptos `/legacy` remains the fallback.

- **Chain.** For a chain slot with plugin candidates a single owner-renderer
  (`select: () => ({})`) is registered and mounts exactly one candidate frame;
  candidates are ordered by `priority` → `order` → `plugin` → `id`, as in
  `/legacy`. The frame's bridge runs its selector; a decline
  (`chain-unselected`), an error or an ownerProps change advances/restarts the
  election. With two `select === true` candidates only the first winner
  renders.
- **Anchors.** A frame reports `anchor`/`anchor-clear` with a rect and
  ownerProps; the wrapper mounts child frames in `.dshr-plugin-nested-slot`
  over the placeholder, forwards ownerProps (including `$callback` markers),
  and sends `anchor-size` to the parent on a child `resize`. A nested chain
  uses the same owner-renderer; hoc layers keep `props.children`.
- **Builtin capture.** A frame captures a built-in entry from its own SlotMap
  (`slots.entries(...).find(e => e.builtin)`) and renders its component; proven
  with `dsh-genui` (the `assistant-step` shadow renders the answer in the
  official shell) and with `official-probe` (captured assistant-step reasoning).
  For unshadowed cells the official shell still renders its own builtin.
- **Checks.** `plugin-smoke` — 177/177: chain decline→winner (`chain-a`/`chain-c`
  not mounted), `x-official.child` and `x-regions.child` anchor frames with
  ownerProps, builtin capture and `dsh-genui` in official slots; `web-e2e` —
  142/142: chain, anchor child and capture on default `/`; `conformance` —
  11/11, install=0/mount=0; `/legacy` and the official panels show no regressions.
- **Remaining.** A chain slot with plugin candidates renders nothing when every
  candidate declines (no stock fallback is substituted; in the loaded official
  shell such slots have no competing stock candidates); `panel`/dshr slots
  without an official region do not render. Leptos `/legacy` keeps its previous
  full set.

## t15 (2026-12-18): final refresh

Full parity is closed by t15: every row of [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.en.md)
is closed or recorded as an owner decision/permanent boundary; the final report
is [reports/full-parity-final-2026-12-18.en.md](../reports/full-parity-final-2026-12-18.en.md).
The plugin-host residual boundary (chain without a stock fallback; `panel`/dshr
slots without an official region) stays accepted; no open code rows remain.
