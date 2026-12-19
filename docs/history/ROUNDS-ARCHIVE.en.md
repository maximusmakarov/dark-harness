[Русский](ROUNDS-ARCHIVE.md) | English

# Rounds log archive

Historical records moved out of [ROUNDS.md](ROUNDS.en.md) in round 273:
detailed records of rounds 115–249 and the status summary of 16.11.2026.
The digest and rounds 250+ remain in ROUNDS.md.

## What remains

Closed per the 14.11.2026 plan: eval set (2.12), perf gates §20, live gate for
compaction 100k, browser e2e, plugin market (catalog/search/card), matrix §4 for
T3, TECH-DEBT/ROUNDS sync. Rounds 74–102 closed the visual diff in Web UI, the
provider settings screen, regional mounting of client-half slots, the
`dsh.client.runtime` enabler (the plugin brings its own UI stack, including
React, into the slot), the tier B PoC — the shared host module table
`dsh.client.host_modules` (React 18.3.1 from the server as a single immutable
artifact per page) — and C-lite: slot React components with
host hooks/`ctx.get('sessions')`, a partial design-system shim, and the first
real DSH plugin in conformance; round 80 brought conformance to n=2
(`dsh-remote@1.1.2`) and added bridge services
(`ctx.get('slots')`/`locale`, `ctx.inject`, `__DSHR_LAST_ERROR__` diagnostics);
round 81 brought conformance to n=4 and closed React contract gaps
(`React.memo`/`forwardRef` types, keyed ids, `locale.register`/`t()`,
`ctx.interval`/`ctx.timeout`) and expanded the primitives shim to seven
components; round 82 brought conformance to n=6 (`dsh-session-superagent@0.10.12`,
`dsh-mnemon@0.5.46`) and confirmed the reference slot surface
(`subscribe`/`getVersion`/`entriesOfSlot`) with a real plugin; round 83 brought
conformance to **n=9** — the target range of ADR-013 §6 (8–12 real plugins) was
closed (`dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`,
`@goodandready/dsh-plugin-notify@0.4.9`; the sidebar, settings panel, and
plugins-page rows were mounted), and round 84 — **C1**: plugin host HTTP routes
work end-to-end (sidecar loopback server + dshr-server allowlist proxy,
`connect-src` to the server origin for frames with `host_modules`; the real
host half of `@kt11/dsh-deepseek-balance` answers with its own JSON via the
plugin frame), and round 85 — **C2**: the design-system shim expanded from 7 to
30+ exports based on actual imports of real plugins (components, named `Icon*`
with Proxy fallback, hooks, `writeClipboard`), conformance brought to **n=11**
(`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without
errors; their settings UI remained unmounted until round 89, C1.2), and round
86 — **C1 hardening**: prefix routes (exact wins, the longest prefix among
prefixes), a live `routes` table in
`GET /v1/plugins/status`, filtering of MCP pseudo-tools
(`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) from the Cordis
plugin tool registry, and a loopback-only policy for plugin routes (403 when
bound outside loopback without explicit `--allow-lan-plugin-routes`), and round
87 — **C1.1**: the sidecar gets DSH-shaped `sessions`/`sessionProjections`
services from an internal server snapshot
(`/v1/internal/session-snapshot`, token in
`<home>/cordis/host.json`, refreshed every 5 s), so usage routes of real
plugins compute statistics over dshr sessions (projections are simplified,
session content is not bridged), and round 89 — **C1.2**: seat `inject` for
slot registrations, Cordis generators in `slots.inject`/`ctx.inject`/`ctx.effect`
and the host service `configForms` (in-memory form in the frame and file-based
for host halves), so the settings UI of `dsh-plugin-studio` and
`dsh-plugin-debugging` actually renders; round 91 (**C1.3**) moved the slot
contract to the generated DSH catalog (122 slots with kind/scope/standard-kit)
and the reference `SlotCore` rules (undeclared/keyed/chain/duplicate,
shadowing winners, children declarations, deferred inject, standard kit +
ownerProps) — bridge harness 98 (+8); round 92 (**C1.4**) aligned host services
`webServer`/`ctx.baseUrl`/`configForms` with the reference contract — exact/prefix
route rules and duplicate-throw, origin accessors from the host bridge,
`file://` baseUrl, snapshot
`{status, value, base, user, revision, writable}` with numeric revision and
`set`/`unset` (bridge harness 102, +4); round 93 (**C2.1**) replaced the
independent design-system shim with ported atoms and all 204 icons from
`deepseek-ai/deepseek-harness` @ `39163dd`
(`packages/client/ui-primitives/src`), so `@deepseek-ai/dsh-client-ui-primitives`
is no longer a "lookalike" shim but a reference port; round 94 (**C2.2**) brought
`Tooltip` to a full reference port (placement engine, `ShortcutKeys`,
`input-modality`); round 95 (**C2.3**) ported the `Menu`/`MenuItemButton` core
from `Menu.tsx`/`MenuRow.tsx` (rows, selection, aria, keyboard walk,
one-level submenu, dismissal; runtime artifact 405,323 bytes), and round 96
(**C2.4**) closed the reference submenu page layout (single-page back-row with
`data-menu-back`, Escape/ArrowLeft with focus on the parent), 200 ms hover
grace, and `MenuGroup`/`observeStickyMenuGroups` (sticky headers via
IntersectionObserver/ResizeObserver; runtime artifact 415,972 bytes), and round
97 (**C2.5**) ported `JsonBlock` from the reference and replaced the simplified
markdown shim with an API-compatible dependency-free subset `MarkdownText`
(GFM subset, URL sanitize, reference props surface; runtime artifact
424,801 bytes), so at the end of C2.5 the remainder is simplified detail
`useMenuSubmenu` focus-transition/page-anchor mechanics, the upstream markdown
stack (mdast/shiki/KaTeX/footnotes/streaming are not included),
store/renderer, `chain`/`hoc`, and `ownerProps` from real shell sites. Rounds
98–101 closed the submenu mechanics in one block (C2.6: side-card/single-page
by measured width, `fixed` flip/clamp, `activeList` keyboard routing,
Escape/ArrowLeft, 200 ms hover grace), store seats (C3.1: `@deepseek-ai/dsh-client-store`
in the module table and `store: handle|factory` in slot registrations), fallback
routes (C1.5: `webServer.registerFallback` with a single place and proxying of
unmatched non-reserved paths), and ownerProps plumbing (`?ownerProps={...}` →
`frame.ownerProps` → component props, reference `PropsRuntime` order); runtime
artifact — 430,139 bytes. Round 102 (C4.1) added the chat/turn model of the
Leptos shell (a user message opens a turn, ordinal in `data-turn` and owner
share), real owner shares of three render sites (`sidebar.session.action`,
`message.action` for user messages, `composer.actions` with
`ComposerChainProps`), and chain election in the bridge (`select(ownerProps)`,
`false` → empty DOM + `chain-unselected`), so owner-specific dispatch now exists
without server-side JS. Final remainder: upstream markdown stack,
renderer semantics, `hoc` nesting, owner props with functions (no callback
bridge), per-frame chain filtering (multiple `select === true` render multiple
frames), and full chat view for `conversation.chat.node`
(`registerUpgrade` is explicitly not supported).

Open and unblocked:

- Shared server-side storage for plugin-market reviews (currently a home-scoped file).
- Experimental client-half contracts (`dsh.client.runtime` and
  `dsh.client.host_modules`: classic script, no ESM or separate signature, the
  React version is pinned by the server, CSP opt-in frames open the origin for
  scripts and `connect-src` for plugin host routes) may change before the full
  tier C per [ADR-040](../adr/040-react-client-half.en.md).
- C-lite/C2/C2.1–C2.6 limitations: since round 93 (C2.1) the design system is
  **ported from reference sources** (`deepseek-ai/deepseek-harness` @ `39163dd`,
  `packages/client/ui-primitives/src`): atoms `Button`, `Input`, `Switch`,
  `Checkbox`, `Tag`, `Pill`, `SegmentedControl`, `SegmentedTabs`,
  `DisclosureRow`, `TextShimmer`, `StateDot`, `PathLabel`, `Toast`, `Modal`,
  `Menu`, `MenuSurface`, `Tooltip`, and **204** `Icon*` (exact SVG paths,
  regular/medium stroke) — instead of the previous independent implementation of
  30+ exports with 18 icons. Partially remaining: the `Menu` core was ported in
  C2.3 (round 95), and in C2.4 (round 96) — reference submenu page layout
  (single-page back-row) with hover grace and `MenuGroup`/`observeStickyMenuGroups`
  (full `Tooltip` closed in C2.2, round 94), and round 97 (C2.5) closed the
  markdown debt as far as possible without the upstream stack: `JsonBlock` — a
  reference port, `MarkdownText` — an API-compatible dependency-free GFM subset
  with reference props surface (upstream micromark/mdast, shiki, KaTeX,
  footnotes and incremental streaming are **not** included), so C2.6
  (rounds 98–101) also closed the submenu detail mechanics
  (side-card/single-page by measured width, focus-transition, hover grace,
  `activeList` routing), and simplified submenu leftovers are gone;
  `Spinner`/`useAnchoredPosition` — dshr extensions; `wide`
  in host-state is currently always true, conformance set — **n=11**
  (the ADR-013 §6 target of 8–12 is reached; the remaining smoke halves are
  synthetic), host services `pluginManager`/`settings` are absent, but since
  round 89 (C1.2) the UI of `dsh-plugin-debugging`/`dsh-plugin-studio` renders
  via seat `inject` and `configForms`: studio serves tabs in Settings,
  debugging — a card in Plugins with a working toggle and Save; when host
  routes are absent, plugins show honest error states rather than being
  silently inert; SlotMap leftovers (`hoc` nesting and renderer semantics;
  `chain` election via `select(ownerProps)` and owner shares of three real
  sites were delivered in C4.1, round 102, but multiple `select === true` render
  multiple frames, owner props with functions are not passed, and full chat
  view for `conversation.chat.node` is still needed; store seats are closed in
  C3.1, rounds 98–101; slot catalog, registration, kinds, winners,
  `children`/deferred inject are closed in C1.3) and React shell context are
  still absent, bridge services are a subset of the reference ones (projections
  `sessionStats` simplified: `llmMs`=0, no thread history), eval-based bundles
  require weakened CSP,
  and `@michengai/dsh-skills-manager` crashes on bundle initialization — triage
  is needed. Further expansion (full design system/SlotMap leftovers/React
  context) is no longer C-lite but C-full: the owner's decision.
- C1.2 leftovers (round 89): browser `configForms` — an in-memory writable form,
  edits do not survive frame reload (file persistence exists only for host
  halves in `<home>/cordis/config-forms/`); semantics of the DSH configuration
  engine (schemas, layers, migrations) are not reproduced; seat-inject failures
  are only logged to the frame log — the plugin remains alive.
- C1.3 leftovers (round 91): chain election is implemented in C4.1 (round 102):
  a chain-slot frame calls `select(ownerProps)` of the registration, `false`
  gives an empty DOM and a `chain-unselected` report, but this is per-frame
  filtering — there is no single owner renderer, and multiple
  `select === true` render multiple frames. `hoc` still does not nest
  `children` between frames; store seats
  (`PropsStore`/`BoundActions`) are closed in C3.1 (rounds 98–101: framework-owned
  instance per scope-key, `useStore(selector, eq)`, baked `actions`,
  reference `inject` arguments), renderer semantics and the mounted session
  model remain; ownerProps — plumbing `?ownerProps={...}` → `frame.ownerProps` →
  props, and since C4.1 (round 102) real shell render sites supply
  `{wide:true}` (`sidebar.session.action`), `{source,kind:"user"}`
  (`message.action`), and `ComposerChainProps` (`composer.actions`), but owner
  props with functions (for example `settings.section.close`) are not passed
  (no callback bridge), and `conversation.chat.node` and the other conversation
  slots await a full chat view.
- C1.4 leftovers (round 92): `webServer.registerFallback` is supported since
  C1.5 (rounds 98–101: one fallback place, a second owner throws, dshr proxies
  only unmatched non-reserved paths), `registerUpgrade` (WebSocket) is still
  explicitly unsupported (needed by third-party SPA/WS plugins; not needed by
  the set's real plugins); browser `configForms` is still in-memory — edits do
  not survive frame reload, and there is no live RPC settings mirror
  (in-memory/file stand-ins, DSH configuration engine semantics are not
  reproduced). The `ui-primitives` port is closed in C2.1 (round 93): atoms and
  all 204 icons were ported from the reference, and in C2.2 (round 94) full
  `Tooltip` was completed, in C2.3 (round 95) — the `Menu`/`MenuItemButton` core,
  in C2.4 (round 96) — the submenu page layout with hover grace and
  `MenuGroup`/`observeStickyMenuGroups`, and in C2.5 (round 97) — `JsonBlock`
  from the reference and the dependency-free GFM subset `MarkdownText` with
  reference props surface; submenu mechanics were closed in C2.6
  (rounds 98–101), upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming)
  and renderer remain; store seats are closed in C3.1 (rounds 98–101), fallback
  routes — in C1.5; C4.1 (round 102) added chain election via owner props and
  owner shares of three real sites, so the next candidate reference work is
  renderer, `hoc` nesting, the callback bridge for functional owner props, and
  the full chat view.
- C2.1–C2.6 leftovers (rounds 93–101): atoms and all 204 icons are ported;
  full `Tooltip` was completed in C2.2, and in C2.3 — the `Menu` core
  (`MenuItemButton`, data/component rows, separators/labels, reserve-icon,
  selection `check`/`fill`, `danger`/`current`, disabled-reason via Tooltip,
  `ShortcutKeys`, footer group, `children` rows, one-level submenu, keyboard
  walk, outside/iframe-blur dismissal, `usePointerGrace`, `focusWithoutRing`,
  portal positioning, dense/compact), in C2.4 — reference submenu page layout
  (single-page back-row `data-menu-back`, Escape/ArrowLeft to the parent),
  200 ms hover grace between cards, and
  `MenuGroup`/`observeStickyMenuGroups` (sticky headers via
  IntersectionObserver/ResizeObserver), and in C2.5 (round 97) — `JsonBlock`
  (collapsible, cap 20,000 characters, `truncatedLabel`) and an API-compatible
  dependency-free GFM subset `MarkdownText` (headings/lists/fenced code/
  blockquote/hr/inline styles, URL sanitize, raw HTML is not rendered).
  Since C2.6 (rounds 98–101) submenu mechanics are closed: side-card/single-page
  is chosen by measured width, the submenu is positioned `fixed` with
  flip/clamp, the keyboard goes through `activeList` (parent/child page),
  Escape/ArrowLeft return focus to the parent row, 200 ms hover grace applies
  between levels, and hovering another row collapses the submenu; the upstream
  markdown stack (micromark/mdast, shiki, KaTeX, footnotes, incremental
  streaming) **not** included in `MarkdownText` remains,
  `Spinner`/`useAnchoredPosition` — dshr extensions; store seats
  (`PropsStore`/`BoundActions`) are closed in C3.1 (rounds 98–101:
  `@deepseek-ai/dsh-client-store` in the module table, `store: handle|factory`,
  instance per scope-key, `useStore(selector, eq)` + baked `actions`,
  reference `inject` arguments), fallback routes — in C1.5; C4.1 (round 102)
  closed chain election (`select(ownerProps)` in the chain-slot frame) and
  delivered owner shares of three real shell sites, so renderer semantics,
  `hoc` nesting, the callback bridge for functional owner props, and full chat
  view (`conversation.chat.node`) remain — C-full.
- C1 leftovers (rounds 84–87): round 87 (C1.1) closed the absence of
  `sessions`/`sessionProjections` services — the sidecar builds them from a
  server snapshot (latency ≤ 5 s, simplified projections: `llmMs`=0, no thread
  history, session content intentionally not bridged). Remaining: no
  SSE/WebSocket/streaming through the proxy (the fallback proxy buffers the
  response). Round 86 closed the exact-only limitation (prefix routes appeared),
  MCP pseudo-tool noise in the registry, and LAN exposure: plugin routes are
  still unauthenticated (as in DSH), so when bound outside loopback the proxy
  responds 403 without explicit `--allow-lan-plugin-routes`
  (`ServerConfig.allow_plugin_routes_lan`).

Awaiting decision (ADR-040 Proposed, tier C/C-full):

- **Full tier C** — the C-lite PoC is done (round 79: slot React components,
  host hooks/`ctx.get('sessions')`, and a partial design-system shim; round 80:
  conformance n=2 and bridge services `ctx.get('slots')`/`locale`/`ctx.inject`;
  round 81: React contract — `memo`/`forwardRef` types, keyed ids, locale
  `register`/`t()`, timers — and conformance n=4; round 82: conformance n=6
  (`dsh-session-superagent@0.10.12` — composer dock, `dsh-mnemon@0.5.46` —
  multi-region and reference slot surface); round 83: conformance n=9 —
  the ADR-013 §6 target is reached (`dsh-plugin-market@1.2.2`,
  `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`);
  round 84: **C1** — plugin host HTTP routes work end-to-end
  (sidecar loopback server, allowlist proxy, `connect-src` to the server origin,
  real host half of the balance plugin), with honestly recorded leftovers
  (`sessions`/`sessionProjections` services, streaming); round 85: **C2** —
  the design-system shim grew from 7 to 30+ exports based on actual imports
  (components, named `Icon*` with Proxy fallback, hooks, `writeClipboard`),
  conformance n=11 (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1`
  render since round 89 via seat `inject`/`configForms`, though
  host services `pluginManager`/settings are still absent); round
  86 — C1 hardening: prefix routes, `routes` table in
  `GET /v1/plugins/status`, MCP pseudo-tool filter, and the loopback-only
  plugin-route policy with opt-in `--allow-lan-plugin-routes`; round 87 —
  **C1.1**: `sessions`/`sessionProjections` bridge from an internal server
  snapshot (latency ≤ 5 s, simplified projections, session content not
  bridged); round
  89 — **C1.2**: seat `inject`, Cordis generators, and `configForms` (in-memory
  form in the frame, file-based for host halves), which removed the inertness
  of settings plugins; round 91 — **C1.3**: slot contract per the reference
  catalog (122 slots with kind/scope/standard-kit; `SlotCore` rules:
  undeclared/keyed/chain/duplicate, shadowing winners, children declarations,
  deferred inject, standard kit + ownerProps); round 92 — **C1.4**: host services
  `webServer`/`ctx.baseUrl`/`configForms` per the reference contract
  (exact/prefix tables and path rules with duplicate-throw,
  `getOrigin()`/`port`/`protocol` from the host bridge, `file://` baseUrl,
  snapshot
  `{status, value, base, user, revision: number, writable}` with `mutate`/`set`/
  `unset` and a numeric revision fence; `registerFallback`/`registerUpgrade`
  are not supported in the sidecar); round 93 — **C2.1**: design-system atoms and all 204
  icons ported from `deepseek-ai/deepseek-harness` @ `39163dd`
  (`packages/client/ui-primitives/src`), so the primitives shim became a
  reference port rather than an independent implementation (runtime artifact at
  the end of the round — 375,894 bytes); round 94 — **C2.2**: full reference port
  of `Tooltip` (`Tooltip.tsx`: label resolver,
  `delayMs`/`focusDelayMs`, `openOnClick` pinning, `onlyWhenClipped`/
  `maxWidth`, portal, nested suppression, `aria-describedby`, pointer modality,
  forward ref; `tooltip-placement.ts` and `input-modality.ts` are ported as-is,
  `ShortcutKeys` exported), runtime artifact — 387,613 bytes; round
  95 — **C2.3**: the `Menu`/`MenuItemButton` core ported from
  `Menu.tsx`/`MenuRow.tsx` (rows/selection/aria, keyboard walk, one-level
  submenu, dismissal; `usePointerGrace`/`focusWithoutRing`/`MENU_TRANSITION_MS`/
  `isMobileDevice` exported), runtime artifact — 405,323 bytes; round
  96 — **C2.4**: reference submenu page layout (`menu-submenu-position.ts`:
  side card or single-page with a non-selecting back-row `data-menu-back`,
  Escape/ArrowLeft with focus on the parent), 200 ms hover grace between
  cards, and `MenuGroup`/`observeStickyMenuGroups` (sticky headers via
  IntersectionObserver/ResizeObserver), runtime artifact — 415,972 bytes; round
  97 — **C2.5**: `JsonBlock` ported from
  `packages/client/ui-primitives/src/markdown/JsonBlock.tsx` (collapsible,
  `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20,000 characters,
  safe `JSON.stringify`), and `MarkdownText` got the reference props surface
  and a dependency-free GFM subset renderer (headings, paragraphs, lists,
  fenced code, blockquote, hr, inline styles, links/images only
  `http(s)`/`mailto`, raw HTML not rendered), runtime artifact — 424,801 bytes;
  rounds 98–101 — **C2.6/C3.1/C1.5 + ownerProps**: submenu mechanics
  (`menu-submenu-position.ts`, `--dsh-submenu` positioning with flip/clamp,
  `activeList`, Escape/ArrowLeft, 200 ms hover grace, `data-menu-back`),
  store seats (`@deepseek-ai/dsh-client-store` in the module table:
  `createSnapshotStore`/`defineStore`/`shallowEqual`, `store: handle|factory`,
  instance per scope-key, `useStore`/`actions`, inject arguments
  `(sessionId, actions)`), fallback routes (`webServer.registerFallback`,
  one place, proxying unmatched non-reserved paths), and
  ownerProps plumbing (`?ownerProps={...}` → `frame.ownerProps` → props after
  store/seat share); runtime artifact — 430,139 bytes; round 102 — **C4.1**:
  chat/turn model of the Leptos shell (turn ordinal in `data-turn` and owner share),
  real owner shares (`sidebar.session.action`, `message.action` for user,
  `composer.actions`), and chain election in the bridge (`select(ownerProps)` →
  empty DOM + `chain-unselected` on `false`), runtime artifact unchanged.
  What is still missing: full design system `@deepseek-ai/dsh-client-ui-*`
  (C2.1 closed atoms and icons, C2.2 — full Tooltip, C2.3 — Menu core,
  C2.4 — submenu page layout/hover grace/MenuGroup, C2.5 — reference JsonBlock
  and markdown subset, C2.6 — submenu positioning/`activeList`/focus-transition
  mechanics; upstream markdown stack remains:
  mdast/shiki/KaTeX/footnotes/streaming), SlotMap leftovers
  (`hoc` nesting, renderer semantics; chain election and owner
  shares of three real sites were delivered in C4.1, round 102, but multiple
  `select === true` render multiple frames, owner props with functions are not
  passed (no callback bridge), and full chat view for
  `conversation.chat.node` is absent; store seats are closed in C3.1),
  `registerUpgrade` (WebSocket; `registerFallback` closed in C1.5),
  React shell context/state and composition between plugins, React version
  selection, and a real `@dshr/cordis-compat` shim. This is a scope/priority
  question for the owner (C-full per ADR-040 remains Proposed); D is not recommended.

Blocked by external condition:

- **Windows sandbox/network** — a real Windows host is needed; the CI step exists
  locally only for compilation.
- **Notarization** — Apple Developer ID, certificate, and app-specific password are needed.

Detailed matrix and blockers: [PARITY.md](../PARITY.en.md), debt registry — [TECH-DEBT.md](../TECH-DEBT.en.md).


## Round 115 — external tracks: GHCR index and release dry-run (16.11.2026)

External tracks are closed as far as possible without credentials;
the remainder is owner actions (tap repository and tag push).

State of the external side, rechecked via the public GitHub API on 16.11.2026:

- there are no tags or releases in `maximusmakarov/deepseek_harness_rust` — workflow
  `Release` has never run on a tag, i.e. the desktop tag jobs have never
  run;
- package `ghcr.io/maximusmakarov/deepseek_harness_rust/dshr` exists: tag
  `0.0.1` (one platform `x86_64_linux`), push and anonymous pull confirmed by
  run `43585903547`; on 16.11.2026 `tags/list` (`{"tags":["0.0.1"]}`) and the index
  manifest are readable without a token, i.e. the package is public;
- all six GHCR macOS verification attempts on 14.11.2026 (`ghcr-mac-verify`)
  failed, so "push the macOS bottle" in Actions is unconfirmed;
- there is no tap repository `homebrew-dshr` (404) — the only real blocker
  for `brew install`;
- `gh`, `GITHUB_TOKEN`, and an SSH key are absent from the local environment
  (`git@github.com` → `Permission denied (publickey)`), so neither the tag nor the tap
  can be created from here.

Fixed in the release path:

- `scripts/publish-bottle-ghcr.py`: the version index is built from all bottles
  in one push. The previous loop in `release.yml` pushed bottles one by one, and each push
  overwrote tag `<version>` with a single-platform index — in a real
  release 3 of 4 platforms would have remained uninstallable;
- `release.yml`, `desktop-linux`: only `dist/*.tar.gz*` were uploaded, so the
  promised `dshr_<version>_amd64.deb` ended up neither in the release nor in `SHA256SUMS`;
  now `dist/*.deb*` is uploaded too;
- `publish` no longer silently depends on GHCR: the job waits for `bottles-ghcr` but
  publishes binary artifacts even if it fails, and the GHCR formula is rendered only on
  a successful push (`needs.bottles-ghcr.result == 'success'`);
- `Release` got `workflow_dispatch` with a `version` input: build/desktop/bottle
  jobs run, `bottles-ghcr` and `publish` are skipped —
  the desktop track is verified without a tag and without a release;
- `scripts/release-version.sh` — single version normalization (`v0.1.0` → `0.1.0`,
  garbage is rejected);
- `scripts/sync-homebrew-tap.sh` + `packaging/homebrew-tap/README.md` — installing the
  GHCR formula into the tap (`root_url`, bottle `sha256`, `ruby -c`, commit
  `dshr <version>`, `--push`, `--dry-run`) and the one-time setup procedure;
- the formula is brought in line with `brew audit --strict` requirements (Homebrew 7.0.13,
  checked against a local tap): the `bottle do` block is sorted
  (ARM macOS → Intel macOS → ARM Linux → Intel Linux), digests are aligned to
  the longest tag, an extra blank line is removed, the `version` line is removed
  (brew scans it from the URL) — the version in `sync-homebrew-tap.sh` is read from the
  release URL. It was also confirmed that brew derives the
  `CurlGitHubPackagesDownloadStrategy` strategy and the path `…/<formula>/manifests/<version>`
  from `root_url "https://ghcr.io/v2/<owner>/<repo>"`,
  matching the publisher.

Tests: `scripts/test-publish-bottle-ghcr.py` checks two platforms in one
index (CI), `scripts/test-sync-homebrew-tap.sh` — tap synchronization and
`release-version.sh` (CI and `scripts/check.sh`).

## Round 116 — external tracks closed: v0.1.0 release and GHCR tap (16.11.2026)

Both tracks that were listed as "blocked by external condition" are verified on
real artifacts.

- `main` (`b17091e..458220d`, 12 commits) and tag `v0.1.0` pushed; workflow
  `Release` (run `43832256936`, 19m59s) passed in full — 5 archives, macOS
  `.app`+DMG, Linux tar+deb, Windows zip, 4 bottles, GHCR push, and `publish`.
- Release `v0.1.0` contains 17 assets, including `dshr_0.1.0_amd64.deb`
  (lost before the round 115 fix), `dshr-ghcr.rb`, `dshr.rb`, `SHA256SUMS`.
- Index `ghcr.io/maximusmakarov/deepseek_harness_rust/dshr:0.1.0` contains all
  four platforms (`arm64_sequoia`, `sonoma`, `aarch64_linux`, `x86_64_linux`) —
  the aggregating push is verified on a real release, not just a mock registry.
- Tap `maximusmakarov/homebrew-dshr` created; formula installed by
  `scripts/sync-homebrew-tap.sh --push` (commit `dshr 0.1.0`), `brew tap
  maximusmakarov/dshr` sees the formula, `brew audit --strict` — 0 warnings.
- `brew fetch maximusmakarov/dshr/dshr` downloaded the index manifest and the
  `arm64_sequoia` bottle from GHCR anonymously, sha256 matched the formula and the release asset;
  `brew install maximusmakarov/dshr/dshr` poured the bottle
  (`poured_from_bottle: true`), `brew test dshr` and `dshr --version` pass —
  installation from GHCR is verified end-to-end.
- Found a Homebrew 7 limitation: a third-party tap requires explicit trust —
  `brew trust maximusmakarov/dshr`, otherwise `Refusing to load formula … from
  untrusted tap`. Recorded in [RELEASE](../RELEASE.en.md#tap) and
  [INSTALL](../INSTALL.en.md#homebrew).

Only the Windows host (sandbox/network) and notarization
(Apple Developer ID) remain blocked. A full `brew install` — one owner command.

## Round 117 — runtime pack for Cordis: `dshr runtime` (16.11.2026)

The last M5b item that does not require an owner decision is closed: the sidecar no longer
depends on system Node.

- `crates/cordis/src/runtime.rs`: registry of packs `<home>/runtimes/<engine>/<version>/`
  with `receipt.json` and the active version in `<engine>/current`. Installation
  is fail-closed: mandatory sha256, optional Ed25519 signature over archive bytes,
  `.tar.gz` extraction rejects absolute paths, `..`, symlinks escaping
  pack boundaries, and special files, limits the unpacked volume
  to 2 GiB, installed via staging + rename (a failed installation leaves no
  half-pack).
- `dshr runtime install|list|use|remove`: `--from` — local `.tar.gz`
  (offline) or `https://` (cache in `<home>/cache/runtime`), `--sha256`
  mandatory, `--signature`/`--public-key` optional, `list --json` for
  scripts.
- sidecar: `DSHR_NODE` → active `node` pack → `node` from PATH; when nothing is available,
  the warning contains a hint with the install command.
- verified live: real `node-v22.11.0-darwin-arm64.tar.gz` (47.8 MB,
  sha256 from `SHASUMS256.txt`) installed over https, `node --version` → v22.11.0,
  `npm --version` → 10.9.0 (pack symlinks are extracted and resolved); with the active
  pack and `PATH` without Node the demo plugin (`cordis__demo__ping`) loads, and after
  removing `current` the sidecar fails with `No such file or directory` — the binary
  really comes from the pack.
- tests: +9 unit (install/activate, sha256, signature, `--force`, rollback on
  failed replacement, remove with fallback, rejection of unsafe paths and symlinks,
  `node_program`) and +2 CLI (round-trip install/list/remove, rejection on bad
  sha256).

M5b remaining: full `@dshr/cordis-compat@1` shim, own npm resolver/CAS,
"tools/hooks" matrix report; C-full — owner decision ([ADR-040](../adr/040-react-client-half.en.md)).

## Round 118 — npm resolver and CAS instead of npm (16.11.2026)

The second M5b item is closed: installing Cordis plugins no longer requires the `npm`
binary.

- New crate `dshr-npm`: registry v2 client (abbreviated packument, cache in
  `<home>/npm/registry`, `DSHR_NPM_REGISTRY` for mirrors), spec parsing
  (`name`, `name@range`, `@scope/name@range`, dist-tags) and npm range
  syntax — spaces (`>= 2.1.2 < 3.0.0` become
  `>=2.1.2, <3.0.0`), hyphen ranges (`1.2.3 - 2.0.0`), and `||`.
- Graph resolving: transitive `dependencies`, reuse of a compatible
  version at the top and nesting of a conflicting one under the dependent;
  `optionalDependencies` best-effort, `devDependencies` ignored, `peerDependencies` — not
  (recorded in TECH-DEBT).
- Store: SRI verification of `dist.integrity` (sha512, fallback sha1), extraction once
  into `<home>/npm/cas/<digest>/`, tarball cache; extraction rejects
  absolute paths, `..`, links outside the package, and special files (cap 512 MiB).
- Materialization via hard links, not symlinks: Node resolves a symlink to the
  real path, so a symlink into the store broke dependency imports from inside
  the package (the error was reproduced on real `dsh-remote`; fixed as in pnpm —
  real directories plus hardlinks to files).
- `dshr plugin npm add|update` moved to the resolver: `add` writes
  `package.json`, installs the tree and lock, `update` re-resolves from
  `package.json`; `file:`/`git+` specs still go through the npm binary.
- Lock `dshr-npm-lock.json`: `lockfileVersion`, `roots`, exact versions,
  integrity, and paths; package lifecycle scripts are not executed at all.

Verified on the live registry: `lodash` → 4.18.1 (loads through Node and reports
its version), `@kt11/dsh-deepseek-balance@0.2.1`, `dsh-mnemon@0.5.46` — 26
packages, of which scoped dependencies resolve from inside the package, `dsh-remote@1.2.0`
— 12 packages; `npm update dsh-mnemon` re-resolved the same 26 packages.

Found compatibility boundary: `dsh-remote` imports the host package
`@deepseek-ai/dsh-tools`, which is absent from the registry tree — the sidecar fails with
`Cannot find package '@deepseek-ai/dsh-tools'`. This is a leftover of the
`@dshr/cordis-compat@1` shim, not the resolver; recorded in TECH-DEBT.

Tests: +12 unit (spec parsing, npm ranges, slot order, integrity,
link-safety) and +5 integration on a local registry stub (transitive
dependencies, version conflict, CAS deduplication, rejection on bad integrity,
offline reinstall from cache) plus a CLI test proving the resolver does not
call `npm`.

## Round 119 — first half of the `@dshr/cordis-compat` shim: a real plugin works (16.11.2026)

For the first time, a published DSH plugin with host imports loads and **executes**
its tools through the sidecar.

- **peerDependencies**: `dshr-npm` installs those too (npm ≥ 7 does), while
  peers are host singletons: installed at the top level, a conflicting copy is
  skipped with a warning, an unavailable peer does not fail the installation (plugins
  pin peers to unpublished host versions). Against peer cycles — graph limits
  (1500 packages, depth 64) with a typed error: before the limits, `dsh-mnemon`
  hung forever.
- **`ctx` surface**: `effect`, `on`/`emit`, `provide`, `tools.register`/
  `tools.list`, `systemPrompt.section`, `sandbox.confine`, `config`; `apply`
  receives config resolved from a **named** `export const Config`
  (schema defaults) — previously the second argument was `undefined` and
  plugins crashed on `config.host`.
- **Tool shape**: `addTool` accepts the host `defineTool` shape
  (`parameters`/`execute`) on par with the dshr shape (`inputSchema`/`handler`).
- **Exact versions**: `Requirement::parse("0.0.1-rc.1")` is no longer read as a
  semver caret range — npm semantics: a bare version is exact (otherwise
  `rc.5` was installed instead of the requested `rc.1`).

Verified:

- `dsh-remote@1.2.0`: 59 packages (12 own + peers and their transitive deps), sidecar
  starts on node from the runtime pack (PATH without Node), registers **21**
  tools `cordis__dsh-remote__rw_*`; the MCP call `rw_info` returned the plugin's real
  response: "Remote host: <user>@<host>:22 … No host + workspace configured
  — call rw_connect with a host to get started.";
- `dsh-mnemon@0.5.46`: installs (54 packages, one peer conflict skipped with a
  warning), but fails on the missing `subagents` service and on
  `configForms.get(...).writable` — recorded as a shim boundary in TECH-DEBT;
- regression test `exposes_the_reference_plugin_surface` checks
  `effect`/`on`/`provide`/`tools.register`/`systemPrompt.section`/`sandbox.confine`
  and resolution of a named `Config` without network;
- a peer-dependency test added to `dshr-npm` (required installs, unavailable
  optional is skipped).

## Round 120 — `subagents` service in the sidecar (16.11.2026)

- The `ctx` gained a `subagents` service: `list()`, `getProvider(name)`,
  `registerProvider(provider)` (returns a disposer and emits
  `subagent/provider-added|removed` via `ctx.emit`); available both as
  `ctx.subagents` and as `ctx.get('subagents')`. This is a registry, not a runtime:
  the agent tree lives in the host process, so `start`/`startActivation`
  are intentionally absent — plugins check their `typeof` and degrade.
- Config forms are created lazily and never return `undefined`: real
  plugins read `.writable` from the snapshot without a null check. The dead
  fallback placeholder added on the first impression of `dsh-mnemon`
  was removed after verification — the failure was not in `configForms` but in the missing
  settings-forms service.
- Check on a live plugin: `dsh-mnemon@0.5.46` passes the `subagents` gate
  (the `subagents.list` error is gone) and hits the next service —
  `agents` (`agents.list`, `agents.get`, `agents.roots`, `agents.isOwnedBy`,
  `agents.getProvider`, …). This is the next shim increment, recorded in TECH-DEBT;
  `dsh-remote@1.2.0` still mounts and provides 21 tools.
- Test `exposes_subagent_registry_and_safe_config_forms`: provider registration,
  `list`/`getProvider`, disposer, and lazy config form.

## Round 121 — `agents`: bridge to the host agent tree (16.11.2026)

- `dshr-core`: `AgentRegistry`/`LiveAgent` — registry of live agents (id, session,
  parent, root, depth, title, model, started_at, monotonic revision) with an
  RAII guard for removal; unit tests for parentage/roots/root_of/revision.
- Server: `AppState` holds the registry, `start_turn` registers the root agent
  for the duration of the turn (title from the session, model — provider name) and removes it via the
  guard; new internal endpoint `GET /v1/internal/agents` (same
  bridge token) serves `{agents, revision}`.
- Sidecar: the `agents` service is hydrated from this endpoint every 2 s,
  normalizes snake_case/camelCase, emits `agent/created`/`agent/disposed` on
  delta, and provides `list`/`roots`/`get`/`isOwnedBy`/`rootOf`/`resolveName`/
  `getProvider`. Only metadata crosses the bridge.
- A `commands` service (slash-command registry: `register`/`list`/`get`/`run`)
  was also added, because `dsh-mnemon` registers a command at startup.

Verified:

- `dsh-mnemon@0.5.46` **mounts** and provides 3 tools
  (`mnemon_view_route`, `mnemon_view_action`, `mnemon_subagent_result`), with no
  warnings; `dsh-remote@1.2.0` still 21 tools. A total of two
  real host plugins in conformance under the sidecar.
- Tests: `AgentRegistry` (2), server endpoint (`/v1/internal/agents` requires a
  token; live agents are visible, after the guard drops the list is empty) — 2, sidecar
  integration test with a local HTTP stub: the plugin sees `count=2`, `roots=[s1]`,
  `rootOf=s1`, `owned=true`, `parentId=s1`.
- Leftover recorded in TECH-DEBT: the settings-forms service (`dsh-mnemon` writes
  a non-fatal "could not persist displayMode") and command output to the UI/agent
  (the registry exists, execution via `commands.run`).

## Round 122 — `settings` service (16.11.2026)

- `ctx.settings` (aliased as `ctx.get('settings')`) implements the contract to the extent
  needed by plugins: `register(ns, schema, {base, applies})` returns a scope with
  `get`/`watch`/`update`/`replace`; the service exposes `describe()`, `get(ns)`,
  `update`, `replace`, `mutate`, `writable`, and `documentPath`.
- Resolution is layered, as in DSH: schema defaults → composite `base` →
  user layer of the document. There is a single document —
  `<home>/cordis/settings.json`, written atomically (`.part` + rename);
  `revision` in the descriptor grows on every commit, `expectedRevision`
  rejects a stale write, `watch` receives `(next, prev)`.
- `configure()` added as a compatible no-op: plugins built against a newer
  settings-form API call it at startup and get a disposer instead of
  crashing.

Verified: `dsh-mnemon@0.5.46` mounts **without a single warning**
(3 tools), `dsh-remote@1.2.0` — still 21. Regression test
`settings_service_resolves_and_persists` checks defaults+base, `watch`,
`update`, descriptors, and writing to `settings.json`.

## Round 123 — plugin commands: from registry to tools and HTTP (16.11.2026)

- Sidecar: `commands.register(...)` now also registers the MCP tool
  `__dshr_command__<name>` (schema `{args, agent}`), which executes the command
  handler; the disposer removes both the command and the tool.
- Host: `dshr-cordis` passes these tools into the agent registry under the name
  `cmd__<plugin>__<name>` (other `__dshr_*` remain hidden) and
  injects a session descriptor `{id, sessionId}` from `ToolCtx` into the call —
  the sidecar has no access to host context.
- HTTP: `GET /v1/commands` returns the command list (name, description, schema),
  `POST /v1/commands/{name}` with `{args, session_id?}` executes the command and
  returns `{output, is_error, files}`; names not from `cmd__*` — 400.

Verified: `dsh-mnemon` publishes the `mnemon` command as `cmd__dsh-mnemon__mnemon`
(in the prompt alongside 3 tools); regression tests —
`plugin_commands_become_tools` (sidecar→tool, session injection) and
`plugin_commands_are_listed_and_run_over_http` (list + run via axum).

Leftover: slash input in the TUI (commands are currently available to the agent and HTTP, but not as
`/command` in the interactive terminal) — recorded in TECH-DEBT.

## Round 124 — conformance matrix and three bugs found (16.11.2026)

- `scripts/conformance.py`: reproducible run over the 11 plugins in the set — clean
  home, `plugin npm add`, `prompt`, collection of tools/commands/warnings;
  result — [CONFORMANCE.md](../CONFORMANCE.en.md).
- Matrix summary: **four plugins with a host half work end-to-end** —
  `dsh-remote` (21 tools, 3 commands), `dsh-mnemon` (3 tools,
  1 command), `dsh-plugin-debugging` (8 tools), `dsh-plugin-notify`
  (2 tools, 1 command). Four — client halves without host tools
  (`dsh-genui`, `dsh-plugin-codegraph-panel`, `dsh-plugin-studio`,
  `@ruoyang/...balance`). `@kt11/...balance` serves HTTP routes (C1).
  `dsh-session-superagent` requires Node ≥ 22.15 (`zstdDecompressSync` from
  `node:zlib`) — mounts with Node 26. `dsh-plugin-market` fails to install because of
  upstream (`workspace:^`/`link:` specs in the published package).

Found and fixed along the way:

- **stdout broke MCP**: `dsh-plugin-notify` prints `[notify] …` via
  `console.log`, and the JSON-RPC channel fell apart ("invalid JSON: expected ident").
  Bootstrap now wraps `process.stdout.write` (only JSON goes through stdout) and routes
  `console.log/info/debug/warn` to stderr.
- **Duplicate tar entries**: installation failed with `File exists` on a package
  whose archive repeats a path. Now a duplicate is overwritten (both in the
  npm store and in the runtime pack), and an under-downloaded CAS directory without `package.json`
  self-heals on the next installation.
- **Node hint**: if a plugin fails on a missing export
  (`does not provide an export named`), the sidecar warning directly says
  that a newer Node is needed instead of a bare stack trace.

## Round 125 — slash commands in the TUI and nightly matrix (16.11.2026)

- The TUI understands `/` input: `/help` prints built-ins (`/help`, `/quit`) and all
  plugin commands (`cmd__*`), `/quit` exits, `/<name> args` finds the
  `cmd__<plugin>__<name>` tool and executes it in the context of the current session
  (cwd = session workspace, `session_id`, output limit), the result is printed to the
  transcript. An unknown command answers with a hint rather than silence.
- Plugin commands are now available on all three surfaces: agent
  (`cmd__*` tools, round 123), HTTP (`/v1/commands`, round 123), and TUI
  (`/name`, this round).
- `.github/workflows/conformance.yml`: nightly matrix run on ubuntu with
  `DSHR_NODE=node` and upload of `conformance.json`/Markdown as an artifact;
  `scripts/conformance.py` got `--markdown` and now writes the table.
- Tests: unit for parsing `/name args` and matching `cmd__*` names; expectrl
  scenario `tui_lists_commands_for_a_slash_input` checks `/help` in a real
  terminal.

## Round 126 — services matrix and honest stubs (16.11.2026)

- Inventory: across all 11 plugins in the set, which services they
  request (`ctx.get(...)`/`ctx.<name>`) was collected — `sessions`, `loader`,
  `agentPresets`, `attachments`, `sessionPersistence`, `credentials`,
  `approval`, `profileContext`, `llm`, `agents`, `jobs`, `sessionQuery`,
  `pluginPackages`, `agentDefaultModel`, `workspaceRegistry`, and others.
- Honest implementations/stubs added: `loader` (`loaded: true`, `await()`
  — no-op), `profileContext`, `workspaceRegistry` (one workspace — session cwd),
  `agentPresets`/`pluginPackages`/`jobs`/`sessionPersistence`/`sessionQuery`
  (empty results), `credentials` (empty: the keyring lives in the host),
  `approval` (fail-closed `deny`), `agentDefaultModel` (`null`). This removes
  `TypeError` crashes in plugins that read service properties immediately.
- The "service → status → what it provides" matrix is recorded in
  [PLUGINS.md §Services matrix](../PLUGINS.en.md#services-matrix); missing
  services (`llm`, `conversation`, `attachments`, `inputTriggers`, `spillStore`,
  `sandboxPolicy`, `directoryPicker`, `configEditor`, `connection`) are listed
  explicitly so as not to create an illusion of support.
- No regression: `dsh-remote` — 21 tools, `dsh-mnemon` — 3,
  `dsh-plugin-debugging` — 8, `dsh-plugin-notify` — 2; no warnings.
- Test `compatibility_services_answer_honestly` checks the shapes of all stubs.

## Round 127 — desktop: attach mode by default (16.11.2026)

- `dshr-desktop` is no longer a supervisor of its server: by default
  it **connects** to an already running `dshr serve`. Settings —
  `<home>/desktop-server.json` (`{"mode":"attach","url":…,"token":…}`),
  overridden by `DSHR_DESKTOP_SERVER_URL`/`DSHR_DESKTOP_TOKEN`; with an empty
  URL a native dialog opens, later — the tray **Server setup… (attach)**.
- In attach mode the app does not start a server, does not configure a provider, does not
  write `desktop-last-good`, and does not stop the server on exit; the check is
  `GET {url}/v1/health` (recovery window with an error if unreachable). The window
  opens at `{url}/?token=…`, "Open in browser" — the same.
- Local mode (supervising a loopback server) is kept for dev/CI:
  `"mode":"local"`, `DSHR_DESKTOP_LOCAL=1`, or `--local`; `--check` respects the
  mode.
- Also fixed two flaky test harnesses (found during runs):
  the desktop crate had no `tempfile` in dev-dependencies (the tests did not
  compile at all), and `temp_home()` in `single_instance` could give two
  parallel tests the same name (clock resolution) — a counter was added;
  in npm integration tests macOS hands out nonblocking listener sockets
  as nonblocking, so the stub sometimes read an empty request and replied 404 —
  now the socket is switched to blocking, and routes are set before accept starts.
  Stress: npm 30/30, single_instance 10/10 without failures.

Verified live: `desktop check ok: http://127.0.0.1:4317/?token=…` against
a running server; a GUI launch writes `attach to
http://127.0.0.1:4317` to `desktop.log` and does not spawn a child `dshr serve`; after quitting
the app the server keeps responding 200. Error paths: empty config →
"attach mode: no server URL…", unreachable URL → "server … is not reachable".

## Round 128 — desktop: server settings inside the app (16.11.2026)

- Like in official DSH (`Settings` inside the app): instead of native
  osascript dialogs, a **dshr server** window appeared — URL/token of the attach server
  and a toggle "Attach to a server" / "Run a local server (dev/CI)".
  Saving goes through the Tauri command `save_server_form`: schema
  validation (`http(s)://`), `/v1/health` check for attach, writing
  `desktop-server.json` (0600), and shell restart.
- If the attach URL is not set, the app **opens this window immediately** (instead of
  a blocking native dialog) — first launch without configuration no longer
  depends on osascript and works the same on macOS/Linux/Windows.
- Validation moved into `validated_server_settings` and covered by tests
  (attach requires an http(s) URL, local mode ignores URL/token, token
  is trimmed). Desktop tests: 40 bin + 3 integration.

## Round 129 — desktop: self-contained app and Settings like official (16.11.2026)

- By default the desktop is again **self-contained**, like official DSH: it
  starts the embedded `dshr serve`, waits for `/v1/health`, and opens the UI; a separate
  server is not needed. Attach to an external server remains an option.
- Native osascript provider dialogs removed: a **Settings** window (tray →
  Settings…, opens on its own at first launch) contains sections **Account**
  (provider, model, account token/API key, Base URL) and **Server** (embedded
  server / attach URL+token). Saving — Tauri command `save_settings_form`:
  schema and key validation, `/v1/health` check for attach, writing
  `desktop.env` (0600) and `desktop-server.json` (0600), shell restart.
- Validation moved into pure functions `validated_provider_form` and
  `validated_server_settings` and covered by tests: DeepSeek account/API-key,
  OpenAI-compatible base URL, unknown provider, keeping a previously
  saved secret when the field is empty.
- Verified: first launch without credentials opens Settings (`desktop.log` —
  "provider is not configured … opening settings") and the app
  stays alive; with `desktop.env` (dummy token) `--check` starts the embedded
  server: `desktop check ok: http://127.0.0.1:53127/?token=…`.
- A deliberate difference from official: there is no OAuth sign-in to a DeepSeek account (we have
  no client for the official account service) — the token/key is entered in Settings and
  stored in `desktop.env` with 0600 permissions.

## Round 130 — desktop: real "Sign in with DeepSeek" and Settings sections (16.11.2026)

- Found and verified the public OAuth of the official client
  (`@deepseek-ai/dsh-deepseek-account` 0.2.2-rc.3): `POST
  /auth-api/v0/dsh/auth_init` (PKCE S256, `state`, `redirect_uri`,
  `login_source: desktop`, five `x-client-*` headers) and
  `POST /auth-api/v0/dsh/auth_exchange` (`code`, `code_verifier`,
  `redirect_uri`, `device_id`, `device_model`, `os_version`) →
  `{token, authorized_url}`; profile — `GET /auth-api/v0/users/current` with
  `x-dsh-auth-token`. Live `auth_init` returned 200 and `authorize_url` with a
  loopback redirect.
- Added module `signin.rs` to the desktop: local callback server, PKCE and
  `state`, opening the system browser, callback verification, exchange, saving
  the grant as `DSH_DEEPSEEK_TOKEN` in `desktop.env` (0600), and restart.
  The **Sign in with DeepSeek** button is in Settings.
- Settings got sections of the official app: **Models** (provider,
  model, Base URL), **Web search** (Brave key → `BRAVE_SEARCH_API_KEY`),
  **Plugins** (list of Cordis plugins with toggles via
  `/v1/plugins/installed` and `/v1/plugins/toggle` — the same endpoints as the
  web UI). Models/keys are still written to `desktop.env`, plugins — through
  the server into the profile config.
- Tests: 45 unit (including platform envelope, callback parsing with `state`,
  S256 challenge) + 3 integration. A full browser round-trip was not run:
  a live account login is needed.

## Round 131 — Settings: Models/Web search/Plugins in the web UI (16.11.2026)

- The web UI got a unified **Settings** screen with sections of the official app:
  Account (hint), **Models** (route/model/base URL — `/v1/config/model`),
  **Web search** (Brave key — new `/v1/config/search`, GET shows
  `configured`/mask/source, POST writes the key and **re-registers
  `web_search` in the live server**), **Plugins** (link to the plugins section).
  Opens via deep-link `#settings`, so the desktop can link to it.
- A `search: {api_key, base_url}` section appeared in the config schema (env
  `BRAVE_SEARCH_API_KEY` takes precedence), `AppState::new` registers `web_search` with
  the key from config, and the POST endpoint updates the tool without a restart.
- The desktop Settings window is reduced to **Account + Server** and an
  **Open app settings** button (Tauri command `open_app_settings` opens the
  web UI at `#settings`). Provider/model are no longer passed as
  `--provider/--model` flags: the source is `config.yaml` (web UI Models), the environment
  supplies only credentials.
- Tests: server `search_config` (write/mask/validation), 45+3 desktop,
  workspace tests, and `check.sh quick` green; `trunk build --release` for
  the web UI passes.
- Live OAuth contract check: `auth_exchange` with a deliberately wrong code
  responds `HTTP 200 {biz_code:1, biz_msg:"INVALID_CODE"}` — the request format is
  accepted, only the code after browser confirmation is needed for sign-in.
- Smoke test of the live server: `/` → 200, `GET /v1/config/search` →
  `configured:false`, `POST` with a key → `configured:true`, mask `smok…-123`.

## Round 132 — Settings in the official style: section sidebar (16.11.2026)


- The Settings screen of the web UI has been reworked into a single screen with a
  sidebar (Account / Models / Web search / Plugins) and the body of the active
  section — like in the official app — instead of a long page. Tabs switch
  sections, `#settings` opens the screen immediately, styles were added to
  `crates/web/style.css` (`.settings*`).
- The desktop Settings window leads to this screen via the **Open app settings**
  button; Account/Server stay in the desktop window.
- Web assets (`trunk build --release`) and `dshr-cli` have been rebuilt (dist is
  embedded via `include_bytes!`/`include_str!`); the workspace gate and
  `check.sh quick` are green.

## Round 133 — sign-in cancellation, timeout and Server tab (16.11.2026)

- Sign-in can be cancelled: the Tauri command `cancel_sign_in` sets a flag, the
  callback wait loop ends with `sign-in cancelled`; the timeout is configurable
  via `DSHR_DESKTOP_LOGIN_TIMEOUT_SECS` (5–3600 s, default 600). The test
  `cancellation_ends_the_flow` covers cancellation; the full round-trip works
  as before.
- A **Server** tab has been added to the Settings sidebar of the web UI: origin,
  `/v1/health` status, and the active model/provider from `/v1/config/model`; the
  mode (embedded/attach) is still set in the desktop window, which the tab
  reports. The `#settings` deep-link loads it as well.
- Desktop: 46 + 3 tests green; web assets rebuilt (`trunk build --release`),
  `dshr-cli` rebuilt with the embedded dist.

## Round 134 — Node runtime pack by default (16.11.2026)

- The Cordis sidecar no longer depends on the system `node`: `ensure_node` looks
  for `DSHR_NODE`, then an installed pack, then **downloads the pinned Node
  24.21.0** (macOS/Linux, arm64/x64) from `nodejs.org`, verifies the sha256 from
  the `node_pack_spec` table and activates the pack; on failure it warns and
  falls back to `node` from PATH. Disabled by `DSHR_RUNTIME_AUTO=0`. Windows
  (zip) remains on the system `node`.
- Live check: `dshr plugin npm add @kt11/dsh-deepseek-balance` in a clean home
  + `serve` → the log shows `dshr: installed node 24.21.0 runtime pack at
  /tmp/pack-home/runtimes/node/24.21.0`, the binary responds `v24.21.0`; a
  repeated start reuses the pack.
- Tests: platform table (4 supported, windows/freebsd → None), `download_pack`
  from a local `file://` (install, `current`, removal of the temp file) and
  rejection of a tampered archive.

## Round 135 — shell i18n, About and DevTools (16.11.2026)

- The desktop shell got ru/en: `DSHR_DESKTOP_LANG` takes precedence over the
  system locale (`LC_ALL`/`LANG`/`AppleLocale`), tray items and dialogs are
  translated (`tr_for`, a mapping and fallback test). The number of languages
  is 2, not 8 as in the official shell.
- The tray gained **About dshr** (version, home, profile, platform) and
  **Developer tools** (`open_devtools`, the Tauri `devtools` feature enabled).
- Desktop tests: 47 + 3.

## Round 136 — origin boundary for plugin routes (16.11.2026)

- An attempt to introduce cookie authentication for plugin routes failed on
  reality: plugin frames live in `sandbox="allow-scripts"` without
  `allow-same-origin`, so the browser sends neither cookies nor tokens. The
  cookie approach was rolled back; the boundary is **origin**: `Origin: null`
  (sandboxed frame), loopback origins, and requests without `Origin` are
  allowed, a foreign site gets 403 `cross-origin plugin request`; the
  loopback-only policy is preserved.
- The test `proxies_plugin_host_routes` checks 403 for `https://evil.example`
  and 200 for `null`/`http://127.0.0.1:4317`; the whole `plugins_live` set is
  18/18.
- The boundaries are recorded in [TECH-DEBT](../TECH-DEBT.en.md) and
  [PLUGINS](../PLUGINS.en.md).

## Round 137 — SSE for plugin routes and draft NSIS (16.11.2026)

- Plugin routes now **stream** responses: if the client asks for
  `text/event-stream`, or the plugin response comes with an SSE content type or
  without `content-length`, the proxy serves `Body::from_stream` without
  buffering and without the 15-second timeout; ordinary responses remain
  buffered with an 8 MiB limit. The test
  `streams_server_sent_events_from_plugin_routes` checks that the first
  `data: one` arrives while the plugin holds the connection (the second one
  300 ms later), `plugins_live` total is 19/19.
- Draft Windows installer: `packaging/windows/dshr.nsi` (per-user, ru/en,
  shortcuts, HKCU uninstall, optional PATH, `~/.dshr` untouched) and a manual
  workflow `windows-installer.yml`. `makensis` is not available locally, it has
  not been run on Windows — the job is not part of the release pipeline (see
  RELEASE.md).

## Round 138 — Settings: key and server on one screen (16.11.2026)

- The desktop Settings window is again **a single page**: provider (DeepSeek /
  OpenAI-compatible), model, auth type, API key, base URL and, right there, the
  server (embedded/attach, URL, token) — with a single **Save and restart**
  button. The `validated_provider_settings` validator writes `desktop.env`
  (0600) and restores the `--provider/--model` flags, so the selected route is
  applied immediately; `BRAVE_SEARCH_API_KEY` is preserved when the key is
  edited.
- Web UI: the Account and Server tabs are merged into a single **Connection**
  (origin, health, active model + an explanation that keys/server are set in
  desktop Settings); sidebar: Connection / Models / Web search / Plugins.
- Tests: `provider_form_keeps_the_chosen_key_and_route` (deepseek + openai,
  flags, base URL, rejection of `ftp://` and an unknown provider), `free_port`
  made robust against the ephemeral port race; desktop 46 + 3.

## Round 139 — Settings pixel parity (16.11.2026)

- The desktop Settings window has been rebuilt on **official styles**:
  `design-platform.css` (tokens `--dsw-alias-*`), `base.css`
  (radii/fonts), and `ModelsSection.module.css` (cards, status dots, editor,
  `keyInput`/`keyToggle`) were extracted from app.asar 0.2.2-rc.3 and embedded
  into the page without modifications. The markup follows the official one:
  `section/title/intro/rows/rowCard/rowHead/
  rowIdentity/credentialDot/rowTag/rowActions/editor/field/editorActions`.
- The key is shown as a mask of the saved value (like `ApiKeyInput`), the draft
  field has an eye button, an empty field keeps the previous secret; cards for
  DeepSeek / OpenAI-compatible / Server with status dots; server-only save no
  longer overwrites the route (empty provider = keep).
- Verification: the page was rendered in headless Chrome (two screenshots in
  `docs/screenshots/`), the test
  `settings_ui_assets_are_the_official_design_system` pins the presence of
  placeholders and key selectors/tokens; desktop 47 + 3.

## Round 140 — Models: provider catalog and model lists (16.11.2026)

- The "settings namespaces" foundation for models: `dshr-config::models` —
  the `<home>/models.yaml` document (`version`, `revision`, `providers`),
  atomic 0600 writes, a revision fence (stale revision → `409`), validation of
  route/base URL/variable name/models, a built-in catalog
  `deepseek-account`/`deepseek-official`/`openai`/`openai-compatible`/`routerai`
  (alias `deepseek`), and `resolve` with profile → `model.base_url` → env →
  catalog priority.
- Server: `GET /v1/config/providers` (catalog + rows + active selection, key
  state only as "found/not found"), `PUT /v1/config/providers/{id}` (full
  profile replacement, `expected_revision`), `DELETE …?expected_revision=N`;
  `POST /v1/config/model` now accepts a custom route with a profile and checks
  the model against the non-empty list. Five integration tests.
- `dshr serve` builds the provider from the profile: endpoint, key variable
  name, custom protocol (`anthropic-messages`/`openai-chat`), fallback to the
  previous env keys; a warning if the active model dropped out of the list.
- Web UI: the Models tab — provider rows (key dot, `active`/`defaults`/protocol
  tags), editor (base URL, key variable name, model table with input types,
  add/remove/reset list), route activation, profile deletion with confirmation,
  adding from the catalog, saving with a revision. The official desktop
  `--provider/--model` flags work as before.
- Verification: config 6 new, server 5 new; web-e2e rewritten for Models
  (provider, profile, add, delete, `models.yaml`); browser run 17/18 — the only
  red check (bash tool `timed out`) is unrelated to Models and reproduces in
  this environment with any UI.
- Remaining (next rounds): custom provider in the UI, reasoning levels,
  retry policy, modal dialogs, model discovery, onboarding, section slots,
  keys via the store; see [TECH-DEBT](../TECH-DEBT.en.md).

## Round 141 — Models: custom provider and reasoning levels (17.11.2026)

- **Custom provider** in the web UI: the **Custom model API** mode creates a
  profile with an arbitrary route (`[a-z][a-z0-9-]*`), protocol
  (`openai-chat`/`anthropic-messages`), a required base URL, a key variable
  name, and at least one model; server validation already accepted such routes,
  the UI form is aligned with it. The card editor was moved out of the provider
  row into a separate `models-editor-card`, so the same form serves adoption
  from the catalog, editing, and creation.
- **Reasoning levels** per model: an off/on toggle, level → API value rows
  (7 levels, no duplicates, non-empty values, `false` when off), "Add level";
  `draft_body` validates before writing, `ModelEntry.reasoning_efforts` is
  saved to `models.yaml` and returned by the API. Runtime adapters do not send
  effort yet (no field in `Request`) — that is a separate layer.
- Verification: web 16 tests (+5: custom/reasoning helpers), web-e2e 18/19 (a
  new check "custom provider persisted with protocol, model and reasoning
  levels"; the only FAIL is the previous environment bash `timed out`).
  Server/config were not touched, their suites remain green.
- Remaining: endpoint model discovery and picker, retry policy, modal dialogs,
  onboarding, section slots, key storage.

## Round 142 — Models: retry policy (17.11.2026)

- A new request retry policy in `models.yaml` (per provider):
  `mode: normal|always`, `max_retries`, `retryable_codes`, `backoff`
  (`initial_delay_ms`/`max_delay_ms`/`jitter_ratio`). Defaults match upstream:
  normal, 5 attempts, five transient codes, 500 ms / 10 000 ms / 0.1; `always`
  retries any error until success/cancel. Validation: non-empty unique codes,
  positive delays, `initial <= max`, jitter `0..1`.
- `dshr-llm` got `RetryPlan` (pure types and timings): `RetryCode`
  classification (429 → RATE_LIMIT, 5xx → SERVER, timeout/transport), attempt
  limit, exponential with a ceiling, deterministic jitter, and handling of
  `Retry-After`. `llm-deepseek` and `llm-openai` no longer use the local
  `MAX_ATTEMPTS = 3`: both execute the plan, so `normal/always`, codes, and
  backoff apply to real requests. `serve` builds the plan from the profile.
- API: `retry` in the provider row and in `PUT /v1/config/providers/{id}`;
  server integration tests check the round-trip and rejection of
  `initial > max`. Web UI: a collapsible **Retry policy** block in the card
  (inherit / transient / always, maxRetries, code checkboxes with labels,
  backoff fields), client-side validation, persistence in `models.yaml`.
- Verification: `dshr-llm` 4 new plan tests, `llm-openai` integration test
  "500 → retry → successful stream", config +1, server round-trip; web 17
  tests; web-e2e 18/19 (the custom provider now saves the retry policy too;
  the only FAIL is the previous environment bash timeout).
- Remaining: `/v1/models` discovery and picker, modal dialogs, onboarding,
  section slots, keys, sending reasoning effort.

## Round 143 — Models: model discovery and picker (17.11.2026)

- Server: `POST /v1/config/providers/discover` (`protocol`, `base_url`,
  `api_key_env`) asks the endpoint for its catalog. OpenAI format — `{base}/models`
  with Bearer; Anthropic format — `{base}/v1/models` with `x-api-key` +
  `anthropic-version`, and for a DeepSeek base with the `/anthropic` suffix —
  `{root}/models` as fallback. It parses `data`/`models` (array or id→name map),
  drops duplicates, and caps at 500. The key is read only from the environment
  by variable name; a 15-second timeout, `404` tries the next URL, other errors
  give `502` with diagnostics.
- Web UI: a **Fetch available models** button in the editor card; the response
  opens a picker with a filter, Select all/Deselect all, and **Update list**.
  Merge: checked entries are added, unchecked ones (among those listed by the
  endpoint) are removed, configured rows not listed are kept; an attempt to
  empty a non-empty list is rejected. The helper `merge_discovered` was
  extracted and covered by tests.
- Verification: server `provider_settings` 6 (+discovery against a local
  endpoint, rejection of `ftp://` and an unknown protocol); web 18 (+merge
  test); web-e2e **19/20** — a new check "discovery lists the endpoint models",
  the custom provider gets models via the picker; the only FAIL is the previous
  environment bash timeout.
- Remaining: deletion modal dialogs, onboarding/welcome, section slots, i18n,
  key storage, sending reasoning effort.

## Round 144 — Models: deletion modals and first-run notice (17.11.2026)

- Deleting a provider and a model row goes through a **modal confirmation**
  (`ConfirmAction` → `.models-modal`): the dialog names the provider/model,
  Delete performs the action only after confirmation, Cancel closes; the Delete
  button is disabled during the write. The inline confirmation was removed.
- **First-run notice**: `ModelsDocument.welcome_version` in `models.yaml`
  (durable, without a revision fence), `POST /v1/config/providers/welcome`
  (`version` 1..1000), a field in `GET /v1/config/providers`. The web UI shows a
  modal "Welcome to Models" while the version is less than current; Continue
  writes the version and the notice no longer appears. If no provider has a
  key, the notice adds a hint about `DEEPSEEK_API_KEY`/
  `DSH_DEEPSEEK_TOKEN`/desktop Settings. A full DeepSeek onboarding with key
  entry is not possible without secret storage — the boundary is recorded.
- Verification: server provider_settings 7 (+durable welcome round-trip,
  rejection of version 0); web 18; web-e2e **21/22** (+"first-run notice
  acknowledged durably", +"model deletion names the model" with cancellation;
  provider deletion now goes through the modal). The only FAIL is the previous
  environment bash timeout.
- Remaining: section slots, i18n, key storage, sending reasoning effort.

## Round 145 — Models: child section slots (17.11.2026)

- The Models section declared two extension points from the upstream contract:
  `settings.models.provider-card` (keyed by route, rendered inside each
  provider card) and `settings.models.footer` (after the list and Add). The
  card owner receives `provider`
  (id/displayName/protocol/settingsPath/active/defaultBaseURL), `configured`,
  and `keyConfigured`; context — `{provider}`.
- Regions: the bridge table got `settings.models.card` (provider-card) and
  `settings.models.footer` (footer) instead of the flat `settings.section`/
  `settings.action`, so the tab no longer mixes cards with the general Settings
  panels. The slot catalog harness was updated (31 regions), along with shell
  CSS, the PLUGINS regions table, and the counters in
  PARITY/LIMITATIONS/ROADMAP.
- Verification: `dshr-cordis` 9 (bridge harness with the new regions), web-e2e
  **22/23** (+"models mounts its child slot regions"; the only FAIL is the
  previous environment bash timeout). The web build/binary were rebuilt.
- Remaining: i18n ru/en, DeepSeek onboarding with a key (secret storage is
  needed), sending reasoning effort.

## Round 146 — Models: key storage and a key in onboarding (17.11.2026)

- New `dshr-config::credentials`: `<home>/credentials.json` (0600, atomic,
  `version`/`revision`/`values`), env overrides the document, mask
  `abcd…wxyz`, validation of the reference (`UPPER_SNAKE`, ≤96) and the secret
  (printable ASCII, 1..4096). API: `POST /v1/credentials/describe` (up to 64
  refs, configured/source/masked only), `PUT /v1/credentials/{reference}`
  (write-only, revision fence), `DELETE` with a revision. Values are never
  returned or logged.
- The provider row now returns `credential_masked`/`credential_source`;
  `dshr serve` and discovery read the key via `credentials::resolve` (env →
  file). The profile still stores only the variable name.
- Web: an **API key** field in the editor card (password + Show/Hide, saved
  mask, "Remove saved key"); on Save the profile is written first, then the
  key under the selected/derived `<ROUTE>_API_KEY`; a partial failure shows
  "profile saved, but the key was not stored". The first-run onboarding got a
  DeepSeek key field and saves it as `DEEPSEEK_API_KEY` before acknowledging
  the notice. Deleting a profile removes the stored key only if the profile
  named the derived `<ROUTE>_API_KEY`; custom/inherited references remain.
- Verification: config 25 (+3 credentials, 0600/mask/revision), server 8
  (+write-only round-trip, join into the row, 409), web 19, web-e2e **24/25**
  (+"onboarding stores the key write-only", +"the credentials file is
  private", the key from the openai editor); the only FAIL is the previous
  environment bash timeout.
- Remaining: i18n, sending reasoning effort, keys in `run`/`tui`.

## Round 147 — Models: manual check in the live UI and two fixes (20.11.2026)

- An independent manual check (subagent, headless Chrome + CDP) passed 7/7
  scenarios: welcome/onboarding with a key, provider list, editor and saving,
  custom provider + discovery, deletion modals, absence of JS errors,
  screenshots. The repository was not modified.
- Two defects were found and fixed:
  1. **HIGH:** in the welcome modal the key field shrank to ~18 px and the
     hint overlapped it (grid `140px minmax(0,1fr) auto` in a narrow card).
     Added `.models-welcome .models-field { grid-template-columns: minmax(0,1fr) }`
     + the hint on a separate line; the welcome copy was updated for
     `credentials.json`.
  2. **LOW:** jitter was shown as `0.10000000149011612` — persisted/resolved
     `jitter_ratio` was moved from f32 to f64 (serve casts to f32 for
     `RetryPlan`), API/UI/`models.yaml` now write `0.1`.
- Re-checking the same two scenarios: PASS (input width 422 px, hint without
  overlap; jitter `0.1` in the field, after Save+reopen, in the API and YAML).
- Verification: config 25, server 9, web 19, e2e 24/25 (the previous environment
  bash timeout); clippy/fmt clean.

## Round 148 — Reasoning effort on the wire + `cargo deny` and doc-test gates (22.11.2026)

- The recorded tech debt "adapters do not send reasoning effort" is closed:
  `model.reasoning_effort` in `config.yaml` (empty = key removed, the value must
  be a declared level, otherwise 400) is resolved by `serve` to the provider's
  value from `models.yaml` and lives on the connection config
  (`DeepSeekConfig`/`OpenAiConfig.reasoning_effort`), so
  `dshr_llm::Request`, `crates/agent`, and `title.rs` are untouched —
  [ADR-043](../adr/043-reasoning-effort-wire.en.md).
- DeepSeek: `thinking` + `output_config.effort` (with `off` only
  `thinking: disabled`); OpenAI-compatible: flat `reasoning_effort` for
  `gpt-oss`, nested `reasoning.effort` for other `gpt-*`, nothing for the rest.
  An unsupported level fails before network I/O; when no level is set, the
  reasoning parameter is not sent at all (upstream substitutes `high` — the
  discrepancy is recorded in PARITY).
- Models UI: a selector for the active model's level with a **Provider
  default** item, shown only with ≥ 2 declared levels;
  `GET /v1/config/providers` returns `active.reasoning_effort`, so the selector
  is not reset after saving. `run`/`tui`/`acp` remained env-only (recorded in
  TECH-DEBT).
- Live check (headless Chrome + CDP, 14/14): the level appears/disappears based
  on model metadata, saving writes `config.yaml`, "Provider default" removes the
  key, a `dshr serve` restart applies the value.
- Gates: `scripts/check.sh` caught up with CI — `cargo deny check` was added
  (with a clear message if the binary is not installed: it is not a workspace
  dependency) and `cargo test --workspace --doc`. `cargo deny` itself was red
  before this work: the wasmtime chain 50.0.1 → 50.0.3 (cleared
  `RUSTSEC-2026-0566..0573`, `-0587`), yanked `wasmi` 2.0.0 → 2.0.2,
  unmaintained `chrono` — a justified ignore in `deny.toml`.
- A retrospective of the same round closed four discrepancies. `crates/web` is
  excluded from the workspace, so neither `cargo test --workspace` nor nextest
  saw it, even though `dist` is compiled into the server via
  `include_bytes!`: a `web_check` step was added to `check.sh` (host tests +
  `cargo check --target wasm32-unknown-unknown`, ~0.2 s) and a `web` job in CI.
  `workspace_tests()` picks the same runner as CI (nextest, otherwise a loud
  fallback to `cargo test`) so the suite is not run twice. `rust-version` was
  raised to the real floor of 1.97 (set by `wasmtime-wasi 50.0.3`;
  `crates/desktop` is a separate workspace with its own lockfile, its 1.90 was
  not touched). The dead ignore `RUSTSEC-2024-0370` was removed (the advisory no
  longer matches anything — verified with a green `cargo deny check` without
  it), and the outdated `chrono` got a line in TECH-DEBT. A fresh
  `RUSTSEC-2026-0592` also surfaced there (`url` 2.5.8: stack overflow in
  `Url::origin()` on nested `blob:` URLs) — per policy this is an upgrade, not
  an ignore: `url` 2.5.9 + `form_urlencoded` 1.2.3. A Models API block was
  added to `plugin-smoke.py` (8 checks: `active.reasoning_effort`, the route
  catalog with levels, a level round-trip, rejection of an undeclared level
  before restart, key removal on "Provider default").
- Incident of this round: `scripts/check.sh quick` looked green although
  `cargo fmt --all -- --check` printed diffs — the output went through
  `| tail -40`, and the process status was `tail`'s. The rule ("take the exit
  code from the command itself, `set -o pipefail` + `${PIPESTATUS[0]}`") is
  recorded in `docs/DEVELOPMENT.md`; gates have been run without a pipe since.
- Verification: config 26, llm-deepseek 15, llm-openai 13, provider_settings
  10, web 23, wasm 11, doc tests 0 passed/5 suites, `check.sh quick` green,
  e2e 25/25, plugin-smoke 97/97.

## Round 149 — Windows-only branches: a real `E0308` and a mechanical gate (22.11.2026)

- `test (windows-latest)` was red for at least four runs in a row:
  `error[E0308]` in `crates/npm/src/install.rs`, "expected
  `Result<(), DshrError>`, found `Result<u64, DshrError>`". The bug came from
  `216aedc` (resolving Cordis plugins without npm) and lived for a week: a local
  `cargo clippy --workspace` does not compile it at all, nor do the Linux/macOS
  legs of the matrix. Exactly one of the nine legs was red.
- The cause was the code's shape, not the type: the body of
  `#[cfg(not(unix))] fn create_symlink` was entirely covered by the attribute,
  so the compiler checked it only on Windows. The other nine platform branches
  in the workspace (`crates/cordis/src/runtime.rs`, `crates/npm/src/store.rs`,
  `crates/desktop/*`) turned out to be type-correct — the only error was in
  `install.rs`.
- Fix: the copy was moved into `copy_instead_of_link`, compiled on every host,
  and the `cfg` stayed on a one-line wrapper. Two unit tests run this function
  on the host, so the return type is now visible locally.
- Gate: `scripts/check-platform-branches.py` fails the build if a body under
  `#[cfg(windows)]`/`#[cfg(not(unix))]` is longer than 6 lines. It runs as the
  first step in `check.sh` and in every CI leg, because a Windows runner is not
  needed for this; the rule is recorded in `docs/DEVELOPMENT.md`.
- Incidentally: `nextest.log is missing` in the same logs was a consequence of
  the `clippy` step failing before `nextest`, not a separate bug.
- Verification: `dshr-npm` 15+6 tests (including two new ones), clippy/fmt
  clean, `check-platform-branches` — 10 platform branches, all bodies ≤ 6 lines.

## Round 150 — green Windows leg: pack fixtures, symlink copy, `file://` (22.11.2026)

- The Windows leg was red for a week, but `nextest` annotations showed at most
  two of seven failures: `grep ... | head -30` in the annotations step truncated
  the list. There was one root cause — `create_symlink` under
  `#[cfg(not(unix))]` returned `Err`, and the pack fixture with `bin/npm` broke
  every test that unpacked it.
- The fixtures were split: the regular one (`bin/node` + `lib/npm-cli.js`) is
  built by `pack_archive`, the symlinked one — `pack_archive_symlinked` under
  `#[cfg(unix)]`. The helper is gated by the same `cfg` as its only caller:
  otherwise Windows clippy with `-D warnings` fails on `dead_code`.
- The semantics of the non-unix symlink were aligned with `crates/npm`: copying
  the contents (`copy_instead_of_link`, compiled on every host) instead of an
  error. The body under `cfg` is a one-line delegate, as
  `MAX_BLOCK_LINES = 6` requires.
- Test `file://` URLs were built via `Path::display`, and on Windows that is
  backslashes, unparseable by curl. `local_url` was introduced: `file:///C:/...`
  for the drive, `file:///...` for the rest. Production code does not build
  `file://`.
- Next, the Windows leg surfaced a second error — `report.path_of` and paths in
  `package-lock.json` were built from a native `Path`, i.e. with `\` on Windows.
  Both texts are cross-platform, so the path is now built from the
  forward-slash representation (`posix`). Reproduced by simulation: backslashes
  in `posix` yield exactly the same two failures as in CI.
- `web e2e` failed on a race: `delete` writes the status text before
  `busy.set(false)`, the check clicked a still-disabled button and lost the
  click. The wait was moved from the status text to the enabled button.
- Verification: run `45020562286` on `e07c38c` — all 9 jobs green, including
  `test (windows-latest)`; `dshr-npm` 6 integration + unit tests, `web-e2e`
  25/25.

## Round 151 — i18n of the Models section: ru/en via `ui.language` (22.11.2026)

- The Models section was the only screen where strings were written as literals
  in the markup. 103 labels were moved into `dshr-i18n` as the `ModelsLabels`
  struct following the `ExportLabels` pattern: one `&'static str` field per
  label and `match self` by language, so a missing string in one language does
  not compile, and the test `models_labels_are_complete_in_both_languages`
  additionally checks that the English arm contains no Cyrillic. Another 27
  messages with substitutions remained as methods returning `String` —
  `&'static str` cannot hold `format!`.
- The language is taken from `ui.language`: `Lang::parse` was already used in
  `crates/cli/src/tui_cmd.rs`, reused here. The default in `UiConfig` is `ru`,
  so the section is Russian by default.
- The language channel is `GET /v1/health`. The `crates/web` bundle is built
  into static assets and embedded in the server via `include_bytes!`, it cannot
  read the config, and there is no server-side template engine in the markup.
  So `health` returns `{status, version, language}`, the UI starts with `Ru` and
  switches when the response arrives; the field is `#[serde(default)]` so an old
  server without `language` does not break the UI.
- `RwSignal<Lang>` is passed into `ModelsSettings` as a prop, labels are built
  once via `Signal::derive(move || lang.get().models_labels())`. Inside closures
  that already captured `busy`/`editing`, imperative handlers read the language
  via `get_untracked()`, otherwise `Lang` would have to be cloned into every
  branch.
- Text is not translated where it is not really text: keys and protocol values
  (`deepseek-account`, `openai-chat-completions`), key variable names, error
  codes, and CSS/ARIA strings stay as they are. The active route title keeps
  `{} · {} — {}` with untranslated provider and model.
- `scripts/web-e2e.py` pins `ui.language: en` in the harness config (otherwise
  the English selectors would stop matching) and got a separate check for a
  Russian home: the section must contain Cyrillic and preserve
  `deepseek-account`. The check first read `innerText` before providers arrived
  and failed on the placeholder — it now waits for the catalog row.
- Incidentally: `busy.set(false)` was moved before writing the status in four
  handlers (`save`, `remove_saved_key`, `delete`, make-active). The race was
  closed in the harness in round 150, but the root was in the source: the
  status text appeared before the button became clickable again.
- `GET /v1/health` got its own test: `health_reports_the_configured_language`
  checks that the `language` field reaches the public handshake — previously
  the response shape was verified only manually.
- Verification: `dshr-i18n` 8, `web` 23 (all on `Lang::En`), wasm-check clean,
  `dshr-server --test http` 27, `web-e2e` 27/27, `plugin-smoke` 97/97,
  `check.sh` green. The `crates/web/dist` artifacts were rebuilt with
  `trunk build --release` (wasm 1.87 MB); a dev build produces 43 MB and is not
  fit for a commit.

## Round 155 — the reasoning toggle uses the catalog levels (23.11.2026)

- A bug that round 153 recorded as a boundary is closed: turning on the
  reasoning toggle in the model editor wrote `reasoning_default`
  (`off`/`low`/`medium`/`high`) regardless of the model. For `deepseek-flash`
  this offered `medium`, which the endpoint rejects
  (`UNSUPPORTED_REASONING_EFFORT`), and silently dropped `max`, which it
  accepts. The catalog check applied only to an untouched profile.
- `reasoning_seed` takes the list of levels from the already loaded snapshot
  (`snapshot.catalog` → `models[].reasoning_levels`) and turns it into the same
  declaration as the server: declared levels get a value, the rest —
  `null`. For a model outside the catalog the previous generic default remains:
  its vocabulary is unknown, and inventing restrictions is worse than showing
  four standard levels.
- Incidentally, this makes the toggle consistent with the active model's list:
  the selector is also built from declared levels, so turning it on no longer
  creates a declaration from which no working level can be chosen.
- The test `turning_reasoning_on_follows_the_catalog` checks three cases: a
  DeepSeek catalog model (`off`/`low`/`high`/`max`, `medium` and `minimal` are
  `null`), an unknown model, and a snapshot that has not arrived yet (generic
  default). `dshr-web` 25 tests.
- A new gate step immediately found a flake in `dshr-desktop`:
  `second_instance_cannot_own_the_same_home` occasionally failed on the third
  check (the lock after `drop` was not released yet). The check was moved to
  `acquire_within(.., 1s)`: the kernel releases the lock of a closed descriptor
  asynchronously, and a single `acquire` raced with that. 10 consecutive runs
  are green.

## Round 154 — `chrono` → `jiff`: a full removal from the tree (23.11.2026)

- The tech-debt item was closed not cosmetically but in substance:
  `cargo tree -i chrono` prints nothing (the entry in `Cargo.lock` remains as an
  *optional* dependency of `croner`; `cargo deny` resolves features, so it is
  not scanned and enabling it will fail again). Before the change, `chrono`
  reached the tree in three ways — its own calls (`dshr-schedule`, `dshr-cli`,
  `dshr-cordis`, `dshr-server`, `dshr-desktop`), the mandatory dependency
  `cron 0.17`, and `rusqlite` with the `bundled-full` feature.
- `jiff` was chosen over `time`: `time` remains only in `dshr-session`
  (`now_rfc3339`), and `croner` supports only the `chrono`/`jiff` backends.
  `jiff 1.0` was already transitively in the tree via `rusqlite`, so no new
  families appeared.
- `cron 0.17` was replaced by `croner 5` (`default-features = false`, features
  `std`+`jiff`). The syntax is compatible: existing six-field expressions
  (`0 */5 * * * *`) keep parsing, and `find_next_occurrence` returns
  `ZonedDateTime`, so the UTC instant is converted to the zone and back to a
  `jiff::Timestamp`. The test `adds_and_persists` still expects
  `2026-01-01T00:05:00Z` — the behavior is the same.
- `rusqlite` moved from `bundled-full` to `bundled`. FTS5 remains available
  (`CREATE VIRTUAL TABLE ... USING fts5` works), verified by the integration
  test `sessions_reindex_and_fts_search`; with the feature, `chrono`,
  `jiff 0.2`, and `time` left the `rusqlite` subtree.
- `format_time` rounds to the second before printing (`Timestamp::round`) so
  `next_run` in `schedules.yaml` stays in the same format with whole seconds as
  before.
- Local offset in the Tauri entry: `jiff::Zoned::now().offset().seconds()`.
- `deny.toml`: the `RUSTSEC-2026-0543` ignore was removed, `cargo deny check` →
  `advisories ok, bans ok, licenses ok, sources ok`.
- Caught my own slip: `crates/desktop` is a **separate** crate with its own
  lockfile and `target/`, not a workspace member, so neither
  `cargo test --workspace`, nor `cargo clippy --workspace`, nor
  `cargo fmt --all` sees it. The `chrono` → `jiff` change there compiled only in
  the `desktop check` CI step (macOS), where it first failed on
  `jiff.workspace = true` (inheritance is unavailable outside the workspace),
  then on the type name (`jiff::ZonedDateTime`, not `Zoned`). A `desktop_check`
  step was added to `scripts/check.sh`: on macOS it runs
  `cargo test --manifest-path crates/desktop/Cargo.toml` and `rustfmt --check`,
  on other platforms it is skipped loudly (the Linux build needs webkit2gtk).

## Round 153 — per-model `thinkingLevelMap` and the effort remap table (23.11.2026)

- Difference (a) from [ADR-043](../adr/043-reasoning-effort-wire.en.md) is closed:
  `reasoning_efforts` in `models.yaml` is now read as upstream's
  `thinkingLevelMap`. The standard levels `off`…`high` are supported by default
  and get their value from the remap table (`off`→`off`, `minimal`→`low`,
  `low`→`low`, `medium`→`medium`, `high`→`high`) — this is verbatim the default
  branch of `mapThinkingLevelToEffort` from pi-ai. `xhigh`/`max` are opt-in:
  without an explicit entry the level is not offered and not sent. A `null`
  value declares the level unsupported.
- Semantics in types: `ReasoningEfforts::Levels` became
  `BTreeMap<String, Option<String>>`. `levels()` returns supported levels (not
  "all keys of the map"), `wire_value()` distinguishes "level not declared"
  from "declared as null", and `reasoning_effort_value()` gives different
  messages for these two cases so `POST /v1/config/model` and `dshr serve` do
  not collapse into one error.
- The catalog writes `null` for levels outside its list (`catalog_efforts`):
  otherwise the new defaults would widen the choice of DeepSeek models to
  `medium`, which the endpoint rejects (`UNSUPPORTED_REASONING_EFFORT`). The
  list `off`/`low`/`high`/`max` did not change — pinned by the catalog test.
- The web level editor does not draw `null` rows, so saving builds the map via
  `reasoning_object_with`, which carries unsupported levels over from the
  source value: otherwise editing any row would silently turn them back on.
  Draft validation (`draft_body`) accepts `null` as a declaration, not as an
  empty value.
- Tests: `dshr-config` 28 (new — `null` in a declaration, a `null` round-trip,
  opt-in `xhigh`, remap `minimal`→`low`), `dshr-web` 24 (carrying `null`
  through saving + accepting it via POST), `provider_settings` 10
  (`minimal: null` rejected, `xhigh` without an entry rejected), workspace 483
  passed.
- The `crates/web/dist` artifacts were rebuilt with `trunk build --release`
  (wasm 1 867 017 B), `index.html` updated together with SRI.
- The remaining boundary: the reasoning toggle in the editor still enables the
  `reasoning_default` map (`off`/`low`/`medium`/`high`) without regard to the
  catalog, so for a DeepSeek model turning the toggle on manually again offers
  `medium`, which the adapter rejects. This predates the round (the catalog
  check applies only to `Provider default`, i.e. an untouched profile); the fix
  requires asking the server for the catalog level list at toggle time — a
  separate increment. **Closed in round 155.**

## Round 152 — one provider resolver for all commands (23.11.2026)

- `<home>/credentials.json` and `<home>/models.yaml` were read only by `serve`:
  `run`/`tui`/`acp`/`schedule` went through the adapters' `from_env` and saw
  only environment variables. A key saved in Models and a provider profile
  applied only to the server.
- Resolution was moved to `crates/cli/src/provider_router.rs` and became shared:
  the `--provider`/`--model` flag → `config.yaml` → profile in `models.yaml`
  (with the catalog as fallback) → secret from the environment, then
  `<home>/credentials.json`. Five `build_provider` copies collapsed into one
  call, four copies of `llm_error` and three copies of
  `read_secret`/`retry_plan`/`default_key_reference`/`reasoning_effort` were
  removed.
- Two queue items were closed incidentally: the profile's
  `model.reasoning_effort` and retry policy now reach
  `run`/`tui`/`acp`/`schedule`, not just `serve`; an empty `--model` no longer
  goes out as an empty string and falls back to the model from the config.
- The key order changed deliberately: the profile's reference is checked first,
  so when both `DEEPSEEK_API_KEY` and `DSH_DEEPSEEK_TOKEN` are set, the account
  grant wins — exactly as in `serve`. The unknown-route error is now the same
  for all commands and points to Settings -> Models; the text was not checked
  anywhere, so it is not a contract.
- A neighboring defect was found and fixed: `Protocol` serialized as
  `open-ai-chat` (`kebab-case` splits `OpenAiChat`), although `docs/CONFIG.md`,
  the API, and `Protocol::id` use `openai-chat`. A profile written by hand per
  the documentation did not parse. The value was pinned by an attribute, the
  split form is kept as an alias, and the test
  `the_protocol_spelling_matches_the_documented_value` checks both sides.
- Tests: 8 unit tests in `provider_router` (catalog, reference by route,
  unknown route, effort level declared/undeclared/empty, retry plan) plus two
  integration ones — a missing key names its reference, and one saved in
  `<home>/credentials.json` carries the run all the way to a request. The
  second requires a clean environment and a `current_dir` outside the
  repository: `dshr` calls `dotenvy::dotenv()` and otherwise picks up the real
  `.env`.
- Verification: `cargo fmt --all --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `crates/config` 27, `dshr-cli` 45+1+2,
  workspace tests.

## Formalization and test catalog (14.11.2026)

- `formal/` — three TLA+ models (`CordisSupervisor` safety+liveness, `ClientAssets`,
  `ApprovalGate` safety+liveness), 5 TLC configs; `./formal/run_tlc.sh` →
  "all models checked". Abstractions and results: `docs/formal/README.md`.
- `docs/testing/test-cases.md` — a catalog of ~150 cases with IDs, levels,
  invariant links, and statuses; `cargo llvm-cov` baseline: 72.9% lines, 66.9%
  functions.
- Derived tests: atomicity of `register_all` under readers, symlink escape in
  assets, recovery after a sidecar crash, CSP injection via `Host`,
  capability scope/TTL.

## Round 156 — Models: full port, stages 0–1 (07.12.2026)

- Stage 0: the remaining port is recorded as R1–R30 in
  [MODELS-PORT](../MODELS-PORT.en.md#full-port-remaining-work-audit-39163dd); stage
  5 was split into "keys — done" and "live apply + live refresh — stage 6";
  ROADMAP and TECH-DEBT got the same statuses; [ADR-044](../adr/044-live-provider-reload.en.md)
  (Proposed) was added for an RwLock provider, reloader, poller, and SSE.
- Stage 1 (catalog/rows/keys): `ProviderProfile.display_name` (only for a route
  outside the catalog, trim/≤80), row order account → official → catalog →
  custom, `load_lenient` + `validate_provider` + `save_preserving` (a broken
  foreign profile — row diagnostics, a valid write goes through),
  `CatalogModel.input`/`input_default`, `credentials::valid_api_key`
  (`NAME=value`, quotes and spaces rejected), profile deletion in "key →
  profile" order, the account row read-only (`signed_in`, no Edit/Delete, "Use"
  preserved), `display_name` reaches `models.yaml`, discovery carries
  `context_window`/`max_tokens`/`input` from `data[]` and enriched `models`.
- UI: the "key variable" field was replaced by a hint of the effective
  reference with its source (`profile`/`catalog`/`derived`) and the name of the
  missing variable; client-side key validation mirrors the server; a `declared`
  tag; 5 new `ModelsLabels` strings (ru/en).
- Verification: `dshr-config` 33 (+4: display_name, order, lenient, catalog
  input), `provider_settings` 14 (+4: order/display_name, forbidding rename and
  deletion of account, rejection of `NAME=value`, lenient row), `dshr-web` 27
  (+2: `valid_api_key`, display_name in the body), web-e2e **27/27** (the edit
  scenario was moved from the account row to the catalog
  `deepseek-official`, the custom provider checks the derived reference and
  `display_name`), workspace tests green.
- Remaining: stages 2–6 — key UX/staged removal, retry inheritance, models
  (expand/capacity/input/reorder), add-card, shell onboarding, and live apply.

## Round 157 — Models: stage 2, key and retry (07.12.2026)

- Key: a single API key input (the "key variable" field was removed back in
  156), the saved mask is a placeholder, Show/Hide only for a non-empty draft,
  copy/cut on the saved mask are blocked. Backspace/Delete on an empty saved
  field (or clearing the replacement) accumulates `api_key_removal` until Save;
  Cancel keeps the key, Apply deletes the credential before writing the
  profile (a partial failure gives `key removed, profile did not save` and a
  settings retry).
- Retry: `RetryDraft` moved to `Option` fields — an empty field means inherit,
  the placeholder shows 5/500/10000/0.1, the body sends `null` or omits the
  field; the "normal unchanged" policy goes out as `retry: null`. Custom code
  was added (Add/Enter, trim, no duplicate created, the last selected code
  cannot be unchecked), bounds and cross-field rules, the backoff fold opens
  only with stored settings, Save is disabled on an invalid retry.
- Card: "Customized settings" (base URL/reference/key/retry) and "Model
  options" (model list) folds, `role=alert` inside the card, Cancel clears the
  diagnostics.
- The UI logic now creates a retry draft when the editor opens; an all-empty
  draft still serializes to `null`, so inheritance is not materialized.
- Verification: `dshr-web` 27 (the retry test was rewritten for Option
  semantics and inheritance; +a staged-removal scenario in e2e), web-e2e
  **29/29** (+2: "cancel preserves a key staged for removal", "saving a staged
  removal deletes the credential"), `dshr-i18n` 8 (116 `ModelsLabels` strings),
  workspace tests green.
- Remaining: stages 3–6 — models (expand/capacity/input/reorder), add-card,
  shell onboarding, and live apply; the list of env-fallback references (R12).

## Round 158 — Models: stage 3, model list (07.12.2026)

- `ModelDraft` got a stable local `key` (not sent to the server) and
  `Option<InputTypes>`: `None` inherits the catalog input types, editing the
  checkboxes materializes an explicit set, an empty set is rejected. An empty
  `input` is saved as `[]`, so opening and saving a card no longer turns
  inheritance into a text-only override.
- Model row: collapsed shows the id and actions, expand reveals the name,
  capacity fields with placeholders `1M`/`128K`, input types, and reasoning;
  the expand state lives in `expanded_models` by `key` and survives reordering.
- Reorder: a drag handle (HTML5 DnD, `DragEvent`) and ↑/↓ on the handle move
  the row as a whole; `move_model` preserves the order in `models.yaml`.
- Reasoning: rows in escalation order, the `off` value is disabled, changing
  the level carries the value per the upstream rule (a value matching the
  level changes; custom values carry over only between thinking levels, to/from
  `off` — reset).
- Discovery: `DiscoveredModel` carries capacities/input, merge fills only new
  rows; a pending key removal blocks Fetch.
- Duplicate model ids are highlighted inline before Save.
- Verification: `dshr-web` 31 (+4: input inheritance, reorder, reasoning order,
  discovery metadata), `dshr-i18n` 8 (123 strings), web-e2e **29/29** (the
  scenarios expand a row before editing its name/reasoning), workspace tests
  green; `dist` rebuilt.
- Remaining: stages 4–6 — add-card, shell onboarding, and live apply;
  env-fallback references (R12).

## Round 159 — Models: stage 4, add card (07.12.2026)

- Instead of the "select + Add" pair and a separate custom button, there is now
  a single **Add model provider** button and a card with segments
  `Catalog provider` / `Custom model API`, a one-line description under the
  toggle, and a disabled mode with a reason when all catalog providers are
  already added.
- The catalog shows only not-yet-configured entries; the selection survives
  mode switching (the panel is mounted once and stays in the DOM), the toggle
  is blocked during `busy`/discovery; the custom panel opens the create form
  with its own button, after which the card closes.
- e2e: +1 check "add card keeps the catalog draft across modes", the add
  scenarios were moved to the new card (waiting for opening and an enabled Add
  button); web-e2e **30/30**.
- Remaining: stages 5–6 — shell onboarding/slots and live apply; env-fallback
  references (R12).

## Round 160 — Perf: fresh upstream, metadata-only list, group commit (07.12.2026)

- P0: the Models port was postponed; stage 5 is preserved in the
  `models-port-wip` branch, the remainder R26–R30/stages 5–7 is recorded in
  [MODELS-PORT](../MODELS-PORT.en.md). The reference clone `deepseek-harness` was
  updated to `dsh-v0.2.3-alpha.4` (`da0d984`, 05.12.2026):
  `reference/REFERENCE.md`, `reference/deepseek-harness.pin.json`,
  `PARITY`/`README` got a note that the parity matrix stays on `39163dd`, while
  the perf audit is on the new pin. A new [PERF-PLAN](PERF-PLAN.en.md) records
  the upstream audit (handle-based persistence, metadata-only `stat`/`list`,
  bounded write batching, session-corpus/session-open benchmarks) and three
  chosen targets.
- P1: `<session>/summary.json` (v2: created/provider/model/title/turns/events/
  last_seq/journal_len/mtime/header_mtime) is written after `TurnEnd`; `list`
  reads only the sidecar, on staleness/absence — a fallback scan and rewrite.
  `open` heals the sidecar; `set_title` updates it. `publish_session` no longer
  calls `store.list()`, opens a single session in `spawn_blocking`;
  `GET /v1/sessions` — a two-second server cache with point updates after
  create/turn/title. `internal_session_snapshot` — one `spawn_blocking`.
- P2: `grep`/`glob`/`apply_patch` were moved to `tokio::task::spawn_blocking`,
  check `CancellationToken` in a loop, `JoinError` → `ToolError::Failed`;
  cancellation tests for glob/grep/apply_patch were added.
- P3: `SessionStore::append_batch` — one `write_all` + one `sync_data`; the
  agent batches `[TurnStart, UserMessage]`, `[AssistantMessage, ToolResult…]`,
  the final `[AssistantMessage, TurnEnd]`, errors — `[AssistantAttempt,
  TurnEnd]`. ADR-045 records the durability semantics (at most the current step
  is lost, previous turns remain intact).
- Measurements (macOS/APFS, release): `SessionStore::list` warm 1000 sessions —
  **17.7–19.5 ms p95** (was 97–108 ms); `GET /v1/sessions` warm — **0.8–0.9 ms**;
  cold after the update — 370 ms once (sidecar rewrite); `dshr sessions list`
  warm — ~20–30 ms; open 100k — 2.2 ms; append batch of 8 events — 5.98 ms p95;
  turn 4 steps/tools — ~30 ms (was 40–50 ms).
- Verification: `dshr-session-jsonl` 11, `dshr-tools` 38, `dshr-agent` 26,
  all `dshr-server`, `dshr-perf` 8 budgets PASS, workspace tests, clippy,
  web-e2e **30/30**.
- Remaining: measure the effect on a real large store; if necessary — bounded
  list concurrency (like upstream `listConcurrency=3`); the Models port — by a
  separate decision.

## Round 161 — Models: live apply, SSE and R12/R14/R15/R28–R30 (07.12.2026)

- Server: `AppState.provider` became `Arc<RwLock<Arc<dyn LlmProvider>>>` with
  reads via `AppState::provider()`; `start_turn` takes one snapshot, so a
  started turn finishes with the old adapter. `dshr_server::Reloader` — a
  closure from the CLI (the server does not depend on `provider_router`),
  `serve_with_reloader` — the `dshr serve` entry, `serve` remains without a
  reloader for tests/embedding.
- Writes that change the provider (`POST /v1/config/model`,
  `PUT/DELETE /v1/config/providers/{id}`, `PUT/DELETE /v1/credentials/{reference}`)
  call `models_api::apply_settings` after commit: a settings mutex, a rebuild
  in `spawn_blocking`, a slot swap, and a broadcast. The response carries
  `restart_required: false`, `applied`, `active_provider`, `apply_error`; on
  error the files remain written and the old provider stays alive.
- `GET /v1/config/providers/events?token=…` — SSE with `providers` (a fresh
  snapshot), `apply_error`, and `resync`. The poller compares `(mtime, len)` of
  `config.yaml`/`models.yaml`/`credentials.json`; the interval is
  `DSHR_SETTINGS_POLL_MS` (2000 ms by default, `0` disables it). Cassette does
  not get a reloader.
- CLI: `build_reloader` rereads `ConfigLoader` and calls
  `provider_router::build`; the saved `config.yaml` wins over
  `--provider`/`--model`, the flags remain a fallback for an empty config.
- Web: the Models section is subscribed to the stream, a snapshot is applied
  only with a non-decreasing `(revision, credentials_revision)` pair and does
  not touch an open `editing` draft. A `409` reloads the snapshot and keeps the
  card open — the repeated Save goes out with the new revision. An
  `applied: false` error is shown as a separate banner; `key_env_fallbacks` is
  displayed next to the effective key reference (R12).
- R29: the "applies after restart" texts were removed from `ModelsLabels`, the
  UI, and the note; save/activation messages say "applied". The note in
  `GET /v1/config/providers` describes live apply.
- R30: ADR-044 was moved to Accepted with an implementation section; updated
  API/SERVER/CONFIG/ROADMAP/TECH-DEBT/MODELS-PORT/PERF-PLAN. New
  `crates/server/tests/live_reload.rs` — 5 tests (swap, reload error, SSE
  `providers`, SSE `apply_error`, external edit via the poller);
  `crates/cli/tests/live_reload.rs` — a process e2e: a real `dshr serve` applies
  a model POST and an external edit of `config.yaml` without a restart; web —
  tests for revision merging, parsing of the `providers` frame, and the
  fallback list.
- Verification: `cargo fmt --all -- --check`, clippy for `dshr-server`,
  `dshr-cli` and the web crate, `live_reload` 5, `model_config` 4,
  `provider_settings` 14, `dshr-web` 35, `dshr-i18n` 8.
- Boundary: `run`/`tui`/`acp`/`schedule` still build the provider at startup;
  `dist` was not rebuilt, browser e2e live-reload is postponed together with
  stage 7.
## Round 162 — Models: onboarding, slots, and closing the port (07.12.2026)

- R5: `UiConfig.credential_onboarding` (default `true`) and the
  `DSHR_DESKTOP` marker are returned in `GET /v1/health`; the desktop shell sets
  the marker for the embedded server and suppresses both first-run steps, while the flag in other
  native shells disables only the key step.
- R26: welcome and key moved from the Models section into the shell component
  `Onboarding` — two steps, any-usable gate (the key step is skipped if at least
  one provider is already `usable`), "Configure later", durable
  `welcome_version`; a failed boot completes the step without diagnostics on top of
  the page.
- R27: `settings.models.provider-card` is once again addressed with `entryKey =
  settingsNs = route`, `settingsPath = []`; owner props carry `declared`,
  `defaultBaseURL`, `baseURLEnv`; the `settings.models.sign-in` region
  is mounted globally and available to onboarding. The erroneous family-namespace
  (`llm-deepseek`/`llm-pi-ai`) is removed.
- Stage 7: `crates/web/dist` rebuilt with `trunk build --release` (wasm
  2,054,722 B), SRI updated. Browser e2e: onboarding goes welcome → key,
  the key is written write-only with 0600; live refresh scenarios added (an external
  `PUT` arrives via SSE, an open draft is not reset) and `409` (SSE
  blocked, conflict reloads the snapshot, the second Save keeps the
  draft) — **31/31** on a host with nested-sandbox skip, 32/32 in a regular
  environment.
- Gates: `cargo test --workspace` (98 suites ok), doc tests, web tests 36,
  clippy workspace + web + wasm-check, desktop 47+3 and rustfmt,
  evals 10/10, perf budgets PASS, plugin-smoke 97/97. `cargo deny check`
  passes with a writable `CARGO_HOME`; the default `~/.cargo/advisory-dbs`
  is read-only in the agent sandbox (environment, not code). Tests
  `sandbox_allows_workspace_write`, `seatbelt_confines_writes` and TUI pty
  are skipped only when nested `sandbox-exec` is unavailable, and run in CI.
- Docs: MODELS-PORT (all R ✅, stages 5–7 ✅), ROADMAP, TECH-DEBT, PERF-PLAN,
  CONFIG/SERVER (health and `credential_onboarding`).

## Round 163 — UI parity A: Phase 0–2, first slice (08.12.2026)

- Phase 0: the DSH `0.2.2-rc.5` visual reference recorded (packages
  `@deepseek-ai/dsh-client-ui-*`, MIT); [UI-PARITY-MATRIX](../UI-PARITY-MATRIX.en.md) created — screen → official component →
  current Leptos component → gap → stage. DSH reference screenshots require
  a token/window of the installed app and are captured manually; for dshr a
  baseline `docs/screenshots/ui/dshr-shell-1440-dark.png` was captured.
- Phase 1: official token layer added to the web shell
  `crates/web/tokens.css` (design-platform/base/focus/scrollbar from
  ui-theme rc.5, MIT): `--dsw-static-*`, `--dsw-alias-*`, radii, font
  stacks, light/dark via `body[data-ds-dark-theme]`. Old CSS variables
  (`--bg`, `--panel`, …) became aliases; `apply_theme` sets the official
  dark-theme marker next to the previous `data-theme` for plugin frames.
- Phase 1: `src/icons.rs` added — Leptos `Icon` with the stroke paths the shell
  needs instead of React `Icon*`; icons hooked up to sidebar buttons.
- Phase 2 (partial): the global header replaced with an AppFrame-like
  `app-shell` (grid 280px + center), sidebar with brand, New session, session
  list (title/model/turns, active), footer and status; the conversation header
  shows title/model; collapse button (56px rail) persisted in
  localStorage; token/connect moved to Settings → Connection.
  `tokens.css`/`layout.css` served by the server on separate routes.
- Boundaries: the mechanical split `main.rs` → `ui/*` is not done yet (done along
  with Phase 3/4), sidebar width drag and session grouping by date are the next
  Phase 2 steps; chat/composer/settings visuals — Phase 3–5.
- Checks: web 36, server `http` 28 (CSS route and SRI link test added),
  web-e2e **34/34** (+3: tokens loaded, collapse 56px, reopen 280px),
  fmt/clippy/wasm-check; `dist` rebuilt; baseline screenshot updated.

## Round 164 — UI parity A: markdown and chat frame (08.12.2026)

- Assistant messages are no longer plain text: safe
  markdown rendering added in `crates/web/src/markdown.rs` on `pulldown-cmark` (tables,
  footnotes, strikethrough, tasklists, math events). Raw HTML from the response
  is escaped, links/images go through an allowlist (`http(s)`, `mailto`, `#`),
  so `inner_html` receives only generated markup.
- `pulldown-cmark 0.13.6` and `pulldown-cmark-escape 0.11.0` vendored into
  `vendor/` (MIT): registry cache is read-only in the agent sandbox, and a vendored
  path dependency makes the build reproducible. `unicase` pinned to the cached 2.8.1.
- Added `chat.css` (markdown typography, user/assistant, tool cards,
  reasoning, turn tail) and `composer.css` (952px input card, textarea,
  primary Send/ghost Cancel); CSS served by the server and checked by
  `serves_pwa_assets`.
- Baseline: `docs/screenshots/ui/dshr-chat-1440-dark.png` — heading, bold,
  inline code, list, composer-card.
- Checks: web 40 (+4 markdown tests: commonmark/table/code, raw HTML,
  unsafe links, empty), server http 28, web-e2e **35/35** (+1: assistant
  answers render through markdown), fmt/clippy/wasm-check; `dist` rebuilt.
- Phase 3 remainder: official tool cards/diff, reasoning, stats/turn
  navigator, auto-follow/scroll-to-bottom, empty hero; Phase 4 composer
  toolbar/model picker/approval, Phase 5 settings.

## Round 165 — UI parity A: mobile drawer, tool diff, auto-follow (08.12.2026)

- Sidebar: mobile drawer (<768px) with a fixed menu button and the
  `sidebar-open` class; hidden on desktop. Removed the dead end where in a narrow
  window the sidebar slid off-screen with no way to open it.
- Tool cards: the summary diff is now rendered line by line (`diff-added`/
  `diff-deleted`/`diff-hunk`/`diff-context`) with
  `--dsw-alias-code-diff-*`/`file-diff-*` tokens rather than as a single line.
- Chat: the auto-follow effect scrolls `#messages` to the bottom only if
  the reader is already at the bottom edge (scroll distance < 120px), so the stream doesn't
  yank them up.
- Checks: web 40, web-e2e **35/35**, fmt/clippy/wasm-check; `dist`
  rebuilt. Phase 3 remainder: reasoning view, stats/turn navigator, empty
  hero; Phase 4 composer toolbar/model picker/approval, Phase 5 settings.

## Round 166 — UI parity A: settings overlay (08.12.2026)

- Settings migrated from a small `dialog` to a DSH-like overlay:
  1040×760, flex column with header/footer, grid `208px + body`, nav buttons with
  active state, cards/fields, mask backdrop. Footer Close is no longer clipped.
- Connection section got API token/Connect (moved from the old header);
  Models/Web search/Plugins remain built-in sections.
- Baseline: `docs/screenshots/ui/dshr-settings-1440-dark.png`.
- Checks: web 40, server http 28 (settings.css), web-e2e 35/35, fmt/clippy;
  `dist` rebuilt. Phase 5 remainder: Appearance/General sections and more
  precise DSH cards; Phase 4 composer/approval and Phase 3 stats/hero.

## Round 167 — UI parity A: approval, hero, Appearance, Enter-to-send (08.12.2026)

- Composer: Enter sends the message, Shift+Enter inserts a line break;
  IME composition does not send. This matches reference input bar behavior
  while keeping the native textarea.
- Approval/question: custom `approval-dialog`/`question-dialog` with a
  DSH-like card, backdrop, primary Allow and ghost Deny.
- Chat: an empty transcript shows the hero "What can I help you with?";
  e2e checks its appearance.
- Settings: Appearance section added with a Dark/Light toggle,
  using the same `apply_theme` as the sidebar.
- Checks: web 40, web-e2e **36/36** (+hero), fmt/clippy/wasm-check;
  `dist` rebuilt. Phase 3 remainder: reasoning view, stats/turn navigator;
  Phase 4: model picker/context meter; Phase 5: precise DSH section cards.

## Round 168 — UI parity A: composer model picker (08.12.2026)

- Shell loads `GET /v1/config/providers` on connect: active route and
  provider/model tree. Composer gained a select with optgroups
  (`DeepSeek Flash`, …) reflecting the active model.
- Model change calls the existing `POST /v1/config/model` (provider/model,
  no new API), and on success updates active-state and status; an error
  is shown in the status.
- Baseline `docs/screenshots/ui/dshr-chat-1440-dark.png` updated — model picker
  visible in the composer.
- Checks: web 40, web-e2e **37/37** (+model picker options),
  fmt/clippy/wasm-check; `dist` rebuilt. Phase 4 remainder: context meter,
  queue; Phase 3: reasoning/stats/turn navigator; Phase 5: precise cards.

## Round 169 — UI parity A: sidebar width drag (08.12.2026)

- Sidebar got a resize handle: pointer drag changes width in the range
  264–420px (reference clamp), value persisted in
  `localStorage:dshr-sidebar-width`; collapse/mobile hide the handle.
- Column width is set by the CSS variable `--dshr-sidebar-width`, so
  collapse (56px) and media queries still take priority over the inline value.
- Checks: web 40, web-e2e **39/39** (+2: drag 280→360 and back),
  fmt/clippy/wasm-check; `dist` rebuilt. Phase 2 remainder — session grouping
  by date.

## Round 170 — UI parity A: sessions by date, Phase 2 closed (08.12.2026)

- Sidebar session list grouped by date (`session-group`), header
  shown once per calendar day; the `For` key remains the session id,
  so live list updates don't lose active/selection.
- This closes Phase 2: grid 280/56, sidebar, header, collapse, mobile drawer,
  width drag (264–420), date grouping and icons.
- Checks: web 40, web-e2e **40/40** (+grouping), fmt/clippy/wasm-check;
  `dist` rebuilt. Remainder: Phase 3 stats/turn navigator, Phase 4 context
  meter, Phase 5 precise cards, Phase 6 visual regression/polish.

## Round 171 — UI parity A: Models in the settings overlay (08.12.2026)

- Models section adapted to the new settings shell: provider cards
  on `bg-layer-1`, normal text weight, borderless tag chips, ghost-style
  buttons, fields with `input-major`; classes and revision-fence unchanged.
- Baseline: `docs/screenshots/ui/dshr-settings-models-1440-dark.png`.
- Checks: web 40, web-e2e **40/40**, `dist` rebuilt. Phase 5 remainder:
  Web search/Plugins cards and Appearance polish; Phase 3/4 — stats and
  context meter; Phase 6 — visual regression/polish.

## Round 172 — UI parity A: settings sections, Phase 5 closed (08.12.2026)

- Web search and Plugins got `settings-section` cards with headings,
  normal label/input styles and ghost buttons; Connection/Appearance/
  Models were already in the new shell.
- Phase 5 closed: overlay, nav, cards and all current sections are styled;
  "General"/agent-loop are not added because they don't exist in the `dshr` API.
- Checks: web 40, web-e2e **40/40**, `dist` rebuilt. Remainder: Phase 3
  stats/turn navigator (needs usage data that `SessionResponse` doesn't have yet),
  Phase 4 context meter, Phase 6 visual regression/polish/final gates.

## Round 173 — UI parity A: visual review screenshots (08.12.2026)

- `scripts/web-e2e.py --screenshots DIR` captures `01-empty`, `02-chat`,
  `03-settings` via CDP `Page.captureScreenshot` after the respective
  states. Manual visual review, not a pixel gate: dynamic IDs/time
  make a pixel diff unstable.
- Phase 6 started; remaining: final polish, full `scripts/check.sh` and
  docs/screenshot updates.
- Checks: web 40, web-e2e **40/40**, `dist` rebuilt. Stats/turn navigator
  and context meter remain out of implementation: `SessionResponse`/`Message` have no
  usage data, and the API isn't changing per plan.

## Round 174 — UI parity A: scroll-to-latest (08.12.2026)

- Chat tracks `at_bottom` on the `#messages` scroll event; if the reader
  scrolled up, a round "Scroll to latest" button (chevron-down) appears,
  returning to the last message. Auto-follow still doesn't
  yank a user reading history.
- Checks: web 40, web-e2e **40/40**, `dist` rebuilt.

## Round 175 — UI parity A: turn jump, Phase 3/4 closed (08.12.2026)

- Turn tail got `turn-jump`: a "Turn N" button scrolls to the first
  node of the corresponding turn via `[data-turn]` (`scroll_into_view`).
- Phase 3 closed to the feasible extent: markdown, tool diff, reasoning,
  auto-follow, hero, turn jump. Usage stats and turn usage panel excluded:
  `SessionResponse`/`Message` carry no usage, and the API isn't changing per plan.
- Phase 4 closed to the feasible extent: composer card, Enter/Shift+Enter, model
  picker, approval/question. Context meter/queue excluded for the same reason
  (no token usage in the API).
- Checks: web 40, web-e2e **41/41** (+turn navigator), `dist` rebuilt.
  Remainder: Phase 6 — final gates and polish.

## Round 176 — UI parity A: final gates and baselines (08.12.2026)

- After moving Plugins to the sidebar, `scripts/plugin-smoke.py` updated:
  the button is searched among all `button`, not inside `header`; smoke is again
  **97/97**.
- Final baselines updated: shell (dark/light), chat, settings, Models;
  `--screenshots` in web-e2e captures empty/chat/settings for manual review.
- Final gates: workspace tests (98 suites) and doc tests, web 40,
  clippy workspace/web, wasm-check, desktop 47+3, evals 10/10, perf budgets
  PASS, plugin-smoke 97/97, web-e2e **41/41**, `cargo deny` (advisories/bans/
  licenses/sources ok) with writable `CARGO_HOME`.
- Phase 6 closed. Remaining items: mechanical split `main.rs` → `ui/*`
  (tech debt, no behavior change), usage stats/context meter excluded
  due to missing API data, DSH reference screenshots — manual checklist.

## Round 177 — UI parity A: module split (08.12.2026)

- Created `crates/web/src/ui/`: `icons.rs` and `markdown.rs` moved as is;
  `ui/chat.rs` got the projection (`ChatNode`, `ToolCallView`,
  `build_chat_nodes`, `tool_diff_preview`, `diff_line_class`), `ui/layout.rs` —
  `scroll_messages_to_bottom`/`session_day`.
- `main.rs` shrank by about 300 lines and imports data/helpers from
  `ui/*`; view components (`ChatNodeRow`, settings, composer) remain in
  `main.rs` for now — recorded in TECH-DEBT, no behavior change.
- Checks: web 40, web-e2e **41/41**, fmt/clippy/wasm-check; `dist`
  rebuilt.

## Round 178 — UI parity A: completion (08.12.2026)

- All phases of option A closed within the agreed scope; results and limitations
  recorded in [UI-PARITY-PLAN](UI-PARITY-PLAN.en.md#13-result-and-boundaries).
- Final checks after the split: web 40, web-e2e **41/41**, plugin-smoke
  **97/97**, fmt/clippy/wasm; server/desktop/evals/perf/cargo-deny run
  earlier in the same slice.
- Deliberately out of scope: React C-full, usage stats/context meter (no
  API data), full extraction of view components from `main.rs` (TECH-DEBT),
  manual DSH reference screenshots.

## Round 179 — loopback auto-auth without a token in the UI (08.12.2026)

- `GET /` on a loopback bind sets an `HttpOnly; SameSite=Strict` cookie
  `dshr_session=<per-process random>`; `authorize` accepts it on par with bearer/query, and
  rate-limit is keyed by the same cookie. For `0.0.0.0` the cookie is not set.
- Web UI: removed API token input from Settings → Connection and the Connect button in the
  sidebar; `get_json`/`post_json`/plugin requests/SSE add bearer only
  when a token is explicit. With an empty token, same-origin requests go via cookie.
- `refresh_sessions`/`new_session`/Onboarding no longer require a non-empty token;
  `?token=` and localStorage remain for remote/attach scenarios.
- Checks: server `http` 29 (loopback cookie, no-cookie 401), web 40,
  manual headless smoke without `?token` (`session-visible True`, `status
  connected`), curl cookie jar 200/401. Other gates — in previous rounds.

## Round 180 — fix for the unreadable Plugins dialog (08.12.2026)

- Cause: compatibility aliases (`--panel`, `--fg`, …) were declared on
  `:root`, while DSH tokens were on `body`. CSS custom properties are substituted at the declaration site,
  so on `:root` `var(--dsw-…)` was empty, aliases
  were inherited empty, and the old `dialog` became transparent with black text.
- Aliases moved to `body`; Plugins dialog got the `plugins-dialog` class,
  an opaque surface, `max-height: 86vh` and inner scroll, tidy
  h3/h4/ul/button.
- Baseline: `docs/screenshots/ui/dshr-plugins-1440-dark.png`.
- Checks: web 40, server http 29, web-e2e 41/41, plugin-smoke **98/98**
  (+opaque surface check), clippy/fmt; `dist` rebuilt.

## Round 181 — settings/plugins like DSH (08.12.2026)

- Settings shell brought to reference geometry: 800×min(800, vh−48), rail
  188px, panel radius 28, mask, title/close in header, nav icons, active
  cell 40px/r12; at <768px — fullscreen with a horizontal rail.
- Plugins went from a raw dialog to a page with DSH structure: title/intro,
  tabs **Discover / Installed / Built-in**, search, package cards (install/
  info/review), installed cards with Switch, client panels with Open/Reload,
  Built-in — tools; `plugins.add`/`plugins.detail` slots preserved.
- Settings → Built-in plugins got a list of installed plugins with the same
  Switch toggles.
- Baselines: settings, settings-builtin-plugins, plugins.
- Checks: web 40, web-e2e 41/41, plugin-smoke **99/99** (+3 tabs),
  clippy/fmt; `dist` rebuilt.

## Round 182 — Plan/Coding/Question/Orchestration modes (08.12.2026)

- Composer got a slash hint: `/` opens a menu of four modes with a
  role (Planner/Engineer/Researcher/Orchestrator), a permissions description and
  keyboard navigation; selection is also available via a chip in the composer.
- `POST /v1/sessions/{id}/turns` accepts optional `preset`; the server validates
  the key, adds the role prompt and applies the allowlist:
  - Plan: read/glob/grep/todo/present/ask_user, read-only;
  - Coding: full tool surface, server mode;
  - Question: read/glob/grep/ask_user, read-only;
  - Orchestration: read/glob/grep/todo/present/ask_user + subagent/workflow/team/schedule,
    read-only.
  Out-of-role tools are rejected before approval policy (`Denied`), not just
  require confirmation.
- Selection persisted in `localStorage:dshr-preset`; `TurnRequest.preset`
  is absent for old clients and doesn't change their behavior.
- Checks: agent 2 preset tests, server http 30 (+preset validation),
  web-e2e **45/45** (+slash/roles/chip), clippy/fmt; `dist` rebuilt.

## Round 183 — real orchestration via subagent (08.12.2026)

- Orchestration is no longer just a read-only role: the server registers
  `SubagentTool` for a turn with this preset. The parent stays without edits/shell,
  while the child runs in a new session with **Coding** permissions (workspace-write/
  server mode) and a base tool set without nested `subagent`.
- `ApprovalPolicy` allows `subagent`/`workflow`/`team`/`schedule` only in
  Orchestration; otherwise these tools still require approval.
- The child uses the same provider/store and carries the Coding role prompt;
  the result is returned to the parent as a tool result.
- Checks: server `http` **31/31** (+orchestration delegates and receives
  `child result`), agent presets, web 40, e2e 46/46, plugin-smoke 99/99,
  workspace clippy/fmt.

## Round 184 — access level like DSH (08.12.2026)

- Composer got a separate access chip and a menu of four levels:
  **Read only**, **Workspace write**, **Full access**, **Auto review EXP**.
  Full access is gated by `--danger`; auto review shown disabled.
- `POST /v1/sessions/{id}/turns` accepts optional `access`; the server
  validates the level, forbids `danger_full` without `--danger`, `auto_review`
  is not implemented (400). Read-only is a hard deny of mutations, not approval.
- `/v1/health` returns `permission_mode`; the UI sets available levels and
  clamps the saved choice to the server mode. Access applies to Coding
  and delegated workers; the Plan/Question/Orchestration parent stays read-only.
- Checks: server http 31, agent access test, web 40, web-e2e **50/50**
  (+access menu/disabled full/read-only chip), plugin-smoke 99/99, clippy/fmt.

## Round 185 — desktop bundle with the current UI (08.12.2026)

- `scripts/package-desktop.sh 0.1.0` rebuilt `dist/dshr.app` with new
  `dshr` and `dshr-desktop`; the embedded loopback server serves the current
  `crates/web/dist`.
- Verified by a live run of `dshr-desktop --local` with a temporary `DSH_HOME`:
  a 1280×860 window shows the same shell, DSH settings, mode/access chips;
  screenshot `docs/screenshots/ui/dshr-desktop-1280-dark.png`.
- Desktop tests: 47 + 3; bundle ad-hoc signed, `.zip` for transfer next to it in
  `dist/` (artifact not committed).

## Round 186 — Full access via risk gate (08.12.2026)

- Full access no longer requires a restart with `--danger`: the item is available on a
  workspace server, but opens a DSH-style warning. Confirm is disabled
  until the "I understand the risks…" checkbox is ticked.
- The server accepts `access: danger_full` on a workspace bind after confirmation;
  a read-only server still responds `403`. For such a turn, `bash`
  is rebuilt with `SandboxMode::DangerFull` (network remains Deny), so
  full access isn't substituted with policy-only.
- Default desktop/CLI remain workspace-write until the user explicitly
  confirms full access in the composer.
- Checks: web 40, e2e **53/53** (+gate unchecked/ack/chip), server http 31,
  manual API 200 for `danger_full` on workspace, manual curl 403 for the read-only
  branch; clippy/fmt.

## Round 187 — per-session preset/access persistence (08.12.2026)

- Session runtime stores the latest `preset`/`access`; a turn without explicit fields
  inherits them, so a reload/a second client doesn't reset the mode.
- `GET/PUT /v1/sessions/{id}/permission` return/save the choice; an invalid
  level → 400, a read-only server doesn't accept workspace/full.
- Web UI: on opening a session it pulls permission, on selecting a mode/
  level and confirming Full access it saves via PUT; on a new session
  it records the current values.
- Checks: server http **32/32** (+permission round-trip), web 40, e2e 53/53,
  clippy/fmt; OpenAPI/API docs updated.

## Round 188 — image attachments and permission persistence (08.12.2026)

- `POST /v1/sessions/{id}/turns` accepts up to 5 inline images
  PNG/JPEG/WebP/GIF (up to 8 MiB each); the agent receives them as
  `ContentBlock::Image`, text may be empty.
- Composer: paperclip + hidden file input, drag&drop, preview strip,
  removal; sending clears attachments. The server validates media type/base64 and
  rejects unknown/huge files.
- `GET/PUT /v1/sessions/{id}/permission` saves preset/access in session
  runtime; a turn without explicit fields inherits them. The UI loads values when
  opening a session and saves on each selection/confirmation of Full access.
- Checks: server http **33/33** (+image +permission), web 40, e2e **55/55**
  (+attachment preview/remove), clippy/fmt; OpenAPI/API updated.

## Round 189 — usage and context meter (08.12.2026)

- `GET /v1/sessions/{id}` returns aggregate `usage` (input/output/cache,
  `last_input_tokens`, `steps`, `llm_ms`); the live `done` event updates totals.
- Composer shows the context meter (`used / context_window`, progress bar) and
  a `ctx` fallback; the session header — total tokens. The context window comes from
  `context_window` of the active model in `/v1/config/providers`.
- Checks: server http 33 (+usage keys), web 40, e2e **56/56** (+context
  meter), clippy/fmt; `dist`/binary rebuilt.

## Round 190 — permission survives server restart (08.12.2026)

- `SessionHeader` got `preset`/`access` (serde default), written to
  `session.json` via `SessionStore::set_permission`.
- `GET/PUT /v1/sessions/{id}/permission` read the header as a fallback and write it
  on change; `start_turn` also inherits the header if runtime is empty.
- Checks: server http 33 (+restart: new AppState sees plan/read_only),
  web 40, e2e 56/56; clippy/fmt.

## Round 191 — plugin detail sheet (08.12.2026)

- Info on the Plugins page now opens a detail sheet: name, version, description,
  homepage/repository, Install/Close; status line preserved.
- The modal uses the same mask/surface as Settings/Full access.
- Checks: web 40, e2e 56/56, plugin-smoke 99/99, server http 33,
  workspace clippy/fmt.

## Round 192 — queue dock and plan dock (08.12.2026)

- Composer no longer loses a message sent during a turn: `send`
  puts it into a local queue (`QueuedTurn`), and an effect on `turns_finished`
  (done/cancelled/error) sends exactly one item after the current turn
  finishes. The button label toggles Send ↔ Queue, a queue strip appears
  above the composer (text, mode, image count, remove item,
  Clear). Switching sessions clears the queue: it belongs to the previous conversation.
- Plan dock: the last `todo` call from the transcript (including one restored
  after reload/session switch) renders above the composer as a collapsible
  `Plan` panel with done/active/pending progress and status dots; expanding
  shows the items, completed ones struck through.
- Checks: web 42 (+2 unit: last todo call and malformed input), e2e
  **62/62** (+5: queue holds the follow-up, Send→Queue, send after
  completion, turns don't mix, plan dock), clippy/fmt; `dist` and binary
  rebuilt.

## Round 193 — Settings Account and General (08.12.2026)

- Settings gained **Account** and **General** sections (Appearance moved into
  General): Account shows local identity — version, profile, home,
  workspace, permission, license, desktop marker, Open Models/Connection buttons;
  it explicitly states that dshr has no cloud account.
- `/v1/health` returns `home`/`workspace`/`profile`/`license` and reads
  `ui.language` from the user layer on every request, so a language change applies
  without a restart.
- `GET/POST /v1/config/ui`: `{language, credential_onboarding}` with validation
  (`en`/`ru`), writing the user layer via temp+rename (0600) and live application.
  General: theme, language (Models re-renders immediately), credential onboarding
  toggle (applies on the next page load).
- Checks: server http 33 (+identity fields and live language), new
  `tests/ui_config.rs` 3 (round-trip, 400 on `fr`/empty body, 401), web **44**
  (+2: projection of an old health reply, em-dash), e2e **66/66** (+4: Account
  home/workspace/version, General reads `en`, live switch to `ru` and
  back with a write to config.yaml), fmt/clippy; OpenAPI (`/v1/config/ui`)
  and docs/API/SERVER updated; `dist` and binary rebuilt.

## Round 194 — Settings Agent presets and default_preset (08.12.2026)

- Settings gained an **Agent presets** section: four cards (Plan,
  Coding, Question, Orchestration) with role, description, access mode
  (read-only / access level) and a marker for the current default; "Make default"
  writes `ui.default_preset`.
- `ui.default_preset` (default `coding`) — a new user-layer key;
  `/v1/config/ui` reads/validates/writes it next to language and onboarding,
  `/v1/health` returns it live. A new session opens with this mode,
  an open one keeps its own (per-session `session.json`).
- Client `localStorage:dshr-preset` removed: the mode no longer diverges
  between browser and server; selection in the composer is still saved in
  the session via `/permission`.
- Checks: server http 33 (+default_preset in health), `tests/ui_config.rs` 3
  (+round-trip `plan`, 400 on `reviewer`), config 33, web 44, e2e **70/70**
  (+4: four roles in the list, default badge `coding`, writing `plan` and moving
  the badge, composer shows Plan after reload), fmt/clippy; `dist`, binary,
  OpenAPI/CONFIG/API/SERVER updated.

## Round 195 — plugin versions and updates (08.12.2026)

- `/v1/plugins/installed` now returns `package`/`version`: wrapper
  `package.json` → dependency → `node_modules/<pkg>/package.json`; the directory
  is profile-dependent (`packages[/profile]/<name>`), the name is validated against
  traversal, file plugins return `null`.
- New `POST /v1/plugins/update {name}`: validates the name and presence of the plugin in
  config (400/404), runs `plugin npm update <name>` (alias preserved,
  not a reinstall) and returns output + new version/package.
- Plugins → Installed: the card shows `package vX.Y.Z`; **Check for updates**
  button queries npm info for each package and shows
  Up to date / Update to X / Update check failed; **Update** calls the new
  endpoint, refreshes the list and live statuses. A network error doesn't block the list.
- Checks: server http **34** (+version from manifest, update 404/400), web
  **48** (+4 `update_state`), e2e **72/72** (+2: seeded `demo` with v1.4.2 and
  the check button), fmt/clippy; OpenAPI/API updated, `dist`/binary.

## Round 196 — auto review (08.12.2026)

- `PermissionMode::AutoReview` (`auto_review`) became a real access level:
  the sandbox behaves like workspace-write, but a would-be approval goes not to
  a human but to a reviewer.
- `dshr-agent` gained `Reviewer`/`ReviewDecision` and `ReviewAudit`;
  `ApprovalPolicy`, when a reviewer is present, doesn't call `Approver` but writes
  an audit record for each decision. Reviewer error/unparseable response —
  **deny**, not "silent allow".
- Server: `LlmReviewer` asks the provider in one short call for strict JSON
  `{decision, reason}` (prompt: allow reads/ordinary edits, forbid
  destructive actions, secrets, network exfiltration and writes outside the workspace); `FileReviewAudit`
  writes `<home>/review-audit.jsonl` and emits `review` in SSE. A read-only server
  still responds 403.
- Web: **Auto review** level available on a workspace server (EXP badge),
  the SSE `review` event is shown in status; no broken approval dialogs.
- Checks: agent **32** (+3: allow/deny/read doesn't reach the reviewer), server
  http 34 (+stored auto_review), new `tests/auto_review.rs` **2** (audit
  `allow:true` + read-only 403), web **49** (+1 availability), e2e **74/74**
  (+2: tool without approval dialog, audit record; EXP check updated),
  fmt/clippy; OpenAPI/API, `dist` and binary updated.

## Round 197 — attachments: text and PDF (08.12.2026)

- Turn attachments expanded to `{name?, media_type, data}` (up to 5 files,
  8 MiB each). Images go the old way; **PDF** is extracted to text
  (`pdf-extract`, `spawn_blocking`), a scan without a text layer → 422;
  **text files** (`text/*`, json/xml/yaml/toml/csv and extensions
  `.md`/`.rs`/`.log`/… ) are inlined as `Attached file: <name>` with a 128 KiB
  character cap; other types → 415 instead of silent dropping.
- Composer accepts the same types (file input + drag&drop); non-images
  render as a chip with name and type (no `<img>`), `name` is sent in the request.
- `deny.toml`: `RUSTSEC-2026-0192` (`ttf-parser` via `lopdf`/`pdf-extract`,
  unmaintained without a vulnerability) ignored with justification; the debt is recorded in
  TECH-DEBT along with the boundary "scanned PDFs are not supported".
- Checks: server http **35** (+text and PDF actually reach the session, 415
  for binary), web **52** (+3: type classification and chip labels), e2e
  **76/76** (+2: text chip and its removal), `cargo deny` green,
  fmt/clippy; `dist` and binary rebuilt.

## Round 198 — Enter-to-send in General (08.12.2026)

- `ui.enter_to_send` (default `true`) added to the user layer: `GET/POST
  /v1/config/ui` and `/v1/health`; Settings → General got a toggle.
- When `false`, Enter in the composer inserts a newline, `Ctrl/Cmd+Enter`
  always sends; Shift+Enter — always newline, IME composition doesn't
  send. The value applies live, no reload.
- Checks: server http **35** (+health), `ui_config` 3 (+persist), web **53**
  (+1 `sends_on_enter` matrix), e2e **78/78** (+2: Enter doesn't send with the
  toggle off, round-trip in `config.yaml`), fmt/clippy; OpenAPI/API/
  CONFIG updated, `dist` and binary rebuilt.

## Round 199 — desktop updater: status, typed errors, Updates UI (08.12.2026)

- `UpdateStatus` (channel/phase/version/detail/errorKind/updatedAt) written to
  `<home>/desktop-update-state.json` on every check/download/install step;
  tray actions moved to the same wrappers, so state is no longer
  lost between windows.
- Errors are typed: `network`/`disk`/`checksum`/`asset`/`install`/`other`.
  Before download — free-space preflight (`df -k`, minimum 250 MiB),
  so a full disk yields `disk` rather than a truncated archive.
- Settings → **Updates** in the desktop shell: Stable/Beta channel, Check now /
  Download / Install and a status line; commands `update_state`,
  `save_update_channel_form`, `update_check`, `update_download`,
  `update_install` (blocking work in `spawn_blocking`).
- Server: read-only `GET /v1/desktop/update` (auth) returns channel and status from
  the file; web General shows the "Desktop update" row when the file exists.
- Checks: desktop **50** unit (+3: error types, status round-trip, `df`) +
  3 integration; server http **36** (+endpoint); web 53; e2e **79/79** (+1:
  row hidden without the desktop shell), fmt/clippy; `dist` and binary
  rebuilt. Notarization not required (owner's decision, personal use).

## Round 200 — review of rounds 192–199 and fixes (08.12.2026)

Independent review of `1a1ec45...HEAD` along two axes (Standards and Spec, separate
subagents). Confirmed findings fixed:

- **Security/data:** `/v1/health` no longer exposes `home`/`workspace`/
  `profile`/`license` without authorization (a LAN client can't see the FS layout);
  `plugin_manifest` checks the dependency key before `node_modules/<pkg>` (can't
  escape the directory); the auto review audit is written with 0600, write errors logged;
  the reviewer got a 30 s timeout (fail-closed).
- **Semantics:** `ui.default_preset` is now applied by the server on
  `POST /v1/sessions` (not just the web shell); a saved `auto_review` doesn't
  bypass a read-only server after restart (403 on turn); `POST /v1/config/ui`
  serialized with the same settings mutex.
- **Attachments:** the turn body limit raised to 64 MiB (axum's default 2 MiB made
  "8 MiB" unreachable); non-images no longer produce an empty `<img>` and
  `imageCount`; a rejected file shows the reason in the composer.
- **Plugins:** update checks go through a new `GET /v1/plugins/updates`,
  which resolves the registry version **within the wrapper's range** (`^1.0.0` doesn't
  get 2.0.0), not via the `latest` dist-tag; the message queue counts `img`
  and `file` separately.
- **E2E determinism:** `web-e2e` pins `--profile default` and seeds
  `packages/demo`, so it doesn't depend on the host's `DSH_PROFILE` (previously passed
  locally only with `desktop`).
- **Docs:** ADR-046 (auto review), ARCHITECTURE §7.3; the notarization decision
  spread into README/PARITY/RELEASE/REL-05; outdated TECH-DEBT claims about
  `registerUpgrade`/C5.6 removed.

Checks: server http **39** (+3: default preset, 3 MiB attachment, manifest escape),
auto_review 3 (+1 stored-level 403), lib 6 (+1 semver-diff), web
**54** (+1 previews), e2e **80/80** (+1 unsupported-file note), desktop 50+3,
`cargo deny` green, fmt/clippy clean; `dist` and binary rebuilt.
Minor cleanups (duplicated type tables, 9–10 signals) recorded in TECH-DEBT P3.

## Round 201 — `wide` by geometry and C1 debt refresh (after review)

- `host-state.wide` is no longer the constant `true`: the shell computes it as
  `!sidebar_collapsed && sidebar_width >= 200` (`host_wide`), so adaptive plugin
  components see the real layout; unit test for boundaries
  (280/200/150/collapsed).
- TECH-DEBT brought in line with the code: SSE/chunked streaming of plugin
  routes was closed back in round 137 (the "no streaming" row marked Done),
  the C1 row no longer claims otherwise; the `wide` row narrowed to the
  actual remainder (static `owner_props` on `sidebar.session.action`).
- Checks: web **55** (+1 `host_wide`), web-e2e 80/80, plugin-smoke untouched
  (its `wide: true` with the default sidebar remains valid),
  fmt/clippy; `dist`/binary rebuilt.

## Round 202 — owner props `sidebar.session.action` follow `wide`

- The sidebar action slot no longer gets the constant `{wide:true}`: with a
  collapsed or narrow (<200 px) sidebar the frame gets `{wide:false}`.
- The boolean `Memo` (`wide_layout`) recomputes once when the boundary is crossed,
  so dragging the width doesn't remount frames on every tick; a value change
  recreates the region once.
- Checks: web 55, e2e 80/80, fmt/clippy; `dist`/binary rebuilt.

## Round 203 — session search in the sidebar (post-plan UX)

- Rationale: host services (`llm`/`conversation`/`attachments`/…) are still not
  requested by any of the n=11 real plugins, so the next visible gap for personal
  use is session navigation.
- Sidebar gained search: filter by title, id and model (case-insensitive),
  clear button, empty state "No matching sessions"; filtering is client-side
  via `visible_sessions` (Memo), the server API unchanged.
- Checks: web **56** (+1 `session_matches`), e2e **82/82** (+2: search hides
  sessions, clear restores the list), fmt/clippy; `dist`/binary rebuilt.

## Round 204 — follow-up queue survives reload (durable queue)

- Server: `GET/PUT /v1/sessions/{id}/queue` — the queue is PUT in full by the shell
  and atomically written to `<session>/queue.json` (0600, temp+rename), limits 20
  turns / 64 MiB; GET returns it after restart.
- Web: the queue is restored on opening a session (local items added before the response
  are kept after the restored ones), every change is PUT; on a 409 after
  reload (server still busy) the item goes back to the head of the queue, and
  `queue_paused` waits for the next completed turn instead of a 409 loop.
- Checks: server http **40** (+persistence/validation), web **58** (+2
  round-trip/defaults), e2e **84/84** (+2: queue file appears and empties),
  fmt/clippy; OpenAPI/API updated, `dist`/binary rebuilt.
- Boundary: the queue runs while a shell is open; with no open client the
  entry waits in the file.

## Round 205 — pasting images/files from the clipboard

- Composer got a `paste` handler: if `clipboardData.files` contains
  files, they go to the same `read_attachment_files` as the picker and drag&drop —
  type/size validation, limit 5, chips and the rejection message work
  identically; text paste is not intercepted.
- Checks: e2e **85/85** (+1: a ClipboardEvent with PNG becomes an attachment),
  web 58, fmt/clippy; `dist`/binary rebuilt.

## Round 206 — plugin route authentication boundary (ADR-047)

- Decision recorded to **not** add per-request auth to plugin host routes:
  a frame has an opaque origin and calls `fetch` without a wrapper, so a
  capability token would have to go in the URL or patch `window.fetch` (breaks
  other people's halves). The boundary is loopback-bind + `Origin: null`/loopback +
  sidecar token on upstream; LAN — explicit `--allow-lan-plugin-routes`.
- ADR-047 + index; TECH-DEBT/PLUGINS no longer call this an "unclosed
  defect" but an accepted boundary. External exposure will need a new design.
- Checks: docs-only (+`cargo fmt`/links); behavior unchanged.

## Round 207 — session rename

- `PATCH /v1/sessions/{id} {title}`: 1–200 characters, no control characters;
  the title is written to the journal header and published in the sessions SSE feed,
  so a second client sees the new name.
- Web: pencil button in the session row (on hover/focus), prompt with the current
  name, optimistic list update and status; the `For` key now includes
  title, otherwise Leptos reused the row and the old name remained in the DOM
  (caught by e2e).
- Checks: server http **41** (+rename/validation/restart), e2e **86/86**
  (+1 counted check: persisted title; the DOM name is checked by a separate
  `wait_until` without a separate check), fmt/clippy; OpenAPI/API updated,
  `dist`/binary rebuilt.

## Round 208 — the queue runs in the server, not the tab

- After each completed turn the server itself takes the first item from
  `<session>/queue.json` and starts it through its own HTTP entry
  (`POST /turns` with `x-dshr-queued: 1`), so the queue continues even without an
  open shell. Turn completion and an explicit `POST /queue/drain` trigger it
  (as of round 218 PUT only saves the list — see below).
- `draining` AtomicBool closes the race "busy is still false, yet self-POST is already
  in flight"; on start failure the item goes back to the head of the file.
- New SSE events: `queue` (queue changed — the shell rereads the file) and
  `turn_started` (server-side turn — the shell adds the user node it didn't
  send itself). Client-side drain and 409 retry removed.
- Checks: server http **41** (+drain without a self-endpoint doesn't lose a turn),
  e2e **86/86** (the queue scenario now goes through the server start), web
  58, fmt/clippy; OpenAPI/API updated, `dist`/binary rebuilt.

## Round 209 — session deletion

- `DELETE /v1/sessions/{id}`: busy session → `409`, otherwise the journal directory
  is deleted; the row is removed from the warm list cache and `{"removed": id}`
  goes to the sessions SSE feed (a second client doesn't wait for resync).
- Web: trash button next to the pencil (hover/focus), confirmation,
  optimistic deletion; if the open session is deleted — SSE is closed and
  the chat is cleared.
- Checks: server http **42** (+delete/repeat 404/cache/restart), e2e
  **89/89** (+3: row, closed chat, server list), web 58, fmt/clippy;
  OpenAPI/API updated, `dist`/binary rebuilt.

## Round 210 — transcript export to Markdown

- `GET /v1/sessions/{id}/export` (auth via header or `?token=`) returns
  `text/markdown` with `Content-Disposition`: title, id/created/model/turns,
  User/Assistant messages, reasoning in `<details>`, tool calls in `json` blocks,
  results in fenced blocks truncated at 4000 characters, images with a type note (base64 is not embedded).
- Sidebar **Export** link for the open session (`download`), works without
  JS blob construction.
- Checks: server http **43** (+markdown, content-type/disposition), e2e
  **91/91** (+export and link), web 58, fmt/clippy; OpenAPI/API updated,
  `dist`/binary rebuilt.

## Round 211 — copy message

- On each chat row (user/assistant) a Copy button appeared on hover/focus:
  the node text is copied via `navigator.clipboard.writeText`, the result
  (`copied` / `copy failed`) goes to the sidebar status line.
- `UiState` got `status`, so the chat row doesn't carry an extra prop;
  web-sys features `Clipboard`/`Navigator`.
- Checks: e2e **92/92** (+1: stubbed clipboard and status), web 58,
  fmt/clippy; `dist`/binary rebuilt.

## Round 212 — command palette (Cmd/Ctrl+K)

- A global `keydown` listener opens the palette; in it: New session,
  Settings, Plugins, Toggle theme, Toggle sidebar, Export session and all
  loaded sessions (dynamically from the list).
- Substring filter, ↑/↓ navigation with wrap-around, Enter runs the selected
  item, Escape closes, clicking the background does too.
- e2e caught a test race: Enter right after typing went to the old list;
  the test now waits for the filtered item (normal user behavior — the
  list updates before the keypress).
- Checks: e2e **95/95** (+3: open, run Settings, Escape), web 58,
  fmt/clippy; `dist` rebuilt.

## Round 213 — composer draft survives reload

- Composer text is written to `localStorage` under the key `dshr-draft:<session>`
  on every input, restored when opening a session, cleared on
  send and session deletion; switching sessions inserts that session's own draft.
- Also, open/new session clear attachments and note (previously the selected file could
  "migrate" into another session); attachments are not persisted — only text.
- Checks: e2e **96/96** (+1: draft → reload → open session), web 58,
  fmt/clippy; `dist` rebuilt.
## Round 214 — queue item ordering

- The queue now has ↑/↓ buttons (disabled at the edges): swap items,
  the persist effect PUTs the new order into `<session>/queue.json`.
- Checks: e2e **99/99** (+DOM order, order in the file, Clear), web 58,
  fmt/clippy; `dist` rebuilt.

## Round 215 — return a queue item to the composer

- The pencil button in a queue row removes the item and restores its
  text, preset, access and attachments to the composer (the draft updates); the queue
  is persisted without this item.
- Checks: e2e **100/100** (+1: edit → composer and the queue shrank),
  web 58, fmt/clippy; `dist` rebuilt.

## Round 216 — README: post-parity capabilities

- §9 lists the 200–215 slices (server-side queue, search/rename/delete,
  export, copy, palette, drafts, paste) and records why host services
  are deferred; the ADR index is updated to 001–047.
- Checks: docs-only; code and `dist` unchanged.

## Round 217 — Standards review of 200–216: ADR and cleanup

- An independent review of `b4d4e6f...HEAD` (Standards axis) found an outdated
  ARCHITECTURE §13.2 (`wide` "always true", `{wide:true}` on
  `sidebar.session.action`) — updated.
- Server-executed queue is an architectural decision, recorded in
  [ADR-048](../adr/048-server-executed-queue.en.md) (self-POST instead of refactoring
  the runner, `draining`, `queue`/`turn_started`, boundaries).
- Minor items: `plugin_updates` no longer drags along an unused `enabled`;
  `delete_session` does not duplicate `status.set` in both branches.
- Checks: fmt/clippy, server http 43, web 58; behavior unchanged.

## Round 218 — Spec review of 200–216: queue races and doc honesty

- **Failed-drain loop:** PUT no longer starts the queue (only turn
  completion and an explicit `/queue/drain`). Otherwise, on a read-only restart, the self-POST
  got 403, the item came back, the `queue` event forced the shell to PUT again —
  and the loop repeated.
- **Cross-session race:** the restore response and the `queue` refresh now check
  `current == id` before writing to the global `queue`; the `queue` SSE event
  checks `session_id` against its own stream. Previously a slow GET from a previous session
  could substitute its queue into the new session and start someone else's prompt.
- **Self-POST host:** instead of a hardcoded `127.0.0.1` — the actual bind
  (`0.0.0.0`→`127.0.0.1`, `::`→`[::1]`, a specific IPv4/IPv6 as-is), otherwise
  `--bind ::1`/LAN binding silently did not start the queue. Unit test
  `self_base_host`.
- **E2E:** restored `Page.reload` in the cold-start retry (it was lost during
  editing) so determinism is actually verified.
- **Docs:** image export is a "type label", not a link; trimming test
  `clip_for_export`; round 207 counters fixed (one check was counted).
- **Self-POST is now covered by an integration test:** TCP listener on a random
  port, `/queue/drain` → the server itself POSTs the turn, the prompt
  and response appear in the log, `queue.json` is empty (http **44**).

## Round 219 — TECH-DEBT/PERF-PLAN: perf plan marked closed

- The `P1 Perf` line in TECH-DEBT described work already done in round 160
  (summary sidecar v2, metadata-only list, TTL cache, `spawn_blocking`,
  `append_batch`/ADR-045). Moved to Done with a link to the measurements.
- PERF-PLAN is no longer called an "active priority".
- Checks: docs-only; code unchanged.

## Round 220 — C3.2: `persist` slot-store through the shell

- The debt `P2 Store-seat draft — plain deep-copy, persist is not persisted` is closed:
  `defineStore({ persist: { key } })` actually stores the snapshot, and
  `clearPersisted()` clears it. Decision — [ADR-049](../adr/049-slot-store-persistence.en.md).
- **Runtime** (`bootstrap.js`): storage key = `<key>` or `<key>:<scope>`,
  hydration is asynchronous (a frame with an opaque origin has no storage of its own) and
  yields to a local mutation, the write is debounced by 120 ms; without `persist` or without
  an adapter the behavior is unchanged. Artifact: `bootstrap.js` 4 216 → 7 397 bytes,
  total artifact 1 247 542 bytes, `checksums.txt` recomputed.
- **Bridge** (`bridge.js`): `window.__DSHR_STORAGE__` (`read`/`write`/`remove`),
  `store` message (`op`/`store_key`/`value`/`id`) in envelope v1.2 and
  a `store-result` reply addressed to the frame that asked.
- **Shell** (`crates/web/src/main.rs`): `store` arm, key
  `dshr.store.<plugin>.<key>`, rejection of empty/long/control-character names,
  value limit 64 KiB, storage error is returned to the plugin rather than crashing the frame.
- **Also removed stale debt text:** `sessionStats.llmMs` has long been non-zero —
  the server sums step latencies from the log since C5.4b; the line in TECH-DEBT and
  the parity doc is fixed (C5.4b was already done, the documentation lagged).
- Checks: web **61** (+3: namespace and name limits, value cap), bridge
  harness **125** (+3: adapter, write→read, remove), smoke **99/99**
  (C2 probe: two mutations → a fresh handle hydrates `n === 2` →
  `clearPersisted()` → the new handle is empty), web-e2e **100/100**, cordis 9,
  fmt/clippy, `scripts/check-runtime-assets.sh`, `dist` rebuilt.
- Incidental cleanup: `cargo fmt --check` on trunk failed on three hunks in
  `crates/server/tests/http.rs` (drift since round 218) — the file was formatted,
  the gate is green; http 44.
- Docs: [ADR-049](../adr/049-slot-store-persistence.en.md), TECH-DEBT (line → Done),
  PLUGINS, LIMITATIONS, DEVELOPMENT, ROADMAP, client-half-parity,
  test-cases (CLI-57).

## Round 221 — runtime pack: `.zip` and Windows Node pins

- The debt `P3 Runtime pack supports only .tar.gz and Unix symlinks` is closed:
  `dshr runtime install` also accepts `.zip`, and the `node@24.21.0` pin is supplemented
  with Windows distributions.
- **Container by bytes:** `ArchiveKind::detect` (gzip `1f 8b` → `.tar.gz`,
  `PK` → `.zip`), so it does not matter how the file is named — a local archive
  or one downloaded by URL. The downloader takes the extension from `NodePackSpec.archive`.
- **Zip unpacking mirrors the tar rules:** `enclosed_name` rejects absolute
  paths and `..`; a symlink (unix-mode in zip) is checked by `link_target_is_safe`
  and rejected if it escapes the pack; special files are rejected
  (`zip_special_entry`), unpacked size ≤ 2 GiB, duplicate names
  are overwritten, permissions come from `unix_mode` (0o755 for any `x`).
- **Windows pins:** `node_pack_spec("windows", "x86_64"|"aarch64")` returns
  `win-x64.zip`/`win-arm64.zip` with sha256 from Node 24.21.0's `SHASUMS256.txt` and
  `bin = node.exe` (the Windows archive has no `bin/`); fallback to the system Node
  remains when the pack cannot be installed.
- **Bug found along the way:** `download_pack` always built
  `InstallRequest::new` with the default `bin` (`bin/node`) and ignored
  `NodePackSpec.bin` — on a Windows zip installation would have failed with "archive has no
  executable at bin/node". Now `request.bin = spec.bin`, covered by
  `download_pack_installs_a_zip_pack_with_its_own_bin`.
- Checks: cordis runtime **26** (+6: zip pack with Windows layout,
  traversal rejection, symlink outside the pack, special-mode classification,
  container detection, `download_pack` with its own `bin`), cli
  `runtime_install_accepts_a_zip_pack`
  (install `--from *.zip --bin node.exe` and check `node.exe` on disk,
  cli-harness 3/3 by the `runtime` filter), fmt/clippy. A live Node run on
  Windows was not verified — a Windows host is needed (remains in LIMITATIONS).
- Docs: TECH-DEBT (line → Done), PLUGINS (limitations and `--from`),
  CONFORMANCE (command), PARITY (row about Node runtime).

## Round 222 — triage of `@michengai/dsh-skills-manager` (report not reproducible)

- The debt `P2 Crash of @michengai/dsh-skills-manager on bundle initialization`
  is closed as **not reproducible**; instead the real gap is recorded —
  the missing `skills` service.
- What was checked on the current tree:
  - `dshr plugin npm add @michengai/dsh-skills-manager@1.4.8` — installs
    (357 packages in a warm home, 395 in a clean one; ~4 min due to peer conflicts
    `@deepseek-ai/cordis`, `@opentelemetry/api`);
  - `dshr serve` + `GET /v1/plugins/status` — `running: true`, tool
    `cordis__@michengai/dsh-skills-manager__create_skill`;
  - `printf 'say ok\n' | dshr prompt` — the same `create_skill` in the tool
    list.
- There is no crash in the bundle text either: all `Object.assign` calls in `lib/client.js` are called with
  a target object, and the client half requires only `react` and
  `@deepseek-ai/dsh-client-ui-primitives` — both provided by the shared runtime.
- **The real gap:** in `lib/index.js` the plugin does
  `ctx.effect(() => ctx.skills.registerProvider(control => ({name, list, get})))`.
  There is no `skills` service in the sidecar (`serviceMap` in `bootstrap.mjs`), so
  `apply` throws a `TypeError`; `ctx.effect` logs it (`[cordis] effect failed`)
  and swallows it, after which the plugin continues to apply and registers its
  tool — but external skill providers do not appear. This is a silent
  functional hole, not a crash.
- **Side observation:** `scripts/conformance.py` on a "cold" home gives for
  this plugin `tools=0`, although on a warm home `dshr prompt` prints
  `create_skill`; the cause is unclear, the matrix set (n=11) is unchanged.
- Docs: TECH-DEBT (line → Done; `skills` added to the missing
  services line with consumer and contract), PLUGINS (services matrix + explanation),
  CONFORMANCE (section "Triage outside the matrix" with commands). Code unchanged.

## Round 223 — C6.1: plugin skill providers (`ctx.skills`)

- The debt `P2 No services ... skills` is closed per [ADR-050](../adr/050-plugin-skill-providers.en.md):
  a plugin registers a provider, its skills are visible to the agent, the body is loaded on
  demand. `@michengai/dsh-skills-manager@1.4.8` no longer silently loses external
  skill providers.
- **Sidecar** (`bootstrap.mjs`): `ctx.skills.registerProvider(factory)` (the disposer
  is returned, the factory is invoked lazily with `control = { invalidate }`) and
  the `__dshr_skills` control tool — `{action:"list"}` returns `index`/`name`/
  `description`/`candidate`, `{action:"get", index, candidate}` — the body
  (`body`/`content`/`text`/`markdown`, otherwise JSON). Bodies are not cached, provider errors
  are logged and do not break other registrations.
- **Manager** (`crates/cordis`): `PluginSkill` + `skill_candidates()`/
  `skill_body()`; provider id — `<plugin>#<index>`, iteration goes over a copy of
  backend handles, so `.await` does not hold the lock; a crashed sidecar does not hide
  other skills.
- **Registry** (`dshr-skills`): `ExternalSkill` + `trait ExternalSkills`, `set_external`
  (one replacement), `attach_source`; `catalog()`/`listing()` return file skills,
  then external ones — the file wins on a name match; `skill` without `name`
  prints the list, a miss in files falls through to the source, `is_empty()` counts a
  pending source.
- **Bridge** (`crates/server/src/skills_bridge.rs`): `SidecarSkills` (late-bound,
  since the tool is registered before filtering the serving table) and
  `refresh_plugin_skills`; `serve` binds the source after `manager.sync`,
  refreshes once and then on every `PluginEvent` (debounce — channel drain).
- Checks: skills **8** (+4: catalog/shadowing, list and load from a plugin,
  missing source, pending source), cordis lib **45**, sidecar **10**
  (+1: `__dshr_skills` list/get/unknown-index against a live plugin), manager
  **10** (+1: namespacing `<plugin>#<index>`, body, plugin stop),
  server lib **11** (+3: empty manager, unattached source, cleanup when
  plugins leave), http 44, smoke 99/99, fmt/clippy. `dist` unchanged — UI
  untouched.
- Docs: [ADR-050](../adr/050-plugin-skill-providers.en.md) (Accepted), TECH-DEBT
  (line about `skills` → to "Closed"), PLUGINS (services matrix).

## Round 224 — C5.6a: plugin `Config` as a settings namespace

- The debt `P2 no settings engine` has moved forward: plugin config no longer lives
  separately from settings. Added:
  - **namespace from the package**: after importing the module, `Config` (named export) or
    `config` is registered as a settings namespace with id = `name` from
    `package.json` (fallback — the directory name);
  - **layers reach the plugin**: `apply(ctx, config)` receives the resolved
    value (schema defaults → base → user section of `settings.json`), not just
    schema defaults; without a schema the behavior is unchanged
    (`resolvePluginConfig`);
  - **`configure({auto})`** is no longer a stub: the auto-page policy is
    written (`autoGenerate` in `describe()`), a second `configure` on the same
    instance is rejected, the disposer removes the policy; `applies` remains `live`;
  - **latent loading bug fixed**: `require` (createRequire) was created
    below the first synchronous document read, the error was swallowed by `try/catch`, and
    `<home>/cordis/settings.json` was read as empty on every start —
    settings survived writing but not a restart. Now `require` is declared before
    loading; pre-seeded `level: debug` actually reaches the plugin.
- Checks: sidecar **11** (+1: `plugin_config_is_a_settings_namespace` —
  namespace, layers, `autoGenerate:false`, rejection of a second `configure`), cordis lib
  45, manager 10, server 11, skills 8, http 44, smoke 99/99, fmt/clippy.
  `dist` unchanged.
- C5.6 boundaries (remainder recorded in TECH-DEBT): legacy import of `settings.yaml`,
  secret redaction in `describe()`, form page generation, schema migrations.

## Round 225 — npm resolver: `workspace:`/`link:` specs in a published package

- The debt `P2 Conformance: dsh-plugin-market` is closed by the fact of installation:
  `dshr plugin npm add dsh-plugin-market@1.3.0` succeeds (15
  packages), and under `serve` the host half registers routes
  `/plugin-market/{config,packages,curated,client.js}`.
- The reason for the previous failure was a broken upstream manifest:
  the published package's `dependencies` contain `@deepseek-ai/cordis:
  "workspace:^"` and `@deepseek-ai/schemastery: "link:..\..\vendor\schemastery"`.
  npm fails on such specs; the registry has neither the workspace nor the vendor directory.
- Resolver rule (consciously tolerant, not silent): in the dependencies of a
  *published* package, `workspace:*`/`^`/`~` and `workspace:` without a range,
  as well as `link:`/`file:`/`portal:`, are rewritten to registry-latest
  (`Requirement::Tag("latest")`) and accompanied by a WARN with the name and spec;
  `workspace:<range>` keeps the range; `npm:` aliases and git URLs remain
  `Invalid` — they mean something different, not a lost location.
- Checks: `dshr-npm` **+3** unit tests (workspace specs, path specs,
  ordinary specs untouched), live market installation (15 packages,
  `@deepseek-ai/cordis@4.1.0`, `@deepseek-ai/schemastery@3.19.0`),
  `serve` + `/v1/plugins/status` (running, routes), conformance for market
  (`install_code 0`, `mount_code 0`), fmt/clippy, smoke 99/99.
- Docs: CONFORMANCE (matrix row and output), TECH-DEBT (row).

## Round 226 — P3: minor duplication after the review of 200

- The debt `P3 UI/tests: minor duplication` is closed on all three points.
- **Shared source of attachment types:** new `crates/attachment` (`dshr-attachment`,
  no dependencies, compiles both natively and to wasm) knows `is_image`,
  `is_pdf`, `is_text`, `accepted`, `kind_label`. The server calls `is_text`
  (`fn is_text_attachment` removed), the web shell calls `accepted`/`kind_label`
  (`attachment_accepted`/`attachment_kind` removed along with their tests, the tests
  moved into the crate and stayed the same plus edge cases). Web-specific "pdf without
  media-type is accepted" lives in `accepted` and is covered by a test.
- **`scripts/web-e2e.py`:** eight inline "find a menu item and click it" blocks
  folded into `choose_menu_option(smoke, dt, selector, label, prelude=...)`;
  `prelude` keeps text input and chip click in the same script because the menu
  rebuilds when opened. Also the harness became strict: a missing item
  throws an error (previously a silent `return false` left the UI in a foreign mode —
  this exact flake surfaced on the first run: the chip stayed in Plan, the turn went
  into plan mode, bash got rejected and the approval dialog did not appear), and the chip check
  now waits for a re-render (`wait_until`) instead of reading text in the same tick.
- **`apply_health`/`dispatch_turn`:** instead of 9–10 positional signals —
  `HealthSignals` (built once next to the signals, three call sites
  pass one value) and `TurnSubmission` + `TurnSignals` (one call site,
  literals with named fields). Behavior unchanged.
- Checks: `dshr-attachment` **4**, web **59** (was 61: two tests moved),
  server 11, web-e2e **100/100**, fmt/clippy; `dist` rebuilt and verified
  by an e2e run against the final build.

## Round 227 — P3: chat rendering moved out of `main.rs`

- First slice of the debt `P3 UI: view components of the shell in main.rs`: new
  `crates/web/src/ui/chat_node.rs` (547 lines) and `main.rs` 7092 → **6486** lines.
- Moved: `ChatNodeRow`, `ChatTurnTail`, `ToolCallCard`, `ToolCallList`,
  `ChatReasoning`, `ChatImages`, `ChatNodeRenderer` with `chat_node_renderer`/
  `is_core_chat_kind`/`CORE_RENDERER_PRIORITY`, `chat_node_owner`,
  `copy_node_text` and the renderer choice tests (`renderer_tests`).
- The components already read the snapshot from `expect_context::<UiState>()` and accepted
  only `index`/`turn`, so the move was a code move: neither classes, nor
  `data-*`, nor slot names (`conversation.chat.node`, `chat.turnTail`,
  `chat.assistant-actions`, `message.action`) changed. Visibility:
  `UiState`/`ClientSlot`/`SlotRegion`/`slot_token` became `pub(crate)`.
- Also removed duplicate imports in the head of `main.rs` (`ToolCallView` is now needed
  only by the main module, `diff_line_class`/`Markdown` — by the new one).
- Checks: web **59** (renderer tests move with the module), web-e2e **100/100**
  against the rebuilt `dist`, `cargo check --tests` warning-free;
  `main.rs` still passes the root `fmt` gate (crates/web is outside the workspace,
  the drift in 31 hunks remains as before and is not in this module).
- The remainder of the debt is recorded in TECH-DEBT: composer, settings sections, plugin panels,
  slot frames, `UiState`.

## Round 228 — P3: slot frames moved out of `main.rs`

- Second slice of the debt `P3 UI: view components of the shell in main.rs`: new
  `crates/web/src/ui/slots.rs` (1156 lines), `main.rs` 6486 → **5346** lines.
- Moved: `ClientSlot`, `SlotAnchor`, `ChainInstance`, `UiState`;
  token and id helpers (`encode`, `token_hash`, `sanitize_id`, `frame_dom_id`,
  `registry_token`, `slot_token`, `frame_for_token`); frame protocol reading
  (`field_of`, `number_of`, `read_anchor`, `read_strings`,
  `read_slots`); bridge responses (`post_message`, `post_to_token`,
  `post_action_result`, `post_config_snapshot`, `post_store_result`,
  `store_*`); host state (`host_wide`, `push_theme_all`, `push_host_state_all`);
  `apply_frame_height`; components `SlotFrame`, `NestedSeat`, `ChainHost`,
  `SlotRegion`, `RegistryFrames`, `PanelRegion`; `apply_clients`,
  `refresh_plugin_views`, `registry_order`, `child_slot_keys`,
  `chain_candidates`.
- Same rule: move only. Slot names, classes, `data-*` attributes and
  frame tokens unchanged; `main.rs` includes the module via `use ui::slots::*`,
  `chat_node.rs` imports `UiState`/`SlotRegion`/`slot_token` from the new module.
  Had to open `pub(crate)` fields on `ClientSlot`/`SlotAnchor`/`ChainInstance`/
  `UiState` (previously they were visible crate-wide as private fields of the root
  module) — this is the only visibility change.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check --tests` warning-free; root `fmt` green.
- Remainder of the debt: composer, settings sections, plugin panels, `App` loop;
  `UiState` is still in `slots.rs` (candidate for a separate `ui/state.rs`).

## Round 229 — P3: DTOs and composer modes moved out of `main.rs`

- Third slice of the debt `P3 UI: view components of the shell in main.rs`: `main.rs`
  5346 → **4791** lines.
- **`crates/web/src/ui/api.rs` (405 lines)** — the whole request/response layer and
  small view models: `SessionSummary`/`SessionsResponse`, `UsageView` with
  `format_tokens`, `Message`/`ToolInfo`, `HealthResponse`/`AccountInfo`/
  `UiConfigResponse`, plugin ones (`InstalledPlugin`, `PluginUpdate*`, `UpdateState`
  with `update_state`, ratings/reviews), `ClientHalfInfo`/`ClientsResponse`/
  `LivePlugin`/`PluginStatusResponse`, `SessionHeader`, `FilePreview`,
  `ApprovalInfo`, `QuestionInfo`. Fields became `pub(crate)` because crate modules
  read each other.
- **`crates/web/src/ui/modes.rs` (165 lines)** — `PresetOption`/
  `AccessOption` tables with `preset_options`/`preset_label`/`preset_role`/`preset_icon`,
  `access_label`/`access_available`, `initial_preset`/`initial_access`/
  `store_access`, `sends_on_enter`, `or_dash`, `enabled_by_default`,
  `coding_preset` (the last two are serde defaults for DTOs).
- `apply_health` deliberately stayed in `main.rs`: it is shell logic (reply →
  signals), not data; `api.rs` is pure data, no `leptos`.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check --tests` warning-free, root fmt green.

## Round 230 — P3: network layer and event projection moved out of `main.rs`

- Fourth slice of the debt `P3 UI: view components of the shell in main.rs`: `main.rs`
  4791 → **3910** lines.
- **`crates/web/src/ui/net.rs` (304 lines)** — everything that goes over the network and to
  storage: SSE listener types and `thread_local` slots (`PANEL_LISTENER`
  now `pub(crate)`, `SOURCE`/`SESSION_FEED` inside the module), `close_events`,
  `initial_token`, `merge_session_summary`/`parse_session_feed`/
  `connect_session_feed`, `events_url`, drafts (`DRAFT_PREFIX`, `load_draft`/
  `save_draft`/`clear_draft`), `stored_token`/`store_token` and HTTP wrappers
  (`with_auth`, `get_json`, `post_json`, `put_json`, `patch_json`,
  `delete_request`).
- **`crates/web/src/ui/events.rs` (608 lines)** — event projection and composer
  models: `current_turn`, `push_text`, `running_assistant`,
  `push_tool_start`/`push_tool_end`, `connect_events` (chat SSE), `UiAttachment`
  with `attachment_previews`/`read_attachment_files`, queue
  (`QueuedTurn`, `SessionQueueResponse`, `queued_turn_value`/
  `queued_turn_from_value`), `TodoItemView`/`current_todos`,
  `TurnSubmission`/`TurnSignals`/`dispatch_turn`.
- Imports between modules: `slots.rs` takes `get_json` from `net`, `events.rs` —
  `events_url`/`post_json`/`SOURCE` from `net`, mode tables from `modes` and DTOs
  from `api`. `dock_tests` in `main.rs` include `ToolCallView` explicitly (previously it
  came from the root namespace).
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check --tests` warning-free, root fmt green.

## Round 231 — P3: `UiState`, health and `PackageCard` by module

- Fifth (final structural) slice of the debt `P3 UI: view components of the shell in
  main.rs`: `main.rs` 3910 → **3806** lines.
- **`ui/state.rs` (34)** — `UiState` moved from `slots.rs`: shell state is now
  separate from slot mechanics. `slots.rs` and `chat_node.rs` import it
  from the new module (fields remain `pub(crate)`).
- **`ui/health.rs` (82)** — `HealthSignals` + `apply_health` moved from the root
  into their own module with explicit dependencies (`AccountInfo`/`HealthResponse` from
  `api`, `PRESET_OPTIONS`/`access_available` from `modes`).
- **`ui/plugins.rs` (42)** — `PackageCard` (catalog card) with `PackageHit` and
  `Icon`; also restored `#[component]` on `App`, which got lost when cutting out
  an adjacent block.
- `main.rs` is now `main()`, `App` and `session_matches` plus tests; everything
  else lives in `ui/*`.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check --tests` warning-free, root fmt green.
- The next step on this debt is no longer a move, but splitting the `view!` tree of
  `App` into components with props (sidebar, chat, composer, settings/plugin dialogs);
  that is a separate slice with e2e control.

## Round 232 — C5.6b: secret redaction in the settings descriptor

- C5.6 debt (config engine) advanced: `describe()` no longer returns
  values of fields with `role('secret')`.
- Ported the reference `@deepseek-ai/dsh-settings/src/redact.ts` (sidecar,
  `bootstrap.mjs`): walk the live schemastery node (`object`/`dict`/`array`/
  `union`/`intersect`/`transform`, `meta.role === "secret"`), cut the field from
  `value`, `base` and `user`, plus record positions `secrets: [{path, set}]` with
  path deduplication (field "known even if empty").
- `describe()` now returns `{ns, autoGenerate, schema, value, secrets, base,
  user, revision, applies}` — the form can draw a write-only input without ever
  receiving the secret.
- Checks: sidecar **12** (+1: `settings_descriptors_redact_secret_fields` —
  a live plugin with a `Config` schema and `api_key`; the secret is absent from the
  tool output, `secrets[0]` = `{path:["api_key"], set:true}`, `user` is also cleaned),
  cordis 45, manager 10, server 11, skills 8, smoke 99/99, fmt/clippy.
- C5.6 remainder: legacy import of `settings.yaml`, form page generation,
  schema migrations.

## Round 233 — P3: session list moved from `App` to `ui/sidebar.rs`

- Start of splitting the `view!` tree of `App`: `main.rs` 3806 → **3747** lines,
  new `crates/web/src/ui/sidebar.rs` (97 lines).
- Moved the `<For>` block with the session list: grouping by day, session row,
  rename/delete buttons, slot `sidebar.session.action` with `owner_props`
  `{wide:true|false}`. Classes, keys (`(id, title)` so rename
  re-renders the row) and occurrences unchanged.
- The technique that removed the previous complexity: the list is an **ordinary function**
  `session_list(visible, sessions, current, wide, open, rename, delete) ->
  impl IntoView`, not a `#[component]`. The closures `open_session`/
  `rename_session`/`delete_session` capture only signals, so they are
  `Copy`; only bounds `Copy + Send + Sync + 'static` were needed — conversion to
  `Callback` is unnecessary. The call in `view!` is the expression `{session_list(...)}`.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check` warning-free, root fmt green.
- Remainder: sidebar header/search/actions, chat scroll, composer, settings and
  plugin dialogs.

## Round 234 — P3: sidebar header moved from `App`

- Continuing the split of `App`: `main.rs` 3747 → **3723** lines, `ui/sidebar.rs`
  147 lines. `main.rs` still holds only `App` and `session_matches`.
- Moved `<header class="sidebar-head">` (slot `shell.leading`, toggle,
  brand, Settings, Theme), the `sidebar-new` button and the session search block with
  the clear button. Inline handlers became `open_settings`/`toggle_theme`
  (`Copy` closures in `App`), search became the `query` parameter.
- Signature: `sidebar_head(query, toggle, open_settings, toggle_theme,
  new_session) -> impl IntoView`; all actions are `Copy + Send + Sync`,
  so `view!` children do not need `Callback`.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check` warning-free, root fmt green.
- Remainder: sidebar actions/status/resize, chat scroll, composer, settings and
  plugin dialogs.

## Round 235 — P3: sidebar tail moved from `App`

- The split of `App` continues: `main.rs` 3723 → **3702** lines,
  `ui/sidebar.rs` 198 lines.
- Moved `<SlotRegion region="sidebar.footer" />`, the `sidebar-actions` block
  (Plugins button and Export link with `download`), `sidebar-status`
  (`#status` and `#version` rows) and `sidebar-resize` with a `pointerdown` handler.
  `</aside>` and the `sidebar-drawer-toggle` button stay in the shell because
  a closing tag cannot be given to a separate `view!`.
- Signature: `sidebar_tail(current, token, status, version, sidebar_width,
  resize_start_x, resize_start_width, resizing, open_plugins)` — nine
  parameters, all `Copy` (signals and closure), so `Callback` is not needed.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check` warning-free, root fmt green.
- Remainder: chat scroll (feed, "Load older", turn tail), composer, Settings/Plugins
  dialogs, `session_matches`.

## Round 236 — P3: chat feed moved from `App`

- The split of `App` continues: `main.rs` 3702 → **3664** lines, new
  `crates/web/src/ui/chat_feed.rs` (62 lines).
- `ChatRow` appeared in `ui/chat.rs` (session, index, key, turn, seq,
  message_id, tail) — a feed row instead of an unnamed 7-tuple; `node_rows`
  in `App` builds `Vec<ChatRow>`.
- `chat_feed(rows, current, at_bottom)` renders `#messages`: `on:scroll`
  (recompute `at_bottom` from distance to the bottom), empty hero, slot `chat.flow`,
  `<For>` over rows with `ChatNodeRow`/`ChatTurnTail`; key is `(session, key)`
  so a session switch remounts the feed. Classes, selectors and slots
  unchanged.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check` warning-free, root fmt green.
- Remainder: composer, queue dock, Settings/Plugins dialogs, `session_matches`.

## Round 237 — P3: queue dock moved from `App`

- The split of `App` continues: `main.rs` 3664 → **3559** lines, new
  `crates/web/src/ui/queue_dock.rs` (141 lines).
- The queue block above the composer moved into the module: header with `Clear`,
  `<li data-queue-id>` list with mode/preview/attachment counters and
  ↑/↓/edit/remove buttons. The logic stayed the same — the dock receives signals
  (`queue`, `current`, `prompt`, `preset`, `access`, `attachments`,
  `attachment_note`) and mutates them in place, so `Callback` wrappers and
  handler rewrites were not needed.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`
  (in e2e the queue is checked separately: send/queue, edit returns the text to the
  composer), `cargo check` warning-free, root fmt green.
- Remainder: composer (form, attachments, chips, sending), todo dock, Settings/Plugins
  dialogs, `session_matches`.

## Round 238 — P3: composer moved from `App` (debt closed)

- The last slice of the `App` split: `main.rs` 3559 → **3164** lines, new
  `crates/web/src/ui/composer.rs` (482 lines).
- The whole composer form moved into the module: textarea with auto-grow and
  Enter semantics, attachment strip with chips and drag&drop, file input, mode
  menu (slash search + keyboard) and access menu (including full-access
  confirmation), model selector, context counter, Send/Queue and
  Cancel buttons, slots `composer.actions`/`composer.chain`.
- The module receives 20 signals (`prompt`, `attachments`, `attachment_note`,
  `attachment_next_id`, `busy`, `preset`, `access`, `preset_menu_open`,
  `access_menu_open`, `preset_index`, `server_access`, `full_access_confirm`,
  `full_access_ack`, `visible_presets`, `slash_query`, `providers`,
  `enter_to_send`, `active_model`, `token`, `status`, `usage`,
  `context_window`) and three `Copy` closures (`show_preset_menu`, `send`,
  `cancel`, `save_permission`). Handlers were not rewritten — the same code
  with the same classes and `data-*`.
- The debt `P3 UI: view components of the shell in main.rs` is **closed**: `main.rs`
  7092 → 3164 lines (−55%), it retains `main()`, the `App` composition,
  `session_matches` and tests.
- Checks: web **59**, web-e2e **100/100** against the rebuilt `dist`,
  `cargo check` warning-free, root fmt green.

## Round 239 — C5.6c: generated plugin settings pages

- The debt "form page generation" from C5.6 is closed with a vertical slice:
  - **sidecar**: control tool `__dshr_settings` — `list` returns the same
    `describe()` descriptors (schema/`value`/`secrets`/`revision`/`applies`),
    `update` takes `ns`, `patch` and `expectedRevision`; a stale revision
    returns `{code:"revision", revision}`, an unknown namespace —
    `{code:"missing"}`. Secrets do not enter the descriptor (redaction of round 232),
    so an empty field does not overwrite a saved secret: it simply does not enter
    the patch.
  - **manager**: `CordisManager::settings_namespaces` (walks all running
    sidecars, sorts plugin → ns, a broken plugin hides nothing) and
    `update_settings` with `SettingsError` (`UnknownPlugin`/`UnknownNamespace`/
    `Revision`/`Rejected`/`Transport`).
  - **server**: `GET /v1/plugin-settings` and `POST /v1/plugin-settings`
    (auth like `/v1`, `409` with current revision, `404` for unknown names,
    `400` for a rejected value, `502` for a bridge failure).
  - **web**: `crates/web/src/ui/plugin_settings.rs`, Settings tab →
    Built-in plugins. Parses schemastery `{uid, refs}` (and plain JSON schema)
    into a field tree (string/number/boolean/union-const; nested — JSON text),
    draws secret fields write-only, sends only changed fields with the
    revision, shows "Nothing to save", `409` → "refresh and retry".
    A secret inside a JSON group is accompanied by a warning because editing
    the group replaces it entirely.
- Also fixed plugin identity from a subdirectory: the sidecar receives
  `DSHR_CORDIS_PACKAGE_DIR` (`CordisPluginSpec::package_dir`), so the
  `Config` namespace comes from the package's own `package.json`, not from the
  basename of the working directory (for `entry: nested/plugin.mjs`).
- Checks: sidecar **14** (+2: list/update/409 and package name from a subdirectory),
  `plugins_live` **20** (+1: descriptor, update, 409, 404, auth), web **65**
  (+6: refs graph, plain schema, write-only secret, changed-only patch,
  malformed number/JSON, wire shape), web-e2e **102/102** (+2: page
  draws schema fields and the saved value reaches `settings.json`),
  workspace `cargo test` green, fmt/clippy, `dist` rebuilt
  (`trunk build --release`).
- C5.6 remainder: legacy import of `settings.yaml` and schema migrations.

## Round 240 — Anneal: functional contract boundary

- Ran the pinned Anneal lane on an x86-64 Linux VM
  (`cargo-anneal 0.2.0-alpha.16`, toolchain `19cba5…`): receipt again
  `selected: 1/59 required crate bodies`, theorem
  `Trusted.MirSemantics.UnitTheorem`, `axioms=[propext]`, 0 `sorry`,
  warning `[anti-vacuity: trivial_property]`. That is, the baseline is reproducible,
  and the debt `Specs.property = True` remains.
- The attempt to close this debt hit two real boundaries, both recorded
  instead of weakening the spec:
  1. **`decide_code` does not become an Anneal unit.** Inlining a scalar guard
     (`tool > TOOL_ASK_USER` instead of a call) removes the call obstacle, but
     `AutoProve.autoVerifyAcyclic` for `decide_code` does not reduce to `true`
     (`rfl` in `Proof.lean` fails on `autoVerifyAcyclic … = true`). The change
     was rolled back, `read_only_allowed_code` remains the only unit.
  2. **The guard postcondition requires a manual proof.** Following the
     `tests/corpora/scalar_specs/annotated_id` template (google/anneal), an
     `Executes` proof was assembled step by step (storage-live, argument copy, `Le`, return);
     `u8`/`bool` writes go through `write_i8`/`write_bool` with
     `checkVal_int_iff`/`checkVal_bool_iff`, but the comparison step does not normalize
     with naive `unfold evalStep`/`change` — the goal retains a big `match` on
     `activeFrameBody`/`mkState` that `rfl` will not reduce. It needs
     inversion lemmas from `Reflection.lean` or explicit `change`/`rw` at each step
     (`multi_u32_add`), not `AutoProve`. The experiment was rolled back; `formal/*` and
     `crates/kernels` unchanged.
- An incidental operational finding: the dev build `cargo-anneal 0.0.0-dev`
  generates `Expected.claim` in terms of `UnitTheoremV2`/`CrateV2` and rejects
  v1 `Spec.lean` at spec-preflight; for this repository pinned
  alpha.16 is required.
- Documentation: `TECH-DEBT` (P2 line with the boundary and next step),
  `docs/formal/AUDIT.md` (F9 and clarification of section 5), ADR-051 (the attempt and
  keeping the debt), `formal/anneal/README.md` (concrete next step +
  warning about the dev build).
- Checks: Anneal receipt reproduced; code and formal files unchanged;
  Rust gates unaffected.

## Round 241 — tech debt registry split into sections

- The goal of the round was to make `docs/TECH-DEBT.md` honest: "Open" no longer
  mixes live debts with already closed ones. The registry is split into:
  - **Closed** — 58 short entries (as before), plus a new section
    **Closed (detailed entries)** of 20 lines: 17 Done lines moved from
    "Open", and 2 two-column entries (`skills` and `Config`) that the first
    pass lost due to the 2-column format — restored with a Done mark;
  - **Open** — 6 live P2: projections thread history, C5.6 remainder
    (`settings.yaml`/migrations), Anneal postcondition, config-engine semantics,
    CSP `unsafe-eval` opt-in, PDF/`ttf-parser`;
  - **C-full — owner's decision (ADR-041/042)** — 9 lines reworded
    as a conscious boundary (design-system, SlotMap, host services, C1 routes,
    React pin, etc.);
  - **Deferred / Won't fix / accepted compromises** — 6 lines (NSIS, Windows
    sandbox, notarization, central reviews, CSP opt-in frames, `external`).
- Also marked `Done` three lines that described closed work but
  carried a live priority (`Owner props`/C4.2, `Conformance: market`,
  `UI main.rs`/227–238); the misleading priority "C5 closed" was removed from
  the C-full line.
- Code untouched; verification was re-parsing the registry: all 40 lines
  of the previous "Open" are present exactly once, tables are valid,
  and "Open" no longer contains Done/Deferred/C-full.

## Round 242 — C5.6d: legacy import of `settings.yaml`

- New module `crates/cordis/src/settings_import.rs` converts
  `<home>/cordis/settings.yaml` to `settings.json` **before** the sidecar starts
  (`connect` is called by both `CordisManager` and one-shot commands, so one
  hook is enough):
  - YAML 1.2 via `yaml-rust2`; nested scalars/arrays/null/real,
    anchors resolved by the loader; non-string keys and unresolved `Alias` —
    an explicit error;
  - write is atomic (`.part` + rename), on Unix 0600; the original YAML
    is renamed to `settings.yaml.imported` (with a unique suffix if the
    name is taken), so a repeated start sees `Nothing`;
  - an existing `settings.json` always wins and the YAML is untouched;
  - broken YAML is logged (`tracing::warn`) and does not block plugins.
- Dependency `yaml-rust2 0.13.2` (pure Rust, MIT/Apache-2.0). `cargo deny`
  also caught yanked `serde 1.0.229` (was in the lock before the round): updated to
  `1.0.230`, advisories green again.
- Checks: cordis lib **49** (+4: nested/arrays/null, JSON-wins, broken YAML,
  anchors/sequence), sidecar **15** (+1: YAML layer reaches the plugin's `Config`,
  `settings.json` created, `settings.yaml.imported` in place),
  `cargo test -p dshr-cordis` 49+1+11+15, clippy/fmt, `cargo deny check`.
- Registry: C5.6d — Done; the open C5.6 remainder is now only schema migrations.

## Round 243 — C5.6 closed, configForms scoped-entry fixed

- **Reference check of "schema migrations".** Checked against DSH packages:
  `@deepseek-ai/dsh-settings` 0.0.1-rc.1 (seam `register/describe/update/
  replace/mutate`, no version/migrations), `dsh-settings-file` 0.0.1-rc.3
  (raw sections in one YAML/JSON, comments, atomic write, **no** migration
  API) and `dsh-config-editor` 0.1.7-alpha.1 (profile patches, no migrations).
  `grep -i migrat` across all three — empty. ADR-042 explicitly places
  "the semantics of the DSH configuration engine (schemas, layers, migrations)" among
  what was consciously deferred beyond C5 and marks it **not a debt**. Therefore the
  C5.6/`pluginManager` line is closed as Done: C5.6a/c/d plus C5.5 — done;
  the remaining parity part is reworded as C-full (ADR-042), not left as
  an "eternal P2".
- **Found and fixed a real configForms defect (C5.6b):** the sidecar wrote
  the file under `encodeURIComponent(entry)`, while the server accepted only
  `[A-Za-z0-9._:-]`, so a scoped id (`@scope/name`) was not addressable from
  the web relay. Now both sides use one percent-encoder
  (`config_form_file_name`, `encode_path_segment` in web), whitespace/control
  are rejected, `@scope/name` → `%40scope%2Fname.json`; test
  `config_forms_address_scoped_entries` checks GET/POST and the file on disk.
  The remainder of the C5.6b line — two writers (sidecar directly and server relay) without
  a shared lock; recorded in TECH-DEBT.
- Checks: server `http` config-form tests 3/3 (+1), web 65, `cargo check`
  server/web, dist rebuilt; full workspace/clippy/fmt — before commit.


## Round 244 — projections/thread model reworded as C-full

- The line "Bridge `sessions`/`sessionProjections` — projections simplified, no thread
  history" was checked against the reference, not memory:
  - ADR-042 explicitly places DSH's thread model beyond C5: "DSH thread model —
    subagent sessions are independent"; this is a conscious boundary, not a debt;
  - `@deepseek-ai/dsh-session-turn-outline` 0.1.2-alpha.3 — a projection unit
    (`turnOutline`) over DSH's `sessionProjections` registry; in dshr the bridge returns
    synthetic `sessionStats`/`tokenUsage` from metadata and usage events,
    while message contents/prompts intentionally do not leave the server;
  - live RPC/streaming of projections — part of the C1 remainders (C-full).
- Result: the line moved from "Open" to C-full with rationale and a reference to the
  reference package; no local P2 remains in it. "Open" is now 4:
  Anneal postcondition, configForms two writers, CSP `unsafe-eval` opt-in, PDF.
- Code untouched; verification was re-parsing the registry (4 open lines,
  C-full 11, no duplicates).

## Round 245 — C5.6b: one lock for two configForms writers

- Server (`mutate_config_form`) and the sidecar host half write one document,
  so read-modify-write is serialized by a shared `<file>.lock`:
  - server: `ConfigFormLock` via `create_new` + pid, wait up to 2 s, then
    `503`; the directory is created before acquisition (otherwise the first POST failed with `500`);
  - sidecar: the same sentinel, budget `DSHR_CONFIG_FORM_LOCK_MS` (default
    2 s, 50 ms in tests); when the lock is busy, mutate returns `false` instead of
    writing over it;
  - sidecar **re-reads** the document from disk before mutate and checks
    `expectedRevision` against the real revision, so an external write by the
    host half is not lost; the write is atomic (`tmp-<pid>` + rename).
- Fixed the revision type: the sidecar wrote `revision` as a string, while the server read only
  `u64` (after a sidecar write the fence reset to 0). Now the sidecar writes
  a number, the server accepts both a number and the old string — existing documents
  retain their revision.
- Checks: server `config_forms_*` **4** (+`config_forms_wait_for_the_writer_lock`:
  mutation waits for the lock and completes after release), sidecar **16**
  (+`config_forms_adopt_external_writes_and_share_the_lock`: stale fence,
  adopting an external value, shared lock), web 65, workspace/clippy/fmt.
- Registry: C5.6b line closed; "Open" — 3 (Anneal, CSP, PDF).

## Round 246 — CSP `unsafe-eval` as opt-in, not by default

- `ServerConfig.allow_unsafe_eval` + CLI `--allow-unsafe-eval` (default
  `false`): the flag adds `'unsafe-eval'` only to the `script-src` of the **plugin frame**
  (`client_host_csp` for inline and `asset_host_csp` for assets); the shell is not
  affected. When enabled, `serve` prints a warning; the public
  `/v1/health` returns `unsafe_eval` so the weakening is visible in audits.
- The flag's register is explicit: 20 `ServerConfig` literals in tests/CLI updated;
  `--allow-unsafe-eval` without a value does not affect behavior.
- Checks: `plugin_frame_unsafe_eval_is_opt_in` — default CSP without
  `unsafe-eval` and `health=false`; with the flag — `script-src 'unsafe-inline' blob:
  'unsafe-eval'` and `health=true`; the server unit test for asset CSP updated.
- `@michengai/dsh-archive-manager` can now be run with the flag (it is not
  in conformance n=11); `docs/PLUGINS`, `LIMITATIONS`, `COMPATIBILITY`, `PARITY`,
  `API`, `SERVER` no longer say "deliberately not enabled".
- Registry: CSP line closed; "Open" — 2 (Anneal postcondition, PDF).

## Round 247 — PDF: ttf-parser removed via lopdf 0.48/skrifa

- `pdf-extract 0.12.1` pins `lopdf = "0.42"`, while `lopdf 0.48` has already moved from
  unmaintained `ttf-parser` to `skrifa` (RUSTSEC-2026-0192). Upstream
  `pdf-extract` (master, 09.12.2026) is still on 0.42, so the crate
  is vendored in `vendor/pdf-extract` as is (MIT, `LICENSE`) and the single
  `Cargo.toml` is fixed (`lopdf = "0.48"`).
- One code fix for 0.48: `Document::get_page_content` no longer returns
  `Result`, so `.unwrap()` in `src/lib.rs` was removed. The remaining changes are
  only dependency mechanics; `README.dshr.md` records the origin and
  the update procedure.
- `crates/server` uses a path dependency; `cargo tree -i ttf-parser`
  is empty, `deny.toml` no longer ignores RUSTSEC-2026-0192, `cargo deny check`
  is green without an advisory exception.
- Checks: `text_and_pdf_attachments_reach_the_session` (PDF → text in the
  transcript) passes on lopdf 0.48; workspace tests/clippy/fmt — before
  commit.
- Registry: PDF line closed; "Open" — 1 (Anneal postcondition).

## Round 248 — Anneal: step toward the guard postcondition and the exact boundary

- Built a manual `Executes` proof for `read_only_allowed_code` following the
  `annotated_id` template, accounting for symbolic steps:
  - `write_i8`/`write_bool` via `checkVal_int_iff`/`checkVal_bool_iff`;
  - `evalPrimitiveOperand_move`/`_const` (otherwise `evalPrimitiveOperand` does not
    reduce by `rfl` because of `isPrimitiveReadableTy`);
  - the `Le` step — via `Anneal.LoopInv.evalStatement_assign_binaryOp` and
    `evalRvalue_binaryOp`, not `change`/`unfold evalRvalue`;
  - move semantics fixed: `_2 = Le(move _2, 5)` yields `liveUninitSlot`
    (`immediate none`), not the previous value; `storageDead` then yields
    `.dead`.
- Remaining boundary: the `evalStep` step does not normalize. After
  `unfold mkState; simp [evalStep, bodyProg, activeFrameBody]` the goal still
  contains `match activeFrameBody … with | some body => … | some stmt => …`,
  where `body`/`stmt` are variables, so the `evalStatement` equation is not
  applied by `rw`. The bundle has no "one-frame evalStep" lemma
  (`activeFrameBody = some body` + `getElem?` block/stmt → `evalStep`);
  that is the next concrete step. `--fast-check` reaches this point;
  the proof is not committed, `formal/*` and `crates/kernels` unchanged.
- Registry: the Anneal line is updated with the exact boundary; "Open" remains 1.

## Round 249 — Anneal: guard postcondition proved, tech debt closed

- `Specs.property` is no longer `True`: `Spec.read_only_guard` states that for
  any in-range `u8` the body returns `true` exactly when
  `decodeScalar(code) ≤ 5`. The proof is manual, in `Executes` steps:
  - `write_i8`/`write_bool` via `checkVal_*_iff`;
  - `evalPrimitiveOperand_move`/`_const` (rfl does not go through because of
    `isPrimitiveReadableTy`);
  - the `Le` step — `Anneal.LoopInv.evalStatement_assign_binaryOp` +
    `evalRvalue_binaryOp`, with correct move semantics (`liveUninitSlot`,
    then `.dead`);
  - the missing bridge — local lemma `evalStep_of_single_frame`
    (`activeFrameBody`/`getElem?` block+stmt → `evalStep = evalStatement`),
    closing the `match` wrapper that does not normalize under a symbolic
    frame.
- Full run on x86-64 Linux with pinned alpha.16:
  `status = selected_unit_verified`, `axioms = [propext]`, 0 sorry,
  `spec_warnings = []` (the `trivial_property` warning is gone), 1/59 required
  bodies, `UnitTheorem`. The receipt summary was updated with the actual numbers
  (2 037 replay'ed kernel declarations).
- `decide_code` remains outside Anneal scope: after inlining the guard
  `AutoProve.autoVerifyAcyclic` is not `true` (round 240); its behavior is
  covered by a matrix test and TLA. This is a boundary, not "proved".
- Docs: `formal/anneal/README`, `docs/formal/README`, `AUDIT` (F8/F9 → Closed),
  ADR-051 (guard postcondition proved), TECH-DEBT (last open line →
  Done). Registry: "Open" — **0**.
- Rust unchanged; Rust gates untouched.
