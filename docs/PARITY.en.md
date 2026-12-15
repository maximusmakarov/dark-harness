[Русский](PARITY.md) | English

# Parity with DSH Desktop (0.2.2-rc.3, `apps/desktop`)

A matrix of user scenarios of the original and `dshr`. Sources: the official
upstream `deepseek-harness@39163dd` (0.2.2-rc.3, `apps/desktop`, `packages/client`),
the reference clone of the community plugin `dsh-desktop@233b76c`, the installed DSH
0.2.2-rc.2 and our own ADRs. Statuses: ✅ present, ⚠️ partial, ❌ absent,
⏸ consciously deferred.

> **The pin was updated on 07.12.2026:** the reference clone was bumped to
> `deepseek-harness@da0d984` (`0.2.3-alpha.4`) for the perf audit
> ([PERF-PLAN](PERF-PLAN.en.md)). This matrix remains frozen at
> `39163dd`/`0.2.2-rc.3`: moving it to the new pin is a separate parity
> task, not part of harness acceleration.

## Desktop

| Original scenario | dshr | Status |
|---|---|---|
| First launch, default profile, setup | auto-creation of home/README/desktop-profile; Settings window (Account + Server) with **Sign in with DeepSeek** or a manual token, `desktop.env 0600`; there is no bundle wizard | ✅ |
| DeepSeek account sign-in (browser PKCE) | **Sign in with DeepSeek**: `auth_init`/`auth_exchange` on `platform.deepseek.com` with PKCE S256, loopback callback, cancel and timeout; token — `desktop.env 0600`; an automated test of the full cycle against a platform stub, live `auth_init`/`auth_exchange` verified | ✅ |
| Launch with a folder (`dsh-desktop <folder>`, drag-and-drop) | the argument, the saved `desktop-folder` and drag-and-drop of a folder onto the window (restart with a new cwd) | ✅ |
| Profiles: list in the tray, switching with restart, last-known-good | CLI `--profile`/`DSH_PROFILE`; tray: list, New profile…, switching writes `desktop-profile` and restarts the shell | ✅ |
| Profile as a composition of bundles/dependencies/patches | config layers + `bundles` with `requires`/semver + bundle/profile `patches` + Cordis sidecar | ⚠️ |
| Window modes (compatibility/extended/enhanced), macOS materials | Compatibility/Enhanced/Extended: overlay title bar on macOS, frameless + custom titlebar on Linux/Windows; Material (macOS vibrancy) | ⚠️ |
| Local web port: random/fixed, LAN confirmation | tray Network: local/LAN with a warning, fixed/random port; as in the original — without a separate LAN confirmation dialog | ✅ |
| Tray: show/hide, profile, terminal, updates, quit; closing the window = hide | tray: show/hide, profiles, browser, terminal, diagnostics, quit; close-to-tray | ⚠️ |
| Web UI: theme | light/dark via the Theme button, localStorage and `?theme=light`; live theme for iframe plugins | ✅ |
| Web UI: settings | the Settings screen with a Connection / Models / Web search / Plugins sidebar. Models is a port of the React section: a catalog of 5 providers, a custom provider (id/protocol/base URL/key/models), rows with a key dot and active route, a profile editor and a model list (id, name, context, max output, input types, reasoning levels) in `<home>/models.yaml` with revision-fence; the active model is validated against the list. Model discovery of the endpoint with a picker (`Fetch available models`, checkboxes, filter, Update list) is present; deleting a provider and a model goes through a modal confirmation, and the first-run notice is versioned and acknowledged durably (`welcome_version` in `models.yaml`), with a hint about env keys. Onboarding is moved into the shell (`Onboarding`): welcome → key with an any-usable gate, "Configure later", `ui.credential_onboarding` and suppression on desktop with the `DSHR_DESKTOP` marker; `settings.models.sign-in` is mounted globally. Section slots (`settings.models.provider-card` keyed by route, `settings.models.footer`) are mounted in their own regions. Keys can be saved from Models/onboarding to `<home>/credentials.json` (0600, write-only API, env takes precedence); deleting a profile cleans the derived `<ROUTE>_API_KEY`, custom references are preserved. Reasoning effort goes out in requests: the active model's level (`config.yaml` → `model.reasoning_effort`) is resolved to the provider value from `models.yaml` and passed by both adapters (DeepSeek `output_config.effort`/`thinking`, OpenAI-compatible `reasoning_effort` or `reasoning.effort` by model family), and the Models UI has a level selector with a "Provider default" item; sending is verified by unit tests of request bodies, since cassette replay does not observe the parameter (ADR 043). Per-model `thinkingLevelMap` is ported with upstream semantics (standard levels by default, `minimal`→`low`, `xhigh`/`max` opt-in, `null` = unsupported level). Difference: there are no thinking budgets (`thinkingBudgetTokens`), and when effort is absent the adapter does not send a reasoning parameter (upstream substitutes `high` and always sends `thinking`). All commands (`serve`, `run`, `tui`, `acp`, `schedule`) build the provider with one function (`crates/cli/src/provider_router.rs`): route and model from `config.yaml`, endpoint/key reference/retry from `models.yaml`, the secret from the environment and then `<home>/credentials.json`. The retry policy is edited, stored and executed by the adapters (normal/always, maxRetries, codes, backoff). The Models section is localized ru/en via `ui.language`: the language arrives with `GET /v1/health` (the bundle is static and does not read the config), strings live in `dshr-i18n`, protocol keys/values are not translated. The other web UI screens are still English, so with the default `ru` the Models section is Russian inside an English shell. Connection/Web search/Plugins — as before (`config.yaml`, `/v1/config/search`, `/v1/plugins/*`). Live apply: `dshr serve` rebuilds the provider after a model/profile/key write and after an external file edit (poller `DSHR_SETTINGS_POLL_MS`), the page receives `providers`/`apply_error` via SSE (`/v1/config/providers/events`) and does not reset an open draft; `restart_required` is always false (ADR-044) | ⚠️ |
| Web UI: tool cards and diff | the `tool_start` card shows a summary and a preview of changes (`-old`/`+new` for `edit`, `+` for `write`, the `apply_patch` body), `tool_end` — the result | ✅ |
| Plugin market | Plugins UI: a catalog with categories and tags, server-side search `?q=`/`?category=`/`?limit=`, a detail card `GET /v1/plugins/catalog/{name}` (rating, review aggregate, installed flag), npm search/info, Install, an installed manager, ratings and reviews with a ★/count aggregate; the shared server-side review database is limited to the user's home | ⚠️ |
| Plugins: `dsh plugin --profile add/remove/update`, restart | CLI add/remove/update/list/enable/disable + Web manager (installed, toggle/remove/install) for the active profile | ✅ |
| Terminal from the tray with private shims | terminal.sh with DSHR_HOME/profile/PATH and the `<home>/bin/dshr` shim | ✅ |
| Updates: background check, channel, installer, Linux → download page | check, notification, Stable/Beta channels, downloading the macOS zip with SHA256SUMS verification, unpacking/reveal, installation via helper (macOS); no notarization | ⚠️ |
| Recovery/safe mode: plugin management, rollback, switch profile, diagnostics | on startup failure — a recovery window (Retry/Safe mode/Diagnostics/Config/Disable+Enable all plugins/per-plugin Cordis/profiles/Quit); safe mode, last-known-good + Rollback profile | ⚠️ |
| `--export-diagnostics`: zip with logs, crash dumps, system-info | `--check`, `--export-diagnostics` (zip: logs, config, system-info) | ✅ |
| Platforms: macOS/Windows installer, Linux deb/AppImage/tar.gz | macOS `.app` + DMG, Linux `.deb`/tar.gz and Windows zip + NSIS installer in release CI | ⚠️ |
| Auto-update/signature/notarization | ad-hoc by default; Developer ID + notarization not required (owner's decision), tooling retained | ✅ |

## Official `apps/desktop` (`0.2.2-rc.3`, `39163dd`)

A comparison of the official Electron shell's behavior with `dshr-desktop`. The runtime
(bundled Node/pnpm, `app.asar`, runtime descriptor) is not ported — only
behavior; distribution and updates of the official shell were deferred by the owner
on 16.11.2026.

| `apps/desktop` behavior | `dshr-desktop` | Status |
|---|---|---|
| Single-instance lock before reading the profile, sole ownership of home | `desktop.lock` (exclusive; waiting up to 3 s for handoff on restart), the second launch forwards the folder and exits | ✅ |
| Login-shell environment (`-ilc env -0`, delimiters, timeout) | `login_env.rs`: one run per process, `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` (1–2,147,483,647 ms, default 10,000), filter of probe/owned variables | ✅ |
| Bundled CLI launcher, works while the application is closed | `<home>/bin/dshr` (+`.cmd`), tray "Install CLI command…" → `~/.local/bin/dshr`, a foreign command is not overwritten | ✅ |
| Welcome: browser sign-in (PKCE) and API-key page | Settings window with **Sign in with DeepSeek** (public OAuth `platform.deepseek.com`, PKCE S256) and a manual token/API key; `desktop.env` 0600 | ✅ |
| NSIS installer: locales, uninstall-data, restart-banner | per-user NSIS (`packaging/windows/dshr.nsi`): ru/en, shortcuts, HKCU entry, optional user PATH, the uninstaller leaves `%USERPROFILE%\.dshr` untouched; built by `release.yml` (the `desktop-windows` job), CI runs a silent install/uninstall; there is no uninstall-data dialog and no restart banner, and no Authenticode signature — [WINDOWS.md](WINDOWS.en.md) | ⚠️ |
| Updates: channels, mandatory-policy, journal, block reuse | Stable/Beta, download with SHA256SUMS, macOS install | ⏸ deferred |
| Signature: Windows EV, publisher | ad-hoc by default; notarization waived by the owner's decision; Windows signing is not planned (free distribution, personal use) | ⏸ not planned |
| Recovery: operation journal, backup patch, diagnostic report | recovery window (profiles, plugins, safe mode), `--export-diagnostics` | ⚠️ |
| Browser guests and file-drag bridge | CUA via Chrome; drag-and-drop of a folder onto the window | ⚠️ otherwise |
| Shell i18n (8 languages) and localized native menus | tray and dialogs: ru/en by `DSHR_DESKTOP_LANG` or the system locale, the remaining strings are en; there are no 8 languages | ⚠️ |
| DevTools, About, native menus | tray: **About dshr** (version/home/profile/platform) and **Developer tools** (Tauri devtools); there are no native menus | ⚠️ |

## Host and tools

| Area | dshr | Status |
|---|---|---|
| LLM providers, tool loop, sessions, resume/fork/rewind, compaction | DeepSeek + OpenAI-compatible | ✅ |
| Node runtime for the Cordis sidecar | auto-provisioning of pinned Node 24.21.0 (macOS/Linux — `.tar.gz`, Windows — `.zip` with `node.exe`, since round 221), sha256, `DSHR_RUNTIME_AUTO=0`, fallback to PATH | ✅ |
| fs/shell/search/todo/present/web tools | present | ✅ |
| `apply_patch` (DSH format) | present, multi-file add/update/delete/move | ✅ |
| LLM session titles | `run`, the HTTP server and the TUI generate a title with the provider (DSH prompt), fallback — the first line | ✅ |
| DSH v4 session import | `sessions import` / `--all` (zstd JSONL → our model, title/tool calls) | ✅ |
| `ask_user` | TUI, Web, ACP elicitation (when the client capability is present); headless fail-closed | ✅ |
| persistent bash, diff-view | `bash` — a persistent shell on Unix (cwd/env between calls, session isolation); Windows stateless; TUI diff details | ✅ |
| MCP: stdio/HTTP, tools/resources/prompts/sampling, OAuth refresh, elicitation | elicitation in stdio, HTTP POST-SSE and background GET-SSE | ✅ |
| ACP v1: sessions, permissions, fs, terminal, image/audio/resource, MCP | present; `session/list`, `session/set_mode`, `session/close`, `session/resume` | ✅ |
| Plugins: WASM core/component, Ed25519, Cordis sidecar | Cordis: audit-log, fs grants, hot reload (watcher + endpoint) and the client half (an eager registry frame per half + a separate sandboxed iframe per slot, the DSH 0.2.2-rc.2 catalog (since round 91 — 122 slots with `kind`/`scope`/standard-kit) and the legacy `panel`/`message.action` (124 keys in total) distributed across 31 shell regions (C4.2, round 104, added `chat.*` and `composer.chain`), an unknown name — fallback to the panel; protocol v1.2: frame token, `region`, slot mode, `context`; `inject`/`effect` lifecycle, capability assets, host actions, reloading of all frames of a plugin; experimental `dsh.client.runtime` — a half brings its own module table/UI stack, including React; tier B PoC `dsh.client.host_modules` — a half optionally takes React 19.3.1 and the module table from the host as one immutable artifact `/v1/runtime/react-19.3.1.js`; module-table bundles resolve `require` from `window.__DSHR_MODULES__`; C-lite (round 79): with host React, `ctx.slots.register(entry, Component)` is a React component (one React root per frame, re-render on host state, error boundary), props with `useTheme()`/`useSession()`/`useSessions()`/`useHostState()`/`wide`, `ctx.get('sessions')` (a subset of the reference service), then a partial design-system shim `@deepseek-ai/dsh-client-ui-primitives`; round 80: bridge services `ctx.get('slots')` (registry + `entries(key)`), `ctx.get('locale')` and `ctx.inject(deps, callback)` for optional integrations, diagnostics `window.__DSHR_LAST_ERROR__`, conformance n=2 (`@kt11/dsh-deepseek-balance@0.2.1` + `dsh-remote@1.1.2`); round 81: React bridge contract — `React.memo`/`forwardRef` types are accepted, keyed registrations without `id` get a unique id `<slot>:<key>`, `ctx.get('slots').entries(key)` returns `component`/`options`, `ctx.locale.register(ns, dicts)` + `t()` in props, `ctx.interval`/`ctx.timeout` are cleared together with the frame, the primitives shim is extended with `JsonBlock`/`MarkdownText` (7 components in total), conformance n=4 (added to the previous two: `@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`); round 82: conformance n=6 — `dsh-session-superagent@0.10.12` commits a composer dock (`conversation.composer.dock`), while the large multi-region `dsh-mnemon@0.5.46` activates, publishes slots and verifies its own shadow registrations via `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot` (the round 81 reference slot surface withstood a real plugin); round 83: conformance n=9 — the ADR-013 §6 target (8–12 real plugins) is reached, added `@99galaxy/dsh-plugin-market@1.2.2` (`sidebar.panellist` → `sidebar.footer` region), `dsh-plugin-codegraph-panel@0.6.5` (`settings.section`; upstream `immediately: true`) and `@goodandready/dsh-plugin-notify@0.4.9` (`plugins.item`/`plugins.row.config` → `plugins.detail` region), all three activate and publish slots without errors, while eval-based bundles (`@michengai/dsh-archive-manager`) require `'unsafe-eval'` in CSP (enabled opt-in with `--allow-unsafe-eval` (off by default)), `@michengai/dsh-skills-manager` fails on initialization — both are outside the set; round 84: **C1** — host HTTP plugin routes work end-to-end (loopback sidecar server with a per-process token, the dshr server's allowlist proxy (exact routes; round 86 added prefix), `connect-src` to the server origin for frames with `host_modules`), the real host half of `@kt11/dsh-deepseek-balance` responds with its JSON through the plugin frame; round 85 — **C2**: the design-system shim grew from 7 to 30+ exports based on actual imports (components `Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`Menu`/`MenuSurface`/`Modal`/`Toast`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`PathLabel`/`TextShimmer`, named `Icon*` with Proxy fallback, `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`), conformance **n=11** (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI remained inert without the `pluginManager`/settings host services until C1.2); round 86 — **C1 hardening**: prefix routes (`kind: "exact"`/`"prefix"`, exact wins, among prefixes — the longest), per-plugin `routes` in `GET /v1/plugins/status`, filtering of MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) from the Cordis plugin tool registry and the loopback-only policy for plugin routes (403 when bound outside loopback without `--allow-lan-plugin-routes`); round 87 — **C1.1**: the sidecar receives DSH-shaped `sessions`/`sessionProjections` from the server's internal snapshot (`/v1/internal/session-snapshot`, token in `<home>/cordis/host.json`, refresh every 5 s), so usage routes of real plugins compute statistics over dshr sessions (projections simplified: `llmMs`=0, no thread history; session contents are deliberately not bridged); round 89 — **C1.2**: seat-`inject` in slot registrations, Cordis generators in `slots.inject`/`ctx.inject`/`ctx.effect` and the `configForms` host service (in-memory writable form in the frame, file form at the host halves), so the settings UI of `dsh-plugin-studio` (real tabs in Settings) and `dsh-plugin-debugging` (a card in Plugins with a working toggle and Save) really renders instead of being silently inert; round 91 — **C1.3**: the slot contract is switched to the generated DSH catalog (122 slots with `kind`/`scope`/framework standard-kit, `window.__DSHR_SLOT_META__`) and the reference `SlotCore` rules — undeclared/keyed/chain/duplicate registrations, shadowing winners, children declarations, deferred inject, standard-kit + `ownerProps`, `ctx.slots.spec(key)`; round 92 — **C1.4**: host services `webServer`/`ctx.baseUrl`/`configForms` according to the reference contract (exact/prefix tables independent, duplicate `(kind, path)` throws, path validation — an absolute pathname without trailing slash/query/hash, `getOrigin()`/`port`/`protocol` return the dshr server origin from the host bridge, `file://` baseUrl, snapshot `{status, value, base, user, revision: number, writable}` with `mutate`/`set`/`unset` and numeric revision-fence; `registerFallback`/`registerUpgrade` are not supported in the sidecar); round 93 — **C2.1**: design-system atoms (`Button`/`Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`TextShimmer`/`StateDot`/`PathLabel`/`Toast`/`Modal`/`Menu`/`MenuSurface`/`Tooltip`) and all **204** `Icon*` are ported from the reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`) onto `--dsw-alias-*` tokens, so `@deepseek-ai/dsh-client-ui-primitives` is a reference port, not an independent shim (the shared runtime artifact at the end of round 93 — 375,894 bytes; round 94 — **C2.2**: full reference port of `Tooltip` (`Tooltip.tsx`: label resolver, `delayMs`/`focusDelayMs`, `openOnClick` pinning, `onlyWhenClipped`/`maxWidth`, portal, nested suppression, `aria-describedby`, pointer-modality, forward ref; `tooltip-placement.ts` — requested side → opposite → perpendicular, viewport clamp, overflow fallback; `input-modality.ts` and `ShortcutKeys` ported and exported), shared runtime artifact — 387,613 bytes; round 95 — **C2.3**: the `Menu`/`MenuItemButton` core is ported from `Menu.tsx`/`MenuRow.tsx` (data/component rows, separators/labels, reserve-icon, selection `check`/`fill`, `danger`/`current`, disabled-reason via the reference `Tooltip`, `ShortcutKeys`, footer group, `children` rows, one-level submenu, keyboard walk, outside/iframe-blur dismissal, `usePointerGrace`, `focusWithoutRing`, portal positioning, dense/compact; `MENU_TRANSITION_MS`/`isMobileDevice` exported), shared runtime artifact — 405,323 bytes; round 96 — **C2.4**: reference submenu page-layout (`menu-submenu-position.ts`: a side card if it fits on the side, otherwise single-page with a non-selecting `data-menu-back` back row, Escape/ArrowLeft with focus on the parent), 200 ms hover grace between cards and `MenuGroup`/`observeStickyMenuGroups` (sticky headers via IntersectionObserver/ResizeObserver), shared runtime artifact — 415,972 bytes; round 97 — **C2.5**: `JsonBlock` ported from the reference (collapsible, `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20,000 characters) and `MarkdownText` got the reference props surface plus a dependency-free GFM subset, shared runtime artifact — 424,801 bytes), only the detailed `useMenuSubmenu` focus-transition/page-anchor mechanics remain simplified, while the upstream markdown stack (micromark/mdast, shiki, KaTeX, footnotes, streaming) was not included before C2.7 — round 103 added it as a separate `markdown.js` of 814,222 bytes, shared artifact 1,244,361 bytes); C1 leftovers — SSE/WebSocket/streaming, the lack of authentication on plugin routes (risk reduced by the loopback-only policy); a full design system (C2.1 closed atoms and icons, C2.2 — full Tooltip, C2.3 — the Menu core, C2.4 — submenu page-layout/hover grace/MenuGroup, C2.5 — reference JsonBlock and the GFM subset of MarkdownText, and rounds 98–101 — C2.6 submenu mechanics (side-card/single-page by measured width, `fixed` positioning with flip/clamp, `activeList` for the keyboard, Escape/ArrowLeft to the parent, 200 ms hover grace, `data-menu-back`), C3.1 store-seats (`@deepseek-ai/dsh-client-store` in the module table: `createSnapshotStore`/`defineStore`/`shallowEqual`; `store: handle\|factory`, framework-owned instance per scope-key, `useStore(selector, eq)` + baked `actions`, inject arguments `(sessionId, actions)`), C1.5 fallback routes (`webServer.registerFallback`, one place, proxying non-reserved unmatched paths) and ownerProps plumbing (`?ownerProps={...}` → `frame.ownerProps` → props after store/seat share), shared runtime artifact — 430,139 bytes, while round 102 (C4.1) added the shell chat/turn model (a user message opens a turn, ordinal in `data-turn` and owner share), owner shares of three real render sites (`sidebar.session.action` → `{wide:true}`, `message.action` for user → `{source,kind:"user"}`, `composer.actions` → `ComposerChainProps`) and chain election (`select(ownerProps)` in a chain slot frame: `false` → empty DOM + `chain-unselected`); `hoc` nesting, owner props with functions, per-frame chain filtering and the full chat view were closed in C4.2 (round 104: `renderSlot` anchors, the `$callback` callback bridge, a unified `ChainHost` owner-renderer, turn/node model and conversation slots), and `registerUpgrade` (WebSocket) is supported since C4.2 (exact-path upgrade routes, upgraded connection tunnel); what remains is core renderer semantics — the shell renders two core chat nodes), there is no shell React context and no composition between plugins (chain election and owner shares of three real sites were delivered in C4.1, round 102; store seats are closed in C3.1) — tier C-full, the owner's decision: per [ADR-041](adr/041-c-full-decision.en.md) it is deferred, followed by targeted increments); client-half replica parity 98.1/100 (must 13/13); WASM: hot reload (fingerprint watcher and `/v1/plugins/reload`) | ✅ |
| Plugin market/ecosystem (fabric/market) | CLI `plugin npm search/info` + the Plugins UI panel; server catalog with categories/tags/search and a package card (`/v1/plugins/catalog*`); installation via CLI/UI; there is no external shared review database | ⚠️ |
| Subagents, teams, workflows, schedules, jobs (durable), LSP, Office, CUA | present | ✅ |
| Windows sandbox/network | AppContainer backend present, enabled by `DSHR_WINDOWS_SANDBOX`; fail-closed; CI runs an argv and runtime test of writing inside/outside the workspace | ⏸ |
| i18n ru/en | TUI/CLI, help and runtime messages ru/en; error texts en (as planned), `--json` does not depend on the language | ✅ |
| OTel, SDK, rate-limit, OpenAPI | present | ✅ |

## Distributions and CI

| Item | dshr | Status |
|---|---|---|
| Binary archives for 5 targets, SHA256SUMS, Ed25519, provenance | present | ✅ |
| Homebrew: binary formula | binary + bottles; `bottles-ghcr` publishes OCI to GHCR; a real push and anonymous manifest pull confirmed in Actions | ✅ |
| Reproducible builds | archives are deterministic; the binary is reproducible with the same toolchain with remap/SOURCE_DATE_EPOCH (verified locally); cross-Linux may differ | ✅ |
| Desktop in release CI | macOS `.app`; Linux/Windows desktop builds and packaging verified in Actions (tar+deb, zip) | ✅ |
| Windows/Linux desktop packages | Linux tar.gz + `.deb`, Windows zip and the NSIS installer; build, packaging and a silent install/uninstall are verified in release CI | ✅ |

## Parity priorities

P0 closed: tray/close-to-tray, profiles, fixed port/LAN, folder drag-and-drop,
diagnostics, `apply_patch`, `ask_user` (including ACP), update channels and installation,
the recovery window with profiles/plugins, first-run home. On 16.11.2026 the official
shell's P0 was closed: single-instance lock, login-shell environment and CLI launcher.
Remaining: updates of the official shell — deferred by the owner's decision;
Windows signing is not planned (free distribution, personal use), notarization
is not required (ad-hoc signature).
P1: plugin market — a catalog with categories/search and a package card is done; a GUI plugin
manager exists; there is no external (shared) review database — reviews live in home.
Rounds 127–133 closed desktop self-containment and Settings: embedded
server by default (attach is an option), DeepSeek browser sign-in, Models/Web search/Plugins sections in the web UI with a sidebar, sign-in cancel/timeout,
`config.yaml` as the single source of the model. Remaining from this block:
a real browser confirmation run, a visual check of the sidebar,
auto-installation of the Node runtime pack (currently the sidecar requires system `node`
or `dshr runtime install`).
P2: a run of brew/desktop CI on a tag; **C-full is closed by phase C5 (ADR-042,
16.11.2026)** — renderer semantics (shadowing by priority, builtin-fallback),
the live session model (`/v1/sessions/events`, `/v1/internal/session-events`,
`llmMs`, per-turn history), the `pluginManager` host services and a settings store with
relay for browser forms; out of scope remained the upstream pnpm manager, the semantics of
the DSH configuration engine and builtin-capture. Next — React compatibility
of client plugins
(regions and the name dictionary — round 76, the `dsh.client.runtime` enabler — round 77,
the tier B PoC `dsh.client.host_modules` — round 78, C-lite — round 79: with host
React, `ctx.slots.register(entry, Component)` renders as a React component with
host hooks (`useTheme`/`useSession`/`useSessions`/`useHostState`/`wide`) and
`ctx.get('sessions')`, there is a partial design-system shim and the first real
DSH plugin in conformance; round 80: services `ctx.get('slots')`/`ctx.get('locale')`
and `ctx.inject`, diagnostics `__DSHR_LAST_ERROR__`, conformance n=2
(`dsh-remote@1.1.2`); round 81: `React.memo`/`forwardRef` types, keyed ids,
`ctx.locale.register` + `t()`, `ctx.interval`/`ctx.timeout`, the primitives shim of
7 components and conformance n=4 (added to the previous two:
`@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`), round 82 —
conformance n=6 (`dsh-session-superagent@0.10.12` — composer dock,
`dsh-mnemon@0.5.46` — multi-region and the reference slot surface), round 83 —
conformance **n=9**: the ADR-013 §6 target (8–12 real plugins) is reached; to
the previous six were added `@99galaxy/dsh-plugin-market@1.2.2` (sidebar),
`dsh-plugin-codegraph-panel@0.6.5` (settings panel) and
`@goodandready/dsh-plugin-notify@0.4.9` (plugins page rows); round 84 —
**C1**: host HTTP plugin routes work partially (sidecar server +
allowlist proxy, a `connect-src` origin for opt-in frames, the real host half of
the balance plugin), with recorded leftovers (services `sessions`/
`sessionProjections`, streaming, the lack of authentication on plugin routes;
exact-only and LAN exposure were closed in round 86),
round 85 — **C2**: the design-system shim grew from 7 to 30+ exports (new
components, named `Icon*` with Proxy fallback, hooks
`useAnchoredPosition`/`useDismissOnOutsidePointer`, `writeClipboard`), and
conformance was brought to **n=11** (`dsh-plugin-debugging@0.8.1`,
`dsh-plugin-studio@0.3.1` activate without errors, their settings UI remained
unmounted without the `pluginManager`/settings host services until C1.2), and round
86 —
**C1 hardening**: prefix routes (`kind: "exact"`/`"prefix"`, exact
wins, among prefixes — the longest), per-plugin `routes` in
`GET /v1/plugins/status`, filtering of MCP pseudo-tools and the loopback-only
policy for plugin routes with opt-in `--allow-lan-plugin-routes`; round 87 —
**C1.1**: the `sessions`/`sessionProjections` bridge (DSH-shaped services from
the server's internal snapshot, latency ≤ 5 s, simplified projections, session
contents are not bridged) — the usage routes of the real balance plugin compute
statistics over dshr sessions; round 89 — **C1.2**: seat-`inject`, Cordis
generators and `configForms` (browser form in-memory, file form at the host halves),
so the settings UI of `dsh-plugin-studio`/`dsh-plugin-debugging` renders,
round 91 — **C1.3**: the slot contract per the reference DSH catalog (122 slots with
kind/scope/standard-kit, the `SlotCore` rules: undeclared/keyed/chain/duplicate,
shadowing winners, children declarations, deferred inject, standard-kit +
`ownerProps`); round 92 — **C1.4**: host services `webServer`/`ctx.baseUrl`/`configForms` are aligned with the
reference contract (exact/prefix route rules and duplicate-throw, dshr server origin, `file://` baseUrl, snapshot
with a numeric revision and `set`/`unset`; `registerFallback`/`registerUpgrade` are not supported in the sidecar); round 93 — **C2.1**:
design-system atoms and all 204 icons are ported from the reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`,
`packages/client/ui-primitives/src`), shared runtime artifact at the end of the round — 375,894 bytes, and round 94 — **C2.2**:
full reference port of `Tooltip` (placement engine, `ShortcutKeys`, `input-modality`; artifact 387,613 bytes), and round 95
— **C2.3**: the `Menu`/`MenuItemButton` core per `Menu.tsx`/`MenuRow.tsx` (rows/selection/aria, reserve-icon, disabled-reason
via Tooltip, `ShortcutKeys`, footer/`children` rows, one-level submenu, keyboard walk, outside/iframe-blur
dismissal, `usePointerGrace`/`focusWithoutRing`, portal positioning, dense/compact; artifact 405,323 bytes), and
round 96 — **C2.4**: reference submenu page-layout (a side card if it fits on the side, otherwise single-page with
a non-selecting `data-menu-back` back row and Escape/ArrowLeft to the parent), 200 ms hover grace between cards and
`MenuGroup`/`observeStickyMenuGroups` (sticky headers via IntersectionObserver/ResizeObserver; artifact 415,972
bytes), and round 97 — **C2.5**: reference `JsonBlock` (collapsible, `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap
20,000 characters with a "truncated" tail, safe `JSON.stringify` with fallback) and `MarkdownText` with the reference props
surface (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/`textInteractionSource`) and
a dependency-free GFM subset (headings, lists, fenced code, blockquote, hr, inline styles, links/images
only `http(s)`/`mailto`, raw HTML is not rendered; artifact 424,801 bytes), and rounds 98–101 — C2.6 submenu mechanics
(side-card/single-page by measured width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft to the parent, 200 ms
hover grace), C3.1 store-seats (`@deepseek-ai/dsh-client-store` in the module table, `store: handle|factory`, instance per
scope-key, `useStore`/`actions`, inject arguments `(sessionId, actions)`), C1.5 fallback routes
(`webServer.registerFallback`) and ownerProps plumbing (`?ownerProps={...}` → `frame.ownerProps` → props; artifact 1,244,361
bytes after C2.7 — round 103 added the upstream markdown stack), so what remains is core renderer semantics, while
`hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions, per-frame chain filtering and the full chat view
were closed in C4.2 (round 104: anchors/`anchor-size`, exact-path upgrade tunnel, the `$callback` callback bridge, a unified
`ChainHost` owner-renderer, turn/node model and conversation slots); chain election by `select(ownerProps)` and owner shares
of three real sites were closed in C4.1, round 102; there is no full React compatibility — the full
design-system, shell React context and core renderer semantics (SlotMap leftovers
are closed in C4.2: `hoc` nesting, owner props with functions, a unified owner-renderer
chain, the full chat view; chain election by `select(ownerProps)` and owner shares
of three real sites were closed in C4.1, round 102; store seats — in C3.1) await a decision on
the C-full tier [ADR-040](adr/040-react-client-half.en.md), this is the owner's question, not
unfinished C-lite work), private terminal
shims.

## Verification (16.11.2026)

- `cargo build --release --workspace --locked` and `cargo deny check` — clean.
- `cargo test --workspace`: **658 passed + 2 ignored, 0 failed** (10.12.2026);
  desktop 53 (50 unit + 3 integration); web crate 65 unit; web-e2e 107 checks.
  The previous 376/38/11/425 were correct on 16.11.2026; the numbers were synchronized
  on 10.12.2026 along with README (see "Weaknesses" in TECH-DEBT).
  To the previous 21 desktop tests were added the single-instance lock, folder forwarding and
  handoff between generations, the login-shell env parser, the timeout, the CLI shim and the link
  in `~/.local/bin`, as well as `tests/single_instance.rs` — a second launch of the binary under
  a foreign lock (with and without a folder) and refusal before Tauri starts. Web tests cover
  shadowing of the built-in core renderer (C5.1) and fallback of a crashed renderer
  (C5.2).
- `scripts/check-reproducible.sh`: two independent builds produced the same sha256
  (`abdca627…`).
- `dshr-desktop --check` live: `desktop check ok`, in `desktop.log` —
  `login shell environment: 54 variables from /bin/zsh`.
- `package-desktop.sh` + `package-dmg.sh`: the `.app` passes `codesign --verify`,
  the DMG is built (UDZO); the installation/archive dry-run was verified earlier.
- Headless Chrome: light theme, version, Plugins; `/v1/tools`, `/v1/plugins/catalog`,
  `/v1/plugins/ratings` respond.
- Browser e2e (`scripts/web-e2e.py`, stdlib CDP): "New session" → prompt →
  the approval modal for `bash` → Allow → execution → response stream → tool
  card → the file is actually written → the session in the journal; 18 checks (a second turn
  with `edit`/diff, provider settings, turn ordinal and mounted regions),
  the `web-e2e` job in CI. A clean run on 16.11.2026 — **18/18**; earlier, in the agent's
  sandbox it was 17/18, because the `bash` tool could not nest seatbelt
  (`sandbox-exec: Operation not permitted`) — an environment limitation, not the code.
  For such environments there remains the opt-in `DSHR_E2E_DANGER=1` (danger-full-access),
  but it changes the approval scenario and does not replace the gate.
- Linux/Windows desktop: [run 43591784883](https://github.com/maximusmakarov/deepseek_harness_rust/actions/runs/43591784883)
  — both builds and packaging are successful; the `.deb` was verified with `dpkg-deb --info`.
- Cordis hot reload was verified on a live `serve`: editing the entry reloads the plugin
  (generation 1→2), adding/removing a plugin in `profile.yaml` starts/stops
  the sidecar, `POST /v1/plugins/reload` responds, `GET /v1/plugins/status` reflects
  the state; `/v1/plugins/installed` follows the supervisor.
- The client half: `python3 scripts/plugin-smoke.py` — 97
  checks in headless Chrome: eager registry frames of all halves, mounting a slot into
  a region per the `slot key → region` table (31 regions), fallback of an unknown name
  to the panel, `context` of repeated regions, targeted `resize`, live theme,
  `ctx.action` (`close`/`reload`/`compose`/`notify` and refusal for an unknown one),
  opening/closing dialogs mounts/unmounts their regions, a multi-file
  capability bundle and a module-table bundle render, reload bumps the version of all
  plugin frames; the plugin-shipped runtime (`dsh.client.runtime`) is discovered
  in `/v1/plugins/clients`, the host page executes it before the bundle, and a
  module-table bundle resolves `require` from `window.__DSHR_MODULES__` and renders
  its mini-framework; tier B PoC: `host_modules` is visible in `/v1/plugins/clients`,
  `/v1/runtime/react-19.3.1.js` is served with immutable caching, the opt-in host page
  links to the runtime and does not embed React, while the `hosted` smoke fixture without React
  in the bundle renders a real interactive React component (`useState`) from the shared
  runtime (the React 19.3.1 PoC of round 77 — separately, manually); C-lite (round 79):
  a slot React component renders via `ctx.slots.register(entry, Component)`,
  the hooks fixture gets `useTheme()`/`useSession()`/`useSessions()`/`wide` from
  `host-state` and `ctx.get('sessions')`, the ui-kit fixture takes
  `@deepseek-ai/dsh-client-ui-primitives` from the shared runtime, and the real plugin
  `@kt11/dsh-deepseek-balance@0.2.1` renders a card in
  `sidebar.footer.action`, injects its CSS and opens a popup; round 80:
  `dsh-remote@1.1.2` is discovered in `/v1/plugins/clients` (with
  primitives in `host_modules`), its registry frame activates without errors in
  the absence of optional services, and the React slot `conversation.session.header.actions`
  mounts into the `conversation.header` region; round 81 (C-lite n=4):
  `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` renders a floating badge in
  `shell.overlay` (`t()` from `ctx.locale.register`, `ctx.interval`), and
  `dsh-genui@0.3.3` — a GenUI toggle in `conversation.input.left` with a keyed slot
  `conversation.chat.node` (`React.memo`/`forwardRef` types are accepted; the shared
  runtime artifact — 149,442 bytes with a shim of 7 primitives); round 82 (C-lite
  n=6): `dsh-session-superagent@0.10.12` mounts a composer dock into the
  `composer.actions` region, while `dsh-mnemon@0.5.46` (a large multi-region) activates,
  publishes slots and verifies its own shadow registrations via
  `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`; round 83 (C-lite n=9):
  `dsh-plugin-market@1.2.2` mounts a frame into the `sidebar.footer` region,
  `dsh-plugin-codegraph-panel@0.6.5` publishes a `settings.section` panel, and
  `@goodandready/dsh-plugin-notify@0.4.9` — `plugins.item`/
  `plugins.row.config` rows; all three activate and publish slots; round 84 (C1):
  the real host half of `@kt11/dsh-deepseek-balance` is no longer stubbed, and
  from the plugin frame it is verified that its routes are proxied: `/dsh-balance/deepseek`
  → `500 {ok:false, code:"not-configured"}` (without a key), `/dsh-usage/sessions?tz=UTC`
  → `200` with JSON and a `sessions` array, an unknown path → dshr 404; the server
  integration test `proxies_plugin_host_routes` covers GET/query/POST/OPTIONS/
  404/reserved prefixes and removal of routes when a plugin stops, while
  `plain_frames_stay_network_free` — that frames without `host_modules` stay with
  `connect-src 'none'`; round 85 (C2): the tree of all modeled primitives
  renders in a host React frame (12 text markers, portal
  Menu/Modal/Toast), and the real contributions of `dsh-plugin-notify`/`dsh-mnemon`
  mount in the Plugins dialog without `__DSHR_LAST_ERROR__`; conformance n=11 —
  `dsh-plugin-debugging@0.8.1` and `dsh-plugin-studio@0.3.1` activate without
  errors, their settings UI remained inert without the
  `pluginManager`/settings host services until C1.2; the shared runtime artifact of round 85 grew to 176,725 bytes (React + ReactDOM UMD + `bootstrap.js`
  + `primitives.js` with 30+ exports); round 86 (C1 hardening): server
  integration tests cover prefix routes (`/probe-prefix`, `/probe-prefix/a/b`),
  per-plugin `routes` in `GET /v1/plugins/status`, the absence of MCP pseudo-tools
  in `tools` and the loopback-only policy (`0.0.0.0:0` without the flag → 403, with
  `allow_plugin_routes_lan` → 200), the round 86 smoke remained 79/79 (the checks did not
  change); round 87 (C1.1) added a bridge check: the smoke queries
  `/dsh-usage/sessions?tz=UTC` from the frame of the real balance plugin and requires
  `sessions` ≥ 1 and totals — 80/80 in total; round 89 (C1.2) added two checks
  of rendering real settings UIs: the `dsh-plugin-studio` frame in
  `settings.plugins.tab` inside the Settings dialog renders tabs via
  seat-`inject` (and its own CSS), while the `dsh-plugin-debugging` card in
  `plugins.bundle.config` renders, toggles and saves via
  `configForms` — 82/82 in total. Round 91 (C1.3) added no new smoke checks
  (the set remains 82/82; synthetic fixtures were supplemented with a mandatory
  `key` for keyed slots, the dictionary — 124 keys including 2 legacy), while the bridge
  harness grew to **98** (+8: undeclared/keyed/chain/duplicate throws, single
  shadowing, catalog standard kit, ownerProps, plain values). Round 92 (C1.4)
  added 4 checks of the `configForms` contract (form contract, stable
  snapshot, set with a numeric revision, unset) — bridge harness **102**; smoke
  remained 82/82, and server `plugins_live` was extended with duplicate-route and
  trailing-slash rules. Round 93 (C2.1) added no new checks: smoke remains
  82/82 (two green runs in a row), but C2-probe was strengthened to structural
  checks of reference contracts — `role=switch` with `aria-label`, `data-tone`,
  `tablist` tabs, the number of `svg` (icons are inlined, not a sprite),
  `label.dshr-checkbox`, `textContent` on `[data-path-label]`; synthetic fixtures
  were brought to the reference contracts (`StateDot state:"done"`, `Tooltip` with
  element-child), bridge harness 102, cordis lib 26, server `plugins_live` 16,
  workspace 366 passed + 3 ignored (desktop 21, 387 total), web-e2e 16/16;
  the shared runtime artifact at the end of round 93 grew to **375,894 bytes** (React + ReactDOM UMD + `bootstrap.js` +
  the ported `primitives.js` with atoms and 204 icons), round 94 (C2.2) — the full reference port of `Tooltip`
  (placement engine, `ShortcutKeys`, `input-modality`; smoke remains 82/82) — brought it to **387,613 bytes**, and round 95
  (C2.3) — the `Menu`/`MenuItemButton` core per the reference core (smoke remains 82/82) — to **405,323 bytes**, and round 96 (C2.4)
  — reference submenu page-layout, 200 ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (smoke remains 82/82;
  C2-probe renders `MenuGroup` and the submenu parent and requires `menuRows >= 3`) — to **415,972 bytes**, and round 97 (C2.5) —
  reference `JsonBlock` and dependency-free GFM subset `MarkdownText` (smoke remains 82/82; C2-probe renders
  `MarkdownText` and `JsonBlock` and checks the DOM/text) — to **424,801 bytes**, and rounds 98–101 (C2.6 submenu mechanics, C3.1
  store-seats, C1.5 fallback routes and ownerProps plumbing; smoke remains 82/82 with an added store-engine check, bridge
  harness 105, server `plugins_live` 17) — to **430,139 bytes**, while round 102 (C4.1: shell chat/turn model, real owner
  shares of three render sites and chain election by `select(ownerProps)`; smoke 82/82, bridge harness **107**, web-e2e
  **18/18**, server `plugins_live` 17) — did not change the artifact (the same **430,139 bytes**).
- Server `plugins_live`: 17 (+2: `internal_session_snapshot_feeds_the_host_bridge` —
  a session snapshot with usage fields, 401 on a wrong token and 404 without it;
  `proxies_the_plugin_fallback_seat` — the fallback route responds to
  a non-reserved path, a reserved path does not go to fallback; the frame-config
  test checks `ownerProps` and rejection of a non-object;
  `plugin_routes_are_loopback_only_unless_opted_in`; `proxies_plugin_host_routes`
  was extended with prefix/status/meta-tools, and round 92 (C1.4) — also with rules
  of duplicate-route (`/probe-route` throws) and trailing-slash rejection).
- Replica evaluation of the client half (`replica-diff`): 98.1/100, must 13/13 —
  `docs/replica/client-half-parity.md` (three added could lines about
  plugin-shipped runtime, shared host module table and C-lite React components —
  dshr additions outside scoring; round 80 extended the C-lite line with bridge services
  and conformance n=2, round 81 — with React contract refinements and conformance n=4,
  round 82 — conformance n=6, round 83 — conformance n=9, round 84 — C1
  host routes, round 85 — C2 (30+ exports of the design-system shim and
  conformance n=11), round 86 — C1 hardening (prefix routes, `routes` in
  status, MCP pseudo-tool filtering, loopback-only policy), round 87 —
  the `sessions`/`sessionProjections` bridge (C1.1, server snapshot), and round 89 —
  C1.2 (seat-`inject`, Cordis generators, `configForms` and the revived settings UI
  studio/debugging) — the same line, no new scoring lines added;
  round 91 — C1.3 (the generated DSH slot catalog + SlotMap registration:
  kinds/scopes/standard-kit, undeclared/keyed/chain/duplicate, winners,
  children/deferred inject), and round 92 — C1.4 (host services `webServer`/
  `ctx.baseUrl`/`configForms` per the reference contract), and round 93 — C2.1
  (design-system atoms and all 204 icons ported from the reference), and round 94 —
  C2.2 (full reference port of `Tooltip`: placement engine, `ShortcutKeys`,
  `input-modality`), and round 95 — C2.3 (the `Menu`/`MenuItemButton` core per
  the reference: rows/selection/aria, keyboard walk, one-level submenu,
  dismissal), and round 96 — C2.4 (reference submenu page-layout: single-page
  back-row, 200 ms hover grace, `MenuGroup`/`observeStickyMenuGroups`), and round 102 — C4.1
  (shell chat/turn model, real owner shares and chain election by
  `select(ownerProps)`)
  extended the same line — additions remain `original=no`,
  the denominator does not grow;
  the arithmetic is the same:
  must 13 × 3 = 39, should 6 × 2 = 12, should partial 1 × 2 × ½ = 1,
  could 1 × 1 = 1 → 39 + 12 + 1 + 1 = 53 out of 54 = 98.15 → 98.1).
- Formalization: `./formal/run_tlc.sh` — 3 models / 5 TLC configs without violations
  (`CordisSupervisor` safety+liveness, `ClientAssets`, `ApprovalGate` safety+liveness);
  models and abstractions — `docs/formal/README.md`.
- Test case catalog `docs/testing/test-cases.md`: ~150 cases with IDs, levels,
  binding to TLA+ invariants and statuses; coverage baseline —
  `cargo llvm-cov --workspace --summary-only`: 72.9% lines (66.9% functions).

## Result of 101 rounds

Closed: desktop (tray, profiles/bundle composition, port/LAN, folder/drag-and-drop,
terminal with shims, stable/beta updates + installation, the recovery window with profiles
and plugins, window modes/material, theme), plugins (npm/Cordis install/update/
enable/disable, Web manager, featured catalog, ratings, Cordis audit/fs grants,
the client half: regional slot mounting, `dsh.client.runtime`, tier B
`dsh.client.host_modules` and C-lite — React slot components, bridge services,
React contract, conformance n=4, round 82 — n=6 (`dsh-session-superagent`,
`dsh-mnemon`) and round 83 — n=9: the ADR-013 §6 target (8–12 real plugins)
is reached (`dsh-plugin-market`, `dsh-plugin-codegraph-panel`,
`dsh-plugin-notify`), round 84 — C1: host HTTP plugin routes work
(loopback sidecar server, allowlist proxy, a `connect-src` origin for opt-in
frames) with recorded leftovers, round 85 — C2: the design-system shim grew from 7 to
30+ exports based on actual imports, conformance n=11
(`dsh-plugin-debugging`, `dsh-plugin-studio` — activation without errors, their
settings UI was inert without host services), round 86 — C1 hardening:
prefix routes, per-plugin `routes` in `GET /v1/plugins/status`, filtering
of MCP pseudo-tools and loopback-only policy for plugin routes with opt-in
`--allow-lan-plugin-routes`, round 87 — C1.1: the `sessions`/`sessionProjections` bridge
from the server's internal snapshot (the usage routes of the real balance plugin compute
statistics over dshr sessions; latency ≤ 5 s, projections simplified, session
contents are not bridged), round 89 — C1.2: seat-`inject`, Cordis generators and
`configForms`, so the settings UI of `dsh-plugin-studio` (tabs in Settings) and
`dsh-plugin-debugging` (a card in Plugins with a toggle and Save) now
really renders (browser `configForms` in-memory, the semantics of
the DSH configuration is not reproduced), round 91 — C1.3: the slot contract per
the reference DSH catalog (122 slots with kind/scope/standard-kit; the
`SlotCore` rules — undeclared/keyed/chain/duplicate, shadowing winners,
children declarations, deferred inject, standard-kit + `ownerProps`), round 92 —
C1.4: host services `webServer`/`ctx.baseUrl`/`configForms` per
the reference contract (exact/prefix route rules and origin accessors,
`file://` baseUrl, snapshot with a numeric revision and `set`/`unset`), round 93 —
C2.1: design-system atoms and all 204 icons ported from the reference sources
(`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`)
onto `--dsw-alias-*` tokens, so the primitives shim became a reference port (the shared
runtime artifact at the end of the round — 375,894 bytes); round 94 — C2.2: the full
reference port of `Tooltip` (placement engine, `ShortcutKeys`, `input-modality`;
artifact 387,613 bytes), and round 95 — C2.3: the `Menu`/`MenuItemButton` core per
`Menu.tsx`/`MenuRow.tsx` (rows/selection/aria, reserve-icon, disabled-reason
via Tooltip, `ShortcutKeys`, footer/`children` rows, one-level submenu,
keyboard walk, outside/iframe-blur dismissal, `usePointerGrace`/
`focusWithoutRing`, portal positioning, dense/compact; artifact
405,323 bytes), and round 96 — C2.4: reference submenu page-layout
(`menu-submenu-position.ts`: a side card or single-page with a non-selecting
back-row `data-menu-back`, Escape/ArrowLeft to the parent), 200 ms hover grace
between cards and `MenuGroup`/`observeStickyMenuGroups` (sticky headers
via IntersectionObserver/ResizeObserver; artifact 415,972 bytes), and round 97
(C2.5) — reference `JsonBlock` (collapsible, cap 20,000 characters) and
the API-compatible dependency-free GFM subset `MarkdownText` with
the reference props surface (artifact 424,801 bytes), and rounds 98–101 —
C2.6 submenu mechanics (side-card/single-page, `fixed` flip/clamp, `activeList`,
Escape/ArrowLeft, 200 ms hover grace), C3.1 store-seats
(`@deepseek-ai/dsh-client-store` in the module table, `useStore`/`actions`,
inject arguments `(sessionId, actions)`) and C1.5 fallback routes
(`webServer.registerFallback`) plus ownerProps plumbing (after C2.7, round 103 — upstream markdown stack: `markdown.js` of 814,222 bytes, shared artifact 1,244,361 bytes), so what remains is core renderer semantics (`registerUpgrade` and ownerProps from real
shell sites; C-full — the owner's decision), host (`ask_user` in
TUI/Web/ACP, `apply_patch`,
LLM titles everywhere, elicitation stdio/HTTP/GET-SSE, DSH import, persistent bash,
TUI diff), distributions (deterministic archives, reproducible binary, bottles,
DMG, Linux/Windows desktop jobs, notarization tooling).

## Known blockers

- **GHCR bottles:** closed at `v0.1.0` — tap `maximusmakarov/homebrew-dshr`
  with a formula, `brew fetch` pulls the bottle from GHCR anonymously, the index contains all
  four platforms. `brew trust maximusmakarov/dshr` is required (Homebrew 7).
- **Windows sandbox:** a real Windows host is needed; locally only
  compilation is checked, the ignored test is moved to Windows CI.
- **Notarization:** not required — the product is for personal use, an ad-hoc signature is sufficient; the tooling remains.
- **Desktop CI/brew:** release jobs run only on a tag; Linux/Windows
  desktop build and packaging were separately verified in Actions, locally — a dry-run.

Every slice: code + test/build + an update of this matrix.
