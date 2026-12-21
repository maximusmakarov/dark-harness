[Русский](PARITY.md) | English

# Parity with DSH Desktop (0.2.2-rc.3, `apps/desktop`)

A matrix of user scenarios of the original and `dshr`. Sources: the official
upstream `deepseek-harness@39163dd` (0.2.2-rc.3, `apps/desktop`, `packages/client`),
the reference clone of the community plugin `dsh-desktop@233b76c`, the installed DSH
0.2.2-rc.2 and our own ADRs. Statuses: ✅ present, ⚠️ partial, ❌ absent,
⏸ consciously deferred.

> **The pin was updated on 07.12.2026:** the reference clone was bumped to
> `deepseek-harness@da0d984` (`0.2.3-alpha.4`) for the perf audit
> ([PERF-PLAN](history/PERF-PLAN.en.md)). This matrix remains frozen at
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
| Web UI: settings | the Settings screen with an Account / General / Agent presets / Connection / Quality / Models / Web search / Plugins sidebar. Models is a port of the React section (5 providers, custom provider, models in `<home>/models.yaml` with revision-fence, discovery, live apply/SSE, reasoning effort, onboarding, credentials 0600); Quality — merged config (defaults → bundles → profile → user), `revision` + `expected_revision` (409), live apply; General/Connection — theme, ru/en language, access, server; Plugins — Installed, Built-in, Official bundles and Market (t12). The whole web UI is localized ru/en (shell, Models, Settings/Quality/Plugins/Market); the language switches in Settings → General without a reload | ✅ |
| Web UI: tool cards and diff | the `tool_start` card shows a summary and a preview of changes (`-old`/`+new` for `edit`, `+` for `write`, the `apply_patch` body), `tool_end` — the result | ✅ |
| Plugin market | Plugins UI: Market with format-1 indexes (http(s)/git+https/git+ssh/git+file), preview + confirmation, filters/sorting/pagination/version selection, `engines.dsh` checks, http indexes only by opt-in; Official DSH bundles/recommendations (30 entries, 1 compatible) with explicit marking; installed manager, npm search/info, ratings/reviews in home. There is no official DeepSeek index and no shared reviews database | ⚠️ |
| Plugins: `dsh plugin --profile add/remove/update`, restart | CLI add/remove/update/list/enable/disable + Web manager (installed, toggle/remove/install) for the active profile | ✅ |
| Terminal from the tray with private shims | terminal.sh with DSHR_HOME/profile/PATH and the `<home>/bin/dshr` shim | ✅ |
| Updates: background check, channel, installer, Linux → download page | check (notification), Stable/Beta channels, user-initiated download and install: macOS zip, Windows `setup.exe` (`/S`), Linux `.deb` (`xdg-open`) or portable tar (helper), mandatory `SHA256SUMS`, optional signature `SHA256SUMS.sig`/`DSHR_UPDATE_PUBLIC_KEY`; no auto-replacement; ad-hoc; Developer ID/notarization not planned (B2 removed) | ⚠️ |
| Recovery/safe mode: plugin management, rollback, switch profile, diagnostics | on startup failure — a recovery window (Retry/Safe mode/Diagnostics/Config/Disable+Enable all plugins/per-plugin Cordis/profiles/Quit); safe mode, last-known-good + Rollback profile | ⚠️ |
| `--export-diagnostics`: zip with logs, crash dumps, system-info | `--check`, `--export-diagnostics` (zip: logs, config, system-info) | ✅ |
| Platforms: macOS/Windows installer, Linux deb/AppImage/tar.gz | macOS `.app` + DMG, Linux `.deb`/tar.gz and Windows zip + NSIS installer in release CI; Authenticode optionally when secrets are present (B1 removed: not planned, personal use); Developer ID/notarization not planned (B2 removed) | ⚠️ |
| Auto-update/signature/notarization | stable/beta + macOS/Windows/Linux install (setup.exe/`.deb`/portable tar, user-initiated, SHA256SUMS/signature); ad-hoc by default; Developer ID/notarization not planned (B2 removed; pipeline optional), Windows Authenticode optionally with `WINDOWS_CERTIFICATE` (B1 removed: not planned, personal use); pipelines and dry-runs stay optional | ⚠️ |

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
| NSIS installer: locales, uninstall-data, restart-banner | per-user NSIS (`packaging/windows/dshr.nsi`): ru/en, shortcuts, HKCU entry, optional user PATH, the uninstaller does not touch `%USERPROFILE%\.dshr`; built in `release.yml` (`desktop-windows` job), CI checks silent install/uninstall; no uninstall-data dialog and no restart-banner; Authenticode optional with `WINDOWS_CERTIFICATE`, otherwise SmartScreen warns (B1 removed: not planned) — [WINDOWS.md](WINDOWS.en.md) | ⚠️ |
| Updates: channels, mandatory-policy, journal, block reuse | Stable/Beta, download with SHA256SUMS, macOS/Windows/Linux install; mandatory policy, journal and block reuse are not ported | ⏸ deferred |
| Signature: Windows EV, publisher | Windows signing is not planned (owner decision 2026-12-17: SignPath Foundation declined on 2026-12-16, paid subscription/certificate not planned for personal use, unsigned; B1 removed), the pipeline and dry-run (`test-sign-windows.ps1`) stay optional; macOS Developer ID/notarization not planned (ad-hoc, B2 removed) | ⚠️ |
| Recovery: operation journal, backup patch, diagnostic report | recovery window (profiles, plugins, safe mode), `--export-diagnostics` | ⚠️ |
| Browser guests and file-drag bridge | CUA via Chrome; drag-and-drop of a folder onto the window | ⚠️ otherwise |
| Shell i18n (8 languages) and localized native menus | ru/en by `DSHR_DESKTOP_LANG` or the system locale on every native surface (tray, Settings, recovery, updates, notifications, errors), plus the whole web UI (shell, Models, Settings/Quality/Plugins/Market); there are no 8 languages | ⚠️ |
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
| Plugins: WASM core/component, Ed25519, Cordis sidecar | Cordis: audit-log, fs grants, hot reload (watcher + endpoint); the client half — 38 official ui packages (14 core + 24 feature; React 19.3.1), contract 1.2, shell-context, SlotMap/owner-renderer/store-seats, conformance n=11; host services/config/thread — t5/t6 equivalents; installation — own resolver/CAS/lock, lifecycle policy, native addons opt-in; the remaining 36 reference packages carry owner decisions (23 equivalent-in-shell, 5 implemented-in-shell, 7 accepted-gap, 1 external boundary AB-2), `/` and desktop serve the official React shell (t4), Leptos is the `/legacy` fallback | ⚠️ |
| Plugin market/ecosystem (official bundles, recommendations) | `GET /v1/plugins/official` and `/v1/plugins/recommendations` (30 entries, 1 compatible; re-verified 2026-12-18), compatible entries install via `plugin npm add`, incompatible ones carry reason/missing/owner; web UI Official DSH bundles section shows the owner; reviews are local + peer-to-peer `plugins.review_federation` feeds | ⚠️ |
| Subagents, teams, workflows, schedules, jobs (durable), LSP, Office, CUA | present | ✅ |
| Windows sandbox/network | AppContainer by default, fail-closed; network deny-only — owner decision (`--network allow` is rejected, `ensure_network_supported`); CI runs argv/runtime tests and `the_helper_rejects_network_allow` | ✅ |
| i18n ru/en | TUI/CLI, help and runtime messages ru/en; the whole web UI ru/en (shell, Models, Settings/Quality/Plugins/Market) with live switching; desktop — ru/en; user-facing server errors (HTTP/API, SSE turn errors, plugin/market) are localized ru/en by `ui.language` with stable `code`/`message_key`; `DshrError`/`--json` are English by design | ⚠️ |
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

Current as of 2026-12-16 (compat-hardening t2–t14; full register — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md)).

- **P0/P1 closed:** tray/close-to-tray, profiles, port/LAN, drag-and-drop, diagnostics,
  `apply_patch`, `ask_user`, stable/beta updates, recovery window, first-run home,
  single-instance, login-shell env, CLI launcher; plugin market gained format-1
  indexes (http(s)+git), preview/confirm, filters/sorting/pagination/versions,
  official bundles/recommendations; Settings → Quality with merged config and
  revision-fence; ACP compaction; web/desktop in clippy/fmt/CI; ru/en i18n for
  Settings/Quality/Plugins/Market and native desktop windows; screenshots refreshed.
- **C-full closed at the local owner-scope parity scope (t8 2026-12-16, t2 2026-12-17):**
  38 official ui packages (14 core + 24 feature; React 19.3.1), contract 1.2,
  shell-context v1, SlotMap/owner-renderer/store-seats/`hoc`, the official shell is the stock shell on `/` and in desktop (t4), Leptos is the
  `/legacy` fallback; conformance n=11. Accepted boundaries: the remaining 36
  reference packages carry owner decisions (23 equivalent-in-shell, 5 implemented-in-shell, 7 accepted-gap, 1 external
  boundary AB-2), builtin capture is implemented (t3), golden diffs are manual;
  `crates/server/assets/vendor/decisions.json`.
- **Host/config/thread:** t5/t6 equivalents (`sandboxPolicy`/`spillStore`/`configEditor`
  with mutating operations, layers, revisions and profile-document migrations,
  settings schema/layers/revision/provenance, `pluginManager` BundleInfo, lineage +
  `turnOutline`, an arbitrary projection-unit registry, persisted cache, event-log/thread
  RPC and synchronous `onChanged`); boundaries — the pnpm manager, per-agent skills,
  one module per sidecar in the profile engine.
- **Plugin installation:** own pnpm-compatible resolver with CAS/lock/offline, npm
  aliases, `workspace:`, `file:`/`.tgz`, git (including transitive), `build-policy.json`
  lifecycle policy, native addons opt-in; legacy npm only for URL tarballs and a root
  `workspace:`.
- **Remaining/out of scope:** no official DSH index and no central reviews service
  (peer-to-peer federation is available); Windows/Apple signing not planned (owner decisions), specialized
  hosts — B7 (closed by VM reports on 2026-12-17); MCP/Cordis sidecar in the platform sandbox by default (t9; residual boundaries — Windows deny-only and t10 read-scope); WASM without key revocation/CT;
  server error texts are localized ru/en (t7), the plugin-frame locale follows `ui.language` (t12); `DshrError`/`--json` remain English machine formats.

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
- Linux/Windows desktop: [run 43591784883](https://github.com/maximusmakarov/dark-harness/actions/runs/43591784883)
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

## Result of 101 rounds and state as of 2026-12-18

Rounds 1–101 (historical context) closed desktop, plugins, host, distributions and
the client bridge; recent changes and the current state are in [ROUNDS.md](history/ROUNDS.en.md),
[TECH-DEBT.md](TECH-DEBT.en.md) and [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md).

State as of 2026-12-18 (compat-hardening and full-parity-hardening t2–t18, documentation t15):

- plugin market: format-1 indexes (http(s)+git+https/git+ssh/git+file), preview +
  confirmation, filters/sorting/pagination/versions/`engines.dsh`; official
  bundles/recommendations (30, 1 compatible); 22 Market checks in web-e2e;
- client runtime: C-full closed at the local owner-scope parity scope (38 official
  ui packages: 14 core + 24 feature, React 19.3.1, contract 1.2, shell-context,
  SlotMap/owner-renderer, conformance n=11; the official React shell is the stock
  shell on `/` and in desktop (t4), plugin frames/slots (t16), chain/anchor/builtin
  capture (t18); Leptos is the `/legacy` fallback; accepted boundaries — 36 reference
  packages with owner decisions, manual golden diff);
- host/config/thread: t5/t6 equivalents with boundaries (see TECH-DEBT/COMPATIBILITY-GAPS);
- installation: own pnpm-compatible resolver/CAS/lock, npm aliases,
  `workspace:`/`file:`/`link:`/`.tgz`/git and transitive git dependencies,
  lifecycle policy (opt-in), native addons opt-in; the upstream pnpm manager is
  not ported (CLI equivalent);
- platforms/signing: Windows network deny-only, Linux ABI v3 (+ `ioctl` on ABI v5+),
  read scope is `protected` by default (t10, confirmed by t14), Windows Authenticode not planned (B1 removed), macOS ad-hoc (Developer ID/
  notarization not planned, B2 removed), Windows GUI smoke automated (VM report),
  specialized hosts (B7 closed by VM reports);
- quality: merged config, revision-fence, ACP compaction;
- i18n: ru/en for Settings/Quality/Plugins/Market and desktop windows, screenshots
  refreshed; the web shell is fully ru/en (ShellLabels, live switch).

Out of scope/accepted boundaries: upstream pnpm, per-agent
skills, the
native OS picker, `dsh.client.external`, WASM key
revocation/CT, residual MCP/Cordis sandbox boundaries (read-scope t10, Windows deny-only), 29 official bundles
with `owner` and plugin-host residual boundaries (t18). The full list with owners is in [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) and [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md);
the final report is [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).

## Known blockers

- **B1 — Windows Authenticode:** removed by the owner decision of 2026-12-17:
  SignPath Foundation declined the application on 2026-12-16 (insufficient public
  visibility); a paid subscription/certificate is not planned for personal use;
  artifacts stay unsigned and SmartScreen warns — verify integrity via `SHA256SUMS`,
  provenance or a source build. The pipeline (`WINDOWS_CERTIFICATE`/password,
  `sign-windows.ps1`, `package-windows.ps1`, `release.yml`, `test-sign-windows.ps1`
  dry-run) stays optional ([SIGNING.md](SIGNING.en.md), [WINDOWS.md](WINDOWS.en.md)).
- **B2 — Apple Developer ID/notarization:** removed by the owner decision of
  2026-12-17: Developer ID/notarization are not planned, the product is for
  personal use with an ad-hoc signature; the pipeline (`APPLE_*`/`DSHR_CODESIGN_IDENTITY`,
  `notarize-app.sh --dry-run`, `test-signing.sh` in macOS CI) stays optional in
  case the decision changes.
- **B3 — Windows GUI stand:** closed 2026-12-17: `scripts/windows-gui-smoke.ps1`
  (WebView2/CDP), CI job `windows-gui`, Windows 11 VM report
  (`docs/reports/windows-gui-smoke-2026-12-17.json`, 7/7); tray icon and visual
  details remain a manual checklist in WINDOWS.md.
- **B4 — central market reviews database:** closed by federation on 2026-12-17:
  `GET /v1/plugins/reviews/federation` + `plugins.review_federation.sources`
  (peer-to-peer, no central service).
- **B7 — specialized OS hosts:** closed 2026-12-17: Windows live verification
  (AppContainer, network, read-only) — `docs/reports/windows-live-2026-12-17.json`;
  Linux ABI v5 `ioctl` verified on a Linux 7.0.0 VM (Landlock ABI v8, test
  `landlock_v5_denies_ioctl_on_device_outside_workspace`); on ABI v3/v4 `ioctl`
  remains a documented boundary (see TECH-DEBT).
- **GHCR bottles:** closed at `v0.1.0` — tap `maximusmakarov/homebrew-dshr`, bottles from
  GHCR anonymously; `brew trust maximusmakarov/dshr` is required (Homebrew 7).
- **Desktop CI/brew:** release jobs run only on a tag; locally — a dry run.

The full register with criteria and row links is [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md).
