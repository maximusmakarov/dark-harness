[Русский](client-half-parity.md) | English

# Client half: parity with DSH 0.2.2-rc.2

Estimate using the Replica methodology (`replica-diff`): the `client-half-features.csv`
matrix against our iframe bridge. Scoring counts must=3, should=2, could=1, partial —
half, `skip` and our own features are not included.

Matrix: [client-half-features.csv](client-half-features.csv)

## Summary

- **Parity: 98.1 / 100** (53 of 54 points)
- must-haves: **13 of 13** — by Replica rules this is "shippable" (all musts done,
  score 80+, no open S1/S2)
- should: 6 done, 1 partial; could: 1 done in scoring + 4 dshr additions outside
  scoring (deep link, plugin-shipped runtime, shared host module table and
  C-lite React slot components); round 84 added C1 host HTTP routes of plugins,
  round 85 — C2 (design-system shim with 30+ exports and conformance n=11),
  round 86 — C1 hardening (prefix routes, `routes` in status, filter of
  MCP pseudo-tools, loopback-only LAN policy), and round 87 — C1.1
  (bridge `sessions`/`sessionProjections` from the server snapshot), and round 89 — C1.2
  (seat-`inject`, Cordis generators and `configForms` that revived the settings UI
  studio/debugging), and round 91 — C1.3 (generated DSH slot catalog +
  SlotMap registration), and round 92 — C1.4 (host services `webServer`/`ctx.baseUrl`/
  `configForms` per the reference contract), and round 93 — C2.1 (design-system atoms and all 204 icons ported
  from reference sources), and round 94 — C2.2 (full reference port of `Tooltip`:
  placement engine, `ShortcutKeys`, `input-modality`), and round 95 — C2.3 (core
  `Menu`/`MenuItemButton` per reference), and round 96 — C2.4 (reference submenu
  page-layout, 200 ms hover grace and `MenuGroup`/`observeStickyMenuGroups`), and
  round 97 — C2.5 (reference `JsonBlock` and API-compatible dependency-free
  `MarkdownText` subset), and rounds 98–101 — C2.6 (submenu mechanics),
  C3.1 (store seats) and C1.5 (fallback routes) plus ownerProps plumbing,
  and round 102 — C4.1 (shell chat/turn model, real owner shares and
  chain election by `select(ownerProps)`) — all
  in the same row;
  no new scoring rows, additions are still `original=no`
- intentionally out of scope (`skip`): the full React component contract, injection into
  the shell DOM, external modules (`dsh.client.external`) — a consequence of ADR-013 §5, not
  incomplete work. C-lite (rounds 79–85; conformance n=11 — target ADR-013 §6 of 8–12
  real plugins reached with room to spare) gives partial React compatibility for simple
  UI plugins outside scoring; the path to full compatibility — [ADR-040](../adr/040-react-client-half.en.md)
  (Proposed: C-full after C-lite, owner decision)

Arithmetic by documented weights (13 must, 7 should, 1 could; one should —
partial, i.e. half):

| Component | Points | Maximum |
|---|---|---|
| must done: 13 × 3 | 39 | 39 |
| should done: 6 × 2 | 12 | 12 |
| should partial: 1 × 2 × ½ | 1 | 2 |
| could done: 1 × 1 | 1 | 1 |
| **Total** | **53** | **54** |

53 / 54 = 98.15 → **98.1**. It is not exactly 100 because of the single partial should:
the module-table bundle executes, React from the host is now available opt-in
(`dsh.client.host_modules`, round 78), and round 79 added a partial
design-system shim, but a full DSH module table (full design-system, React shell
context) is still missing.

The round 77 row `Plugin-shipped runtime/module table (bring your own React)` —
is a **dshr addition** (`original=no`, like the deep link): the enabler `dsh.client.runtime`
lets the half bring its own module table and, for example, a bundled React.
Such rows are not included in scoring, so parity does not change — the same 53 of 54.
If the row were counted as an original feature, it would be 54/55 = 98.18 → 98.2; in the matrix
it is intentionally marked `original=no`.

The round 78 row `Shared host module table (React served by the host)` — is also a
**dshr addition** (`original=no`): the half optionally takes React and the module
table from the host, the host page loads one versioned immutable artifact
`/v1/runtime/react-18.3.1.js` instead of embedding ~140 KB into each page.
Scoring does not change: must 13/13 (39 of 39), should 6 done (12 of 12) and
1 partial (1 of 2), could 1 done (1 of 1) — **53 of 54 = 98.15 → 98.1**.

The round 79 row `React component slots with host hooks/services + partial
design-system` — is also a **dshr addition** (`original=no`, like the previous
runtime rows): with host React the half registers a React slot-contract component
(`ctx.slots.register(entry, Component)`), the bridge holds one React root per frame,
the component receives host hooks (`useTheme`/`useSession`/`useSessions`/`useHostState`)
and `wide` (currently always true), `ctx.get('sessions')` exposes a subset of the reference
service, and the shared runtime publishes a partial independent design-system shim
`@deepseek-ai/dsh-client-ui-primitives`; conformance — the real MIT plugin
`@kt11/dsh-deepseek-balance@0.2.1`. Scoring does not change, the arithmetic is the same:
must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and 1 partial
(1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) — **39 + 12 + 1 + 1 = 53 of
54 = 98.15 → 98.1**. If the row were counted as an original feature, it would be
54/55 = 98.18 → 98.2; therefore it is intentionally marked `original=no`. The
`React component model` row in the matrix remains must/`skip`: C-lite is not a full
React contract (slot catalog and `SlotCore` rules — `kind`/`scope`/standard-kit,
registration, shadowing winners, `children`/deferred inject — were closed in C1.3,
round 91, but chain select dispatch, hoc nesting, store seats and ownerProps
from real shell sites remain; there is no full design-system and React shell context).

Round 80 extended **the same row** C-lite without adding new scoring rows:
bridge services the reference plugins rely on — `ctx.get('slots')`
(slot registry with `entries(key)`), `ctx.get('locale')` (minimal
`{active: "en", locale: "en"}`) and `ctx.inject(deps, callback)` (callback only
when all dependencies are resolved, so optional
`betterSidebar`/`sidebarRight`/`webTerminals` are not mounted), plus the
`window.__DSHR_LAST_ERROR__` diagnostic — and a second conformance plugin `dsh-remote@1.1.2`
(MIT, upstream client half unchanged, sha256 in `package.json`).
The row is still a **dshr addition** (`original=no`, could/yes), so the
arithmetic does not change: must 13/13 (13 × 3 = 39 of 39), should 6 done
(6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of
1) — **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If the bridge services or the
second plugin were counted as original features, the denominator would grow; in the matrix
the row is intentionally marked `original=no`.

Round 81 extended **the same row** C-lite without adding new scoring rows:
the React contract of the bridge accepted `React.memo`/`forwardRef` types (objects with `$$typeof`,
not only functions), keyed registrations without `id` received unique ids
`<slot>:<key>`, `ctx.get('slots').entries(key)` — the reference form with `component` and
`options`, `ctx.locale.register(ns, dicts)` + `t()` in component props and
`ctx.interval`/`ctx.timeout`, torn down together with the frame; the primitives shim grew to
7 components (`JsonBlock`/`MarkdownText`), and conformance — to n=4
(`@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`). The row
is still a **dshr addition** (`original=no`, could/yes), there are no new rows in the matrix,
so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39), should 6 done
(6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1)
— **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. The accumulated dshr additions (deep
link, plugin-shipped runtime, shared host module table, C-lite) are still
`original=no`, so the denominator does not grow.

Round 82 extended **the same row** C-lite without adding new scoring rows:
conformance grew to n=6 — vendored `dsh-session-superagent@0.10.12` (MIT,
upstream client half unchanged, sha256 in `package.json`) commits the
composer dock (`conversation.composer.dock`), and `dsh-mnemon@0.5.46` (a large
multi-region plugin, the same vendored fixture scheme) activates, publishes slots
and verifies its own shadow registrations through the reference slot surface
(`ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`) added in round 81 —
no bridge changes were needed. The row is still a **dshr addition**
(`original=no`, could/yes), there are no new rows in the matrix, so the arithmetic does not
change: must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and
1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. The accumulated dshr additions (deep
link, plugin-shipped runtime, shared host module table, C-lite) are still
`original=no`, so the denominator does not grow.

Round 83 extended **the same row** C-lite without adding new scoring rows:
conformance grew to **n=9** — target ADR-013 §6 (8–12 real plugins)
reached. Vendored MIT plugins with unchanged upstream client half
(sha256 in `package.json`, host halves are stubs):
`@99galaxy/dsh-plugin-market@1.2.2` (`sidebar.panellist` → region
`sidebar.footer`, `react` only), `dsh-plugin-codegraph-panel@0.6.5` (panel
`settings.section`, upstream `immediately: true`, `react` only) and
`@goodandready/dsh-plugin-notify@0.4.9` (`plugins.item`/`plugins.row.config` →
region `plugins.detail`, primitives + react). All three activate, publish
slots and leave no errors; smoke mounts the market sidebar frame. The row
is still a **dshr addition** (`original=no`, could/yes), there are no new rows in the
matrix, so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39),
should 6 done (6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done
(1 × 1 = 1 of 1) — **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If the three
new plugins or reaching the target range were counted as original features,
the denominator would grow; in the matrix the row is intentionally marked `original=no`.
The accumulated dshr additions (deep link, plugin-shipped runtime, shared host
module table, C-lite) are still `original=no`, so the denominator does not grow.

Round 84 extended **the same row** C-lite without adding new scoring rows:
host HTTP routes of plugins started working end-to-end (**C1**). The sidecar brings up a
loopback-only HTTP server (`127.0.0.1`, random port, per-process token), the half
registers routes via `ctx.inject(['webServer'])`/`webServer.register({name,
kind: 'exact'/'prefix', path, handler})`, the manager reads the internal `__dshr_routes`
(`__dshr_*` tools are filtered from the registry) and exposes `http_route(path)`, and
the dshr server proxies only allowlist paths (method/query/body, request ≤ 1 MiB,
response ≤ 8 MiB, timeout 15 s, permissive CORS for opaque-origin frames, reserved
and unknown paths → 404). Frames with `host_modules` received `connect-src <origin
of the server>` — without this the plugin's browser fetch to its route did not pass;
frames without `host_modules` remain network-free. The real host half
`@kt11/dsh-deepseek-balance` is no longer stubbed (upstream is vendored verbatim,
host sha256 `8771ae90…`, client sha `f0a4080…` unchanged), and smoke through the plugin
frame checks its JSON: `/dsh-balance/deepseek` → `500 {ok:false,
code:"not-configured"}` without a key, `/dsh-usage/sessions?tz=UTC` → `200` with JSON and
a `sessions` array, unknown path → dshr 404. The row is still a
**dshr addition** (`original=no`, could/yes), there are no new rows in the matrix, so
the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39), should 6 done
(6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1)
— **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C1 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked `original=no`.
The accumulated dshr additions (deep link, plugin-shipped runtime, shared host module
table, C-lite) are still `original=no`, so the denominator does not grow.

Round 85 extended **the same row** C-lite without adding new scoring rows:
the design-system shim grew from 7 to 30+ exports based on actual imports of real
plugins — components `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`, `Menu`,
`MenuSurface` (forwardRef container), `Modal`, `Toast`, `SegmentedControl`,
`SegmentedTabs`, `DisclosureRow`, `PathLabel`, `TextShimmer` (the former
`Button`/`StateDot`/`Tooltip`/`Icon`/`Spinner`/`JsonBlock`/`MarkdownText`
are preserved, `Tooltip` became `forwardRef`), named `Icon*` components with
SVG glyphs and a Proxy fallback for unknown names, `writeClipboard`
(navigator.clipboard + execCommand fallback) and hooks `useAnchoredPosition` /
`useDismissOnOutsidePointer`. Conformance grew to **n=11**: vendored
`dsh-plugin-debugging@0.8.1` (MIT, client sha256 `9b828160…`) and
`dsh-plugin-studio@0.3.1` (MIT, client sha256 `1194c18b…`) — upstream client
halves unchanged, host halves are stubs; both activate without errors, but
their settings UI was gated by host services `pluginManager`/settings and remained
unmounted until C1.2 (normal degradation, as with `dsh-remote` with optional
services). Smoke (79/79) adds two checks: the tree of all modeled
primitives renders in a host-React frame (12 text markers, portal
Menu/Modal/Toast), and real contributions of `dsh-plugin-notify`/`dsh-mnemon` mount
in the Plugins dialog without `__DSHR_LAST_ERROR__`. The row is still a
**dshr addition** (`original=no`, could/yes), there are no new rows in the matrix,
so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39), should 6 done
(6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1)
— **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C2 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked `original=no`.
The accumulated dshr additions (deep link, plugin-shipped runtime, shared host module
table, C-lite) are still `original=no`, so the denominator does not grow.

Round 86 extended **the same row** C1/C-lite without adding new scoring
rows: C1 hardening. `webServer.register` accepts `kind: "exact"` and
`kind: "prefix"` (exact wins, among prefixes — the longest; the same in
`CordisManager::http_route` and the fallback proxy), `GET /v1/plugins/status` returns
per-plugin `routes` — a live table of host routes next to `tools`,
MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/
`get_prompt`) are filtered from the plugin's tool registry, and plugin routes
when bound outside loopback respond 403 unless
`--allow-lan-plugin-routes` (`ServerConfig.allow_plugin_routes_lan`) is explicitly passed — this
closes the previously recorded debt "routes public as DSH / LAN exposure". The row
is still a **dshr addition** (`original=no`, could/yes), there are no new rows in the
matrix, so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39),
should 6 done (6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done
(1 × 1 = 1 of 1) — **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If the
C1 hardening were counted as an original feature, the denominator would grow; in the matrix the row
is intentionally marked `original=no`. The accumulated dshr additions (deep link,
plugin-shipped runtime, shared host module table, C-lite) are still
`original=no`, so the denominator does not grow.

Round 87 extended **the same row** C1/C-lite without adding new scoring
rows: the `sessions`/`sessionProjections` bridge (**C1.1**). The server writes
`<home>/cordis/host.json` (`{url, token}`) and publishes
`GET /v1/internal/session-snapshot` — recent ≤50 sessions (id/title/created_at/
model/turns/steps and usage events assistant/turn/step/tokens; message contents
and prompts do not leave the server; 404 without a configured token, 401 on
an invalid `x-dshr-internal-token`). The sidecar receives the path via
`DSHR_HOST_BRIDGE`, every 5 s (unref timer) refreshes the snapshot and translates it
into DSH-shaped services: `ctx.get('sessions')` (`list()`/`get(id)`,
`header.createdAt` in epoch ms, a DSH-shaped `log` with `request/context`,
`session/title`, `assistant/message` with `usage`) and
`ctx.get('sessionProjections')` (`snapshot(session).values`: `sessionStats`
turns/steps/`llmMs`=0 and `tokenUsage`). As a result, the usage routes of the real
`@kt11/dsh-deepseek-balance` (`/dsh-usage/sessions`) list actual dshr sessions
and compute totals — smoke queries the route from the plugin frame and
requires `sessions` ≥ 1 and totals (`plugins_live` 16, smoke 80/80). The row
is still a **dshr addition** (`original=no`, could/yes), there are no new rows in the
matrix, so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39),
should 6 done (6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done
(1 × 1 = 1 of 1) — **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C1.1
were counted as an original feature, the denominator would grow; in the matrix the row is intentionally
marked `original=no`. The accumulated dshr additions (deep link, plugin-shipped
runtime, shared host module table, C-lite) are still `original=no`, so the
denominator does not grow.

Round 89 extended **the same row** C1/C-lite without adding new scoring
rows: **C1.2** — seat-`inject`, Cordis generators and `configForms`.
Slot registration can give the component props via a factory
`inject: () => ({...})` (a factory error degrades the component, but not the plugin);
`ctx.slots.inject`/`ctx.inject`/`ctx.effect` accept `function*` — the body
runs, `yield` disposers are removed in reverse order (this
unblocked `dsh-plugin-studio`, which registers tabs with a generator);
`ctx.get('configForms')`/`ctx.configForms.get(entryId)` returns the form
`{getSnapshot, subscribe, mutate(ops, revision)}` with a stable snapshot
(`useSyncExternalStore` requirement) and a revision contract, while the form in the frame
is in-memory and writable (edits do not survive a frame reload), and for host halves
the bootstrap writes the file variant `<home>/cordis/config-forms/<entry>.json`.
As a result, the settings UI of `dsh-plugin-studio@0.3.1` (real tabs in Settings,
`settings.plugins.tab`, its own CSS, honest error states with stub
host routes) and `dsh-plugin-debugging@0.8.1` (a card in Plugins,
`plugins.bundle.config`, toggle + Save via `configForms`) actually renders, rather than remaining inert; smoke 82/82 (+2), bridge harness 90 (+3).
The row is still a **dshr addition** (`original=no`, could/yes), there are no new rows in
the matrix, so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39),
should 6 done (6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done
(1 × 1 = 1 of 1) — **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C1.2
were counted as an original feature, the denominator would grow; in the matrix the row is intentionally
marked `original=no`. The accumulated dshr additions (deep link, plugin-shipped
runtime, shared host module table, C-lite) are still `original=no`, so the
denominator does not grow.

Round 91 extended **the same row** C1/C-lite without adding new scoring
rows: **C1.3** — the slot contract per the reference catalog. The slot catalog
is generated from `deepseek-ai/deepseek-harness` (`packages/extensions/
cordis-client-runner/src/client/slot-catalog.ts`, commit `39163dd`) — 122 slots
with `kind` (single 45 / list 48 / keyed 22 / chain 4 / hoc 3), `scope`
(root 57 / session 60 / session-maybe 5), framework standard-kit and
an `inject` flag (`crates/cordis/src/slot-catalog.json`, the host page publishes it
as `window.__DSHR_SLOT_META__`). Registration repeats reference `SlotCore`:
undeclared throws (except dshr extension spaces), `keyed`/`list`/`hoc`/
`chain` require `key`/`id`/`id`/`select`, re-registration into a cell at the
same `priority` throws, a different `priority` shadows (lowest renders),
`children` declarations live and are cascade-removed with the entry (this
unblocked `dsh-mnemon`'s own slots — `mnemon.component.*`),
`ctx.slots.inject` waits for the slot declaration, the shell receives only
shadowing winners, and props are assembled as standard-kit → seat `inject` →
`ownerProps` from `window.__DSHR_FRAME__.ownerProps` → `t`; added
`ctx.slots.spec(key)`. Checks: bridge harness 98 (+8: undeclared/keyed/chain/
duplicate throws, single shadowing, catalog standard kit, `ownerProps`, plain
values), smoke 82/82 (no new checks — real plugins already follow
reference rules; synthetic fixtures received a mandatory `key`, the dictionary —
124 keys including 2 legacy), workspace 365 + 3 ignored. Boundaries: `chain` is not
dispatched by `select` (mounted as layers), `hoc` does not nest `children`
between frames, store seats (`PropsStore`/`BoundActions`) and mounted session
models are absent, ownerProps is supplied only by the frame seam (harness/shell
extensions). The row is still a **dshr addition** (`original=no`, could/yes),
there are no new rows in the matrix, so the arithmetic does not change: must 13/13
(13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and 1 partial
(1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C1.3 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked
`original=no`. The accumulated dshr additions (deep link, plugin-shipped runtime,
shared host module table, C-lite with all C1/C2/C1.1/C1.2 extensions) are still
`original=no`, so the denominator does not grow.

Round 92 extended **the same row** C1/C-lite without adding new scoring
rows: **C1.4** — host services per the reference contract. `webServer` was aligned with
`packages/host/webserver/src/index.ts`: exact and prefix tables are independent,
a duplicate `(kind, path)` throws `webserver: duplicate <kind> route`, the path must
be an absolute pathname without a trailing `/`, `?` and `#` and must not overlap
reserved dshr API prefixes, `getOrigin()`/`port`/`protocol` return the dshr server origin
from `<home>/cordis/host.json` (host-bridge), not the loopback port of the
sidecar proxy, and `registerFallback`/`registerUpgrade` are not supported in the sidecar and
throw an explicit error. `ctx.baseUrl` is a reference Cordis loader-context property:
the `file://` URL of the plugin package root, needed by host halves (for example,
`dsh-plugin-studio`) for path resolution. `configForms` was aligned with
`config-form-types.ts`: the snapshot is exactly
`{status, value, base, user, revision: number, writable}` with stable
identity between reads, `mutate(ops, expectedRevision?)` with atomic
`set`/`unset` and a numeric revision fence, helpers `set(field, value)`/`unset(field)`;
the form in the frame is in-memory (edits do not survive reload), while host halves have a
file at `<home>/cordis/config-forms/<entry>.json`. Checks: bridge harness 102 (+4:
form contract, stable snapshot, set with numeric revision, unset), server
`plugins_live` 16 (the proxy test extended with duplicate-route and trailing-slash
rules), smoke 82/82, workspace 365 + 3 ignored. Boundaries: `registerFallback`/
`registerUpgrade` are not supported, browser `configForms` is not persisted across
reload, there is no live RPC settings mirror; the remainder of reference work is the real
port of `ui-primitives` from `packages/client/ui-primitives` (the next candidate),
store seats/renderer, chain dispatch/hoc nesting and ownerProps from real
shell sites. The row is still a **dshr addition** (`original=no`, could/yes),
there are no new rows in the matrix, so the arithmetic does not change: must 13/13
(13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and 1 partial
(1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C1.4 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked
`original=no`. The accumulated dshr additions (deep link, plugin-shipped runtime,
shared host module table, C-lite with all C1/C2/C1.1/C1.2/C1.3 extensions)
are still `original=no`, so the denominator does not grow.

Round 93 extended **the same row** C1/C-lite without adding new scoring
rows: **C2.1** — design-system atoms and all 204 icons were ported from
reference sources. `crates/server/assets/runtime/primitives.js` was rewritten per
`deepseek-ai/deepseek-harness` @ `39163dd`,
`packages/client/ui-primitives/src`: `Button` (variants
primary/ghost/outline/toolbar, sizes md/sm, leading icon, forwardRef), `Input`,
`Switch` (role switch, `aria-label`), `Checkbox` (native input + label,
`data-modal-autofocus`), `Tag` (`data-tone`), `Pill`, `SegmentedControl`
(tablist + indicator, roving tabindex, walk-keys, `<id>-<value>`/`-panel`),
`SegmentedTabs`, `DisclosureRow` (`expandOnRowClick`/`previewChevron`/
`collapsedContent`/`headerAccessory`/running shimmer), `TextShimmer`, `StateDot`
(done/warning/ongoing/error/idle, SVG spinner, `appearance: "step"`), `PathLabel`,
`Toast` (portal, `role=alert`, `holdMs`+fade), `Modal` (portal, mask, Escape,
focus), `Menu`, `MenuSurface` (forwardRef, `data-menu-material`/`phase`),
`Tooltip` (cloneElement anchor); all **204** `Icon*` are generated from upstream
`icons/artwork.ts` (exact SVG paths, stroke regular 1 / medium 1.3, inline instead of
a document sprite, Proxy fallback for future names); styles — reference
`--dsw-alias-*` tokens with fallbacks; synthetic fixtures were aligned with
reference contracts (`StateDot state:"done"`, `Tooltip` element-child), while
the C2 probe checks structural features (`role=switch`/`aria-label`,
`data-tone`, tablist tabs, `svg` count, `label.dshr-checkbox`, path-label
`textContent`). dshr extensions not part of the reference port: `Spinner`,
simplified `MarkdownText`/`JsonBlock` (upstream requires shiki/katex/mdast) and
`useAnchoredPosition`; `writeClipboard`/`useDismissOnOutsidePointer` were ported
per reference algorithms. Checks: smoke 82/82 (two consecutive runs), bridge
harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 + 3 ignored
(desktop 21 — 386 total), web-e2e 16/16; the shared runtime artifact grew from 176,725
to **375,894 bytes**. Boundaries: full `Menu` (submenu/focus) and `Tooltip`
(placement) are not ported, `MarkdownText`/`JsonBlock` are simplified; store
seats/renderer, chain dispatch/hoc-nesting and ownerProps from real shell sites
remain C-full. The row is still a **dshr addition** (`original=no`,
could/yes), there are no new rows in the matrix, so the arithmetic does not change:
must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and 1 partial
(1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C2.1 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked
`original=no`. The accumulated dshr additions (deep link, plugin-shipped runtime,
shared host module table, C-lite with all C1/C2/C1.1/C1.2/C1.3/
C1.4/C2.1 extensions) are still `original=no`, so the denominator does not grow.

Round 94 extended **the same row** C1/C-lite without adding new scoring
rows: **C2.2** — the last simplified atom of C2.1 was brought to a full
reference port. `Tooltip` repeats `packages/client/ui-primitives/src/
Tooltip.tsx`: the label resolver is evaluated only on show; independent
hover/focus triggers with `delayMs`/`focusDelayMs`; `openOnClick` pinning with
outside-pointer/Escape/Tab dismiss; `onlyWhenClipped`, `maxWidth`, `portal`,
`data-side`/`data-pinned`, nested suppression via context, `aria-describedby`
on pinning, pointer-modality (focus after pointer does not raise the bubble),
touch hover excluded, forward ref through the anchor clone. `tooltip-placement.ts`
is ported as is: requested side → opposite → perpendicular, viewport clamp,
overflow fallback; `input-modality.ts` (`data-input-modality`,
`pointerModality`) and `ShortcutKeys` (keycaps with `+` separators) are ported and
exported, and the C2 probe is extended with a `Tooltip` node in the synthetic fixture
(`ShortcutKeys` is rendered inside the Tooltip). Checks: smoke 82/82, bridge harness 102, cordis lib 26,
server `plugins_live` 16, workspace 365 + 3 ignored (desktop 21 — 386 total),
web-e2e 16/16; the shared runtime artifact grew from 375,894 to **387,613 bytes**.
Boundaries: full `Menu` (submenu/focus) is still not ported,
`MarkdownText`/`JsonBlock` are simplified (upstream requires shiki/katex/mdast); store
seats/renderer, chain dispatch/hoc-nesting and ownerProps from real shell sites
remain C-full. The row is still a **dshr addition** (`original=no`,
could/yes), there are no new rows in the matrix, so the arithmetic does not change:
must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and 1 partial
(1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C2.2 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked
`original=no`. The accumulated dshr additions (deep link, plugin-shipped runtime,
shared host module table, C-lite with all C1/C2/C1.1/C1.2/C1.3/
C1.4/C2.1/C2.2 extensions) are still `original=no`, so the denominator does not grow.

Round 95 extended **the same row** C1/C-lite without adding new scoring
rows: **C2.3** — `Menu`/`MenuItemButton` were rewritten per the reference core
`packages/client/ui-primitives/src/Menu.tsx`/`MenuRow.tsx`: data `items` and
component `MenuItemButton`, separators/labels, `reserveIcon` columns
(contextual), selection `check`/`fill`, `danger`/`current`, disabled reason
via reference `Tooltip`, `shortcut` + `ShortcutKeys`, `children` rows and
a `footer` group, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/`describedby`/
`keyshortcuts`/`current`), `dense`/`compact`, portal positioning by
anchor-rect (`minWidthFromAnchor`/`anchorPoint`/`align`/`side`) and
the contextual attribute; keyboard walk (Arrow/Home/End with roving focus, Escape
closes and returns focus via `focusWithoutRing`, Tab "settles" a row /
Shift+Tab leaves, `autoFocus`), one-level submenu on hover/ArrowRight with
closing on ArrowLeft/Escape/selection, outside-pointer dismissal + closing on
blur in the iframe, `closeOnPointerLeave` with 200 ms grace (`usePointerGrace`);
exported `MenuItemButton`, `MENU_TRANSITION_MS`, `usePointerGrace`,
`focusWithoutRing`, `isMobileDevice`. Checks: smoke 82/82, bridge harness 102,
cordis lib 26, server `plugins_live` 16, workspace 365 + 3 ignored (desktop 21 —
386 total), web-e2e 16/16; the shared runtime artifact grew from 387,613 to
**405,323 bytes**. C2.3 boundaries: the full upstream submenu machinery
(`useMenuSubmenu`: single-panel back-page, inter-level hover grace) and
`MenuGroup`/`observeStickyMenuGroups` are not ported (closed in C2.4 — the next
paragraph); `MarkdownText`/`JsonBlock`
are simplified (upstream requires shiki/katex/mdast), store seats/renderer, chain
dispatch/hoc-nesting and ownerProps from real shell sites remain C-full.
The row is still a **dshr addition** (`original=no`, could/yes), there are no new rows
in the matrix, so the arithmetic does not change: must 13/13 (13 × 3 = 39 of 39),
should 6 done (6 × 2 = 12 of 12) and 1 partial (1 × 2 × ½ = 1 of 2), could 1 done
(1 × 1 = 1 of 1) — **39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C2.3
were counted as an original feature, the denominator would grow; in the matrix the row is intentionally
marked `original=no`. The accumulated dshr additions (deep link, plugin-shipped
runtime, shared host module table, C-lite with all C1/C2/C1.1/
C1.2/C1.3/C1.4/C2.1/C2.2/C2.3 extensions) are still `original=no`, so the denominator
does not grow.

Round 96 extended **the same row** C1/C-lite without adding new scoring
rows: **C2.4** — reference submenu page-layout and `MenuGroup`. Submenu placement
repeats `packages/client/ui-primitives/src/menu-submenu-position.ts`:
if the child card fits beside the parent (right or left) — it is a
side card, otherwise the single-page layout turns on: child rows replace the
parent page, above a non-selecting back-row (`data-menu-back`,
chevron-left, `submenuBackLabel` or the parent's label) + separator, and
Escape/ArrowLeft return to the parent page with focus on the parent
row. Focus contract: hover opens the submenu without stealing focus, while
ArrowRight/click focus the first child row. Between the parent and child
cards a 200 ms hover grace applies — moving the cursor into the child cancels the
scheduled close (`cancelSubmenuClose`). `MenuGroup` +
`observeStickyMenuGroups` are ported per `MenuGroup.tsx`: `section[role=group]`
with `aria-labelledby`, attributes `data-menu-group`/`data-menu-group-start`/
`data-menu-group-heading` and a sticky heading (`data-stuck`) via
IntersectionObserver/ResizeObserver. The C2 probe now renders `MenuGroup` and
a submenu parent and requires `menuRows >= 3`. Checks: smoke 82/82, bridge
harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 + 3 ignored
(desktop 21 — 386 total), web-e2e 16/16; the shared runtime artifact grew from
405,323 to **415,972 bytes**. Boundaries: the detailed `useMenuSubmenu` mechanics
of focus-transition/page-anchor remain simplified (we have CSS/JS positions);
`MarkdownText`/`JsonBlock` are simplified as of C2.4 (upstream requires
shiki/katex/mdast; closed in C2.5 — below),
store seats/renderer, chain dispatch/hoc-nesting and ownerProps from real
shell sites remain C-full. The row is still a **dshr addition**
(`original=no`, could/yes), there are no new rows in the matrix, so the arithmetic does not
change: must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and
1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C2.4 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked
`original=no`. The accumulated dshr additions (deep link, plugin-shipped
runtime, shared host module table, C-lite with all C1/C2/C1.1/
C1.2/C1.3/C1.4/C2.1/C2.2/C2.3/C2.4 extensions) are still `original=no`, so the
denominator does not grow.

Round 97 extended **the same row** C1/C-lite without adding new scoring
rows: **C2.5** — reference `JsonBlock` and an API-compatible `MarkdownText`
subset. `JsonBlock` is ported from
`packages/client/ui-primitives/src/markdown/JsonBlock.tsx`: collapsible (▾/▸),
props `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20,000 characters with
a "truncated" tail and safe `JSON.stringify` with a fallback to `String`.
`MarkdownText` received the reference props surface
(`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/
`textInteractionSource`) and a dependency-free renderer of a GFM subset:
headings 1–6, paragraphs, ul/ol, fenced code, blockquote, hr, inline
`code`/`**bold**`/`*italic*`/`~~strike~~`, links and images only
`http(s)`/`mailto` (unsafe protocols `javascript:`/`data:` are dropped;
relative images are not rendered), raw HTML is not rendered, `variant="compact"` gives
`data-markdown-variant`/`data-text-interaction-source`. The C2 probe renders
`MarkdownText` (heading, bold, fenced code, link) and `JsonBlock` (expanded
JSON) and checks DOM/text. The upstream stack (micromark/mdast, shiki, KaTeX,
footnotes, incremental streaming) is **not** ported — `MarkdownText`
remains a subset. Checks: smoke 82/82, bridge harness 102, cordis lib
26, server `plugins_live` 16, workspace 365 + 3 ignored (desktop 21 — 386 total),
web-e2e 16/16; the shared runtime artifact grew from 415,972 to
**424,801 bytes**. The row is still a **dshr addition**
(`original=no`, could/yes), there are no new rows in the matrix, so the arithmetic does not
change: must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and
1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. If C2.5 were counted as an original
feature, the denominator would grow; in the matrix the row is intentionally marked
`original=no`. The accumulated dshr additions (deep link, plugin-shipped
runtime, shared host module table, C-lite with all C1/C2/C1.1/
C1.2/C1.3/C1.4/C2.1/C2.2/C2.3/C2.4/C2.5 extensions) are still `original=no`, so the
denominator does not grow.

What remains from should (does not block):

| Feature | State | How it differs |
|---|---|---|
| Bundles built for the reference module table | partial | the shim `__ModuleLoader__.load({id, factory})` executes `factory` and `apply(ctx)`; `require` resolves modules from `dsh.client.runtime` if the half published them (in the PoC — React 18.3.1), or from the host shared runtime if the half optionally declared `dsh.client.host_modules` (React 18.3.1 + jsx shims + design-system primitives `@deepseek-ai/dsh-client-ui-primitives`, since round 93 (C2.1) ported from reference: atoms and all 204 icons; since round 94 (C2.2) — full `Tooltip`; since round 95 (C2.3) — core `Menu`/`MenuItemButton`; since round 96 (C2.4) — reference submenu page-layout, 200 ms hover grace and `MenuGroup`/`observeStickyMenuGroups`; since round 97 (C2.5) — reference `JsonBlock` and API-compatible dependency-free `MarkdownText` subset, while the upstream markdown stack (micromark/mdast, shiki, KaTeX, footnotes, streaming) is not included, and the detailed `useMenuSubmenu` focus-transition/page-anchor mechanics remain simplified). There is no full DSH module table (full design-system, React shell context) — this is the only unclosed should feature, which is why the score is 98.1, not 100 |

Rounds 98–101 extended **the same row** C1/C-lite without adding new
scoring rows: **C2.6** — submenu mechanics (side-card vs single-page
is chosen by the measured width of the child card, the submenu is positioned
`fixed` with flip/clamp against the parent card, keyboard is routed
through `activeList`, Escape/ArrowLeft return focus to the parent and close the
submenu, 200 ms hover grace between levels, hovering another row collapses the submenu,
`data-menu-back`/`submenuBackLabel`), **C3.1** —
store seats (`@deepseek-ai/dsh-client-store` in the shared module table:
`createSnapshotStore`/`defineStore`/`shallowEqual`; `store: handle|factory` in
slot registration, a framework-owned instance per scope-key, the component gets
`useStore(selector, eq)` and baked `actions`, the inject factory gets
reference arguments `(sessionId, actions)`; draft is a plain deep copy, `persist` since round 220 (C3.2) is persisted via the shell into page storage), **C1.5** — fallback routes (`webServer.registerFallback`,
one place, a second owner throws; dshr proxies only
non-reserved unmatched paths; `registerUpgrade` remains explicitly not
supported) and **ownerProps plumbing** (`?ownerProps={...}` → JSON object validation
→ `window.__DSHR_FRAME__.ownerProps` → merge into props after
store/seat share, reference `PropsRuntime` order; real shell sites do not
provide data yet — the Leptos shell needs a chat/turn model). Checks: smoke 82/82,
bridge harness 105, cordis lib 26, server `plugins_live` 17, workspace 366 + 3
ignored (desktop 21 — 387 total), web-e2e 16/16; the shared runtime artifact grew from
424,801 to **430,139 bytes**. The row is still a **dshr addition**
(`original=no`, could/yes), there are no new rows in the matrix, so the arithmetic does not
change: must 13/13 (13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and
1 partial (1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. The accumulated dshr additions
(deep link, plugin-shipped runtime, shared host module table, C-lite with all
C1/C2/C1.1/C1.2/C1.3/C1.4/C2.1/C2.2/C2.3/C2.4/C2.5/C2.6/C3.1/
C1.5 extensions) are still `original=no`, so the denominator does not grow.


Round 102 (C4.1) extended **the same row** C-lite/C4 without adding new
scoring rows: the Leptos shell opens a new turn on every user message and
writes the ordinal into `data-turn` of each message and into the owner share;
`SlotFrame`/`SlotRegion` received `owner_props` (the frame gets `&ownerProps=`),
and real render sites supply owner props: `sidebar.session.action` →
`{wide:true}`, `message.action` for user messages →
`{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`),
`composer.actions` → `ComposerChainProps`
`{sessionId, session:{id,model,turns}, pendingInteraction:null}`. The bridge elects
chain slots: the frame calls `select(ownerProps)` of its registration; `false` →
`clear()`, empty DOM and a `chain-unselected` report, `true` → the selected
entry renders (owner-specific dispatch without server JS). Checks: smoke 82/82,
bridge harness **107** (+2 chain-select), cordis lib 26, server `plugins_live` 17
(ownerProps validation), workspace 366 + 3 ignored (desktop 21 — 387 total),
web-e2e **18/18** (+2: turn ordinal on messages, mounted
`composer.actions`/`message.action` regions); the shared runtime artifact did not change —
430,139 bytes. The row is still a **dshr addition** (`original=no`, could/yes),
there are no new rows in the matrix, so the arithmetic does not change: must 13/13
(13 × 3 = 39 of 39), should 6 done (6 × 2 = 12 of 12) and 1 partial
(1 × 2 × ½ = 1 of 2), could 1 done (1 × 1 = 1 of 1) —
**39 + 12 + 1 + 1 = 53 of 54 = 98.15 → 98.1**. The accumulated dshr additions
(deep link, plugin-shipped runtime, shared host module table, C-lite with all
C1/C2/C1.1/C1.2/C1.3/C1.4/C2.1/C2.2/C2.3/C2.4/C2.5/C2.6/C3.1/
C1.5/C4.1 extensions) are still `original=no`, so the denominator does not grow.

## How this is confirmed

| Area | Evidence |
|---|---|
| discovery | `crates/cordis/src/client.rs`: `discover_client_half`, tests for entry/exports/escape; server test `/v1/plugins/clients` |
| security | path canonicalization, package confinement, traversal test; capability assets are checked against a foreign/expired cap (server test) |
| slots | `crates/cordis/src/bridge.js`: the `SLOT_REGIONS` table — 122 slots of the DSH 0.2.2-rc.2 catalog (since round 91 — with `kind`/`scope`/standard-kit) plus legacy `panel`/`message.action`, 124 keys in total, 17 regions, fallback `panel`; `tests/bridge_harness.mjs` (order, `inject` groups, `list()`, slot mode); smoke: tabs and slot switching |
| slot contract (C1.3) | `crates/cordis/src/slot-catalog.json` — a catalog generated from `deepseek-ai/deepseek-harness` (@ `39163dd`, `cordis-client-runner/src/client/slot-catalog.ts`; the `source` field in JSON): 122 slots with `kind` (single 45 / list 48 / keyed 22 / chain 4 / hoc 3), `scope` (root 57 / session 60 / session-maybe 5), framework standard-kit and an `inject` flag; `crates/cordis/src/client.rs`: `SLOT_CATALOG_JSON` (`include_str!`), the host page publishes `window.__DSHR_SLOT_META__`; `crates/cordis/src/bridge.js`: `SLOT_META`/`declaredSlots` (catalog + runtime declarations), `declareChildSlots`/`undeclareChildSlots` (children live and are cascade-removed with the entry), `normalize` (undeclared/keyed/list/hoc/chain requirements, same-cell same-priority throw, shadowing), `winners` (single/keyed/list/chain/hoc), `slotStandardProps` + `frameOwnerProps` (standard-kit → seat inject → ownerProps → t), `slots.inject` (deferred until declared), `slots.spec`; tests: bridge harness 98 (+8: undeclared/keyed/chain/duplicate throws, single shadowing, catalog standard kit, ownerProps, plain values), smoke 82/82 (real plugins follow the same rules, synthetic fixtures with a mandatory `key`, 124-key dictionary) |
| regions | an eager registry frame per half (`mode=registry`) and an iframe `mode=slot` per registration (`crates/web/src/main.rs`: `SlotRegion`/`SlotFrame`/`RegistryFrames`/`PanelRegion`); smoke: mounting into each region, fallback for an unknown name, `context` of repeated regions, closing a dialog removes its frames |
| lifecycle | harness: `activate`/`deactivate`/`dispose`, `effect` cleanup; smoke: the eager frame survives closing, panel hot reload |
| theme | harness: `onTheme`; smoke: theme switching reaches all frames |
| actions | harness: round-trip `action-result` addressed to the sender; smoke: `close`, `reload`, `compose`, `notify`, unknown action |
| loading | server tests for inline and capability assets; smoke: multi-file bundle and module-table bundle render |
| runtime | `crates/cordis/src/client.rs`: `ClientHalf.runtime`/`runtime_path`, `host_page`/`host_page_assets` embed the runtime before the bundle, `requireShim` resolves `window.__DSHR_MODULES__`; `crates/server/src/lib.rs`: `/host` reads and validates the runtime (confined to the package, ≤ 8 MiB, `</script>` → 400); tests: cordis +4, `plugins_live` +3, smoke +3 (discovery, runtime-before-bundle, require render); React 18.3.1 PoC (UMD in `runtime.js`, 143,197 bytes) — rendering, `useState`, `ctx.onTheme` verified manually |
| shared runtime | `crates/cordis/src/client.rs`: `HOST_MODULES`, `HOST_RUNTIME_VERSION`, `host_runtime_url`, `PageRuntime` (order shared → plugin runtime → bundle); `crates/server/src/lib.rs`: `GET /v1/runtime/{file}` (immutable cache, 404 for an unknown version), `client_host_csp` (server origin only for opt-in frames); `crates/server/assets/runtime/` + `scripts/check-runtime-assets.sh`; tests: cordis +4, `plugins_live` +3, smoke +5 (discovery `host_modules`, immutable artifact, host page without embedded React, React from the shared runtime, `useState`) |
| react slots / host state | `crates/cordis/src/bridge.js`: React mode `ctx.slots.register(entry, Component)`, one React root per frame, `host-state` (`theme`/`wide`/`session`/`sessions`), hooks `useTheme`/`useSession`/`useSessions`/`useHostState`, `ctx.get('sessions')`, error boundary; `crates/web/src/main.rs`: `push_host_state_all`; `crates/cordis/src/client.rs`: `HOST_MODULES` with primitive ids; tests: bridge harness 107 checks (host-state/`ctx.get`/`ctx.get('slots')`/`locale`/`ctx.inject`/`__DSHR_LAST_ERROR__` + round-81 `reactScenario`: memo type, host props/hooks, `t()` place, keyed ids, `slots.entries` shape, round-89 C1.2: seat-`inject` props, generator `slots.inject`, generator `effect`, round-91 C1.3: catalog standard kit, `ownerProps` spread, plain catalog values, rounds 98–101 C3.1: `useStore`/`actions` in props, mutation of a framework-owned instance, inject arguments `(sessionId, actions)`, round-102 C4.1: chain-select `false`/`true`), smoke 82/82 (fixtures `hooks`, `hosted`, `ui-kit`, `dsh-remote`, `ruoyang-balance`, `dsh-genui`, `dsh-session-superagent`, `dsh-mnemon`, `dsh-plugin-market`, `dsh-plugin-codegraph-panel`, `dsh-plugin-notify`, `dsh-plugin-debugging`, `dsh-plugin-studio`; C1 host routes — through the real host half `@kt11/dsh-deepseek-balance`) |
| chat/turn model & chain election (C4.1) | `crates/web/src/main.rs`: turn node per user message, ordinal in `data-turn` and in the owner share, `owner_props` on `SlotFrame`/`SlotRegion` (frame URL `&ownerProps=`), real sites `sidebar.session.action` (`{wide:true}`), `message.action` for user messages (`{source:{role,index}, kind:"user"}`, reference `UserBeforeOwnerProps`) and `composer.actions` (`ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`); `crates/cordis/src/bridge.js`: `chainElected` calls the registration `select(frameOwnerProps)`, a `false` election `clear()`s the frame, empties the DOM and posts `chain-unselected`; tests: bridge harness 107 (+2 chain-select), web-e2e 18 (+2: turn ordinal, mounted `composer.actions`/`message.action` regions), server `plugins_live` 17 (ownerProps validation); smoke 82/82; limits: owner props carrying functions are not delivered (no callback bridge), several `select === true` results render several frames (per-frame filtering, not one owner renderer) and `conversation.chat.node` still needs a full chat view |
| design-system primitives | `crates/server/assets/runtime/primitives.js` — since round 93 (C2.1) a **reference port** of `@deepseek-ai/dsh-client-ui-primitives` (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`): atoms `Button` (variants primary/ghost/outline/toolbar, sizes md/sm, leading icon, forwardRef), `Input`, `Switch` (role switch, aria-label), `Checkbox` (native input + label, data-modal-autofocus), `Tag` (`data-tone`), `Pill`, `SegmentedControl` (tablist+indicator, roving tabindex, walk-keys, id-value/-panel), `SegmentedTabs`, `DisclosureRow` (expandOnRowClick/previewChevron/collapsedContent/headerAccessory/running shimmer), `TextShimmer`, `StateDot` (done/warning/ongoing/error/idle, SVG spinner, appearance step), `PathLabel`, `Toast` (portal, role=alert, holdMs+fade), `Modal` (portal, mask, Escape, focus), `Menu` (since round 95, C2.3 — core per reference: data/component rows, reserve-icon, selection, aria, keyboard walk, one-level submenu, dismissal), `MenuSurface` (forwardRef, data-menu-material/phase), `Tooltip` (since round 94, C2.2 — full reference port: placement-engine, `ShortcutKeys`, `input-modality`) and all **204** `Icon*` from upstream `icons/artwork.ts` (exact SVG paths, stroke regular 1 / medium 1.3, inline instead of a sprite, Proxy fallback); styles — reference `--dsw-alias-*` tokens with fallbacks; since round 95 (C2.3) `Menu`/`MenuItemButton` — reference core (data/component rows, reserve-icon, selection, aria, keyboard walk, one-level submenu, dismissal), and round 96 (C2.4) closed the reference submenu page-layout (`menu-submenu-position.ts`: side card or single-page with a non-selecting back-row `data-menu-back` and Escape/ArrowLeft to the parent), 200 ms hover grace (`cancelSubmenuClose`) and `MenuGroup`/`observeStickyMenuGroups` (sticky `data-stuck` via IntersectionObserver/ResizeObserver), and round 97 (C2.5) — reference `JsonBlock` (collapsible ▾/▸, `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20,000 characters, safe `JSON.stringify`) and an API-compatible dependency-free GFM subset `MarkdownText` with the reference props surface (headings/lists/fenced code/blockquote/hr/inline styles, URL sanitize, raw HTML not rendered), and rounds 98–101 (C2.6) — submenu mechanics (side-card/single-page by measured width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft to the parent, 200 ms hover grace, `data-menu-back`); `Tooltip` was closed in C2.2 (round 94); the upstream markdown stack (micromark/mdast, shiki, KaTeX, footnotes, streaming) is not included, `Spinner`/`useAnchoredPosition` are dshr extensions. The file is in `checksums.txt`/`README.md`; smoke: the `ui-kit` fixture resolves it from the shared runtime, genui uses `JsonBlock`/`MarkdownText`, and the C2 probe renders the tree of all modeled primitives, including `MenuGroup`/submenu parent (`menuRows >= 3`) and `MarkdownText`/`JsonBlock` (checks `.dshr-markdown h1`, `.dshr-markdown pre code` and `.dshr-json-block-body`), and checks structural features (role=switch/aria-label, data-tone, tablist, svg, label.dshr-checkbox, path-label textContent, data-menu-group) |
| conformance | **Eleven** real MIT plugins in `crates/cordis/tests/fixtures/` (n=11 — target ADR-013 §6 8–12 reached with room to spare; upstream client halves unchanged, sha256 in `package.json`, host halves are stubs except `@kt11/dsh-deepseek-balance` since round 84): `@kt11/dsh-deepseek-balance@0.2.1` — smoke: React card in `sidebar.footer.action`, own CSS injection, popup on click; since round 84 (C1) the host half is real (upstream unchanged, host sha256 `8771ae90…`), and its routes respond through the proxy: 500 `not-configured` without a key and 200 JSON for the usage route; `dsh-remote@1.1.2` (round 80) — smoke: discovery with primitives in `host_modules`, registry frame without errors when optional services are absent, React slot `conversation.session.header.actions` mounts into the `conversation.header` region; `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (round 81, sha256 `ca700695…`) — floating badge in `shell.overlay` via `ctx.effect`/`ctx.interval`/`ctx.locale`, renders without errors; `dsh-genui@0.3.3` (round 81, sha256 `8f0500ad…`) — GenUI toggle in `conversation.input.left` and keyed registration of `conversation.chat.node` via `React.memo`, renders without errors; `dsh-session-superagent@0.10.12` (round 82, sha256 `d58f0fa2…`) — composer dock `conversation.composer.dock` mounts into the `composer.actions` region without errors; `dsh-mnemon@0.5.46` (round 82, sha256 `d967402b…`) — a large multi-region plugin: activates, publishes slots and verifies its own shadow registrations via `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`; `@99galaxy/dsh-plugin-market@1.2.2` (round 83, sha256 `27abb2db…`) — sidebar entry (`sidebar.panellist` → `sidebar.footer` region), smoke: the frame mounts; `dsh-plugin-codegraph-panel@0.6.5` (round 83, sha256 `f834fadb…`) — `settings.section` panel (upstream flag `immediately: true`), activates and publishes the slot; `@goodandready/dsh-plugin-notify@0.4.9` (round 83, sha256 `7a2843fa…`) — `plugins.item`/`plugins.row.config` rows (`plugins.detail` region), primitives + react, activates and publishes slots; `dsh-plugin-debugging@0.8.1` (round 85, C2, client sha256 `9b828160…`) and `dsh-plugin-studio@0.3.1` (round 85, C2, client sha256 `1194c18b…`) — primitives-heavy halves (30+ shim exports): activate without errors; their settings UI has rendered since round 89 (C1.2) — studio shows tabs in Settings, debugging — a card in Plugins via seat-`inject`/`configForms` (browser form in-memory). Not in the set: `@michengai/dsh-archive-manager` (needs `'unsafe-eval'` in CSP) and `@michengai/dsh-skills-manager` (bundle crash on initialization) |
| host routes (C1) | `crates/cordis/src/bootstrap.mjs`: loopback-only `node:http` server (`127.0.0.1`, random port), per-process token, `webServer.register({name, kind, path, handler})` with path validation (package/reserved prefixes) and `kind: "exact"`/`kind: "prefix"` (round 86: exact wins, among prefixes — the longest; the same in the manager and proxy), `ctx.inject(['webServer'])`, `credentials.resolve` from env, internal `__dshr_routes`; `crates/cordis/src/lib.rs`: `SidecarHttp`/`sidecar_http` (port, token, route table), filter of `__dshr_*` tools and (round 86) MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) from the registry; `crates/cordis/src/manager.rs`: `http_route(path)` (exact→prefix, longest-prefix) and `http_routes()`, `PluginStatus.routes` — a live route table in `GET /v1/plugins/status` (round 86); `crates/server/src/lib.rs`: fallback `plugin_http_proxy` (allowlist, method/query/body, 1 MiB request / 8 MiB response / 15 s, reserved → 404, permissive CORS), loopback-only LAN policy (round 86: 403 when bound outside loopback without `allow_plugin_routes_lan`/`--allow-lan-plugin-routes`, `crates/cli/src/serve_cmd.rs`) and `client_host_csp(allow_connect)` — `connect-src <origin>` only for frames with `host_modules`; tests: `plugins_live` 17 (+1 fallback: `proxies_the_plugin_fallback_seat` — a non-reserved unmatched path goes to the fallback, reserved does not; +1: `internal_session_snapshot_feeds_the_host_bridge` — snapshot with usage fields, 401/404; `plugin_routes_are_loopback_only_unless_opted_in`; `proxies_plugin_host_routes` — GET/query/POST/OPTIONS/prefix/404/reserved/route removal/status `routes`/meta-tools, and since round 92 (C1.4) — duplicate-route (throws) and trailing-slash rejection; `plain_frames_stay_network_free`), smoke 82/82 (real host half `@kt11/dsh-deepseek-balance` through the plugin frame) |
| host services (C1.4) | `crates/cordis/src/bootstrap.mjs`: `validRoutePath` (absolute pathname without trailing slash/query/hash, outside reserved dshr API prefixes), `webRoutes` (independent `exact`/`prefix` tables, duplicate `(kind, path)` throws `webserver: duplicate <kind> route`), `getOrigin()`/`port`/`protocol` from the host-bridge file `<home>/cordis/host.json`, `unsupportedWebServerFeature` (`registerFallback`/`registerUpgrade` throw), `ctx.baseUrl` = `pathToFileURL(root + sep).href`, reference-shape `configForms` (`base`/`user`, numeric `revision` with a stable snapshot, `mutate` with `set`/`unset` and expectedRevision fence, helpers `set`/`unset`); `crates/cordis/src/bridge.js`: `browserConfigForm`/`configFormsService` with the same snapshot shape and in-memory form (does not survive reload); tests: bridge harness 102 (+4: form contract, stable snapshot, set with numeric revision, unset), `plugins_live` 16 (duplicate-route/trailing-slash in the proxy test); limitations — `registerFallback`/`registerUpgrade` not supported, browser form in-memory, no live RPC settings mirror |
| sessions bridge (C1.1) | `crates/server/src/lib.rs`: `ServerConfig.internal_token`, `serve()` generates a per-run token and writes `<home>/cordis/host.json` (`write_host_bridge`), `GET /v1/internal/session-snapshot` (`internal_session_snapshot`: recent ≤50 sessions, id/title/created_at/model/turns/steps + usage events, 401 on invalid `x-dshr-internal-token`, 404 without a configured token); `crates/cordis/src/lib.rs`: `DSHR_HOST_BRIDGE` in the sidecar env; `crates/cordis/src/bootstrap.mjs`: `refreshHostSessions` (every 5 s, unref), `dshSessionFromSnapshot`, services `sessions`/`sessionProjections` in `serviceMap`; tests: `plugins_live` 17 (+1 fallback: `proxies_the_plugin_fallback_seat` — a non-reserved unmatched path goes to the fallback, reserved does not; +1: `internal_session_snapshot_feeds_the_host_bridge`) and smoke 82/82 (the C1.1 check is in the set: the usage route of the real `@kt11/dsh-deepseek-balance` returns `sessions` ≥ 1 and totals); limitations — snapshot delayed ≤ 5 s, no thread history (`turns_detail` is served by the server since C5.4b, the sidecar does not read it yet), session contents are not bridged; `sessionStats.llmMs` — total step latency from the journal since C5.4b, not 0 |
| seat inject / generators / configForms (C1.2) | `crates/cordis/src/bridge.js`: `injectedProps` (seat-`inject` `() => ({...})` is merged into component props; a throwing factory is logged to the frame and degrades the component, not the plugin), `cordisDisposer` (generator `slots.inject`/`ctx.inject`/`ctx.effect`: the body executes, `yield` disposers are removed in reverse order), `browserConfigForm`/`configFormsService` (`get(entryId)` → `{getSnapshot, subscribe, mutate(ops, revision)}`, stable snapshot for `useSyncExternalStore`, revision contract; in-memory writable form in the frame); `crates/cordis/src/bootstrap.mjs`: file form `<home>/cordis/config-forms/<entry>.json` for host halves; tests: bridge harness 102 (+3 in C1.2; +8 in C1.3 — see the slot contract row; +4 in C1.4 — see the host services (C1.4) row), smoke 82/82 (+2: real `dsh-plugin-studio` settings tab in `settings.plugins.tab` via seat-`inject`; `dsh-plugin-debugging` card in `plugins.bundle.config` renders, toggle+Save go through `configForms`); limitations — browser form in-memory (edits do not survive a frame reload), DSH config engine semantics not reproduced, seat-inject failures are only logged |
| store seats (C3.1) | `crates/server/assets/runtime/bootstrap.js`: `shallowEqual`/`createSnapshotStore`/`defineStore` under `@deepseek-ai/dsh-client-store` in `window.__DSHR_MODULES__` (deep-copied draft instead of `immer`; `persist` since C3.2 is persisted through the shell — see the store persist row); `crates/cordis/src/bridge.js`: `storeInstances`/`resolveStoreInstance`/`storeProps`/`injectArguments` (instance per scope-key, `useStore(selector, eq)`, baked `actions`, `(sessionId, actions)` for session scope); `crates/cordis/src/client.rs`: `HOST_MODULES` (7 ids); tests: bridge harness 105 (+3), smoke 82/82 (+store-engine check) |
| store persist (C3.2) | `crates/server/assets/runtime/bootstrap.js`: `defineStore` with `persist` — storage key `<key>`/`<key>:<scope>`, async hydration (local mutation wins), 120 ms debounced write, `clearPersisted` removes the key; `crates/cordis/src/bridge.js`: `window.__DSHR_STORAGE__` (`read`/`write`/`remove`), `store` and `store-result` messages; `crates/web/src/main.rs`: `store` arm, `store_storage_key`/`store_read`/`store_write`/`store_remove` (namespace `dshr.store.<plugin>.<key>`, 64 KiB value limit, rejection of empty/long/control names; the plugin name is taken from the frame envelope — the same trust as config forms); tests: web 61 (+3), smoke C2 probe (hydration and `clearPersisted`) |
| submenu mechanics (C2.6) | `crates/server/assets/runtime/primitives.js`: `menuHoverAllowed`, measuring the natural width of the hidden panel, `fixed` positioning with flip/clamp, `activeList` (scope = child panel when focus is inside, otherwise the parent list), Escape/ArrowLeft returning focus to the parent row, `cancelSubmenuClose` (200 ms grace), collapsing on hovering another row, `data-menu-back`; smoke C2 probe (82/82) |
| layout | smoke: `resize` sets the height of a specific frame (clamp 24–640 px) |

Commands:

```sh
cargo test -p dshr-cordis          # bridge harness 107 (каталог слотов, регионы, slot-режим, React-режим/host-state, сервисы моста, React-контракт, раунд-89 C1.2: seat inject/generator slots.inject/generator effect, раунд-91 C1.3: reference slot contract, раунд-92 C1.4: configForms-контракт, раунды 98–101 C3.1 store-seats, раунд-102 C4.1 chain-election) + assets + runtime + shared host runtime + manager
cargo test -p dshr-server --test plugins_live   # 17 checks incl. the C1 host-route proxy + hardening (prefix/status/meta-tools/LAN), the C1.4 reference route rules (duplicate throws, trailing slash rejected) and the C1.1 internal session snapshot (401/404 + usage fields)
python3 scripts/plugin-smoke.py    # 82 проверки в headless Chrome (включая hooks, ui-kit, C1.1 bridge, C1.2 seat-inject/configForms-рендер settings-UI и одиннадцать реальных плагинов: deepseek-balance, dsh-remote, ruoyang-balance, dsh-genui, dsh-session-superagent, dsh-mnemon, dsh-plugin-market, dsh-plugin-codegraph-panel, dsh-plugin-notify, dsh-plugin-debugging, dsh-plugin-studio)
```

Scoring is recalculated by the weights above manually from the matrix
`client-half-features.csv` (there is no separate script in the repository).

## What's next: proposals and owner decision

1. C-full per [ADR-040](../adr/040-react-client-half.en.md) — this is an **owner decision
   on scope/priority**, recorded in [ADR-041](../adr/041-c-full-decision.en.md)
   as deferred (targeted increments on demand), not the remainder of C-lite: the full design-system
   `@deepseek-ai/dsh-client-ui-*`, SlotMap leftovers (`hoc` nesting,
   renderer semantics, owner props with functions without a callback bridge and the full
   chat-view; chain election by `select(ownerProps)` and owner shares of three real
   render sites were closed in C4.1, round 102, store seats — in C3.1), React shell context/state
   and composition between plugins — only if demand for the DSH UI ecosystem appears;
   C-lite (React slot components with host hooks/`ctx.get('sessions')` and
   design-system primitives) was done in rounds 79–83, round 85 (C2)
   expanded the shim to 30+ exports and brought conformance to n=11, and round 89 (C1.2)
   added seat-`inject`, Cordis generators and `configForms`; therefore the settings UI of
   `dsh-plugin-studio`/`dsh-plugin-debugging` now renders (although the reference
   host services `pluginManager`/settings and the semantics of the DSH config engine
   are still absent, and the browser form is in-memory). Round 91 (C1.3) closed
   the slot catalog and `SlotCore` rules: 122 slots with kinds/scopes/standard-kit,
   undeclared/keyed/chain/duplicate, shadowing winners, children declarations,
   deferred inject, standard-kit + ownerProps and `ctx.slots.spec(key)` —
   the SlotMap remainder is listed above. Round 92 (C1.4) aligned the host services
   `webServer`/`ctx.baseUrl`/`configForms` with the reference contract (route rules
   and origin accessors, `file://` baseUrl, snapshot with numeric revision and
   `set`/`unset`), and round 93 (C2.1) closed the real port of `ui-primitives` from
   `packages/client/ui-primitives` (atoms and all 204 icons), and round 94 (C2.2)
   brought `Tooltip` to a full reference port (placement-engine, `ShortcutKeys`,
   `input-modality`; artifact 387,613 bytes), and round 95 (C2.3) — the core
   `Menu`/`MenuItemButton` (rows/selection/aria, keyboard walk, one-level submenu,
   dismissal; artifact 405,323 bytes), and round 96 (C2.4) — reference submenu
   page-layout, 200 ms hover grace and `MenuGroup`/`observeStickyMenuGroups`
   (artifact 415,972 bytes), and round 97 (C2.5) — reference `JsonBlock` and
   API-compatible dependency-free `MarkdownText` subset (artifact 424,801 bytes),
   and rounds 98–101 — C2.6 submenu mechanics (side-card/single-page by measured
   width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft, 200 ms hover grace),
   C3.1 store seats (`@deepseek-ai/dsh-client-store` in the module table,
   `store: handle|factory`, instance per scope-key, `useStore`/`actions`, inject
   arguments `(sessionId, actions)`), C1.5 fallback routes
   (`webServer.registerFallback`) and ownerProps plumbing (`?ownerProps={...}` →
   `frame.ownerProps` → props; artifact 430,139 bytes), and round 102 (C4.1) —
   shell chat/turn model, owner shares of three real render sites and chain election
   in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`),
   so what remains is the upstream markdown stack (micromark/mdast, shiki, KaTeX,
   footnotes, streaming), renderer semantics, `hoc` nesting, `registerUpgrade`
   (WebSocket), owner props with functions without a callback bridge, per-frame
   chain filtering and a full chat-view for `conversation.chat.node`, and the next
   candidate for reference work is the renderer, `hoc` nesting, a callback bridge
   for functional owner props and the chat-view.
2. Host routes of DSH plugins: C1 (round 84) made them work
   (sidecar server + allowlist proxy + `connect-src`, the real host half
   `@kt11/dsh-deepseek-balance` responds with its JSON), and round 86 (C1 hardening)
   added prefix routes, `routes` in `GET /v1/plugins/status`, the MCP pseudo-tool filter
   and the loopback-only LAN policy with opt-in
   `--allow-lan-plugin-routes`; round 87 (C1.1) closed the `sessions`/`sessionProjections`
   services (usage routes of real plugins compute
   statistics over dshr sessions from a snapshot with ≤ 5 s delay and a simplified projection);
   what remains — SSE/WebSocket/streaming and the absence of authentication on
   plugin routes. `wide` in host-state should reflect the actual sidebar width.
3. Conformance set of real npm packages: the M5b goal of 8–12 plugins
   is **reached with room to spare** — n=11 (`@kt11/dsh-deepseek-balance@0.2.1`,
   `dsh-remote@1.1.2`, `@ruoyang/dsh-plugin-deepseek-balance@1.0.2`,
   `dsh-genui@0.3.3`, `dsh-session-superagent@0.10.12`, `dsh-mnemon@0.5.46`,
   `@99galaxy/dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`,
   `@goodandready/dsh-plugin-notify@0.4.9`, `dsh-plugin-debugging@0.8.1`,
   `dsh-plugin-studio@0.3.1`); a nightly run and a matrix report remain. For
   eval-based bundles an opt-in `'unsafe-eval'` CSP is needed, and
   `@michengai/dsh-skills-manager` requires initialization triage.
