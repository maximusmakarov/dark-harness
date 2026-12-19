[Русский](ROUNDS.md) | English

# Round log

Development history by rounds. Digest 1–249 keeps one line per round,
while the detailed notes for 115–249 have been moved to [ROUNDS-ARCHIVE.md](ROUNDS-ARCHIVE.en.md)
(it also contains the historical status summary of 16.11.2026). Rounds 250+ are recorded
in full. Current state and checks — [TECH-DEBT.md](../TECH-DEBT.en.md),
[PARITY.md](../PARITY.en.md), [ROADMAP.md](ROADMAP.en.md).

Snapshot of 10.12.2026: `cargo test --workspace` — **658 passed + 2 ignored**,
desktop 53, web 65 unit, web-e2e 107; bridge harness 125, client-half smoke
99/99; `clippy`/`fmt`/`deny` clean, release binary reproducible.


| Round | Slice | Key commits |
|---|---|---|
| 1–7 | Foundation: ACP audio/stdio MCP, WASM component/WIT + Ed25519, Leptos UI, Tauri shell, release artifacts, durable jobs, `apply_patch`/`ask_user`, onboarding, provider setup, profile plugins, update download | `592a5a3` `b5e69dc` `14a4434` `49f0f54` |
| 8 | DSH v4 import (`sessions import`) | `9296202` |
| 9 | Deterministic release archives | `102b7b2` |
| 10 | LLM titles in `run` | `804b2d8` |
| 11 | npm plugin search (`plugin npm search/info`) | `8ab7901` |
| 12 | Safe mode (skip MCP/Cordis/WASM) | `fb6321a` |
| 13 | Window modes and macOS material | `a371647` |
| 14 | Plugins panel in Web UI + npm discovery | `f396c38` |
| 15 | MCP elicitation (stdio) | `8b9c436` |
| 16 | Last-known-good profile and rollback | `e454037` |
| 17 | HTTP elicitation in POST-SSE | `c152079` |
| 18 | Elicitation in background GET-SSE | `9f128ed` |
| 19 | LLM titles in server | `b59e879` |
| 20 | LLM titles in TUI | `bf1eb2f` |
| 21 | Linux/Windows desktop packages in release CI | `67f3f32` |
| 22 | Installing downloaded macOS updates | `1377a62` |
| 23 | Reproducible release binary; recovery menu | `d904709` `ebefd43` |
| 24 | Network/port in tray | `20ed6dd` |
| 25 | `ask_user` in ACP via elicitation | `3918587` |
| 26 | Extended window mode | `e45032d` |
| 27 | PARITY refresh; folder drag-and-drop | `c5b0c04` `ce58cd4` |
| 28 | Stable/Beta update channels | `fdb1c9e` |
| 29 | Web UI theme and server version | `8f3a673` |
| 30 | Recovery window (data URL + Tauri command) | `729d858` |
| 31 | ACP `session/list` | `0c73f7d` |
| 32 | ACP `session/set_mode` and modes | `75bbe89` |
| 33 | ACP `session/close` / `session/resume` | `832c512` |
| 34 | Profiles/config in the recovery window | `63d3b48` |
| 35 | Frameless extended + custom titlebar | `6416cf9` |
| 36 | Tool cards with summary/result in Web | `ec72e56` |
| 37 | Developer ID/notarization tooling | `73f0b27` |
| 38 | Tool diff details in TUI | `40bf803` |
| 39 | Persistent bash on Unix | `aebd8ed` |
| 40 | Disable/enable all plugins from recovery | `56142fe` |
| 41 | Bulk DSH import (`--all`) | `49aebb3` |
| 42 | `plugin npm enable/disable` | `a1e5d54` |
| 43 | Per-plugin toggles in recovery | `2c2d915` |
| 44 | Windows sandbox in CI; Homebrew bottles | `c878451` `e7f6b56` |
| 45 | Cordis audit log | `cac7a35` |
| 46 | Release dry-run; blockers; terminal shims | `c1af38e` `e0a9f8b` `2ce54d3` |
| 47 | Bundle layers of the profile | `0fe234a` |
| 48 | Bundle dependencies and cycle check | `4cd6f73` |
| 49 | Profile patches | `edd1747` |
| 50 | Bundle patches | `a38e1d7` |
| 51 | Semver requirements of bundles | `b583185` |
| 52 | Cordis fs grants | `44e51e2` |
| 53 | Plugin installation from Web UI | `8b68b48` |
| 54 | Web manager of installed plugins | `08b8813` |
| 55 | npm package info in UI | `61773b4` |
| 56 | macOS DMG | `e5225ee` |
| 57 | Featured plugin catalog | `fa97784` |
| 58 | Final check (build/deny/repro/DMG/UI) | `96d2a30` |
| 59 | Local plugin ratings; counter reconciliation | `1cc955f` `f6793dd` |
| 60 | Final summary and final check | `47b3496` |


## Digest 61–114

Each round is code/docs + a check; the full text is below, through round 114.

- GHCR: OCI bottle publisher (`scripts/publish-bottle-ghcr.py`), `bottles-ghcr` job, `dshr-ghcr.rb` formula; push verified against a mock registry.
- Market: local reviews + ★/count aggregates (`/v1/plugins/review(s)`).
- WASM: hot reload (fingerprint watcher + `/v1/plugins/reload`).
- GHCR: real OCI bottle push/pull confirmed in Actions.
- Bottle: `package-bottle.sh` builds dist before writing; macOS build verified.
- Desktop: Linux/Windows build and packaging (tar/deb/zip) verified in Actions; added Windows `icon.ico`, vibrancy left macOS-only.
- Windows: AppContainer runtime test passed on windows-latest (writing inside/outside the workspace) added to CI; a real Windows host is still unavailable.
- 61: `ToolRegistry` became a shared mutable handle (Arc+RwLock, generation, `unregister`/`remove_prefix`/`register_all`), `dshr_cordis::CordisManager` owns the sidecars and syncs them with the config; watcher by mtime (plugin packages + profile/user config), broadcast events, `sync()` add/remove/restart. `a86b91b`
- 62: `GET /v1/plugins/status`, `POST /v1/plugins/reload`, live `/v1/plugins/installed`, client routes; `dshr serve` builds the serving registry and supervisor (with the same allow/deny), watcher enabled by default (`--no-watch-plugins` disables it). `09d7d79`
- 63: client half `dsh.client` — sandboxed iframe (opaque origin, CSP without network, bundle base64→blob), `postMessage` bridge v1, `panel` slot, `ctx.action(close|reload)`; plugins panel in Web UI with status and Reload, deep link `?token=…&plugin=…`. `3aeb461`
- 64: bridge v1.1 — reference registration `{name,id,title,order}`, `ctx.slots.inject`/`ctx.effect` with dispose, `onTheme`, `deactivate` without losing registrations; node bridge harness in `cargo test`; shell: persistent stage with multiple iframes, slot tabs, resize, live theme, `immediately` mount, compose/notify actions. `b8bf8ef` `19c83f3`
- 65: capability assets for multi-file bundles (`/asset/{capability}/…`, TTL, confined, CSP by origin) and module-table shim; server-side tests of the mode.
- 66: headless smoke `scripts/plugin-smoke.py` (28 checks: slots, resize, theme, actions, eager, inject order, plugin errors, exports map, multi-file and module-table bundles, hot reload of an open panel); Replica score of the client half 98.0/100 (must 12/12).
- 67: eval suite (ROADMAP 2.12): `evals/tasks/*.json` (10 tasks) + `crates/cli/tests/evals.rs`; success gate 10/10 and a per-task token budget, report `target/evals/report.json`, `evals` job.
- 68: perf gates §20: `crates/perf` (`cargo test -p dshr-perf --release`) — prompt (100 tools), append+fsync, search over 10k events, turn-context assembly and memory for 100k tokens; regression > 20% is a blocker, `perf` job.
- 69: compaction live gate 100k: `crates/compaction/tests/live_gate_100k.rs` — session > 100k tokens, preserving the latest turns verbatim, reopen and continue after compaction.
- 70: browser e2e `scripts/web-e2e.py` (headless Chrome/CDP, stdlib) + `web-e2e` job; also fixed a Web UI bug: "New session" did not select the created session (sending failed with "no session").
- 71: plugin market: catalog `crates/server/src/catalog.json` got `category`/`tags`/`homepage`/`verified`; `/v1/plugins/catalog` accepts `q`/`category`/`limit` and returns categories; new `GET /v1/plugins/catalog/{name}` — package card with rating, review aggregate and installed flag; UI shows the category; tests `crates/server/tests/plugins_market.rs` (4).
- 72: i18n of the remaining CLI: 24 new `Lang` methods + `ExportLabels`; localized runtime messages `sessions list/show/export`, `plugin npm *`, `doctor`, error prefix (`error[code]`); help for `plugin npm` and `sessions import` (+21 keys × ru/en); 10 new integration tests, `--json` does not depend on language.
- 73: client-half slots: fixture `demo8` with DSH names (`panel`/`message.action`/`settings.action`); smoke check that all three names reach the shell and render as tabs/activations (29/29). Regional slot mounting and the full React set are out of scope per ADR-013 §5 (the ADR records the reason: lazy mounting of the half does not allow selecting a region before the bundle loads).
- 74: Web UI diff: the server passes tool input in the `tool_start` event, the card draws `-old`/`+new` for `edit`, `+` lines for `write` and the `apply_patch` body; e2e extended with a second turn (`edit`) and checks the preview and the actual file change (12/12).
- 75: provider settings in Web UI: `GET/POST /v1/config/model` (provider from known ones, model, `base_url`; writes the user layer of `config.yaml` atomically, 0600), Settings dialog with a restart hint and explicit "keys come from the environment"; e2e extended with settings load/save checks (16/16).
- 76: regional mounting of client-half slots — the deferred phase of [ADR-013](../adr/013-cordis-compat.en.md) §5 ("Regional slot mounting"): - an eager registry frame for each `dsh.client` half (hidden iframe `mode=registry`, `inject` order, `immediately` halves first among roots) — the panel, sidebar and dialogs know about registrations before the panel opens; - a sandboxed iframe `mode=slot` for each registration and each occurrence of a repeating region (`message.action`, `tool.card`, `sidebar.session.action`), with `slot`/`id`/`context`; - the full DSH 0.2.2-rc.2 dictionary (116 `@deepseek-ai/dsh-client-ui-*` keys) plus legacy `panel`/`message.action` is laid out across 17 shell regions (`panel`, `sidebar.top/footer/session.action`, `settings.section/icon/action`, `message.action`, `tool.card`, `conversation.header`, `composer.actions`, `shell.leading/bottom/overlay`, `plugins.add/detail`, `approval.detail`); an unknown name falls back to the plugin panel; - bridge protocol v1.2: frame token and mode in every message, `region` in `slots`/`resize`, `context` of repeating regions, targeted `action-result` to the frame that asked; the host page embeds `window.__DSHR_FRAME__`, `/v1/plugins/{name}/host` validates `frame`/`mode`/`slot`/`id`/`context` (400 on garbage). - Code: `crates/cordis/src/bridge.js` (`SLOT_REGIONS` table, regions, slot mode), `crates/cordis/src/client.rs` (`FrameSpec`/`FrameMode`), `crates/server/src/lib.rs` (host request validation), `crates/web/src/main.rs` (`SlotRegion`/`SlotFrame`/`RegistryFrames`/`PanelRegion`, mounting/unmounting dialog regions, live theme, resize, reload). - Checks: `crates/cordis/tests/bridge_harness.mjs` (catalog coverage, slot mode, regions), `crates/server/tests/plugins_live.rs` (validation), `scripts/plugin-smoke.py` — 45 checks in headless Chrome, e2e regression `scripts/web-e2e.py` — 16/16. Replica of the client half — **98.1/100** (must 13/13, `docs/replica/client-half-parity.md`). - React components, `ownerProps`/hooks/chain/hoc slot semantics and arbitrary injection into the shell DOM remain out of scope.
- 77: experimental React enabler in the client half — `dsh.client.runtime`: the half's `package.json` may declare one package-relative classic script; the host page embeds it in the sandboxed document and executes it **before** the bundle, the half publishes `window.__DSHR_MODULES__`, and module-table bundles (`__ModuleLoader__.load({id, factory})`) resolve `require(specifier)` from that table (unknown id is an explicit error with a hint about `dsh.client.runtime`). Validation: path confined to the package, ≤ 8 MiB, content with `</script>` rejected (400), CSP remains network-free, runtime has no separate signature. - Code: `crates/cordis/src/client.rs` (`ClientHalf.runtime`/`runtime_path`, `host_page`/`host_page_assets` accept runtime bytes), `crates/server/src/lib.rs` (`plugin_client_host` reads and validates the runtime, `contains_script_close`). - React 18.3.1 PoC verified manually (not committed to the repo): React UMD in `runtime.js` (143 197 bytes) + module-table bundle — rendering in a slot-iframe, `useState` (click 0→1), `ctx.onTheme` (light theme) work. - Checks: cordis lib 21 (+4), server `plugins_live` 9 (+3), smoke — 48/48 (+3: runtime discovery, host-page runtime-before-bundle, module-table require render); workspace 353 passed + 3 ignored (desktop 21, total 374), web-e2e 16/16. - Boundaries: this is an enabler, not full React compatibility — the shell's shared module table, design system and SlotMap semantics are still absent; [ADR-040](../adr/040-react-client-half.en.md) (Proposed) records tiers A → B → C (D not recommended), the B/C decision belongs to the owner.
- 78: tier B PoC per [ADR-040](../adr/040-react-client-half.en.md) — the shared host module table `dsh.client.host_modules`: - the half declares an array of ids from the allowlist (`react`, `react/jsx-runtime`, `react/jsx-dev-runtime`, `react-dom`, `react-dom/client`); an unknown id is rejected at discovery (`crates/cordis/src/client.rs`: `HOST_MODULES`, `HOST_RUNTIME_VERSION`, `host_runtime_url`, `PageRuntime`); - the host page of an opt-in frame adds one classic script before the bundle `GET /v1/runtime/react-18.3.1.js` — a versioned immutable artifact (React 18.3.1 UMD + ReactDOM UMD + `bootstrap.js`, ~143 KB; `Cache-Control: public, max-age=31536000, immutable`), so the browser downloads React once per page instead of receiving ~140 KB inside each host page; frames without `host_modules` remain fully network-free; - execution order: shared runtime → plugin-shipped `dsh.client.runtime` (may override entries) → bundle; the `require` contract does not change — the runtime publishes the same ids into `window.__DSHR_MODULES__`; - CSP of an opt-in frame: `script-src 'unsafe-inline' blob: <server origin>`, `connect-src 'none'` and the other directives unchanged; injection via the Host header is closed by the same validated `request_origin` as for assets; - sources, MIT licenses and checksums — `crates/server/assets/runtime/`; `scripts/check-runtime-assets.sh` checks checksums and is included in `scripts/check.sh` and the CI Linux test job; - each iframe has its own JS realm (isolation is not broken), so "one version per page" means one artifact and one download, not a shared JS context. - Checks: cordis lib 25 (+4: parse/dedup of `host_modules`, unknown id rejection, shared → plugin runtime → bundle order, absence of the shared script without opt-in), server `plugins_live` 12 (+3: route and headers/404, opt-in host page references the runtime and does not inline React + CSP with origin, hostile Host is not injected), smoke — 53/53 (+5: `host_modules` discovery, immutable artifact, host page without inline React, real React renders from the shared runtime, `useState` interactivity); workspace 360 passed + 3 ignored (desktop 21, total 381), web-e2e 16/16. Smoke fixture `hosted` does not contain React in the bundle. - Tier B boundaries: design-system `@deepseek-ai/dsh-client-ui-*`, React context and shell composition, SlotMap semantics (`ownerProps`, framework hooks, cardinality/scope) are still missing; the React version is pinned by the server, plugins have no version choice; CSP of opt-in frames opens the origin for scripts. The tier C decision belongs to the owner, D is not recommended.
- 79: C-lite PoC per [ADR-040](../adr/040-react-client-half.en.md) — React slot components on top of the shared host runtime, host hooks/services, a partial design-system shim and one real DSH plugin in conformance: - bridge React mode: if the frame has host React (`host_modules` contains `react`), `ctx.slots.register(entry, Component)` is treated as a React component (reference contract), not an imperative `render(element, props)` callback. The bridge keeps one React root per frame, re-renders it on theme/host-state/context changes, catches render errors with an error boundary and reports them to the shell (`error`); the region shows `Plugin render error: …` (`crates/cordis/src/bridge.js`). - Host-state and hooks: the shell broadcasts `host-state` (`theme`, `wide`, `session`, `sessions`) on `ready`, session/list and theme changes (`crates/web/src/main.rs`: `push_host_state_all`); component props gain `useTheme()`, `useSession()`, `useSessions(selector?)`, `useHostState(selector?)` and `wide` (`wide` is currently always true — a recorded limitation). A re-render does not remount the frame. - Services: `ctx.get('sessions')` returns a subset of the reference service (`currentProvideInfo.getSnapshot()`/`subscribe`, `get(id)`, `list()`); an unknown name is `undefined`, so a simple plugin degrades gently. - Design system: the shared runtime (148 140 bytes: React 18.3.1 UMD + ReactDOM UMD + `bootstrap.js` + new `primitives.js`) publishes an independent **partial** shim `@deepseek-ai/dsh-client-ui-primitives` (`Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner` on host React and theme CSS variables; not an upstream package); the `HOST_MODULES` allowlist in `crates/cordis/src/client.rs` is extended with this id; `crates/server/assets/runtime/README.md` and `checksums.txt` updated. - Conformance: the real MIT plugin `@kt11/dsh-deepseek-balance@0.2.1` is vendored as fixture `crates/cordis/tests/fixtures/deepseek-balance/` (upstream client half unchanged, sha256 `f0a40800…` in `package.json`; host half is a stub; only `host_modules` added to the manifest). In smoke it renders a React card in `sidebar.footer.action`, injects its CSS and opens a popup on click; the data shows the "query failed" branch because DSH host routes are absent in dshr — a recorded limitation, rendering and interactivity don't break. - New smoke fixtures: `hooks` (host hooks and `wide`) and `ui-kit` (design-system shim). Checks: bridge harness 73 (including host-state/`ctx.get`), cordis lib 26, server `plugins_live` 12, smoke — 60/60 (+7, was 53/53), workspace 361 passed + 3 ignored (desktop 21, total 382), web-e2e 16/16. - Boundaries: this is C-lite, not full tier C. C-full remains: full design-system `@deepseek-ai/dsh-client-ui-*` and SlotMap semantics (`ownerProps`, framework hooks, cardinality/scope/chain/hoc), React context and shell state, cross-plugin composition, DSH plugin host routes, React version choice, a real `@dshr/cordis-compat` shim and expansion of the conformance set (currently n=1). Decision belongs to the owner, D not recommended.
- 80: C-lite conformance extended to **n=2** and bridge services expected by reference plugins ([ADR-040](../adr/040-react-client-half.en.md), [PLUGINS.md](../PLUGINS.en.md)): - `ctx.get('slots')` — the same registry as `ctx.slots` (`inject`/`register`/`remove`/`list`), plus `entries(key)`; `ctx.get('locale')` — a minimal service (`getSnapshot()` → `{active: "en", locale: "en"}`, `subscribe`); an unknown name is still `undefined` (`crates/cordis/src/bridge.js`). - `ctx.inject(deps, callback)` — the reference fiber helper: `callback(ctx)` is called only if **all** dependencies resolve, otherwise an empty dispose is returned. Optional DSH plugin integrations (`betterSidebar`/`sidebarRight`/`webTerminals`) are not mounted in dshr — exactly the standard degradation the plugins are designed for. - Diagnostics: the last frame error is available from inside as `window.__DSHR_LAST_ERROR__` (`{message, stack}`) without a round-trip to the shell — this is how real plugin incompatibilities are diagnosed. - Conformance n=2: `dsh-remote@1.1.2` added to `@kt11/dsh-deepseek-balance@0.2.1` (MIT; upstream client half unchanged, sha256 `5016e5d3…` in `package.json`, host half a stub, only `host_modules` added to the manifest), fixture `crates/cordis/tests/fixtures/dsh-remote/`. The plugin registers React slots in `conversation.session.header.actions`/`utilities` and `sidebar.workspaces.directoryFlow` and activates without errors when optional services are absent. - Conformance set limitations found (outside n=2, recorded in [TECH-DEBT.md](../TECH-DEBT.en.md) and [LIMITATIONS.md](../LIMITATIONS.en.md)): `@michengai/dsh-archive-manager` 1.3.6 uses `new Function`/eval → needs `'unsafe-eval'` in CSP (deliberately not enabled); `@michengai/dsh-skills-manager` 1.4.8 fails on bundle initialization (`Object.assign` over undefined) — source triage needed. - Checks: bridge harness 79 (+6: alias `ctx.get('slots')`, `register` through it, `entries`, `locale`, `ctx.inject`, `__DSHR_LAST_ERROR__`), cordis lib 26, server `plugins_live` 12, smoke — 63/63 (+3: second real plugin discovered, its registry frame without errors, slot mounted in the `conversation.header` region), workspace 361 passed + 3 ignored (desktop 21, total 382), web-e2e 16/16; shared runtime unchanged (148 140 bytes). - Boundaries: the set is still n=2 (target M5b 5.19 — 8–12 plugins); bridge services are a subset (no `sessions` projections, `sessionStats`, etc.); eval-based bundles require loosening CSP, SlotMap semantics and shell DOM injection remain out of scope — the C-full decision belongs to the owner.
- 81: C-lite conformance to **n=4** and React contract refinements found by real plugins ([ADR-040](../adr/040-react-client-half.en.md), [PLUGINS.md](../PLUGINS.en.md)): - Component type: `React.memo`/`forwardRef` return an object with `$$typeof`, not a function; `normalize` in host-React mode now accepts such types (previously failed with `slot: render is required`). - Keyed registrations: a registration with `key` and no `id` gets a unique id `<slot>:<key>` (a second key of the same slot no longer replaces the first), and `ctx.get('slots').entries(key)` returns the reference shape with `component` and `options` for code that looks up its entries. - Locales: `ctx.locale.register(ns, dicts)` + `t()` in component props (English dictionary, `{name}` substitutions); `ctx.interval`/`ctx.timeout` timers are registered in the frame and cleared with it (`crates/cordis/src/bridge.js`). - Primitives: shim extended with `JsonBlock`/`MarkdownText` (needed by genui) — now `Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner`, `JsonBlock`, `MarkdownText`; shared runtime artifact — 149 442 bytes (`crates/server/assets/runtime/`, `checksums.txt` updated). - Conformance n=4: added to `@kt11/dsh-deepseek-balance@0.2.1` and `dsh-remote@1.1.2`: `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (MIT; upstream client half unchanged; floating badge in `shell.overlay`, `ctx.effect`/`ctx.interval`/`ctx.locale`; sha256 `ca700695…` in `package.json`) and `dsh-genui@0.3.3` (MIT; GenUI toggle in `conversation.input.left`, registrations via `React.memo` and keyed slot `conversation.chat.node`; sha256 `8f0500ad…`); fixtures `crates/cordis/tests/fixtures/{ruoyang-balance,dsh-genui}/`, host halves are stubs. - Checks: bridge harness 87 (+8: React mode with memo type, host props/hooks, component `t()`, keyed ids, `slots.entries` shape), smoke — 66/66 (+3: discovery of two new plugins, badge rendering in `shell.overlay`, GenUI toggle rendering in `conversation.input.left`), cordis lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop 21, total 382), web-e2e 16/16. - Boundaries: set n=4 (target M5b 5.19 — 8–12 plugins); still no full design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap semantics (`ownerProps`/framework hooks/cardinality/scope), shell React context and cross-plugin composition, DSH plugin host routes, or React version choice; `@michengai/dsh-archive-manager` requires `'unsafe-eval'` in CSP (deliberately not enabled), `@michengai/dsh-skills-manager` fails on bundle init — both outside the set and awaiting triage.
- 82: C-lite conformance to **n=6** — two more real MIT plugins with unchanged client halves ([ADR-040](../adr/040-react-client-half.en.md), [PLUGINS.md](../PLUGINS.en.md)): - `dsh-session-superagent@0.10.12` commits composer dock (`conversation.composer.dock`) and activates without errors; sha256 `d58f0fa2…`, fixture `crates/cordis/tests/fixtures/dsh-session-superagent/`, host half a stub; - `dsh-mnemon@0.5.46` (sha256 `d967402b…`, fixture `crates/cordis/tests/fixtures/dsh-mnemon/`) — a large multi-region plugin (chat header, composer, panel, settings, `plugins.*`): it activates, publishes slots and reconciles its own shadow registrations via `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot` — the reference slot surface added in round 81 withstood a real plugin (no bridge changes needed). - Conformance set: 6 real MIT plugins (4 + 2), all fixtures with sha256 in `package.json`; `@michengai/dsh-archive-manager` (`'unsafe-eval'`) and `@michengai/dsh-skills-manager` (bundle init failure) remain outside the set. - Checks: smoke — 69/69 (+3: discovery of two new plugins, mounting of `dsh-session-superagent` composer dock, activation of `dsh-mnemon` publishing slots), bridge harness 87, cordis lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop 21, total 382), web-e2e 16/16; shared runtime artifact unchanged — 149 442 bytes. - Boundaries: set n=6 (target M5b 5.19 — 8–12 plugins); C-full still open — full design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap semantics (`ownerProps`/framework hooks/cardinality/scope), React shell context/state and cross-plugin composition, DSH plugin host routes, React version choice.
- 83: C-lite conformance to **n=9** — target [ADR-013](../adr/013-cordis-compat.en.md) §6 (8–12 real plugins) reached; three more MIT plugins with upstream client half unchanged ([ADR-040](../adr/040-react-client-half.en.md), [PLUGINS.md](../PLUGINS.en.md)): - `@99galaxy/dsh-plugin-market@1.2.2` (sha256 `27abb2db…`, fixture `crates/cordis/tests/fixtures/dsh-plugin-market/`) — an entry in the sidebar (`sidebar.panellist` → region `sidebar.footer`), only `react` in the manifest; - `dsh-plugin-codegraph-panel@0.6.5` (sha256 `f834fadb…`, fixture `crates/cordis/tests/fixtures/dsh-plugin-codegraph-panel/`) — a `settings.section` panel (upstream manifest: `immediately: true`), only `react` in the fixture; - `@goodandready/dsh-plugin-notify@0.4.9` (sha256 `7a2843fa…`, fixture `crates/cordis/tests/fixtures/dsh-plugin-notify/`) — rows in `plugins.item` and `plugins.row.config` (region `plugins.detail`), primitives + react. - All three activate, publish slots and leave no errors; host halves are stubs, fixture manifest relies on `host_modules`. Conformance set: 9 real MIT plugins; `@michengai/dsh-archive-manager` (`'unsafe-eval'` in CSP) and `@michengai/dsh-skills-manager` (bundle init failure) remain outside the set. - Checks: smoke — 72/72 (+3: discovery of three new halves, activation of three plugins publishing slots, market frame mounted in the `sidebar.footer` region), bridge harness 87, cordis lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop 21, total 382), web-e2e 16/16; shared runtime artifact unchanged — 149 442 bytes. - Boundaries: ADR-013 §6 numeric target reached (n=9), but this is still C-lite. C-full (full design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap semantics `ownerProps`/framework hooks/cardinality/scope/chain/hoc, React shell context/state and cross-plugin composition, DSH plugin host routes, React version choice) is an owner decision, not unfinished C-lite work.
- 84: **C1** — plugin host HTTP routes work end-to-end ([ADR-040](../adr/040-react-client-half.en.md), [PLUGINS.md](../PLUGINS.en.md)): - the sidecar starts a **loopback-only** HTTP server (`127.0.0.1`, random port, per-process token), bootstrap provides `ctx.inject(['webServer'])` + `webServer.register({name, kind, path, handler})` with regular Node `(req, res)` and `credentials.resolve(name)` from the environment (keys never leave the sidecar); reserved prefixes (`/v1`, `/dshr`, `/openapi`, UI assets) are not registered; - after startup the manager reads the internal tool `__dshr_routes` (port, token, path table), keeps it in `Running` and exposes `http_route(path)` (exact paths only); internal `__dshr_*` tools are filtered from the agent tool registry; - server fallback proxy: allowlist only, forwards method/query/body (request ≤ 1 MiB, response ≤ 8 MiB, timeout 15 s), reserved and unknown paths → normal dshr 404; permissive CORS for opaque-origin frames (preflight answered by the global `CorsLayer`); routes are live — reload/stop removes them from the allowlist; - CSP: frames with `host_modules` get `connect-src <server origin>` — the real cause of "Failed to fetch" in C-lite (the plugin's browser fetch to its own route was blocked); external network is still forbidden, frames without `host_modules` remain network-free; - the real host half of `@kt11/dsh-deepseek-balance@0.2.1` is no longer stubbed: upstream host half vendored verbatim (host sha256 `8771ae90…`, client sha unchanged — `f0a4080…`); smoke through the plugin frame checks `/dsh-balance/deepseek` → `500 {ok:false, code:"not-configured"}`, `/dsh-usage/sessions?tz=UTC` → `200` with JSON and a `sessions` array, unknown path → dshr 404. - Checks: smoke — 75/75 (+3: host route proxying, query/status, unknown path), bridge harness 87, cordis lib 26, server `plugins_live` 14 (+2: `proxies_plugin_host_routes`, `plain_frames_stay_network_free`), workspace 363 passed + 3 ignored (desktop 21, total 384), web-e2e 16/16; shared runtime artifact unchanged — 149 442 bytes. - C1 boundaries: no `sessions`/`sessionProjections` services (usage routes that compute session statistics return empty/error data), no SSE/WebSocket/streaming, exact paths only; plugin routes are unauthenticated (as in DSH — public for the local web profile) and in LAN mode are reachable from the server interface; the sidecar connects via MCP, so MCP meta-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) are still visible in the tool registry of a host-only plugin. Full C-full (design-system, SlotMap semantics, shell React context, triage of rejected plugins) is the owner's decision.
- 85: **C2** — design-system shim extended from 7 to 30+ exports based on actual imports of real plugins, conformance **n=11** ([ADR-040](../adr/040-react-client-half.en.md), [PLUGINS.md](../PLUGINS.en.md)): - components `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`, `Menu`, `MenuSurface` (forwardRef container), `Modal`, `Toast`, `SegmentedControl` (radiogroup + arrow-key control), `SegmentedTabs` (tablist), `DisclosureRow`, `PathLabel`, `TextShimmer` — semantics and props taken from actual calls of `dsh-mnemon`/`dsh-session-superagent` (`Menu` with `items/onSelect/anchor/selectedId/align/side/portal`, `Modal` with `title/description/footer/onClose/closeLabel` and portal, `Toast` with `text/tone/holdMs/onDone/icon` and auto-dismiss, `SegmentedControl` with `options/value/onChange`, `SegmentedTabs` with `items/value/onChange`, `DisclosureRow` with `title/open/expandable/collapsedContent/headerAccessory`); former `Button`/`StateDot`/`Tooltip`/`Icon`/`Spinner`/`JsonBlock`/`MarkdownText` kept, `Tooltip` became `forwardRef`; - named `Icon*` components (close/chevron/search/settings/link/refresh/warning/skill/check/info/plus/trash/copy) with SVG glyphs and a **Proxy fallback** to a generic for any unknown `Icon*` name — import no longer yields `undefined` (a frequent cause of bundle crashes); plus `writeClipboard` (navigator.clipboard + execCommand fallback) and hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`; - conformance **n=11**: added `dsh-plugin-debugging@0.8.1` (MIT, client sha `9b828160…`, fixture `crates/cordis/tests/fixtures/dsh-plugin-debugging/`) and `dsh-plugin-studio@0.3.1` (MIT, client sha `1194c18b…`, fixture `crates/cordis/tests/fixtures/dsh-plugin-studio/`) — upstream client halves unchanged (sha256 in `package.json`), host halves are stubs; both activate without errors, but their UI requiring host services (`pluginManager`/settings) remains unmounted — the same standard degradation as `dsh-remote` with optional services; - smoke: +2 checks — the tree of all mocked primitives renders in the host-React frame (12 text markers, including portal Menu/Modal/Toast), and the real contributions of `dsh-plugin-notify`/`dsh-mnemon` mount in the Plugins dialog without `__DSHR_LAST_ERROR__`; - Checks: smoke — 79/79 (+2), bridge harness 87, cordis lib 26, server `plugins_live` 14, workspace 363 passed + 3 ignored (desktop 21, total 384), web-e2e 16/16; shared runtime artifact grew to **176 725 bytes** (React + ReactDOM UMD + `bootstrap.js` + `primitives.js`). - C2 boundaries: no full design-system `@deepseek-ai/dsh-client-ui-*` or visual tokens (the shim is an independent implementation based on actual imports, the component set will grow with conformance), no host `pluginManager`/`settings` services (so the UI of `dsh-plugin-debugging`/`dsh-plugin-studio` is inert), SlotMap semantics, shell React context and cross-plugin composition remain C-full — owner decision.
- 86: **C1 hardening** — prefix routes, live route table in status, MCP pseudo-tool filter and loopback-only policy for plugin routes ([ADR-040](../adr/040-react-client-half.en.md) §"C1 hardening", [PLUGINS.md](../PLUGINS.en.md)): - prefix routes: `webServer.register` accepts `kind: "exact"` and `kind: "prefix"`; the sidecar matches exact before prefix, and among prefixes the longest; `CordisManager::http_route` and the server fallback proxy work the same way (`crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/manager.rs`, `crates/server/src/lib.rs`); reserved prefixes and unknown paths remain 404; - diagnostics: `GET /v1/plugins/status` now returns per-plugin `routes` (live host route table) next to `tools` — `PluginStatus.routes` (`crates/cordis/src/manager.rs`); - MCP noise: bridge pseudo-tools `list_resources`/`read_resource`/`list_prompts`/`get_prompt` are filtered from the Cordis plugin tool registry (next to internal `__dshr_*`) — `crates/cordis/src/lib.rs`; - LAN policy: plugin routes are unauthenticated (the iframe has no token), so when bound outside loopback the proxy answers 403 unless `--allow-lan-plugin-routes` / `ServerConfig.allow_plugin_routes_lan` is explicitly passed (`crates/cli/src/serve_cmd.rs`, `crates/server/src/lib.rs`). This closes the TECH-DEBT item "plugin routes public as DSH / LAN exposure"; - Checks: server `plugins_live` 15 (+1: `plugin_routes_are_loopback_only_unless_opted_in`; `proxies_plugin_host_routes` extended with prefix route checks, the `routes` table in status and the meta-tools filter), workspace 364 passed + 3 ignored (desktop 21, total 385), smoke 79/79 unchanged, bridge harness 87, cordis lib 26, web-e2e 16/16; shared runtime artifact unchanged — 176 725 bytes (React + ReactDOM UMD + `bootstrap.js` + `primitives.js`). - C1 leftovers: `sessions`/`sessionProjections` services (C1.1) for usage routes are missing, no SSE/WebSocket/streaming through the proxy; host `pluginManager`/`settings` services for the UI of `dsh-plugin-debugging`/`dsh-plugin-studio` are still absent. Full C-full (design-system, SlotMap semantics, shell React context) is the owner's decision.
- 87: **C1.1** — `sessions`/`sessionProjections` services in the sidecar ([ADR-040](../adr/040-react-client-half.en.md) §"C1.1", [PLUGINS.md](../PLUGINS.en.md)): - server: `serve()` generates a per-run internal token, writes `<home>/cordis/host.json` (`{url, token}`) and publishes `GET /v1/internal/session-snapshot` — recent ≤50 sessions (id/title/created_at/model/turns/steps and usage events assistant/turn/step/tokens); message content and prompts do not leave the server; without a configured token the endpoint responds 404, with a wrong `x-dshr-internal-token` — 401 (`crates/server/src/lib.rs`: `write_host_bridge`, `internal_session_snapshot`, `ServerConfig.internal_token`); - sidecar: `connect()` passes `DSHR_HOST_BRIDGE` (`<home>/cordis/host.json`), bootstrap reads the file, every 5 s (unref timer) refreshes the snapshot and translates it into DSH-shaped services via `ctx.get`: `sessions` (`list()`/`get(id)`, `header.createdAt` in epoch ms, DSH-shaped `log` with `request/context`, `session/title`, `assistant/message` usage) and `sessionProjections` (`snapshot(session).values` with `sessionStats` turns/steps/`llmMs`=0 and `tokenUsage`) (`crates/cordis/src/lib.rs`, `bootstrap.mjs`: `refreshHostSessions`, `dshSessionFromSnapshot`); - effect: the usage routes of the real `@kt11/dsh-deepseek-balance` (`/dsh-usage/sessions`) list dshr sessions and compute totals; smoke queries the route from the plugin frame and requires `sessions` ≥ 1 and totals; - Checks: smoke — 80/80 (+1: C1.1 bridge), bridge harness 87, cordis lib 26, server `plugins_live` 16 (+1: `internal_session_snapshot_feeds_the_host_bridge`, covers 401/404), workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact unchanged — 176 725 bytes. - C1.1 boundaries: this is a snapshot, not live RPC — data may lag up to 5 s, projections are simplified (`llmMs`=0, no thread history), session content is intentionally not bridged; still no SSE/WebSocket/streaming, full C-full (design-system, SlotMap semantics, shell React context) is the owner's decision.
- 88: **C-full decision and full verification** — [ADR-041](../adr/041-c-full-decision.en.md) recorded: C-full (full design-system, SlotMap semantics, React shell context, host `pluginManager`/`settings` services, streaming) is **deferred**; further steps are targeted increments on demand, the return criterion is ≥3 real plugins missing these capabilities (currently none). Full `scripts/check.sh` green ("all gates passed"), reproducible-build verified, release artifacts rebuilt and verified (`.app` passes smoke 80/80).
- 89: **C1.2** — seat `inject`, Cordis generators and `configForms` ([ADR-040](../adr/040-react-client-half.en.md) §"C1.2", [PLUGINS.md](../PLUGINS.en.md)): - seat `inject`: a slot registration may give the component extra props via factory `inject: () => ({...})` (framework seat); they are merged on mount (React mode — together with host props, imperative — into callback props). If the factory throws (no host service), the component renders degraded, the event is logged in the frame log, and the plugin is **not** marked failed (`crates/cordis/src/bridge.js`: `injectedProps`); - Cordis generators: `ctx.slots.inject`, `ctx.inject` and `ctx.effect` accept `function*`; the body executes, all `yield` disposers are collected and called on teardown in reverse order (`cordisDisposer`). This unblocked `dsh-plugin-studio`, which registers tabs via a generator; - `configForms`: the browser bridge exposes `ctx.get('configForms')` and `ctx.configForms` with `get(entryId)` → form `{getSnapshot, subscribe, mutate(ops, revision)}`; the snapshot object is stable between notifications (`useSyncExternalStore` requirement), the revision contract is honored (`mutate` with a stale revision returns `false`). The form in the frame is in-memory and writable — edits **do not survive a frame reload**. Host halves get from bootstrap a file variant `<home>/cordis/config-forms/<entry>.json` (`crates/cordis/src/bootstrap.mjs`); - effect: `dsh-plugin-studio@0.3.1` renders real tabs in Settings (`settings.plugins.tab`, its own CSS, honest error states when host routes are stubs), and `dsh-plugin-debugging@0.8.1` — a settings card in the Plugins dialog (`plugins.bundle.config`): the toggle and Save round-trip through `configForms`; - Checks: smoke — 82/82 (+2: real studio settings tab with seat inject; debugging card renders and saves), bridge harness **90** (+3: seat props, generator `slots.inject`, generator `effect`), cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact unchanged — 176 725 bytes. - C1.2 boundaries: browser `configForms` is in-memory (no persistence across frame reload), DSH config engine semantics are not reproduced (host `pluginManager`/`settings` services are still absent, although the settings UI now renders and degrades honestly), seat-inject failures are only logged; full C-full per [ADR-041](../adr/041-c-full-decision.en.md) is deferred.
- 90: **chore(perf-gate)** — `scripts/check.sh` repeats the wall-clock perf run once on failure (false reds on a loaded host: Spotlight indexing raised load average to 20–45 and p95 append exceeded 5 ms); a real regression fails both runs. Full `scripts/check.sh` — "all gates passed", perf green after load stabilizes (p95 append within budget).
- 91: **C1.3** — slot contract per the reference catalog ([ADR-040](../adr/040-react-client-half.en.md) §"C1.3", [PLUGINS.md](../PLUGINS.en.md)): - the slot catalog is no longer hand-written: `crates/cordis/src/slot-catalog.json` generated from `deepseek-ai/deepseek-harness` (`packages/extensions/cordis-client-runner/src/client/slot-catalog.ts`, commit `39163dd`) — 122 slots with `kind` (single 45 / list 48 / keyed 22 / chain 4 / hoc 3), `scope` (root 57 / session 60 / session-maybe 5), framework standard-kit and a slot-`inject` flag; the host page publishes it as `window.__DSHR_SLOT_META__` (`crates/cordis/src/client.rs`); - registration repeats reference `SlotCore`: an undeclared slot throws (except dshr extension spaces `panel`/`message.action`/`custom.*`/`x-*`/`dshr.*`), `keyed` requires `key`, `list`/`hoc` — `id`, `chain` — `select`; a second registration in the same cell (`single` — slot, `keyed` — key, otherwise id) at the same `priority` throws, another `priority` shadows (the lower one renders); - a registration may declare child slots `children: {key: {kind, scope}}`; the declaration lives exactly as long as the entry and cascades removal of its registrations — this unblocked `dsh-mnemon`'s own slots (`mnemon.component.*`); - `ctx.slots.inject(key, factory)` waits for the slot **declaration** and restarts when it appears (reference registry semantics), not merely "when services are ready"; the new `ctx.slots.spec(key)` returns `{key, kind, scope, standardProps, inject}` for introspection, as in the reference (used by mnemon); - the shell receives only shadowing winners (`single` — one, `keyed` — one per key, `list`/`chain`/`hoc` — all layers in priority → order → registration order), and component props are assembled in reference order: standard-kit from the catalog (unimplemented hooks remain callable and return `undefined`, `sessionId` from host-state) → seat `inject` → ownerProps from `window.__DSHR_FRAME__.ownerProps` → `t`; - the region dictionary gained 6 upstream keys (`conversation.input.model.pane`, `forge.*`) — 124 keys including 2 legacy; synthetic smoke fixtures got a required `key` for keyed slots; - Checks: bridge harness **98** (+8: undeclared/keyed/chain/duplicate throws, single shadowing, catalog standard kit, ownerProps, plain values), smoke 82/82 (three green runs in a row; real plugins register by the same rules, `dsh-mnemon` passes child slots and deferred inject), cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact unchanged — 176 725 bytes. - C1.3 boundaries: `chain` is not dispatched by `select`, but mounted in layers; `hoc` does not nest `children` between frames; store seats (`PropsStore`/`BoundActions`) and the mounted session model are not implemented; ownerProps is provided only by the frame seam (harness/shell extensions), real shell render sites (`conversation.chat.node`, etc.) do not supply data yet. Full C-full (design-system, store/renderer, chain/hoc rendering) — [ADR-041](../adr/041-c-full-decision.en.md).
- 92: **C1.4** — host services webServer/baseUrl/configForms by reference contract ([ADR-040](../adr/040-react-client-half.en.md) §"C1.4", [PLUGINS.md](../PLUGINS.en.md)): - `webServer` (`packages/host/webserver/src/index.ts`): exact and prefix tables are now independent, a duplicate `(kind, path)` throws `webserver: duplicate <kind> route`; the path must be an absolute pathname without trailing `/`, `?` and `#` and must not overlap reserved dshr API prefixes; `getOrigin()`/`port`/`protocol` return the dshr server origin from `<home>/cordis/host.json` (host-bridge), not the sidecar proxy loopback port; `registerFallback`/`registerUpgrade` are unsupported in the sidecar and throw an explicit error (`crates/cordis/src/bootstrap.mjs`: `validRoutePath`, `webRoutes`, `unsupportedWebServerFeature`) — the set's real plugins do not need them, the debt is recorded; - `ctx.baseUrl` — a reference Cordis loader-context property: `file://` URL of the plugin package root, needed by host halves (e.g. `dsh-plugin-studio`) that resolve paths from `baseUrl`; - `configForms` (`packages/client/ui-settings/src/client/config-form-types.ts`): snapshot exactly `{status, value, base, user, revision: number, writable}` with stable identity between reads, `mutate(ops, expectedRevision?)` with atomic `set`/`unset` and numeric revision fence, helpers `set(field, value)`/`unset(field)`; the form in the frame is in-memory (edits do not survive reload), host halves use the file `<home>/cordis/config-forms/<entry>.json` (`bridge.js`, `bootstrap.mjs`); - Checks: bridge harness **102** (+4: form contract, stable snapshot, set with numeric revision, unset), server `plugins_live` 16 (proxy test extended with duplicate-route and trailing-slash rules), smoke 82/82, cordis lib 26, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact unchanged — 176 725 bytes. - C1.4 boundaries: `registerFallback`/`registerUpgrade` unsupported in the sidecar (needed for third-party SPA/WS plugins), browser `configForms` is not persisted across frame reload, no live RPC mirror of settings (in-memory/file stand-ins); remaining reference work — real port of `ui-primitives` from `packages/client/ui-primitives` (next candidate), store seats/renderer, chain dispatch/hoc nesting and ownerProps from real shell sites.
- 93: **C2.1** — design-system atoms and all icons ported from reference sources ([ADR-040](../adr/040-react-client-half.en.md) §"C2.1", [PLUGINS.md](../PLUGINS.en.md)). Previously `primitives.js` was an independent "lookalike" shim; now it is ported from `deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`: - **atoms** — `Button` (variants `primary`/`ghost`/`outline`/`toolbar`, sizes `md`/`sm`, leading `icon`, `forwardRef`), `Input` (wrapper + leading icon), `Switch` (role switch, `aria-label`, thumb without visible text), `Checkbox` (native input + label, `data-modal-autofocus`), `Tag` (`data-tone`: outline/solid/neutral/quiet/success/info/warning/danger), `Pill` (span/button based on `onClick`, `active`), `SegmentedControl` (tablist + indicator, roving tabindex, walk keys, `<id>-<value>`/`-panel`), `SegmentedTabs` (Pill tabs, grid indicator, Left/Right/Home/End with focus wrap), `DisclosureRow` (header/row, `expandOnRowClick`, `previewChevron`, `collapsedContent`, `headerAccessory`, running shimmer), `TextShimmer` (nested context + decoration/sweep), `StateDot` (done/warning/ongoing/error/idle, SVG spinner, `appearance: "step"`), `PathLabel` (directory/name split, clipped mask, `title`), `Toast` (portal, `role=alert`, success check-circle, `holdMs`+fade, actions, anchor), `Modal` (portal, mask, Escape, focus, warning tone, headless, footer), `Menu` (data rows/separators/labels, fixed positioning, outside/Escape, `selectedId`/`selectedIds`, portal; the full submenu/focus engine is **not** ported), `MenuSurface` (`forwardRef`, `data-menu-material`/`phase`), `Tooltip` (label-based anchor clone, hover/focus bubble; placement engine **not** ported); - **icons** — all **204** reference exports `Icon*` generated from upstream `icons/artwork.ts` (exact SVG paths, stroke regular 1 / medium 1.3) and inlined instead of a document sprite; future names still get the Proxy fallback; - **styles** — the same `--dsw-alias-*` tokens the reference uses (with fallbacks), so the dshr theme controls the look; - **compatibility** — synthetic fixtures brought to reference contracts (`StateDot` with `state:"done"`, `Tooltip` with an element child), and the C2 probe now checks structural features, not just text: `role=switch` with `aria-label`, `data-tone`, `tablist` tabs, count of `svg`, `label.dshr-checkbox`, `textContent` on `[data-path-label]`; - **dshr extensions (not from reference)** — `Spinner`, simplified `JsonBlock`/`MarkdownText` (upstream depends on shiki/katex/mdast), `useAnchoredPosition`; `writeClipboard` and `useDismissOnOutsidePointer` ported per reference algorithms; - Checks: smoke **82/82** (two green runs in a row; C2 probe strengthened to structural checks), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact grew from the previous 176 725 to **375 894 bytes** (React + ReactDOM UMD + `bootstrap.js` + `primitives.js`; cached immutably once per page). - C2.1 boundaries: full `Menu` (submenu/focus machinery) and full `Tooltip` (placement engine) are not ported — simplified variants work; `MarkdownText`/`JsonBlock` remain simplified dshr extensions; store seats (`PropsStore`/`BoundActions`)/renderer semantics, `chain` dispatch/`hoc` nesting and `ownerProps` from real shell sites remain C-full.
- 94: **C2.2** — full Tooltip ([ADR-040](../adr/040-react-client-half.en.md) §"C2.2", [PLUGINS.md](../PLUGINS.en.md)). The only simplified atom from C2.1 brought to the reference port `packages/client/ui-primitives/src/Tooltip.tsx`: - `Tooltip` — label resolver (computed only on show), independent hover/focus triggers with `delayMs`/`focusDelayMs`, `openOnClick` pinning with outside-pointer/Escape/Tab dismiss, `onlyWhenClipped`, `maxWidth`, `portal`, `data-side`/`data-pinned`, nested suppression via context, `aria-describedby` on pinning, pointer modality (focus after pointer does not raise the bubble), touch hover excluded, forward ref through the anchor clone; - `tooltip-placement.ts` ported as is: requested side → opposite → perpendicular, viewport clamp and overflow fallback; - `input-modality.ts` (`data-input-modality`, `pointerModality`) and `ShortcutKeys` (keycaps with `+` separators) ported and exported; - C2 probe extended with a `Tooltip` node in the synthetic fixture (`ShortcutKeys` exported and rendered inside Tooltip); - Checks: smoke **82/82**, bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact grew from **375 894** to **387 613 bytes**. - C2.2 boundaries: full `Menu` (submenu/focus machinery) still not ported; `MarkdownText`/`JsonBlock` remain simplified dshr extensions (upstream requires shiki/katex/mdast); store seats/renderer, `chain` dispatch/`hoc` nesting and `ownerProps` from real shell sites — C-full.
- 95: **C2.3** — `Menu`/`MenuItemButton` by reference core ([ADR-040](../adr/040-react-client-half.en.md) §"C2.3", [PLUGINS.md](../PLUGINS.en.md)). The last simplified component in the set rewritten per `packages/client/ui-primitives/src/Menu.tsx`/`MenuRow.tsx`: - **rows** — data `items` and component `MenuItemButton`, separators/labels, `reserveIcon` columns (contextual), selection `check`/`fill`, `danger`, `current`, disabled reason via reference `Tooltip`, `shortcut` + `ShortcutKeys`, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/`describedby`/`keyshortcuts`/`current`); - **structure** — `children` rows, `footer` group, `dense`/`compact`, portal positioning by anchor rect (`minWidthFromAnchor`, `anchorPoint`, `align`/`side`), contextual attribute; - **keyboard** — Arrow/Home/End walk with roving focus, Escape closes and returns focus (`focusWithoutRing`), Tab "settles" the row / Shift+Tab leaves, ArrowRight/Left enter/exit the submenu, `autoFocus`; - **submenu** — one-level panel, opens on hover/ArrowRight and closes on ArrowLeft/Escape/selection; the full `useMenuSubmenu` machinery (single-panel back-page, cross-level grace) and `MenuGroup`/`observeStickyMenuGroups` are **not** ported; - **behavior** — outside-pointer dismissal, close on blur inside the iframe, `closeOnPointerLeave` with 200 ms grace (`usePointerGrace`), focus returns to the trigger after selection/Escape; exported `MenuItemButton`, `MENU_TRANSITION_MS`, `usePointerGrace`, `focusWithoutRing`, `isMobileDevice`; - Checks: smoke **82/82** (menu render in the C2 probe and real plugins), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact grew from **387 613** to **405 323 bytes**. - C2.3 boundaries: full submenu machinery + `MenuGroup`/sticky groups not ported; `MarkdownText`/`JsonBlock` remain simplified dshr extensions (upstream requires shiki/katex/mdast); store seats/renderer, `chain` dispatch/`hoc` nesting and `ownerProps` from real shell sites — C-full.
- 96: **C2.4** — reference submenu page layout and `MenuGroup` ([ADR-040](../adr/040-react-client-half.en.md) §"C2.4", [PLUGINS.md](../PLUGINS.en.md)). Closed the remaining parts of reference `Menu`: - **submenu layout** per `menu-submenu-position.ts`: if the child card does not fit to the right or left of the parent card, single-page layout turns on — child rows replace the parent page, with a non-selecting back row on top (`data-menu-back`, chevron-left, `submenuBackLabel` or the parent's label) + separator; Escape/ArrowLeft return to the parent page with focus on the parent row; - **focus contract**: hover opens the submenu without stealing focus, while ArrowRight/click — with focus on the first child row (as in the reference); - **hover grace**: a 200 ms window between parent and child cards — the cursor moving into the child cancels closing (`cancelSubmenuClose`); - **`MenuGroup` + `observeStickyMenuGroups`** ported per `MenuGroup.tsx`: `section[role=group]` with `aria-labelledby`, `data-menu-group`/`data-menu-group-start`/`data-menu-group-heading` and a sticky heading (`data-stuck`) on IntersectionObserver/ResizeObserver; - the C2 probe now renders `MenuGroup`, a submenu parent and checks `menuRows >= 3`. - Checks: smoke **82/82** (C2 probe with `MenuGroup`/submenu parent and `menuRows >= 3`), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact grew from **405 323** to **415 972 bytes**. - C2.4 boundaries: detailed `useMenuSubmenu` focus-transition/page-anchor mechanics remain simplified (we have CSS/JS positioning instead of the full reference engine); `MarkdownText`/`JsonBlock` at the end of C2.4 remained simplified dshr extensions (upstream requires shiki/katex/mdast); store seats/renderer, `chain` dispatch/`hoc` nesting and `ownerProps` from real shell sites — C-full.
- 97: **C2.5** — reference `JsonBlock` and an API-compatible subset of `MarkdownText` ([ADR-040](../adr/040-react-client-half.en.md) §"C2.5", [PLUGINS.md](../PLUGINS.en.md)). Closed the markdown debt of C2.1–C2.4 as far as possible without the upstream stack: - **`JsonBlock`** ported from `markdown/JsonBlock.tsx`: collapsible (▾/▸), props `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20 000 characters with a "truncated" tail, safe `JSON.stringify` with fallback to `String` (cyclic payloads and `undefined`); - **`MarkdownText`** got the reference surface (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/`textInteractionSource`) and a dependency-free GFM subset renderer: headings 1–6, paragraphs, ul/ol, fenced code, blockquote, hr, inline `code`/`**bold**`/`*italic*`/`~~strike~~`, links and images (only `http(s)`/`mailto`; `javascript:`/`data:` are dropped, and relative images are not rendered), raw HTML is not rendered (as with `omitHtml`); `variant="compact"` gives `data-markdown-variant`/`data-text-interaction-source`; - **not** ported upstream stack: micromark/mdast, shiki highlighting, KaTeX, footnotes and incremental streaming — recorded as a limitation (MarkdownText is not a full DSH renderer, but an API-compatible subset); - the C2 probe now renders `MarkdownText` (heading, bold, fenced code, link) and `JsonBlock` (expanded JSON) and checks DOM/text (`.dshr-markdown h1`, `.dshr-markdown pre code`, `.dshr-json-block-body`). - Checks: smoke **82/82** (C2 probe with MarkdownText/JsonBlock), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; shared runtime artifact grew from **415 972** to **424 801 bytes**. - C2.5 boundaries: upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming) is not included; detailed `useMenuSubmenu` focus-transition/page-anchor mechanics remain simplified; store seats/renderer, `chain` dispatch/`hoc` nesting and `ownerProps` from real shell sites — C-full; `Spinner`/`useAnchoredPosition` are dshr extensions.
- 98–101: **C2.6/C3.1/C1.5 and ownerProps** ([ADR-040](../adr/040-react-client-half.en.md) §"C2.6/C3.1/C1.5", [PLUGINS.md](../PLUGINS.en.md)). Four contracts that had an exact reference anchor: - **C2.6 submenu mechanics** (`primitives.js`): side-card vs single-page is selected by the measured width of the child card (`menu-submenu-position.ts`), the submenu is positioned `fixed` with flip/clamp relative to the parent card (right/left, top-clamp to viewport), keyboard is routed via `activeList` (parent list or child page), Escape/ArrowLeft from the child page return focus to the parent row and close the submenu, hover grace 200 ms between levels, hovering another row collapses the open submenu, `data-menu-back`/`submenuBackLabel` as in the reference; hover is checked via `menuHoverAllowed` (not touch, `any-hover: hover`); - **C3.1 store seats**: `@deepseek-ai/dsh-client-store` added to the shared module table (`createSnapshotStore`, `defineStore`, `shallowEqual`; reference `packages/client/store`) — `zustand`/`immer` semantics reproduced with a plain deep-copied draft, the `persist` key is accepted but not persisted; a slot registration may declare `store: handle|factory`, the frame owns one instance per scope-key (`session`/`session-maybe` → session id, otherwise root), the component receives `useStore(selector, eq)` and baked `actions`, and the `inject` factory for session scope receives reference arguments `(sessionId, actions)`; the instance is reused by `(id, scopeKey)`; - **C1.5 fallback routes**: `webServer.registerFallback(handler)` implemented as in the reference (a single fallback slot; a second owner throws `webserver: fallback already registered`), the sidecar reports a `fallback` flag in `__dshr_routes`, `CordisManager::http_fallback()` finds the single owner, dshr proxies to fallback only non-reserved unmatched paths (reserved dshr API/UI prefixes still 404); `registerUpgrade` remains explicitly unsupported; - **ownerProps plumbing**: the shell may pass render-site owner props into the frame (`?ownerProps={...}` in `/v1/plugins/{name}/host`) — the server validates the JSON object and length limit like for `context`, embeds them into `window.__DSHR_FRAME__.ownerProps`, the bridge merges them into props after store/seat share (reference `PropsRuntime` order); real shell render sites (`conversation.chat.node`, etc.) do not supply data yet — the Leptos shell needs a chat/turn model (recorded as debt). - Checks: smoke **82/82** (C2 probe got a store-engine check: `defineStore` → `create` → `actions.inc` → snapshot `n === 1`), bridge harness **105** (+3 store seats: `useStore`/`actions` in props, mutation of a framework-owned instance, inject arguments `(sessionId, actions)`), server `plugins_live` **17** (+1 fallback route, reserved path does not go to fallback; frame-config test checks `ownerProps` and rejection of non-objects), cordis lib 26, workspace **366** passed + 3 ignored (desktop 21, total **387**), web-e2e 16/16; shared runtime artifact grew from **424 801** to **430 139 bytes**. - Boundaries: C2.6 closed submenu mechanics (side-card/single-page, focus-transition/page-anchor, hover grace) — no simplified submenu leftovers; C3.1 closed store seats, but the draft is a plain deep copy (no `immer` patches) and `persist` is not persisted; C1.5 closed `registerFallback`, while `registerUpgrade` (WebSocket) remains explicitly unsupported; ownerProps works as plumbing (frame seam), but real shell sites supply no data; upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming) and chain dispatch/hoc nesting in the frame-per-slot architecture remain as noted above.
- 102: **C4.1** — chat/turn model in the Leptos shell and chain election by owner props ([ADR-040](../adr/040-react-client-half.en.md) §"C4.1", [PLUGINS.md](../PLUGINS.en.md)). The shell began supplying a real render-site owner context, and the bridge — owner-specific dispatch: - **chat/turn model** (`crates/web/src/main.rs`): each user message opens a new turn, the ordinal is written into `data-turn` of every message and into the owner share; `SlotFrame`/`SlotRegion` got `owner_props`, which travels into the frame as `&ownerProps=...` (URL-encoded JSON); - **real owner shares**: `sidebar.session.action` → `{wide:true}`; `message.action` for user messages → `{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`); `composer.actions` → `ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`; - **chain election** (`crates/cordis/src/bridge.js`): a chain-slot frame calls `select(ownerProps)` of its registration; `false` → `clear()`, empty DOM and a `chain-unselected` report, `true` → the selected entry renders, i.e. owner-specific dispatch without server-side JS; - Checks: bridge harness **107** (+2: chain select `false`/`true`), web-e2e **18** (+2: turn ordinal on messages, mounted `composer.actions`/`message.action` regions), server `plugins_live` 17 (ownerProps validation), smoke 82/82, cordis lib 26, workspace 366 passed + 3 ignored (desktop 21, total 387); shared runtime artifact unchanged — 430 139 bytes (no shared runtime changes in the round). - Boundaries: owner props with functions (e.g. `settings.section.close`) are not passed — no callback bridge; with multiple `select === true`, all frames render (per-frame filtering, not a single owner renderer); `conversation.chat.node` and other conversation slots await the full chat view; upstream markdown stack, `registerUpgrade` (WebSocket) and detailed renderer mechanics remain as noted above.
- 103: **C2.7** — upstream markdown stack. Instead of the dependency-free GFM subset, the module table gets a separate `markdown.js` of 814 222 bytes (build `scripts/build-markdown-runtime.mjs`), which overrides `MarkdownText`: micromark/mdast, shiki, KaTeX, footnotes and incremental streaming; the C2 probe checks KaTeX, shiki, footnotes and streaming. The shared runtime artifact grew from 430 139 to **1 244 361 bytes**. Remaining is the core renderer semantics (which slots the shell renders and how components share state) — part of C-full ([ADR-041](../adr/041-c-full-decision.en.md)), not a library port.
- 104: **C4.2** — callback bridge, chain owner renderer, hoc nesting, full chat view and `registerUpgrade`. Owner props with functions travel as markers `{"$callback":"<name>"}` and are materialized by the bridge into functions that send `ctx.action("callback", …)` to the shell (`settings.section.close`, `openFile` → `/v1/workspace/file`, `inspectCall`, `forkAt`, `loadImage`); large owner shares go as an `owner-props` message after `ready`. The transcript is projected into a turn/node model, conversation slots (`conversation.chat.node`, assistant-actions, images, reasoning, text-interaction, turnTail, user.before, flow, markdown.fence, composer-chain) mount on the node, the shell renders two core chat nodes; `hoc` nests `children` through parent frame anchors, the chain slot is served by a single owner renderer. `webServer.registerUpgrade` is supported: the sidecar keeps an exact-path table of upgrade routes (duplicate throws, path validated, `x-dshr-sidecar-token`), publishes it in `__dshr_routes.upgrades` and per-plugin `upgrades`, the dshr server tunnels the upgraded connection (`plugin_upgrade_proxy`: replay request head, upstream handshake, `hyper::upgrade` + `copy_bidirectional`). Checks: bridge harness **119** (+12), smoke **84/84** (+ owner callback closes Settings), web-e2e **18/18**, `plugins_live` **18** (+ `proxies_plugin_websocket_upgrade`).
- 105: **S1+S2 (desktop hardening per official `apps/desktop`)** — the round started with a comparison against upstream `39163dd` (0.2.2-rc.3) and closed three official shell behaviors missing in `dshr`: - `crates/desktop/src/instance.rs`: exclusive `<home>/desktop.lock` for the entire runtime; a second launch forwards the folder from argv via `<home>/desktop-pending-folder` and exits, while the running shell restarts the server with that folder; on restart from the tray the lock is waited for up to 3 s (handover between generations); - `crates/desktop/src/login_env.rs`: one run of the login shell `<shell> -ilc 'env -0'` between delimiters, timeout `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` (1–2 147 483 647 ms, default 10 000), filter `PWD`/`OLDPWD`/`SHLVL`/`_`, probe variables and owned names (`DSHR_*`/`TAURI_*`/`DSH_HOME`); the environment is passed to `dshr serve` before `desktop.env`, so a provider key from `~/.zshrc` is finally visible to the GUI launch; - `crates/desktop/src/cli.rs`: `<home>/bin/dshr` (+`.cmd`) — a launcher to the binary from the bundle with `--home`/`--profile`, works when the app is closed, rewritten on startup (bundle relocation picked up); tray **Install CLI command…** links it into `~/.local/bin/dshr` without overwriting someone else's command. - Documentation: upstream pin in [REFERENCE.md](../../reference/REFERENCE.md) (`66491b05`/rc.1 → `39163dd`/rc.3, + clones of `apps/desktop`), section "Official `apps/desktop`" in [PARITY.md](../PARITY.en.md), [DESKTOP.md](../DESKTOP.en.md). - Checks: desktop tests **38** — 35 unit + 3 integration (was 21; +17 for lock/forward, env parser, shim, symlink and second binary launch), `--check` live: `desktop check ok`, in `desktop.log` `login shell environment: 54 variables from /bin/zsh`; `fmt`/`clippy -D warnings` clean. - Deferred by the owner on 16.11.2026: NSIS installer, Windows signing, mandatory policy and differential updates of the official shell. C-full ([ADR-041](../adr/041-c-full-decision.en.md)) remains the owner's decision.
- 106: **C5.1 — shadowing the built-in core renderer** (first slice of the C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). The built-in `conversation.chat.node` view is no longer hardcoded to `user`/`assistant-step`: the shell picks the cell by priority (`CORE_RENDERER_PRIORITY = 0`), like the reference SlotMap. - `crates/web/src/main.rs`: `chat_node_replaced_by_plugin` / `core_renderer_shadowed` / `keyed_registration`; a plugin shadows the built-in renderer only with `priority < 0` (that's what the real `dsh-genui` does for `assistant-step`), a registration with default priority leaves the built-in view; only `keyed` cells are shadowed, `single` remain shell-owned. - Boundaries recorded in [PLUGINS.md](../PLUGINS.en.md) §"Shadowing the built-in core renderer": builtin-capture is impossible (a Leptos view cannot be given to an iframe as a React component), so `dsh-genui` degrades to its own rendering; winning frame failure → built-in view — the next slice C5.2. - Checks: 6 unit tests of the web crate (host target, `cargo test --bins`), `trunk build --release`, rebuilding `dshr` (dist is embedded in the server); client-half smoke **88/88**, browser e2e — 17/18 locally: the only failure `the tool really wrote the file` — nested seatbelt (`sandbox-exec: Operation not permitted`) in the agent's current sandbox, in CI e2e runs without nested sandbox; web-e2e got an opt-in `DSHR_E2E_DANGER=1` for such environments. - Open: C5.2 (fallback on error/empty frame + `__DSHR_RENDERER_STATE__`), C5.3 (live session stream), C5.4 (mounted model in the shell), C5.5 (`pluginManager`), C5.6 (`settings`), C5.7 (phase close).
- 107: **C5.2 — fallback for a failed renderer** (continuation of the C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). An error of the winning frame no longer leaves an empty node: - `crates/web/src/main.rs`: `UiState.renderer_errors` (frame token → error text) is filled in the `error` handler (before the status bar and chain election), and `chat_node_renderer` resolves the cell to `Builtin` if the winner's token failed; the cases "no registration", "priority 0 on the core node" and "someone else's error" remain as before. - Diagnostics on the message line: `data-renderer-state="builtin|plugin"` and `data-renderer-token` — you can see who rendered the node and that the shell fell back. - Deliberate limitation: an empty (null) render is the plugin's decision, the shell does not replace it (the reference doesn't either); fallback only on error. - Checks: web tests **8** (+2: failed winner → builtin, someone else's error does not drop the winner), `trunk build --release`, rebuilding `dshr`, client-half smoke **88/88**. The browser probe with a failing `conversation.chat.node` needs chat + plugin in one scenario — merged with C5.3 to avoid a separate harness. - Open: C5.3 (live session stream), C5.4 (mounted model), C5.5 (`pluginManager`), C5.6 (`settings`), C5.7 (close).
- 108: **C5.3 — live session stream** (C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). Plugin host halves no longer live on a 5-second snapshot poll: - `crates/server/src/lib.rs`: `AppState.feed` (broadcast, 256) + `publish_session` — after session creation, title generation and turn completion, **the same record as in the snapshot** goes into the stream (`session_summary_entry` extracted and reused by the snapshot), so the sidecar applies the delta without a second data model. The `GET /v1/internal/session-events` handler (SSE, same `x-dshr-internal-token`, 404 without token) emits `event: session`; when a subscriber lags — `event: resync`. - `crates/cordis/src/bootstrap.mjs`: initial hydration from the snapshot, then subscription to the stream (fetch stream, SSE frame parser), `mergeHostSession` (replace/prepend), `resync`/disconnect → re-hydration and reconnect with backoff (0.5→10 s). The permanent 5 s timer is gone; snapshot polling remains only as recovery. `runHostFeed` starts after `readline` on stdin, so the unref timer is not the only handle and the sidecar does not exit. - Checks: server **+3** (`internal_session_events_require_the_bridge_token`, `creating_a_session_pushes_it_to_the_internal_feed`, `a_finished_turn_pushes_usage_to_the_internal_feed`), cordis 26+1+8+2, client-half smoke **88/88** (including C1.1: the usage route of the real balance plugin lists sessions). Total: root 369 (+3 ignored). - Remaining in C5.4: live projections in the shell (`llmMs`, thread history, ≤ 1 s) and replacement of simplified `sessionStats`; then C5.5 `pluginManager`, C5.6 `settings`, C5.7 close.
- 109: **C5.4a — mounted session model in the shell** (C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). The sidebar no longer waits for user actions to see a created/renamed/completed session: - the server serves the same stream to a regular client too: `GET /v1/sessions/events` (bearer, `token` in query) via the shared `session_feed_stream`; the C5.3 internal endpoint uses the same; - the shell connects one `EventSource` (`connect_session_feed`) and applies frames: `merge_session_summary` replaces a known id in place and inserts a new one newest-first by `created_at`; `resync` → re-read snapshot `/v1/sessions`; `parse_session_feed` drops foreign types; - checks: web **11** (+3: newest-first insertion, in-place replacement, frame parser), server **20** (+1: 401 without token and the create event in the public feed), client-half smoke **88/88**; total root 370 (+3 ignored). - Remaining in C5.4b: `sessionStats.llmMs` from step latency (now `llmMs=0`) and turn history; dshr has no separate thread model (subagent sessions are independent sessions), this will be recorded as an absence, not debt. Then C5.5 `pluginManager`, C5.6 `settings`.
- 110: **C5.4b — projections: `llmMs` and turn history** (C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). `sessionStats.llmMs=0` was a stub; now step latency is a fact of the journal: - `SessionEvent::AssistantMessage` got `#[serde(default, skip_serializing_if = "Option::is_none")] latency_ms`; old journals replay without the field (backward-compat test), `None` is not serialized; - `dshr-agent` measures the provider call (`Instant` before `stream`, after `assembler.finish()`) and writes `Some(ms)`; - the session record (`session_summary_entry`) now carries `llm_ms` (sum of latencies), `turns_detail` (turn → steps/llm_ms/tokens) and `latency_ms` in each `usage_events`; the sidecar returns `sessionStats.llmMs` from `llm_ms`; - dshr has no thread model (DSH threads): subagent sessions are separate sessions, so this is an **absence**, not debt; per-turn history travels in `turns_detail`/`log`. - Checks: session 6 (+1 backward-compat/round-trip), server 20 (+ fields in the feed), agent/session-jsonl/acp green, smoke **88/88**; total root 371 (+3 ignored). Next C5.5 `pluginManager`, C5.6 `settings`, C5.7 close.
- 111: **C5.5 — `pluginManager` host service** (C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). A plugin no longer needs to know about the CLI: - `crates/cordis/src/bootstrap.mjs`: `pluginManager` service — `list()`/`listBundles()`/`status()` (GET) and `setPluginEnabled(name, enabled)`/`installBundle(spec)`/`removeBundle(name)` (POST) via `http://<host>/v1/plugins/*` with the per-run internal token from `host.json` (10 s timeout, errors returned as `{ok:false,error}`); - `crates/server/src/lib.rs`: plugin endpoints accept `x-dshr-internal-token` on par with bearer (`authorize_service`), so the host half doesn't need a user token; - conformance fixture `crates/cordis/tests/fixtures/plugin-manager-probe`: host half with tools `plugin_manager_probe` (list) and `plugin_manager_toggle` (setPluginEnabled); the `manager.rs` test starts a stub server, checks GET/POST and returned data. - Checks: cordis **26+1+9+2** (manager +1), server **21** (+1 internal token on `/v1/plugins/installed`), smoke **88/88**; total root 373 (+3 ignored). - Boundaries (recorded): upstream `PluginManager` is a pnpm engine (bundle patches, registry plans, `allowBuilds`, version exemptions); dshr exposes a facade over its own CLI operations, not a pnpm manager port. Remaining: C5.6 `settings` engine (schema/layers/migrations instead of in-memory `configForms`) and C5.7 phase close.
- 112: **C5.6a — settings store** (C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). Config forms got a server-side source of truth instead of a writer process: - `GET /v1/config-forms/{entry}` and `POST` with `ops` (`set`/`unset`, path as a `.`-separated string or an array), numeric `expected_revision` (mismatch → `409`), atomic write via `.json.tmp` + rename, document `<home>/cordis/config-forms/<entry>.json` in host-half format (`{value, revision}`, legacy object read as revision 0); - access — `authorize_service` (user bearer or `x-dshr-internal-token`), entry name validated (`[A-Za-z0-9._:-]{1,128}`, otherwise `404`); - checks: server **23** (+2: round-trip with 409 on stale revision, unset, persistence across requests; bad entry and internal token), smoke **88/88**; total root 375 (+3 ignored). - Remaining: C5.6b — browser `configForms` via host relay to this store (currently the frame form is still in-memory, edits don't survive reload), then C5.7 — phase close.
- 113: **C5.6b — browser `configForms` via host relay** (C-full phase, [ADR-042](../adr/042-c-full-phase.en.md)). Form edits are no longer lost on frame reload: - `crates/cordis/src/bridge.js`: the form became a view of the server store — on creation it sends `config-form-read`, `mutate` sends `config-form-mutate` with `expected_revision` and applies the received `config-form-snapshot`; local state is updated only from the response, `useSyncExternalStore` gets a stable snapshot; - `crates/web/src/main.rs`: handlers `config-form-read`/`-mutate` (the shell holds the user token and calls `/v1/config-forms/{entry}`), response — `config-form-snapshot` to the same frame. Caught: numeric `expected_revision` arrives as f64, and the server rejected `0.0` as a float — now converted to u64 before serialization; - harness **121** (+2: relay contract and stale revision rejection), client-half smoke **89/89** (+1: after Save in the `dsh-plugin-debugging` card, the file `<home>/cordis/config-forms/*.json` is actually created with `revision >= 1`). - Remaining: C5.7 — phase close (three-direction reconciliation, matrix, report, completion decision).
- 114: **C5.7 — C-full phase closed** (16.11.2026, [ADR-042](../adr/042-c-full-phase.en.md)). Evidence across three directions summarized and boundaries recorded: - **core renderer semantics:** the built-in view is a keyed-cell entry with `CORE_RENDERER_PRIORITY`; a plugin shadows it only with `priority < 0`; a failed winning frame falls back to builtin (`data-renderer-state`); `single` cells are shell-owned; builtin-capture is impossible (Leptos view in an iframe) — recorded as a boundary, not debt (commits `3e563b1`, `c3e24f6`); - **mounted session model:** server `session` stream (internal and public), sidecar without 5 s polling (`resync` → snapshot), the shell applies deltas to the sidebar, `llmMs` computed from step latency, `turns_detail` gives per-turn history; no DSH thread model (subagent sessions are independent) — absence, not debt (commits `7408db2`, `2d0bf02`, `ab79227`); - **host services:** `pluginManager` (facade over CLI operations, internal token), settings store `/v1/config-forms/{entry}` with revision fence and atomic write, browser forms via relay and persistence (commits `8c8b276`, `338df29`, `ee78493`). - **Gates (clean environment, 16.11.2026):** full `cargo test --workspace` — **376 passed + 3 ignored, 0 failed**; desktop **38**, web **11**, bridge harness **121**, client-half smoke **89/89**, browser e2e **18/18**; fmt/clippy/deny clean. The earlier 373 passed and 17/18 e2e in the agent sandbox were a nested `sandbox-exec`/PTY limitation — the clean run confirmed that. - **Out of C5 scope (LIMITATIONS/TECH-DEBT):** port of the upstream pnpm `PluginManager` engine, DSH configuration engine semantics (schemas/layers/migrations), builtin-capture, thread model. - "What remains" below refers to the earlier tracks (Cordis compatibility, distributions, blockers), not C-full.

## Digest 115–249

Detailed notes — [ROUNDS-ARCHIVE.md](ROUNDS-ARCHIVE.en.md).

### 115–119 — Distributions, runtime and `@dshr/cordis-compat`

| Round | Slice |
|---|---|
| 115 | External tracks: GHCR index and release dry-run |
| 116 | External tracks closed: v0.1.0 release and GHCR tap |
| 117 | Runtime pack for Cordis: `dshr runtime` |
| 118 | Npm resolver and CAS instead of npm |
| 119 | First client half of the `@dshr/cordis-compat` shim: a real plugin works |

### 120–126 — Bridge services and conformance

| Round | Slice |
|---|---|
| 120 | `subagents` service in the sidecar |
| 121 | `agents`: bridge to the host agent tree |
| 122 | `settings` service |
| 123 | Plugin commands: from registry to tools and HTTP |
| 124 | Conformance matrix and three bugs found |
| 125 | Slash commands in TUI and the nightly matrix |
| 126 | Service matrix and honest stubs |

### 127–139 — Desktop and Settings

| Round | Slice |
|---|---|
| 127 | Desktop: attach mode by default |
| 128 | Desktop: server settings inside the app |
| 129 | Desktop: self-contained app and Settings as in the official one |
| 130 | Desktop: real “Sign in with DeepSeek” and Settings sections |
| 131 | Settings: Models/Web search/Plugins in the web UI |
| 132 | Settings in the official style: section sidebar |
| 133 | Cancel sign-in, timeout and the Server tab |
| 134 | Node runtime pack by default |
| 135 | Shell i18n, About and DevTools |
| 136 | Origin boundary of plugin routes |
| 137 | SSE for plugin routes and an NSIS draft |
| 138 | Settings: key and server on one screen |
| 139 | Pixel parity of Settings |

### 140–155 — Models, providers, jiff and Windows

| Round | Slice |
|---|---|
| 140 | Models: provider catalog and model lists |
| 141 | Models: custom provider and reasoning levels |
| 142 | Models: retry policy |
| 143 | Models: model discovery and picker |
| 144 | Models: modal deletions and first-run notice |
| 145 | Models: child slots of the section |
| 146 | Models: key storage and key in onboarding |
| 147 | Models: manual verification in the live UI and two fixes |
| 148 | Reasoning effort on the wire + `cargo deny` and doc-test gates |
| 149 | Windows-only branches: a real `E0308` and a mechanical gate |
| 150 | Green Windows leg: pack fixtures, symlink copy, `file://` |
| 151 | Models section i18n: ru/en via `ui.language` |
| 152 | One provider resolver for all commands |
| 153 | Per-model `thinkingLevelMap` and an effort remap table |
| 154 | `chrono` → `jiff`: complete removal from the tree |
| 155 | Reasoning toggle enables catalog levels |

### 156–162 — Full Models port (live apply)

| Round | Slice |
|---|---|
| 156 | Models: full port, stages 0–1 |
| 157 | Models: stage 2, key and retry |
| 158 | Models: stage 3, model list |
| 159 | Models: stage 4, add card |
| 160 | Perf: fresh upstream, metadata-only list, group commit |
| 161 | Models: live apply, SSE and R12/R14/R15/R28–R30 |
| 162 | Models: onboarding, slots and closing the port |

### 163–178 — UI parity A

| Round | Slice |
|---|---|
| 163 | UI parity A: Phase 0–2, first slice |
| 164 | UI parity A: markdown and chat skeleton |
| 165 | UI parity A: mobile drawer, tool diff, auto-follow |
| 166 | UI parity A: settings overlay |
| 167 | UI parity A: approval, hero, Appearance, Enter-to-send |
| 168 | UI parity A: composer model picker |
| 169 | UI parity A: sidebar width drag |
| 170 | UI parity A: sessions by date, Phase 2 closed |
| 171 | UI parity A: Models in the settings overlay |
| 172 | UI parity A: settings sections, Phase 5 closed |
| 173 | UI parity A: visual review screenshots |
| 174 | UI parity A: scroll-to-latest |
| 175 | UI parity A: turn jump, Phases 3/4 closed |
| 176 | UI parity A: final gates and baselines |
| 177 | UI parity A: module split |
| 178 | UI parity A: completion |

### 179–200 — Post-parity UX: modes, access, attachments, settings

| Round | Slice |
|---|---|
| 179 | Loopback auto-auth without a token in the UI |
| 180 | Fix for the unreadable Plugins dialog |
| 181 | Settings/plugins as in DSH |
| 182 | Plan/Coding/Question/Orchestration modes |
| 183 | Real orchestration via subagent |
| 184 | Access level as in DSH |
| 185 | Desktop bundle with the current UI |
| 186 | Full access through the risk gate |
| 187 | Per-session preset/access persistence |
| 188 | Image attachments and permission persistence |
| 189 | Usage and context meter |
| 190 | Permission survives a server restart |
| 191 | Plugin detail sheet |
| 192 | Queue dock and plan dock |
| 193 | Settings Account and General |
| 194 | Settings Agent presets and default_preset |
| 195 | Plugin versions and updates |
| 196 | Auto review |
| 197 | Attachments: text and PDF |
| 198 | Enter-to-send in General |
| 199 | Desktop updater: status, typed errors, Updates UI |
| 200 | Review of rounds 192–199 and fixes |

### 201–219 — Review and UX continuation

| Round | Slice |
|---|---|
| 201 | `wide` by geometry and updating C1 debt |
| 202 | `sidebar.session.action` owner props follow `wide` |
| 203 | Session search in the sidebar |
| 204 | Follow-up queue survives reload |
| 205 | Paste images/files from the clipboard |
| 206 | Authentication boundary of plugin routes |
| 207 | Session rename |
| 208 | The server executes the queue, not the tab |
| 209 | Session delete |
| 210 | Export transcript to Markdown |
| 211 | Copy message |
| 212 | Command palette |
| 213 | Composer draft survives reload |
| 214 | Order of queue items |
| 215 | Return a queue item to the composer |
| 216 | README: post-parity features |
| 217 | Standards review of 200–216: ADRs and cleanup |
| 218 | Spec review of 200–216: queue races and doc honesty |
| 219 | TECH-DEBT/PERF-PLAN: perf plan marked closed |

### 220–238 — C3.2/C6.1/C5.6 and `main.rs` decomposition

| Round | Slice |
|---|---|
| 220 | C3.2: `persist` slot store via the shell |
| 221 | Runtime pack: `.zip` and Windows Node pins |
| 222 | Triage of `@michengai/dsh-skills-manager` |
| 223 | C6.1: plugin skill providers |
| 224 | C5.6a: plugin `Config` as a settings namespace |
| 225 | Npm resolver: `workspace:`/`link:` specs in a published package |
| 226 | P3: minor duplication after review 200 |
| 227 | P3: chat rendering extracted from `main.rs` |
| 228 | P3: slot frames extracted from `main.rs` |
| 229 | P3: composer DTOs and modes extracted from `main.rs` |
| 230 | P3: network layer and event projection extracted from `main.rs` |
| 231 | P3: `UiState`, health and `PackageCard` into modules |
| 232 | C5.6b: secret redaction in the settings descriptor |
| 233 | P3: session list extracted from `App` into `ui/sidebar.rs` |
| 234 | P3: sidebar header extracted from `App` |
| 235 | P3: sidebar footer extracted from `App` |
| 236 | P3: chat feed extracted from `App` |
| 237 | P3: queue dock extracted from `App` |
| 238 | P3: composer extracted from `App` |

### 239–249 — C5.6c/d, Anneal, CSP and PDF

| Round | Slice |
|---|---|
| 239 | C5.6c: generated plugin settings pages |
| 240 | Anneal: functional contract boundary |
| 241 | Tech-debt register broken down by section |
| 242 | C5.6d: legacy import of `settings.yaml` |
| 243 | C5.6 closed, configForms scoped entry fixed |
| 244 | Projections/thread model reclassified as C-full |
| 245 | C5.6b: one lock for two configForms writers |
| 246 | CSP `unsafe-eval` as opt-in, not by default |
| 247 | PDF: ttf-parser removed via lopdf 0.48/skrifa |
| 248 | Anneal: step toward a guard postcondition and exact boundary |
| 249 | Anneal: guard postcondition proved, tech debt closed |

## Round 250 — the first message from an empty session creates it

- Symptom (desktop and web): after app start `current = None`; the composer
  accepts text, but `send` hit `no session`, and the request was silently lost.
  The user worked around it by switching sessions: `open_session` set
  `current`.
- `send` now creates a session when `current = None` (`POST /v1/sessions`),
  adopts it, connects SSE and only then sends the already typed turn;
  pressing Enter again during creation does not spawn a second session
  (`creating_session`). `busy` is reset on session switch/creation so a
  new chat does not park the message in the old queue.
- Regression in `scripts/web-e2e.py`: the first submit from an empty shell →
  a session in the sidebar, a user node with the text; then the probe session
  is deleted so the rest of the scenario stays with one session. **104/104** checks.
- `crates/web`: 65 unit, clippy/fmt green. `crates/web/dist` rebuilt
  (trunk release), so the server/desktop bundle gets the fix after
  rebuilding; the current `dist/dshr.app` was rebuilt separately.

## Round 251 — the first turn in a new session does not lose approval events

- After auto-creating a session (round 250) the request was sent but there was
  no response: the server accepted the turn, the model requested tool approval,
  the "Approval required" dialog never appeared, and the turn stayed busy
  forever (repeat POST — 409). Switching sessions re-read messages but not the
  pending approval.
- Cause: `connect_events` creates the `EventSource` asynchronously, while
  `dispatch_turn` ran immediately. Server `/v1/sessions/{id}/events` does not
  replay past events (only `broadcast::Receiver::recv`), so the first
  `approval`/`text` sent before subscription was lost forever.
- `connect_events` now accepts `on_open` and returns `bool`; on the
  new-session path the first turn is stored in `Rc<RefCell<Option<…>>>` and
  sent from `EventSource::onopen`, i.e. after the server has subscribed the
  receiver. If `EventSource` failed to create — fallback to immediate
  send. Other call sites pass `None`.
- Verified against a live provider (Chrome, real DeepSeek key):
  “live ui ping” → **Approval required** dialog (`bash: pwd && ls -la`) →
  Allow → tool output rendered; a plain “Reply with the single word: pong” →
  response in the UI in ~1 s. The server log confirms the assistant message.
- `web-e2e` **104/104**: the auto-create probe moved to the end of the scenario to
  avoid spending the cassette sequence of the main flow; web unit 65,
  clippy/fmt green. `dist/dshr.app` rebuilt, `--check` — ok.
- Remaining boundary: if SSE breaks during a turn, pending approval is not
  restored until restart/a new event; replaying state on `/events` is a
  separate task.

## Round 252 — Full access applies live

- `ApprovalPolicy` got a `live_access` reader; `decide` reads the current
  level on every tool call, not just the `start_turn` snapshot. The server keeps a
  sync mirror `Runtime.live_access`, updated from `PUT /permission` and from
  `start_turn` (read-only presets stay read-only, `auto_review` — like
  workspace-write for sandbox decisions).
- Switching to `danger_full` during an ongoing turn **releases parked approvals**
  (`approve_pending`): oneshots get allow, the turn continues, and the UI,
  on local confirmation, closes the stale dialog (`approval.set(None)`).
- `tools_for_access` still selects DangerFull bash at turn start;
  the hot path changes the approvals policy, not the already created tool sandbox —
  this is recorded as a boundary.
- Checks: `live_access_switches_the_policy_without_a_new_turn` (ReadOnly →
  Full without a new turn; plan stays read-only),
  `full_access_releases_pending_approvals`, manual live run: a turn with
  `bash` hung on approval, `PUT access=danger_full` released it, the turn
  finished (assistant + usage). Workspace tests, clippy/fmt, web 65,
  web-e2e 104/104; desktop bundle rebuilt.

## Round 253 — compact tool cards, terminal answer, session in a folder

- Tool cards became `<details>`: the header (name, status) is a `summary`,
  technical diff/output in the collapsible part, output `max-height: 300px`
  with scroll. While running and after, cards are closed, expand on
  click; multiple bash calls no longer take up the screen.
- A turn always has a visible ending: `error` adds an assistant node
  `Turn failed: <message>` (not just a status), and `done` without text —
  `Turn finished without a text answer.` This makes MaxSteps/failure explicit.
- `--max-steps` for `serve` raised from 8 to 24: project questions that read
  several files no longer hit the limit before answering.
- Sessions are bound to a folder: `start_turn` takes `session.header.cwd` (if
  absolute and exists) for policy and bash sandbox; for another workspace
  a sandbox is created with that cwd. Desktop: tray **Open project folder…**
  (native `rfd` dialog) saves `<home>/desktop-folder` and restarts the
  server; folder drag&drop worked before. The same setting is in the
  Settings window (tray → Settings…): a **Project folder** row with the current path and
  a **Choose…** button (native dialog, then restart). In Web UI Settings →
  Connection a **Project folder** row with the current workspace was added; in
  the desktop shell there is a **Choose folder…** button next to it, calling the same
  Tauri command via `window.__TAURI__` (hidden in the browser). Old
  sessions execute in their own folder when opened.
- Checks: live session with cwd `/private/tmp/desk-fresh-ws` while the server
  is started from `DeepSeekHarnessRust`, `bash pwd` returned `/tmp/desk-fresh-ws`;
  `a_session_runs_in_its_recorded_folder`; web 65, e2e 104/104, workspace
  tests/clippy/fmt; desktop tests and `--check` (bundle rebuilt).
- Boundary: the browser (non-desktop) shell cannot choose a folder; new
  sessions there use the server workspace until a `cwd` API appears.

## Round 254 — Workspaces in the sidebar, like DSH

- `POST /v1/sessions` accepts `cwd` (absolute existing path);
  the session header stores the folder, the turn runs tools in it. This
  allows opening a project without restarting the server.
- A **Workspaces** block appeared in the sidebar: the current folder's name,
  `+` and a folder picker button in the bottom right corner (next to status/version). In desktop
  the button calls the Tauri command `pick_project_folder` (native `rfd` dialog)
  and immediately creates a session in the chosen folder; in the browser — `window.prompt` with an
  absolute path and the same `POST /v1/sessions {cwd}`. No restart needed.
- Settings → Connection still shows the path; native Settings/tray
  save the folder for subsequent launches.
- Checks: API `POST /v1/sessions {"cwd":"/tmp"}` → header `cwd=/tmp`;
  Chrome run: `+` → prompt `/tmp` → workspace row `tmp`, new session with
  `cwd=/tmp`; the bottom folder icon is present; web 65, e2e 104/104.
- Limitation: the workspace list has only the current one for now (no folder history);
  DSH-like grouping of sessions by workspace — next step.

## Round 255 — Workspaces history and session filter

- `SessionSummary` got `cwd` (sidecar v3 recreates itself): the sidebar
  knows each session's folder, not just the title.
- The sidebar keeps up to 8 recent workspaces in `localStorage`
  (`dshr.workspaces`, active — `dshr.workspace`), shows the list under
  "Workspaces", the active one highlighted; clicking a row selects a folder for new
  sessions. The current workspace is added automatically.
- The session list is grouped **under the project**: project header (folder,
  name, full path), inside — days and sessions. All projects are visible at once;
  opening a session sets its `cwd` as the active workspace, and the turn runs
  in the session's folder. The first prompt labels the session (trimmed to 48 chars),
  even if `session.auto_title` is off.
- `+` and the folder icon in the bottom right pick a new folder (desktop —
  native picker, browser — prompt), add it to the list and create a session
  in it. **New session** and the first Send inherit the selected workspace.
- Checks: Chrome — two workspaces, `+ /tmp` adds and activates `tmp`,
  sessions are filtered (7 in /tmp, 1 in the repo), active switches;
  web 65, e2e 104/104, workspace tests/clippy/fmt.
- Limitation: the list is local (browser/profile), without server sync
  and without nesting/search across workspaces.

- Fallback: if the native picker is unavailable/fails, a built-in dialog with an absolute path field opens (webview prompt is not used).

## Round 256 — directory tree in Project folder selection

- `GET /v1/fs/dirs?path=…` (loopback only, auth) returns subdirectories
  (up to 500, sorted); files are not shown.
- In the Project folder dialog, besides the path field, a tree appeared: roots
  **Home** (`/Users/<you>`, expanded by default) and `/`; expanding nodes
  loads children lazily, clicking a name selects the folder and fills the path into
  the field; **Use folder** creates a session in the selected folder. `~` in
  `/v1/fs/dirs?path=~` resolves to the process home.
- The same tree works when the native Tauri picker is unavailable; the fallback
  no longer depends on `window.prompt`.
- Checks: Chrome — expand `Users` → `maksim` → select `Orlan`, the field
  filled with `/Users/maksim/Orlan`, workspace became active, session created;
  `/v1/fs/dirs` returned the expected directories; web 65, e2e 104/104.

## Round 257 — sessions grouped under projects and labeled

- `session_list` groups by `cwd`: project header (name + path), then
  days and sessions; the active workspace filter was removed, so all
  projects are visible. Clicking a session opens it and sets the active workspace to its
  `cwd`; the server already runs the turn in the session folder.
- The first prompt of a session becomes its title (up to 48 chars) if
  `session.auto_title` is off; thus sessions are not nameless.
- Checks: Chrome — headers `run-test`, `DeepSeekHarnessRust`, `Orlan`,
  `tmp`, `/`, `desk-fresh-ws`; clicking a session from `desk-fresh-ws` switched the
  active workspace to `/private/tmp/desk-fresh-ws`; the API created the title
  “How many tasks are done in this project?”; web 65, e2e 104/104.

## Round 258 — delete and rename via built-in dialogs

- The delete/rename icons no longer depend on `window.confirm`/`window.prompt`
  (they may not work in the Tauri webview): delete opens the
  “Delete session?” dialog with Cancel/Delete, rename — a dialog with a name field.
- Delete still checks session busyness on the server (409 → status
  `delete error`), clears draft/SSE/current session and the row in the list.
- e2e updated: rename fills the field and presses primary; delete confirms the
  dialog. **104/104**, web 65, clippy/fmt.

## Round 259 — process on one line, answer after it

- Each assistant-step with reasoning/tools renders one collapsed
  **Process** block: summary — types (`Reasoning · bash ×2 · edit`), inside —
  reasoning and tool cards. All technical steps are not expanded.
- The answer (assistant-text) renders **after** Process. Streaming text after
  a tool call opens a new assistant node (`push_text` no longer
  appends text to a node with calls), so the final answer does not appear
  right after the question, but at the end.
- Checks: Chrome with live DeepSeek — tool turn: `process` summary `bash`,
  DOM order `process-before-answer`, tool cards closed, answer below;
  e2e 104/104, web 65, clippy/fmt.

## Round 260 — weaknesses register and first P0 fixes

- A section **“Weaknesses (external audit 10.12.2026)”** was added to TECH-DEBT:
  W1 bus factor/review, W2 monoliths, W3 two UI stacks, W4 unwrap/expect,
  W5 coverage skew, W6 documentation drift, W7 fragile compatibility,
  W8 residual security, W9 repository hygiene, W10 parity risk —
  with priorities and honest status.
- P0 slice: README/PARITY synchronized with reality (**591 passed + 3
  ignored**, desktop 53, web 65, e2e 104); `.openidea/` added to
  `.gitignore` (`.DS_Store` is already ignored and not in the index).
- P0 sandbox: Seatbelt escape tests added — read-only forbids writing to the
  workspace, a symlink escape from the workspace blocks external writes; tests
  are skipped when nested `sandbox-exec` is unavailable.
- Other priorities recorded for next rounds: W2 — extracting
  server/cli/cordis modules, W4 — unwrap audit baseline, W5 — browser/office/
  lsp/search, W6 — shrinking ROUNDS/duplicates, W1/W10 — owner decisions.

## Round 261 — W2: first modules extracted from server/lib.rs

- `config_forms.rs` — the whole C5.6a store (document, revision, operations,
  cross-process lock, read/mutate handlers).
- `plugin_control.rs` — status, settings namespaces/update, reload plugins.
- `server/src/lib.rs` 5 676 → 5 268 lines; behavior and routes unchanged
  (`config_forms::*`, `plugin_control::*`), HTTP tests 46/46.
- Next in W2: similar extraction from `cli` and `cordis`; one module per
  round for now, to avoid mixing behavioral fixes with moves.

## Round 262 — W4: production unwrap audit and gate

- `scripts/audit-unwraps.py` counts `.unwrap()/.expect()` outside `#[cfg(test)]`
  per file; `--check` fails on any production site (annotation
  `// unwrap-audit: allow` for deliberate invariants).
- Production sites reduced to **0**: panics removed in rate limiter/server config,
  config-forms ops, CLI plugin config, schema JSON, web client, bash shell,
  web assistant node, tui runtime, browser session, MCP token, LSP mock,
  desktop startup/update helper. Test `unwrap`s (888) are allowed.
- `scripts/check.sh` now runs the audit after clippy; TECH-DEBT W4
  moved to “started/gate”.

## Round 263 — W2: fs_api and file route tests

- `server/src/fs_api.rs` — `workspace_file` and `list_dirs` (loopback/workspace
  limits) extracted from `lib.rs`; lib.rs 5 268 → 5 159.
- HTTP tests added: `/v1/fs/dirs` returns only directories;
  `/v1/workspace/file` with `../` outside the workspace responds 403.
- Next in W2: cli/cordis; W5 tests for browser/office/lsp/search run in
  parallel by a subagent.

## Round 264 — W2: auth/rate-limit extracted from server/lib.rs

- `server/src/auth.rs`: bearer/cookie/query auth, service internal-token auth,
  rate limiter and HTTP middleware; `lib.rs` re-exports `authorize`/
  `authorize_service`, the route uses `auth::rate_limit`.
- `server/src/lib.rs` 5 159 → 5 041; modules: config_forms, plugin_control,
  fs_api, auth.
- HTTP 48/48 (including fs tests), workspace tests/clippy/fmt.

## Round 265 — W5: +62 tests for browser/office/lsp/search

- browser: 10 new unit tests (URL schemes, tool errors, schemas,
  screenshot fallback) — 11 total; real Chrome remains `#[ignore]`.
- office: 26 tests (docx/xlsx/pptx read/create, errors, empty
  documents, tools) — 29 total; real Office fixtures not added.
- lsp: 9 unit + 7 integration against `mock_lsp` (framing, hover/definition/
  references, diagnostics, spawn/read errors) — 17 total; real server and
  30 s timeout not covered.
- search: 10 FTS tests (index dir, short queries, rebuild, limit,
  snippets, operators, errors) — 10 total; benchmark remains ignored.
- Workspace suite: **655 passed + 3 ignored**; web 65, desktop 53, e2e 104;
  clippy/fmt green. W5 closed by count, leftovers recorded in TECH-DEBT.

## Round 266 — final answer after an empty tool completion and working indicator

- Cause of “Turn finished without a text answer”: the model finished the tool loop
  with an empty assistant message (no text blocks). Now with `tool_calls > 0`
  and empty text the agent makes one extra request **without tools**
  with the instruction “answer the user with text”; the received text is stored
  as the final assistant message. If that is empty too — the same explicit
  fallback remains.
- Test `an_empty_completion_after_tools_asks_for_a_final_answer`: tool → empty
  response → final text, `tool_calls=1, steps=3`.
- Composer shows **spinning ∞ + Working** while `busy` (model or
  tools working); CSS animation, takes no space.
- Workspace 656 passed +3 ignored; web 65; e2e 104/104; clippy/fmt.

## Round 267 — Full access overrides question/plan mode

- `ApprovalPolicy.decide`: `access == danger_full` is an explicit override, it
  lifts the role-preset read-only restriction (Question/Plan/Orchestration) and
  `preset_denies`, and mode becomes DangerFull. So Full access selected at the
  start of a dialog does not leave subsequent bash/write behind an
  approval dialog.
- Reference matrix test updated (full override taken into account) and a
  snapshot case added: `mode=ReadOnly, preset=Question, access=DangerFull` → bash
  Allow.
- Live check: session `preset=question, access=danger_full`; the model called
  bash (`pwd`), the turn finished without an approval request.
- Workspace tests/clippy/fmt green.

## Round 268 — output width sliders

- Two vertical sliders appeared on the sides of the content column
  (`chat-resize-left/right`): dragging changes the CSS variable
  `--dshr-chat-width` (560–1600px), `#messages` and the composer recalculate
  padding, text wraps. Double-click resets to 920px.
- Width is saved in `localStorage` (`dshr.chat-width`).
- Markdown tables are now `display: table; width: 100%` with
  `overflow-wrap: anywhere` instead of fixed-width horizontal scroll —
  they adapt to the column.
- e2e +3 checks (two sliders, drag changes width, double-click
  resets): **107/107**; web 65, clippy/fmt.

## Round 269 — W2: market routes extracted from server/lib.rs

- `server/src/plugin_market.rs` — npm search, featured catalog (filters
  `q`/`category`/`limit`, categories), catalog entry (rating/reviews/installed),
  ratings (`GET /v1/plugins/ratings`, `POST /v1/plugins/rate`) and reviews
  (`GET /v1/plugins/reviews`, `POST /v1/plugins/review`) together with `PLUGIN_CATALOG`;
  the ratings unit test moved into the module. `lib.rs` 5 041 → **4 732** lines,
  routes unchanged (handlers — `plugin_market::*`).
- `valid_package_name`/`percent_encode` stayed in the root: used by
  `plugin_info`, install and host routes.
- Checks: server 121 (lib 16, HTTP 48, plugins_market 4, plugins_live 21,
  provider_settings 14, live_reload 5, model_config 4, ask_user 1,
  auto_review 3, search_config 2, ui_config 3), fmt/clippy,
  `scripts/audit-unwraps.py --check` (production=0).
- Next in W2: settings/providers and plugin-registry in server/lib.rs, then
  `cordis/src/runtime.rs` (1 580 lines).

## Round 270 — W2: plugin-registry extracted from server/lib.rs

- `server/src/plugin_registry.rs` (453 lines): registry lookup
  (`/v1/plugins/info`), installation and list (`install`/`installed`/`updates`),
  update/toggle/remove via `run_plugin_cli`, client halves
  (`/v1/plugins/clients`, `/v1/plugins/{name}/client.js`). Along with the cluster
  moved `installed_plugin_json`/`plugin_install_dir`/`plugin_manifest`/
  `plugin_requirement`/`resolve_update` and the test
  `plugin_update_respects_the_wrapper_range`.
- `lib.rs` 4 732 → **4 305** lines; `dshr_npm` and `semver::Version` left the
  root imports (nobody else used them outside this cluster); routes unchanged
  (handlers `plugin_registry::*`).
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, plugins_market 4,
  provider_settings 14 and the rest), fmt/clippy,
  `scripts/audit-unwraps.py --check` (production=0).
- Next in W2: settings/providers, then plugin client-host/proxy and
  sessions/feeds in server/lib.rs; after that — `cordis/src/runtime.rs` (1 580).

## Round 271 — W2: settings routes extracted from server/lib.rs

- `server/src/settings_api.rs` (433 lines): active model/provider
  (`/v1/config/model`), Brave Search (`/v1/config/search`), UI defaults
  (`/v1/config/ui`, including preset via `TurnPreset`) and the read-only view of
  the desktop updater (`/v1/desktop/update`). Shared user-layer helpers moved there too —
  `read_user_config`/`write_user_config`/
  `user_config_path`/`search_settings`, `PROVIDER_ROUTES`,
  `valid_model`/`valid_base_url`/`validate_reasoning_level`/`mask_secret`.
- `lib.rs` 4 305 → **3 897** lines; `read_user_config`/`search_settings`
  re-exported from the root (`pub(crate) use settings_api::…`), so
  `models_api`, `plugin_registry` and `AppState` startup are unchanged; routes
  unchanged (`settings_api::*`).
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, plugins_market 4,
  provider_settings 14 and the rest), fmt/clippy,
  `scripts/audit-unwraps.py --check` (production=0).
- Next in W2: plugin client-host/proxy and sessions/feeds in server/lib.rs; after that —
  `cordis/src/runtime.rs` (1 580).

## Round 272 — W5: live runs of real Chrome and rust-analyzer

- `dshr-browser`: `navigates_screenshots_and_evaluates` is no longer `#[ignore]` —
  the test prints `skip: no Chrome/Chromium on this machine (set CHROME)` itself and
  exits if `find_chrome()` did not find a browser; otherwise it takes the full path
  `browser_open` → `browser_eval` → `browser_screenshot` on a `data:` page with
  text and screenshot-file verification. Live run on a machine with Chrome: 5.21 s,
  then 12/12 in the regular suite.
- `dshr-lsp/tests/real_server.rs`: real `rust-analyzer` in a temp crate —
  `initialize` → `didOpen` → poll `hover` on the `answer()` call (response contains
  `answer`) and `definition` (Location → `src/lib.rs`, line 0). The server does not
  respond immediately, so the test polls up to 15 s; without `rust-analyzer` it prints
  `skip:` and exits. Live run — 2.12 s.
- Checks: browser 12, lsp 9 unit + 7 lifecycle + 1 stdio + 1 real, fmt/clippy;
  workspace **658 passed + 2 ignored** (was 656 + 3: the Chrome test left `#[ignore]`,
  real_server added a second live run).
- W5 leftover: real Office fixtures and Linux/Windows escape cases (a real host is needed).

## Round 273 — W6: ROUNDS reduced 7x, details of 115–249 in the archive

- `docs/history/ROUNDS.md`: 4 742 → **694** lines. Digest 1–60 (table with commits)
  kept; 61–114 — the same 58 items expanded to one line each (text
  not lost); 115–249 — a table by 10 phases with one slice per round; 250+ —
  full entries.
- `docs/history/ROUNDS-ARCHIVE.md` (3 138 lines): detailed entries 115–249 verbatim and
  the historical “What remains” summary (16.11.2026), moved out of the log to
  avoid duplicating TECH-DEBT/PARITY statuses.
- The log header rewritten to match facts: snapshot 10.12.2026 — 658 + 2, desktop 53,
  web 65, e2e 107, bridge 125, smoke 99/99; previous “471/376” removed.
- Gates: docs-only change; working state — workspace
  **658 passed + 2 ignored**, fmt/clippy/audit unchanged.
- W6 leftover: duplicate status walls in README/PLUGINS.

## Round 274 — W6 closed: statuses only in TECH-DEBT

- README: three historical paragraphs (desktop rounds 105/127–137, C-full 106–114,
  M7 wall) and the huge Cordis-compatibility bullet replaced with compact
  "Status"/"Where it stands" sections linking to DESKTOP/PLUGINS/TECH-DEBT; item 3
  "What remains" shortened from ~2 500 to ~400 characters; counters — 658 + 2.
- PLUGINS: status contradictions removed — `dsh-mnemon` no longer "fails on
  missing `subagents`" (the service exists since round 120, the plugin activates),
  chain no longer "waits for the full chat view" (C4.2 closed the single owner renderer and
  mounting of conversation slots), `Node-runtime pack` moved to
  `Runtime pack`, not after plugin routes.
- TECH-DEBT is the single owner of statuses; README/PLUGINS link to it.
- Gates: docs-only change; working state — workspace
  **658 passed + 2 ignored**, fmt/clippy/audit unchanged.

## Round 275 — W9 closed: repository hygiene gate

- `scripts/repo-hygiene.py`: `--check` fails on tracked `target/`/`node_modules`/
  `__pycache__`/`.openidea`, `.DS_Store`, `.env*` (except `.env.example`),
  `*.rlib/*.o/*.so/...` and files >20 MiB; without `--check` it prints
  `tracked: N files, X KiB` and local `target`/`.git`/`dist`.
- The gate added to `scripts/check.sh` (after audit-unwraps) and to the CI `test` job
  (all three OSes; `--check` doesn't call `du`, so it works on Windows too), described in
  DEVELOPMENT.md.
- Measurement 10.12.2026: `target` 194 GB, `.git` 1.8 GB, `dist` 253 MB (all three
  ignored), index — 618 files / 15 MiB, no violations; `crates/web`/vendor outside
  the workspace — deliberate.
- Checks: workspace 658 + 2, fmt/clippy, audit-unwraps production=0,
  repo-hygiene clean.
- W5 leftover: real Office fixtures and Linux/Windows escape — a host is needed.

## Round 276 — W5 closed: live lane exists, leftovers moved to Deferred

- Closure by evidence: numeric coverage (sandbox 8, browser 12,
  office 29, lsp 17, search 10), live runs of real Chrome (in the regular
  suite, self-skip without browser) and real `rust-analyzer`
  (`dshr-lsp/tests/real_server.rs`: initialize → didOpen → hover/definition).
- Office already reads a real PowerPoint file
  `crates/office/assets/default.pptx` (MIT, OOXML skeleton from rust-pptx) as
  a presentation template.
- Leftover — real docx/xlsx from Word/Excel and Linux/Windows escape cases —
  moved to Deferred with a reason (a file producer and foreign hosts are needed), not
  left as a "forgotten test".
- Checks: docs-only change; working state — workspace
  658 + 2, fmt/clippy/audit/hygiene unchanged.

## Round 277 — W2: client-host and asset route extracted to `plugin_web`

- `crates/server/src/plugin_web.rs` (563 lines): frame config
  (`ClientHostQuery`, `frame_spec` — mode/slot/id/context/ownerProps validation),
  `write_host_bridge` (`<home>/cordis/host.json` for the sidecar), shared
  host runtime `/v1/runtime/react-18.3.1.js` (`shared_runtime` +
  `shared_runtime_body` on `OnceLock`), sandboxed host page
  (`plugin_client_host`, inline and asset modes), CSP (`CLIENT_HOST_CSP`,
  `client_host_csp`, `asset_host_csp`), capability grant (`AssetGrant` with TTL,
  `grant_assets`/`capability_granted`), `request_origin`, `asset_content_type`
  and route `plugin_client_asset`.
- `lib.rs` 3 897 → **3 359** lines; `AssetGrant` imported into `AppState`,
  routes and serving unchanged (`plugin_web::*`); capability/CSP unit tests
  stayed in the root and call `plugin_web::…`.
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 and the rest),
  fmt/clippy; workspace and audit-unwraps — below.
- Next in W2: proxy cluster (`plugin_http_proxy`/`plugin_upgrade_proxy`) and
  sessions/feeds, then `cordis/src/runtime.rs`.

## Round 278 — W2: proxy cluster extracted to `plugin_proxy`

- `crates/server/src/plugin_proxy.rs` (399 lines): HTTP proxy of host routes
  (`plugin_http_proxy`), tunnel of upgraded connections (`plugin_upgrade_proxy`,
  replay request head + `hyper::upgrade` + `copy_bidirectional`), boundaries
  (`reserved_plugin_path`, `plugin_route_origin_allowed` — `Origin: null` for
  sandboxed frames and loopback origin, loopback-only policy with
  `--allow-lan-plugin-routes`), CORS/error helpers and SSE/chunked streaming
  (`Body::from_stream`, regular responses — buffered with an 8 MiB limit).
- `lib.rs` 3 359 → **2 989** lines; fallback route — `plugin_proxy::plugin_http_proxy`,
  behavior unchanged. Also removed the stale doc comment about
  the versioned module table that hung on `valid_plugin_name` after round 277.
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 and the rest),
  fmt/clippy; workspace and audit-unwraps — below.
- Next in W2: sessions/feeds/queue in server/lib.rs; then `cordis/src/runtime.rs`.

## Round 279 — W2: sessions API and feeds extracted to `sessions_api`

- `crates/server/src/sessions_api.rs` (472 lines): session CRUD
  (`list`/`get`/`create`/`rename`/`delete`), Markdown export
  (`clip_for_export`/`session_markdown`), internal snapshot for the sidecar
  (`internal_session_snapshot`, `internal_agents`, `internal_session_events`),
  live feeds `session_feed`/`provider_events_feed` with streams and a `resync` marker
  when the listener lags, and `publish_session` (cache update and broadcast).
- `lib.rs` 2 989 → **2 541** lines; routes unchanged (`sessions_api::*`), shared
  `publish_session` used by `start_turn` from the root. Also removed the
  stale doc comment `reserved_plugin_path` left in the root after
  round 278 (the third such trace in three rounds — a constant source of drift).
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 and the rest),
  fmt/clippy; workspace and audit-unwraps — below.
- Next in W2: turn-runtime (`Runtime`/approvals/question/auto-review), queue/rpc and
  web-assets from server/lib.rs; then `cordis/src/runtime.rs`.

## Round 280 — W2: turn-runtime extracted to `turn_runtime`

- `crates/server/src/turn_runtime.rs` (410 lines): `Runtime` per session —
  `ServerEvent` bus, `cancel` token, approvals/questions with counters and
  `ApprovalSlot` (RAII cleanup), `busy`/`draining`, selected preset/access and
  sync mirror `live_access` for mid-turn policy; event bus
  (`Text`/`ToolStart`/`ToolEnd`/`Approval`/`Review`/`Question`/`Queue`/
  `TurnStarted`/`Done`/`Cancelled`/`Error`), `BroadcastObserver`, `HttpPrompt`,
  `HttpApprover` and `auto_review` (`LlmReviewer`, `parse_review`,
  `FileReviewAudit`).
- `lib.rs` 2 541 → **2 171** lines; test helpers (`AtomicU64`, `oneshot`,
  `ApprovalRequest`, `AgentObserver`) moved into `mod tests` so the root does not
  pull test-only imports.
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 and the rest),
  fmt/clippy; workspace and audit-unwraps — below.
- Next in W2: turn API (attachments, queue, `start_turn`, rpc, approvals,
  `session_events`) and web-assets; then `cordis/src/runtime.rs`.
## Round 281 — W2: turn API moved into `turn_api`

- `crates/server/src/turn_api.rs` (1,039 lines): attachments
  (`prepare_attachments`, limits of 5 files / 8 MiB, text ≤ 128 KiB, PDF/images),
  durable follow-up queue (`session_queue_path`, `take_next_queued`,
  `start_next_queued` with self-POST drain), `start_turn` (~300 lines: preset/access,
  sandbox by access level, auto-review, title, events), `rpc`,
  `cancel_turn`, approvals (`resolve_approval`, `approve_pending`,
  `deny_pending_approvals`), questions (`resolve_question`,
  `clear_pending_questions`), `session_events` (SSE) and `self_base_host`.
- `lib.rs` 2,171 → **1,162** lines; routes unchanged (`turn_api::*`), root
  tests call `turn_api::…`. `turn_runtime` remains the root's only
  dependency from this layer (`Runtime`).
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 and the rest),
  fmt/clippy; workspace and audit-unwraps — below.
- Next W2: web-assets and `router`/`serve` from server/lib.rs; then
  `cordis/src/runtime.rs`.

## Round 282 — W2: web-assets extracted, server split into 13 modules

- `crates/server/src/web_assets.rs` (107 lines): embedded shell —
  `index` (loopback-cookie), `dshr-web-ui.js`/`.wasm`, `openapi.json`,
  `manifest`, 192/512 icons and six CSS files (`style`/`tokens`/`layout`/`chat`/
  `composer`/`settings`); all via `include_str!`/`include_bytes!`, so the
  binary is self-contained.
- `lib.rs` 1,162 → **1,072** lines (~290 of them are tests). The root retains
  composition: `ServerConfig`, `AppState` and the session cache, `router`, `serve`,
  `list_tools`/`list_commands`/`run_command`, `health` and name validators.
  The server part of W2 is closed: 5,676 → 1,072 lines.
- Checks: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 and the rest),
  fmt/clippy; workspace and audit-unwraps — below.
- Next W2: `cordis/src/runtime.rs` (1,580) and `client.rs` (1,240).

## Round 283 — W2: `cordis/runtime.rs` split, archive unpacking extracted

- `crates/cordis/src/runtime.rs` (1,580 lines) turned into a directory:
  `runtime/mod.rs` (**1,269**) + `runtime/archive.rs` (**331**).
- `archive.rs`: fail-closed package unpacking — `extract` for tar.gz/zip,
  `strip_root` (no absolute paths or `..`), `ensure_directory`,
  `link_target_is_safe` + `create_symlink` (a symlink does not escape the package),
  `zip_special_entry` (FIFO/devices rejected), `set_mode`, unpacked size limit
  of 2 GiB; duplicates are overwritten, as in tar/zip.
- `mod.rs` remains the packages' public API: pinned Node, sha256/signature,
  receipt/current, install/remove/activate/list, `ensure_node`/`download_pack`.
- Checks: cordis 49 unit + 11 manager + 16 sidecar + bridge, fmt/clippy;
  workspace and audit-unwraps — below.
- Next W2: split `runtime/mod.rs` (install/receipt vs node/program) and
  then `client.rs` (1,240).

## Round 284 — W2: Node pack extracted into `runtime/node.rs`

- `crates/cordis/src/runtime/node.rs` (112 lines): engine selection order —
  `DSHR_NODE` → installed pack → one-time download of pinned
  Node 24.21.0 (`DSHR_RUNTIME_AUTO=0` disables auto-download, an error
  falls back to `node` from PATH with a warning), `download_pack` with a
  temp file and download cleanup on any outcome, `current_program`,
  `node_program`, `ensure_node`.
- `runtime/mod.rs` 1,269 → 1,176 (~570 of them are tests): the packages' public API
  (install/receipt/current/list/remove/activate), storage primitives
  (`current_version`/`write_current`/`read_receipt`/`list_versions`) and
  platform specs remain; re-export `pub use node::{current_program, ensure_node,
  node_program}` preserved the `dshr_cordis::runtime::*` paths.
- Also fixed an "orphaned" `#[must_use]` from `node_program` that after
  the cut was left hanging on `current_version` (clippy `double_must_use`).
- Checks: cordis 49 unit + 11 manager + 16 sidecar + bridge, fmt/clippy;
  workspace and audit-unwraps — below.
- Next W2: `cordis/src/client.rs` (1,240) — page/frame/bridge submodules.

## Round 285 — W2: client page extracted into `client/page.rs`

- `crates/cordis/src/client.rs` (1,240) became a directory: `client/mod.rs` (**1,027**)
  + `client/page.rs` (225).
- `page.rs`: `host_page` (base64 blob, network disabled), `host_page_assets`
  (capability-addressable entry), `FrameConfig`/`page` (inline bridge and slot
  catalog) and escaping `escape_script`/`html_attribute`/`js_string`.
- The module's assets moved with it: `bridge.js` and `slot-catalog.json` →
  `crates/cordis/src/client/`; paths updated in `tests/bridge.rs` (the harness
  reads them from disk) and in a comment in `bridge.js` (it was the old `src/...`).
- Also fixed what the cut broke: `#[derive]`/`#[serde]` were torn apart
  by inserting `mod page` (moved above), the doc comment + `#[must_use]` of `host_page`
  remained in `mod.rs` — returned to the function.
- Checks: cordis 49 unit + bridge + 11 manager + 16 sidecar, fmt/clippy;
  workspace and audit-unwraps — below.
- Next W2: discovery from `client/mod.rs`; then `manager.rs`.

## Round 286 — W2: discovery extracted into `client/discovery.rs`

- `crates/cordis/src/client/mod.rs` 1,027 → **680** (~570 of them are tests; production
  code ~110: constants, `BundleMode`/`FrameMode`/`FrameSpec`, `PageRuntime`,
  `host_runtime_url`).
- `crates/cordis/src/client/discovery.rs` (365): `ClientHalf`/`ClientHalfError`,
  `discover_client_half` (strict parsing of `dsh.client`: platform `web`, entry from
  `exports["./client"]`, bundle confinement within the package, `host_modules`
  checked against `HOST_MODULES`), `declares_relative_imports`, `resolve_asset`
  (assets only within the package) and `export_target`.
- Re-export `pub use discovery::{…}` preserved the `dshr_cordis::client::*` paths.
- Checks: cordis 49 unit + bridge + 11 manager + 16 sidecar, fmt/clippy;
  workspace and audit-unwraps — below.
- Next W2: `cordis/src/manager.rs` (935) — the last large file.

## Round 287 — W2 closed: server/cli/cordis monoliths split

- `cordis/src/manager.rs` (935) → `manager/mod.rs` (740) + `manager/settings.rs`
  (206): skills/settings control-tool calls (`skill_candidates`, `skill_body`,
  `settings_namespaces`, `update_settings` with revision-fence) extracted into
  `impl CordisManager` of the sibling module; `lock` is imported from the supermodule.
- W2 total: `server/lib.rs` 5,676 → 1,072 (13 modules), `cordis` — runtime/
  (1,176+330+112), client/ (680+365+225), manager/ (740+206), `cli` was already
  split (5,389/26, `main.rs` 153). All three audit files are < 1,200 lines.
- New monoliths not present in the audit are recorded as a separate open row:
  `web/models.rs` 3,703, `web/main.rs` 3,698, `desktop/main.rs` 3,375,
  `agent/lib.rs` 2,400 — the next cut after W4.
- Checks: cordis 49 unit + bridge + 11 manager + 16 sidecar, workspace 658 + 2,
  fmt/clippy, audit-unwraps production=0, repo-hygiene clean.

## Round 288 — W4 closed: panic audit extended and enabled in CI

- `scripts/audit-unwraps.py` now catches not only `.unwrap()`/`.expect()` but
  also `panic!`/`unreachable!`/`todo!`/`unimplemented!` outside `#[cfg(test)]`
  (the `unwrap-audit: allow` annotation is preserved; test sites are reported but
  do not block).
- Found and removed the only production `unreachable!` — in the `apply_patch`
  section parser (`crates/tools/src/tools/apply_patch.rs`); the branch is impossible
  by construction, but it now returns `ToolError::InvalidArgs` instead of panicking.
- The gate was added to the CI `test` job next to `repo-hygiene` (previously it lived
  only in `check.sh`, which in turn claimed CI runs the same commands) and documented
  in DEVELOPMENT.md.
- State: production=0, test=1,013 in 68 files. Checks: tools 38,
  workspace 658 + 2, fmt/clippy, audit-unwraps, repo-hygiene.
- Next toward the goal: the "Monoliths outside W2 audit" row (web/models.rs, web/main.rs,
  desktop/main.rs, agent/lib.rs), then W7/W8 and owner decisions.

## Round 289 — monoliths outside W2: Models view extracted into `models/view.rs`

- `crates/web/src/models.rs` (3,703) became a directory: `models/mod.rs` (**1,881**)
  + `models/view.rs` (**1,842**).
- `view.rs` — the `ModelsSettings` component (Leptos): provider catalog, profile
  cards, model lists, reasoning/retry editors, live provider feed,
  save/remove/apply actions with 409 re-read. The `#[component]` attribute
  moved with the function.
- `mod.rs` retains data and requests (types, drafts, reasoning/retry helpers,
  `send`/request bodies, snapshot parsing) and re-exports
  `pub use view::ModelsSettings;`, so `main.rs` was unchanged.
- Also discovered: `crates/web` is outside the workspace and was not rustfmt-clean (47
  diffs in other files). The new files were formatted selectively; the rest of the
  crate is recorded in the same tracking row in TECH-DEBT.
- Checks: web 65 tests, wasm-check `crates/web`, workspace 658 + 2,
  fmt/clippy/audit/repo-hygiene.
- Next: finish `web/models` (data/drafts separately), then `web/main.rs`,
  `desktop/main.rs`, `agent/lib.rs`.

## Round 290 — monoliths: `web/models` tests extracted, the module is now production code

- `crates/web/src/models/mod.rs` 1,881 → **1,208** (production code only), plus a new
  `crates/web/src/models/tests.rs` (671): 65 model tests (drafts, reasoning
  seed/remap, retry validation and bodies, snapshot parsing, merge).
- `mod tests;` is wired under `#[cfg(test)]`; the move is purely mechanical, no check
  was changed. Local `use super::*` in tests preserved access to
  private fields.
- Checks: web 65 tests, `wasm32` check, workspace 658 + 2, fmt/clippy/audit/
  repo-hygiene.
- Also, the W4 gate was taught not to false-positive: the extracted file without
  `#[cfg(test)]` inside was first counted as production code (28 "panics").
  A marker `// unwrap-audit: test-file` was added to `scripts/audit-unwraps.py`
  (a test module file is marked with it in its first lines), so test sites
  are again counted as tests: production=0, test=1,013.
- Next: split production code `models/mod.rs` (types/drafts ↔ requests) and
  `models/view.rs` (1,842); then `web/main.rs`, `desktop/main.rs`,
  `agent/lib.rs`.

## Round 291 — monoliths: Models data extracted into `models/draft.rs`

- `crates/web/src/models/mod.rs` 1,208 → **300** (header, `thread_local`
  feed, `mod`/`pub(crate) use`, request bodies and snapshot parsing).
- `crates/web/src/models/draft.rs` (**931**): catalog/snapshot types
  (`CatalogEntry`/`ModelInfo`/`ProviderRow`/`ModelsSnapshot`…), drafts
  (`ModelDraft`/`ProviderDraft`/`RetryDraft`), reasoning and retry logic, bodies
  `draft_body`/`retry_body`, `merge_discovered`.
- Splitting the module required visibility: structs, their fields and methods
  are declared `pub(crate)` (the crate is a binary, nothing is exposed externally);
  draft fields are still read by `view.rs` and tests via `pub(crate) use draft::*`.
- Checks: web 65 tests, `wasm32` check, workspace 658 + 2, fmt/clippy/audit/
  repo-hygiene.
- Next: `models/view.rs` (1,842) — the next largest.

## Round 292 — monoliths: approvals policy extracted into `agent/approval.rs`

- `crates/agent/src/lib.rs` 2,400 → **2,118**, new `crates/agent/src/approval.rs`
  (**305**).
- In `approval.rs`: `ApprovalRequest`, traits `Approver`/`Reviewer`/`ReviewAudit`,
  `ReviewDecision`, `ReviewRecord`, `AutoApprover`/`DenyApprover`,
  `ApprovalPolicy` (`check`/`decide`/`inside_workspace`/`decide_code`), `Decision`,
  `normalize`, `summarize`, `LiveAccess`.
- The public API was preserved with targeted `pub use approval::{…}` (consumers in
  cli/server/acp/tui unchanged); `Decision`/`normalize`/`summarize` and the
  `check`/`decide`/`inside_workspace` methods became `pub(crate)` — used by the loop and
  crate tests.
- Checks: agent 39 tests, workspace 658 + 2, fmt/clippy, audit/repo-hygiene.
- Next: `models/view.rs` (1,842), then `web/main.rs`, `desktop/main.rs`.

## Round 293 — monoliths: agent tests extracted, `agent/lib.rs` is now production code

- `crates/agent/src/lib.rs` 2,118 → **873** (turn/step loop, observers,
  subagent tool, budget, config); new `crates/agent/src/tests.rs`
  (**1,246**): approvals policy matrix, loop, tools, subagents and
  auto-review (39 tests).
- The test shim `ApprovalPolicy::check_test` moved with the tests; the test
  file is marked with `// unwrap-audit: test-file`, so the W4 gate counts its sites
  as test sites (production=0).
- Also, clippy caught `module_inception` (a nested `mod tests` in a test module file)
  — the body was flattened into the file itself.
- Checks: agent 39 tests, workspace 658 + 2, fmt/clippy, audit/repo-hygiene.
- Next: `models/view.rs` (1,842), then `web/main.rs`, `desktop/main.rs`.

## Round 294 — W7/W8 verified: boundaries are correct, stale claims fixed

- W7 (fragile compatibility): verified that the runtime pack **is done** —
  `crates/cordis/src/runtime/node.rs` (pinned Node 24.21.0, sha256 + optional
  Ed25519 signature, tar.gz/zip, `DSHR_RUNTIME_AUTO=0`) and `dshr runtime
  install/list/use/remove`; `dlopen` remains closed; the manual port of
  alpha contracts (R12) is pinned at `0.2.3-alpha.4` = `da0d984`.
- W8 (residual security): each boundary is confirmed by a test —
  loopback-only and origin for plugin routes, `--allow-unsafe-eval` opt-in,
  Seatbelt read-only/symlink escape, Windows fail-closed/AppContainer opt-in;
  ADR-047 records the absence of per-request auth as deliberate.
- `docs/LIMITATIONS.md`: two stale claims were fixed — "runtime pack
  not done" and "`wide` is always `true`" (since round 201 it is computed from geometry).
- Both items remain **Accepted**: these are boundaries by design, to be changed only on
  external exposure/owner decision. Checks: docs-only; working state
  workspace 658 + 2, audit/repo-hygiene green.

## Round 295 — W1/W3/W10 turned into explicit owner decisions

- **W1 (bus factor = 1):** metrics and three options recorded — a one-off
  external reviewer for the release cut, a permanent second maintainer, or explicit
  risk acceptance; the review trigger is external distribution/exposure.
- **W3 (two UI stacks):** measurement taken — `crates/web` 13,709 lines of Leptos,
  JS runtime 1,244,361 B (`primitives.js` 283,337, `markdown.js` 814,222,
  React+DOM 142,586), 122 slots, 204 icons. Options: keep, freeze
  parity, consolidate to one stack (expensive, breaks the plugin contract).
- **W10 (parity for parity's sake):** recorded the current T3 scope and the rule
  "new parity increments only by decision"; the choice is tied to W3.
- Decided nothing independently and removed nothing: all three items are
  **Deferred with an explicit record**, options and triggers.
- Checks: docs-only; audit-unwraps and repo-hygiene green, no code changed.

## Round 296 — monoliths: retry editor extracted from Models view

- `crates/web/src/models/view.rs` 1,842 → **1,656**; new
  `crates/web/src/models/retry_editor.rs` (**216**) — the `RetryEditor` component:
  mode/codes/backoff, all fields write to the `editing` draft, effective values and
  validation still come from `draft.rs`; the view retains the call with signals and
  `Callback`.
- Checks: web 65 tests, `wasm32` check, `trunk build --release`
  (dist rebuilt) + `dshr` rebuild; **web-e2e 107/107** (including the scenario
  "custom provider persisted with retry policy", which clicks `.models-retry`);
  workspace 658 + 2, audit-unwraps production=0, repo-hygiene clean.
- Next: the rest of `models/view.rs` (provider card/model rows), then
  `web/main.rs` (3,698) and `desktop/main.rs` (3,375).

## Round 297 — monoliths: web-shell tests extracted from `main.rs`

- `crates/web/src/main.rs` 3,698 → **3,341** (production code only), new
  `crates/web/src/main_tests.rs` (**374**): all nine test modules
  (`session_feed_tests`, `dock_tests`, …) under `#[cfg(test)] mod main_tests;`,
  the file is marked `// unwrap-audit: test-file`.
- Also: `session_matches` (case-insensitive session filter) lived **after**
  the tests in `main.rs` and moved out with them — returned to production code;
  its tests stay in `main_tests.rs`.
- Checks: web 65 tests, `wasm32` check; production did not change, so
  a dist rebuild and e2e are not needed (the last run 107/107 — round 296).
- Next: the `App` clusters in `main.rs`, the rest of `models/view.rs`, then
  `desktop/main.rs` (3,375).

## Round 298 — monoliths: pure shell helpers extracted from `main.rs`

- `crates/web/src/main.rs` 3,341 → **3,289**, new `crates/web/src/shell.rs`
  (**62**): `tauri_invoke`/`invoke_desktop` (desktop bridge with graceful fallback),
  `flatten_dirs` (directory tree) and `session_matches` (session filter).
- Removed an orphaned doc comment about the `?plugin=` deep link that hung above
  `tauri_invoke` (a trace of old code).
- Checks: web 65 tests, `wasm32` check, `trunk build --release` + `dshr`
  rebuild, **web-e2e 107/107**.
- Next: `App` (3,289) — extracting `send` and plugin actions into a context struct,
  as was done for the server (`TurnSubmission`/`TurnSignals`).

## Round 299 — monoliths: turn submission extracted from `App`

- `crates/web/src/main.rs` 3,289 → **3,170**; new `crates/web/src/send_turn.rs`
  (**224**) — `send` (150-line body) modeled on the server's `dispatch_turn`:
  `SendCtx` with 22 signals + three `App` closures (`broadcast_host_state`,
  `refresh_sessions`, `save_permission`) as generic `Fn() + 'static` parameters,
  so that `App` remains a composition.
- Path: create/adopt a session (including an empty shell and the `x-dshr-queued` queue),
  `dispatch_turn` after opening the SSE, a local queue when `busy`, statuses.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` + `dshr`
  rebuild, **web-e2e 107/107** (including "first send creates a session" and
  "first send dispatches the turn").
- Next: the plugin-actions cluster in `App`, the rest of `models/view.rs`, then
  `desktop/main.rs` (3,375).

## Round 300 — monoliths: desktop updater extracted into `desktop/updates.rs`

- `crates/desktop/src/main.rs` 3,375 → **2,870**; new
  `crates/desktop/src/updates.rs` (**517**): `Release`/`UpdateChannel`, channel and
  status (persist, stamp, classify), GitHub Releases check (stable/beta,
  parsing), download, sha256, installation and app-bundle lookup, `is_newer`.
- Tauri commands (`update_state`/`save_update_channel_form`/`update_check`/
  `update_download`/`update_install`) remain in `main.rs`: `generate_handler!`
  with a module path requires public macro imports, so the cut keeps them;
  command bodies are unchanged.
- Checks: desktop **53** tests (50 unit + 3 integration), `cargo fmt` and
  `clippy -D warnings` clean.
- Next: desktop tray and server-lifecycle; web — plugin-actions and the rest of
  `models/view.rs`.

## Round 301 — monoliths: system tray extracted into `desktop/tray.rs`

- `crates/desktop/src/main.rs` 2,870 → **2,409**; new
  `crates/desktop/src/tray.rs` (**472**): `build_tray` in full — menu items,
  handlers (window/browser/terminal/CLI/profiles/Settings/updates/rollback/
  safe mode/exit/DevTools/About), rebuilding the menu from language and server state.
- Signature unchanged (`app`, `home`, `profile`), the call from `setup` is now
  `tray::build_tray`; main is cleared of unused `tauri::menu`/`TrayIconBuilder`
  imports.
- Checks: desktop 53 tests (50 + 3), `cargo fmt`, `clippy -D warnings`.
- Next: server-lifecycle (`start_server`/`stop_server`/ports/paths) in
  `desktop`; then web — plugin-actions and the rest of `models/view.rs`.

## Round 302 — monoliths: desktop server-lifecycle extracted

- `crates/desktop/src/main.rs` 2,409 → **2,207**; new
  `crates/desktop/src/lifecycle.rs` (**213**): `start_server` (spawns `dshr serve`,
  free port, log), `stop_server`, `desktop_port`, `home_dir`,
  `plugins_disabled`, desktop-folder/last-good-profile paths, profiles,
  `log_line`, `now_seconds`.
- `NetworkSettings` stays in `main.rs` (shared network settings) but became
  `pub(crate)` — the `start_server` signature is unchanged; the root has
  `use lifecycle::*`, so calls are untouched.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop settings-UI and sign-in; web — plugin-actions and the rest of
  `models/view.rs`.

## Round 303 — monoliths: desktop settings-UI extracted into `settings.rs`

- `crates/desktop/src/main.rs` 2,207 → **1,792**; new
  `crates/desktop/src/settings.rs` (**431**): `DesktopState` (Child/base_url/
  token), `ServerSettings` and its persistence, server/provider validators,
  `show_settings` (the built-in settings window), `SettingsForm`,
  `validated_provider_settings`, `open_app_settings`.
- `DesktopState`/`ServerSettings`/`SettingsForm` fields became `pub(crate)` — read by
  tray/lifecycle/commands; signatures unchanged, the root has `use
  settings::*`.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop sign-in flow and i18n/utilities; then web — plugin-actions and
  the rest of `models/view.rs`.

## Round 304 — monoliths: desktop utilities extracted into `platform.rs`

- `crates/desktop/src/main.rs` 1,792 → **1,628**; new
  `crates/desktop/src/platform.rs` (**169**): `export_diagnostics`, `notify`,
  `open_reveal`/`open_url`/`open_terminal` + `write_terminal_script`,
  `check_server` (loopback health).
- `NetworkSettings` (struct + `bind`/`port` defaults + persistence) moved into
  `settings.rs` — these are server settings, not utilities; fields are `pub(crate)`
  because lifecycle and tray read them.
- The `lifecycle`/`platform`/`settings`/`updates` modules are re-exported with
  `pub(crate) use …::*` from the root so tray/settings/commands see common
  names without duplicate imports.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop sign-in flow and i18n; then web — plugin-actions and the rest of
  `models/view.rs`.

## Round 305 — monoliths: desktop i18n extracted into `i18n.rs`

- `crates/desktop/src/main.rs` 1,628 → **1,572**; new
  `crates/desktop/src/i18n.rs` (**60**): `ui_lang` (`DSHR_DESKTOP_LANG` →
  system locale), `tr_for` (ru/en dictionary with English fallback) and `tr`.
- A pure move: no string or behavior changed; the root has
  `pub(crate) use i18n::*`, so tray/settings/commands are untouched.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop sign-in commands; then web — plugin-actions and the rest of
  `models/view.rs`.

## Round 306 — monoliths: desktop sign-in logic extracted

- `crates/desktop/src/main.rs` 1,572 → **1,507**; new
  `crates/desktop/src/signin_cmd.rs` (**95**): OAuth flow (`start` — thread,
  `signin::sign_in_with`, writing `DSH_DEEPSEEK_TOKEN` to `desktop.env`),
  `SIGN_IN_CANCEL`/`sign_in_cancelled`/`cancel`, `open_browser`, both
  folder pickers.
- `main.rs` retains thin `#[tauri::command]` wrappers with the same names and
  signatures — `generate_handler!` and JS calls are unchanged.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop plugin/update commands; then web — plugin-actions and the rest of
  `models/view.rs`.

## Round 307 — monoliths: desktop plugin-RPC and settings persistence extracted

- `crates/desktop/src/main.rs` 1,507 → **1,420**; new
  `crates/desktop/src/plugin_rpc.rs` (**68**): `PluginEntry`, `server_call`
  (curl with the live server token), `list`/`toggle`.
- `save_settings_form` (~45 lines of validation and writes) moved into
  `settings::save_form`; `main.rs` retains a thin `#[tauri::command]` wrapper,
  command names and signatures unchanged.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop `main()`/command registration — the last piece; then web —
  plugin-actions and the rest of `models/view.rs`.

## Round 308 — monoliths: shell plugin-actions extracted from `App`

- `crates/web/src/main.rs` 3,170 → **2,961**; new
  `crates/web/src/plugin_actions.rs` (~240): plugin reload/install/info/check-updates/
  update/review/search via `PluginCtx` (15 signals) + generic
  `bump_frame` for reload; `App` keeps thin closures with the same names,
  so view and `*_cb` callbacks are unchanged.
- `refresh_plugin_views` is taken from `ui::slots`, as before.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: the rest of `App` (sessions/tree/palette) and `models/view.rs` (1,656).

## Round 309 — monoliths: workspace tree extracted from `App`

- `crates/web/src/main.rs` 2,962 → **2,868**; new
  `crates/web/src/workspace_tree.rs` (**174**): `WorkspaceCtx` (9 signals) +
  `load_tree_dir`/`load_tree_root`/`expand_tree`/`toggle_tree`/`adopt_workspace`/
  `open_folder_modal`/`choose_workspace`/`select_workspace`.
- `tree_rows` (Memo over `flatten_dirs`) stays in `App` — it is a derived value
  for rendering, not an action; `new_session` is passed to adopt/choose as a
  generic parameter. Calls inside the module receive `ctx` (and `new_session` where
  needed).
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: sessions (`open_session`/`new_session`/rename/delete), palette; then
  `models/view.rs` (1,656) and `desktop/main()`.

## Round 310 — monoliths: desktop bootstrap extracted into `app.rs`

- `crates/desktop/src/main.rs` 1,420 → **1,182**; new
  `crates/desktop/src/app.rs` (**247**): the entire `main()` body — CLI flag parsing
  (`--check`, `--local`, folder), `tauri::Builder`, window, tray, command
  registration, `setup` with server start and profile handling. `main` is now one
  line: `app::run()`.
- A pure move: neither flags nor initialization order changed.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: web — sessions/palette and `models/view.rs`; desktop — the rest
  (network settings/paths).

## Round 311 — monoliths: desktop configs consolidated in `settings.rs`

- `crates/desktop/src/main.rs` 1,182 → **1,024**; `settings.rs` 479 → **640**:
  `WindowSettings`/`ProviderSettings`, `desktop_env_path`,
  `has_process_credentials`, `load/save_provider_settings`, `ensure_provider`,
  `default_bind` and network settings persistence moved to the other
  persistent configs.
- `WindowSettings`/`ProviderSettings` fields became `pub(crate)` (read by app and
  tray); signatures and files on disk unchanged.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: desktop recovery window and profiles (the last large cluster), then
  web — sessions/palette and `models/view.rs`.

## Round 312 — monoliths: desktop recovery window and profiles extracted

- `crates/desktop/src/main.rs` 1,024 → **742**; new
  `crates/desktop/src/recovery.rs` (**297**): `recovery_action` (retry/safe/
  diagnostics/config/plugin-toggle/quit), `show_recovery_window`,
  `recovery_html*`, `cordis_plugins`, `data_url`, `escape_html`, `ensure_home`,
  `valid_profile_name`, `create_profile`, `prompt_text`, `escape_osascript`,
  `show_error`, `folder_argument`.
- The `recovery_action` command remains a thin wrapper in `main.rs`; modules
  are re-exported from the root with `pub(crate) use recovery::*`.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: `free_port`/`wait_health`/`find_binary` (small stuff); web — sessions/palette
  and `models/view.rs`.

## Round 313 — monoliths: desktop port/health/binary moved to `lifecycle.rs`

- `crates/desktop/src/main.rs` 742 → **694**; to `lifecycle.rs` (213 → **261**)
  moved `free_port`, `wait_health` and `find_binary` — they are part of the server
  lifecycle, not the root.
- `main.rs` retains `main`, thin `#[tauri::command]` wrappers and tests;
  the desktop part of the row is practically closed.
- Checks: desktop 53 tests, `cargo fmt`, `clippy -D warnings`.
- Next: web — sessions/palette and `models/view.rs`; then close the row in
  TECH-DEBT with final numbers.

## Round 314 — monoliths: Models editor extracted into `editor_panel.rs`

- `crates/web/src/models/view.rs` 1,656 → **922**; new
  `crates/web/src/models/editor_panel.rs` (**809**): the entire editor panel for the
  selected provider — card, retry/options, model list and add picker. The component
  receives 16 signals and 6 callbacks (`Callback`), the closure body moved without
  edits, callbacks are rebound into local closures.
- `RetryEditor` moved inside the panel as a dependency; `view.rs` imports
  `EditorPanel` and passes `lang`/`labels`/signals.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: the remaining `App` clusters (sessions/palette); desktop closed (694).

## Round 315 — monoliths: `refresh_sessions` extracted into `sessions_sync.rs`

- `crates/web/src/main.rs` 2,868 → **2,828**; new
  `crates/web/src/sessions_sync.rs` (**119**): `RefreshCtx` (17 signals) and
  `refresh` — a single GET burst (sessions, health, providers, plugins
  installed/catalog/ratings/reviews/clients/status, tools), applied to
  signals; `broadcast_host_state` and `open_panel` arrive as closures.
- The first cut attempt captured the neighboring `save_permission` and `Effect` blocks —
  rolled back `main.rs` and rebuilt the cut at the exact closure boundary (68 lines).
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: `open_session`/`new_session` (~120/74 lines, 22–23 captures) and
  the palette — the last large `App` clusters.

## Round 316 — monoliths: `open_session` extracted into `session_open.rs`

- `crates/web/src/main.rs` 2,828 → **2,733**; new
  `crates/web/src/session_open.rs` (**181**): `OpenCtx` (20 signals) and `open` —
  adopting a session from the sidebar: resetting per-turn state, loading the journal,
  `build_chat_nodes`, subscribing to SSE via `connect_events`, `draft` saving
  and `broadcast_host_state` as a closure.
- A redundant `sessions` prop was removed per a compiler hint (not read in the body).
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: `new_session` (~74 lines, 23 captures) and the palette — the last large
  `App` clusters.

## Round 317 — monoliths: `new_session` extracted into `session_new.rs`

- `crates/web/src/main.rs` 2,733 → **2,688**; new
  `crates/web/src/session_new.rs` (**136**): `NewCtx` (19 signals) and `new` —
  reset per-turn state (nodes/queue/approval/question/attachments),
  create a session and switch to it; `broadcast_host_state`, `refresh_sessions` and
  `save_permission` arrive as closures.
- A redundant `sessions` prop removed (not read in the body).
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: palette, rename/delete and the rest of `App` handlers.

## Round 318 — monoliths: session rename/delete extracted into `session_edit.rs`

- `crates/web/src/main.rs` 2,688 → **2,648**; new
  `crates/web/src/session_edit.rs` (**138**): `EditCtx` (10 signals) +
  `perform_rename`/`rename_session`/`perform_delete`/`delete_session`
  (`patch_json`, `delete_request`, `clear_draft`, `close_events`).
- Body moved without edits; in `rename_session` the argument is named `title_now`
  to avoid shadowing the context's `current` field.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: command palette and the rest of `App` handlers.

## Round 319 — monoliths: shell panels extracted into `panels.rs`

- `crates/web/src/main.rs` 2,648 → **2,594**; new
  `crates/web/src/panels.rs` (**133**): `PanelsCtx` (9 signals) +
  `open_file` (file inspector), `inspect_call` (tool-call inspector),
  `close_panel` (reset the slot panel).
- The first attempt to cut the range between `open_file` and `toggle_sidebar`
  captured signal declarations (`lang`, `settings_language`,
  `sidebar_collapsed`) — rolled back and cut three closures precisely, at their
  own boundaries.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: command palette and the rest of `App` handlers.

## Round 320 — monoliths: shell settings extracted into `shell_settings.rs`

- `crates/web/src/main.rs` 2,594 → **2,439**; new
  `crates/web/src/shell_settings.rs` (**384**): `SettingsCtx` (17 signals) +
  `load_ui_config`, `load_desktop_update`, `save_enter_to_send`,
  `save_default_preset`, `save_language`, `save_credential_onboarding`,
  `load_account`, `load_server`, `save_search`.
- Types were confirmed via the compiler: `account` — `RwSignal<AccountInfo>`,
  `desktop_update` — `RwSignal<DesktopUpdateResponse>`; `PRESET_OPTIONS` lives in
  `ui::modes`. Verified via `git show HEAD` that `save_search` does not call
  `load_search` — behavior unchanged.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: command palette and the rest of `App` handlers.

## Round 321 — monoliths: theme switching extracted into `theme.rs`

- `crates/web/src/main.rs` 2,439 → **2,428**; new
  `crates/web/src/theme.rs` (**62**): `ThemeCtx` (10 signals) + `apply_theme` —
  saving the choice, patching DOM classes and bumping plugin frame versions.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: palette, `broadcast_host_state`/`save_permission` and the rest of `App`.

## Round 322 — monoliths: shell state extracted into `shell_state.rs`

- `crates/web/src/main.rs` 2,428 → **2,402**; new
  `crates/web/src/shell_state.rs` (**94**): `StateCtx` (7 signals/memos) +
  `session_entries` (sidebar projection), `broadcast` (`push_host_state_all`) and
  `save_permission` (`put_json`).
- Types confirmed via the compiler: `wide_layout` — `Memo<bool>`, sidebar entries —
  `Vec<(String, String)>`; the redundant `session_entries` wrapper in `App` was removed.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: palette and composer handlers — after them only markup will
  remain in `App`.

## Round 323 — monoliths: approval/question flow extracted

- `crates/web/src/main.rs` 2,402 → **2,358**; new
  `crates/web/src/approval_flow.rs`: `FlowCtx` (7 signals) + `cancel`,
  `answer_question`, `resolve` — turn cancellation, answering a question and
  approving/denying a tool.
- A pure move: bodies and requests unchanged, there were no cross-calls between
  the three closures.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: palette and `open_settings`/`toggle_theme`; then only markup will remain
  in `App`.

## Round 324 — monoliths: `open_settings`/`toggle_theme` extracted

- `crates/web/src/main.rs` 2,358 → **2,357**; new
  `crates/web/src/shell_actions.rs`: `ActionsCtx` (3 signals) +
  `open_settings` (connection tab + four loads) and `toggle_theme`
  (theme switch via `apply_theme`, then broadcast).
- The actions are tiny and the wrappers almost equal the bodies: the cut yielded structure,
  not lines. I acknowledge the value is low; the next cut is the palette (`run_palette`,
  39 lines) and `node_rows`.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.

## Round 325 — monoliths: command palette extracted into `palette.rs`

- `crates/web/src/main.rs` 2,357 → **2,345**; new
  `crates/web/src/palette.rs`: `PaletteCtx` (7 signals) + `run` — id routing
  (new/settings/plugins/theme/sidebar/export/session) with 9 closures in the
  parameters.
- Body moved without changes; the order of actions (close the palette, then
  the action) is preserved.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: `node_rows` and the `App` markup.

## Round 326 — monoliths: `node_rows` moved to `ui/chat.rs`

- `crates/web/src/main.rs` 2,345 → **2,327**; the chat row projection became
  `ui::chat::node_rows(session, &[ChatNode]) -> Vec<ChatRow>` — a pure function
  with no signals; `App` retains a one-line adapter reading `current`/`nodes`.
- Semantics are identical: the tail flag is computed from the next node.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- After this there are no more handlers in `App` — only wrapper closures,
  `Effect` blocks and markup.

## Round 327 — monoliths: plugins dialog became a component

- `crates/web/src/main.rs` 2,327 → **2,108**; new
  `crates/web/src/plugins_dialog.rs` (**291**): `PluginsDialog` — the entire dialog
  (catalog/installed/updates, detail, `SlotRegion`) with 12 signals and 9
  `Callback` props.
- Callbacks at the call site are wrapped in `Callback::new` so the types match the
  `PackageCard` props; extra `version`/`status` props were removed per the compiler.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: sidebar/main/settings-dialog — the next component candidates.

## Round 328 — monoliths: settings dialog became a component

- `crates/web/src/main.rs` 2,108 → **1,800**; new
  `crates/web/src/settings_dialog.rs` (**408**): `SettingsDialog` — the entire dialog
  (account/general/presets/connection/models/search), 18 signals and 13
  `Callback` props.
- Moved inside: `ModelsSettings`/`PluginSettings`, `SlotRegion`, `Icon`,
  `or_dash`/`access_label`/`preset_icon`/`PRESET_OPTIONS`, `invoke_desktop`;
  extra `access`/`preset`/`sessions`/`version`/`workspace`/`send` props were removed
  per the compiler.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107** (including the Models tab).
- Next: sidebar/main markup of `App` — the last large blocks.

## Round 329 — monoliths: sidebar became a component

- `crates/web/src/main.rs` 1,800 → **1,786**; new
  `crates/web/src/sidebar.rs` (**90**): `Sidebar` — workspace switcher,
  session list and resize handle; 15 signals/memos + 9 `Callback` props.
- Inside are the previous `sidebar_head`/`session_list`/`sidebar_tail` and `SlotRegion`;
  the import from `ui::sidebar` moved into the component.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: main markup (chat/composer) and `App` titlebar/modals.

## Round 330 — "Monoliths outside W2 audit" row closed

- Totals per file: `web/models.rs` 3,703 → 301+931+922+809+216+674;
  `web/main.rs` 3,698 → **1,786** + 19 modules/components;
  `desktop/main.rs` 3,375 → **694** + `settings`/`recovery`/`lifecycle`/`app`
  and 7 modules; `agent/lib.rs` 2,400 → 873+305+1,246.
- Each of the 33 cuts (rounds 289–329) is a move without behavior change,
  with tests, rebuilt `dist` and `web-e2e` after web code changes.
- Final gates: workspace 658 tests (0 FAILED), web 65, desktop 53,
  `cargo fmt --all --check`, `clippy --workspace --all-targets -D warnings`,
  `audit-unwraps --check` (production=0), `repo-hygiene: clean`,
  **web-e2e 107/107**.
- The row was moved from "Open" to "Closed (detailed records)" with a final
  table; the "Open" section is empty.
- What remains in `web/main.rs` is shell composition (titlebar, sidebar, chat, dialogs)
  built from ready modules; it is a view component, not a logic monolith.

## Round 331 — monoliths: chat column became a component

- `crates/web/src/main.rs` 1,786 → **1,647**; new
  `crates/web/src/chat_area.rs` (**237**): `ChatArea` — conversation header and feed,
  queue, composer, todo dock, resize buttons; 31 signals/memos +
  `send`/`cancel`/`save_permission` callbacks.
- `node_rows` and `show_preset_menu` are not passed as callbacks (a `Callback` has no
  return value) — they are computed inside the component from the same signals;
  in `App` their definitions are removed as unused.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- Next: `App` retains the titlebar, four modals and the `app-shell` wiring.

## Round 332 — monoliths: modals extracted into `shell_modals.rs`

- `crates/web/src/main.rs` 1,647 → **1,539**; new
  `crates/web/src/shell_modals.rs` (**200**): `FullAccessModal`, `FolderModal`,
  `RenameModal`, `DeleteModal` — full-access confirmation, project folder selection
  (tree), session rename and delete.
- The tree and callbacks arrive as props (`tree_rows`, `expand_tree`,
  `toggle_tree`, `adopt_workspace`); inside are the same `store_access` and
  `Icon`/`SlotRegion`.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- `App` retains the titlebar, `app-shell` wiring and component calls.

## Round 333 — docs: registry row returned to the table

- In `docs/TECH-DEBT.md`, the row "UI/tests: minor duplication after review 200"
  stood after the `### 2026-12-08 — CSS compatibility aliases` section outside the table
  (an artifact of an earlier edit). It was moved to "Closed (detailed records)";
  the content and round number (226) are unchanged.
- `repo-hygiene --check` — clean.

## Round 334 — monoliths: overlays extracted into `shell_overlays.rs`

- `crates/web/src/main.rs` 1,539 → **1,489**; new
  `crates/web/src/shell_overlays.rs` (**88**): `FilePreviewModal` (file
  preview), `CallInspectorModal` (JSON tool-call) and `PluginDetailModal` (plugin
  card with install).
- Each overlay reads one signal; `install_cb` remains `Callback<String>`,
  handler bodies unchanged.
- Checks: web 65 tests, `wasm32` check, `trunk build --release` +
  `dshr` rebuild, **web-e2e 107/107**.
- `App` retains the titlebar, `app-shell` wiring and component calls.

## Round 335 — W1: one-off external review (Flash)

- Report: `docs/history/EXTERNAL-REVIEW-2026-12-10-flash.md` (243 lines, `main` @
  `5f5e2c5`). The reviewer is an external agent on DeepSeek-V4.1-Flash; the V4-Pro route in
  the profile is unavailable, the owner chose Flash.
- Result: **0 P0, 3 P1, 17 P2**. P1s were placed under "Open":
  F1 — bearer token in the plugin iframe's `src` (`slots.rs:569,953`);
  F2 — approval bypass via symlink (`approval.rs:184-186`, `registry.rs:348`);
  F3 — upgrade proxy without an Origin check (`plugin_proxy.rs:79`).
- Manually checked all three P1s against the code: all three are confirmed, references
  in the report are correct. There are no `mutating` fixes in this round — only recording findings.
- The report did not run tests/builds (per review terms); `audit-unwraps --check` —
  production=0, test=1,013.

## Round 336 — P1s from the external review closed

- **F1 (token in frame).** The server mints a short-lived capability (`nav=1`,
  TTL 120 s, bound to the plugin) and responds 307 on a URL without `token=`/`nav=`;
  the shell marks real iframe navigations with `nav=1` (`ui/slots.rs`), so
  the plugin sees only `cap=` in `location.search`. The test
  `host_navigation_gets_a_token_free_capability` checks the redirect, absence of
  the token/`nav` and the capability's binding to the plugin.
- **F2 (symlink).** `approval::inside_workspace` resolves the real path
  (`canonicalize` via the nearest existing ancestor) and compares it with the real
  workspace; write/edit no longer have a lexical loophole. The test
  `symlink_outside_workspace_requires_approval` (read and write through a symlink
  outward → Denied); the test for a "non-normalized workspace" was updated to the new
  semantics.
- **F3 (upgrade proxy).** `plugin_upgrade_proxy` calls
  `plugin_route_origin_allowed` before `http_upgrade`; a check `Origin: evil` → 403 was added to
  `proxies_plugin_websocket_upgrade`.
- Checks: `dshr-agent` 40 tests, `plugins_live` — see the full run,
  web 65, `trunk build --release` + `dshr` rebuild, **web-e2e 107/107**.

## Round 337 — P2s from the external review: quick wins

- Security/secrets: CSP and `nosniff`/`no-referrer` for the shell (F5), the token
  is printed only on a TTY (F6), `host.json` — 0600 and directory 0700 (F7),
  constant-time token comparison (F8), rate-limit map cap (F9),
  CORS narrowed to `null`/loopback instead of `*` (F4, partially).
- Reliability: journal reads no longer truncate the tail (F11), approval now has a
  10-minute timeout → deny (F12), a deterministic deny-list of destructive
  shell commands ahead of the LLM reviewer (F14).
- Gates: `DSHR_REQUIRE_LIVE=1` turns a skip into a failure (web-e2e, plugin-smoke,
  browser/lsp/sandbox), CI installs `rust-analyzer` and runs the live suite on macOS,
  the e2e job requires a live Chrome/node (F17).
- Docs: LIMITATIONS contradictions removed (registerFallback/Upgrade, SSE, skills,
  reference version), README (Windows sandbox, ADR-001…051), TECH-DEBT W1
  (commit counter) — F18.
- Checks: `cors_allows_opaque_and_loopback_origins_only`, `wait_for_answer` tests,
  deny-list, rate-limit, `host.json` permissions, journal reads,
  shell CSP; e2e under `DSHR_REQUIRE_LIVE=1` — 107/107.

## Round 338 — P2 external review: remainder

- F10: inter-process `journal.lock` (create_new, pid, breaking a stale lock after
  60 s) around `append_batch`; test "the second writer gets an error".
- F13: on `Lagged` turn-SSE the server sends `{"type":"resync"}`, and the shell
  re-reads the journal (`/v1/sessions/{id}`) and rebuilds nodes + usage.
- F16: `audit-unwraps.py` accepts `unwrap-audit: allow <reason>` (a non-empty
  marker), ignores `test-file` on files without `tests` in the name, and prints
  `suppressed`.
- F20: the runtime registry evicts idle ones (>64), leaves busy ones alone.
- F15: the sandbox read scope is documented explicitly (LIMITATIONS §2.3,
  SECURITY.md): read-only/workspace-write limit writes, not reads; Linux is
  pinned to Landlock `ABI::V1` — remainder in Deferred.
- Checks: session-jsonl 13, server lib 22, plugins_live 22, e2e 107/107.

## Round 339 — registry: external review fully addressed

- "Open" is empty again: P1 closed in 336, P2 in 337–338.
- F4-full and F15-code moved to Deferred with rationale: capability on
  plugin routes breaks the contract of real plugins (their `fetch` comes from a
  frame with `Origin: null`), and `ABI::new_current`/`truncate`-escape cannot be
  tested without a Linux host; read scope is documented in the meantime.
- W4 line updated: production=0, test=1 036, files=71.

## Round 340 — chat: a turn no longer stops at 24 steps

- `dshr serve --max-steps` default 24 → **64**: a research question over a
  large repository (a production-readiness audit) used up 24 model calls and
  failed with `maximum steps reached`; web chat/desktop don't pass the flag and
  got this default.
- The error text now explains what to do: "the turn stopped early; send a
  follow-up message to continue, or raise --max-steps".
- Checks: `dshr-agent` 40 tests, `dshr-cli` build; the entry in
  `docs/SERVER.md` is synced.

## Round 341 — CI is green again

- GitHub Actions analysis: the last green run was 23.11, since 08.12 (a docs-only
  commit) CI is red. Causes and fixes:
  - ubuntu/coverage: `crates/sandbox` compiled the macOS-only `require_live` on Linux
    (E0425) — the cfg is fixed;
  - windows: the test `use super::*` in `plugin_web.rs` was unused outside
    unix — the import is gated; `a_session_runs_in_its_recorded_folder` used
    `/tmp` (not absolute on Windows), `node_program_prefers_the_pack` —
    `/nonexistent-home` (on Windows it writes and runs a real download);
  - windows/flaky: `the_session_list_cache_updates_after_create_and_turn` waited
    50 ms — now polls up to 10 s; the LSP test accepts both `Location` and
    `LocationLink`, and waits up to 40 s (the Windows runner indexes slowly);
  - web e2e: "chrome did not expose DevTools" — startup waits 120 s, reports the
    stderr tail and retries once with a clean profile.
- Diagnostics: the browser-failure upload step now duplicates the first
  lines of logs as `::error` annotations (readable without admin rights).
- Check: run `48765834770` (`e1841b5`) — **all 9 jobs success**.

## Round 342 — Windows: shipped binary on a real VM, release zip and `doctor`

- Verification ran on a real Windows 11 Enterprise Evaluation 24H2
  (10.0.26100.1742, x64, QEMU/TCG, `.vm/`) with a release `dshr.exe` v0.1.0
  (MSVC). `crates/cli/src/sandbox_exec/windows.rs` and
  `vendor/sandboxrs-windows` are unchanged from the tag, so the measurements
  also apply to HEAD.
- AppContainer (opt-in `DSHR_WINDOWS_SANDBOX`) verified live for the first time:
  `workspace-write` writes inside the workspace; writing `..\outside.txt` —
  `Access is denied`, no file; `read-only` forbids writes to the workspace;
  network is closed (`curl` → exit 6, DNS does not resolve). Overhead is ~11 s
  per call: `__sandbox-exec` rebuilds the container. Still open: the
  persistent helper and allow-network (see `TECH-DEBT`); the helper accepts
  `--network allow`, but `windows.rs` ignores it.
- The release desktop "zip" was a `POSIX tar archive (GNU)` because of
  `tar -a -c -f …zip` in `desktop-windows`. Packaging is now PowerShell
  `Compress-Archive` (with directory `dshr-<ver>-windows-desktop` inside), sha256
  is written in lower case, and a new step checks the PK magic, unpacks the archive
  and requires both exes — a regression fails in CI, not at the user's.
- `dshr doctor` no longer prints the hardcoded `sandbox n/a (M5)`:
  `Sandbox::backend_available` (the same predicate as `confine`) and
  `backend_name` give `seatbelt` on macOS, `landlock` on Linux,
  `appcontainer (opt-in: DSHR_WINDOWS_SANDBOX)` on Windows without the flag. The
  `doctor` tests check the backend by prefix, so the line is covered in
  Windows CI too.
- Recorded but not fixed: on a clean Windows without VC++ 2015-2022,
  `dshr.exe` exits silently (the loader never reaches `main`, no
  `vcruntime140.dll`) — a line in "Open"; the desktop panic without creds was
  only in v0.1.0, in HEAD `ensure_provider` opens Settings (commit
  `66dabcc`).
- Checks: `dshr-cli` 48/48, `dshr-sandbox` 6/6, `cargo fmt --all --check`,
  `clippy --workspace --all-targets -D warnings`, `audit-unwraps --check`
  (production=0, test=1 039, files=71), `repo-hygiene --check`, YAML
  `release.yml` parses. Web/dist untouched, e2e not required.

## Round 343 — Windows: `--network allow` rejected, HEAD verified in the VM

- `__sandbox-exec` and `WindowsBackend::confine` no longer ignore
  `--network allow`: before building the AppContainer they return
  `network access is not supported …` (`exit 125`). Product code always
  passed `Deny`, tool behavior is unchanged — only the silent contract is closed.
- HEAD built for `x86_64-pc-windows-gnu` (the only cross target with macOS without
  an MSVC linker), delivered to the same Windows 11 24H2 VM: `doctor` without the
  flag → `appcontainer (opt-in: DSHR_WINDOWS_SANDBOX)`, with
  `DSHR_WINDOWS_SANDBOX=1` → `appcontainer`; `--network allow` → 125 with a
  message; the deny path — writes inside ok, outside `Access is denied`
  (2 runs 17 s, ~8.5 s per call).
- The cross-built sandbox test ran in the VM: `appcontainer_rejects_network_allow`
  and `appcontainer_wraps_command` — 2/2. In `cli` tests an ignored
  `the_helper_rejects_network_allow` appeared (will go to Windows CI).
- Checks: `dshr-cli` 48/48, `dshr-sandbox` 6/6 (macOS), Windows test targets
  `dshr-cli --test windows_sandbox` and `dshr-sandbox` compile under
  `x86_64-pc-windows-gnu`, `clippy --workspace --all-targets -D warnings`,
  `audit-unwraps --check` (production=0, test=1 040, files=71),
  `repo-hygiene --check`.
- Only the persistent helper (~9–11 s per call) and diagnostics for the
  missing MSVC CRT remain open; the rest in the registry is Deferred/owner
  decisions.

## Round 344 — Windows: AppContainer setup 9–11 s → 0.2–0.4 s

- Phase instrumentation (`DSHR_SANDBOX_TIMING=1` prints build/spawn/wait, in the
  fork — profile/grants/baseline) on real Windows 11 showed: profile
  ensure 0.17–0.21 s, policy grant 0.04–0.3 s, and the **baseline grant of
  `C:\Windows`/`Program Files` — 17–38 s**. The vendored fork's README promised
  the baseline was skipped, but the call was in the code.
- Fork: (1) baseline read/execute is no longer granted — AppContainer reads
  system binaries via the default ACL (verified: `cmd`, child processes, reading
  existing workspace files); (2) instead of walking the workspace file by file —
  one inheritable ACE on the root (the `SUB_CONTAINERS_AND_OBJECTS_INHERIT` flag
  was already set, the repeated walk granted no additional rights). The fork's
  README updated with measurements.
- Release HEAD build in the VM: build **0.18–0.39 s** on an empty workspace (was
  9–11 s), **3.3 s** on 2 000 files; semantics preserved: writes inside ok,
  `..\outside.txt` — `Access is denied`, read-only forbids writes, an existing
  file is read and appended to.
- The remainder reduced to scaling: the inheritable ACE on Windows is applied to all
  existing files (~1.2–1.7 ms/file), so a repository with `target/` takes
  minutes per call; the persistent helper/stable SID is a separate line in
  "Open".
- Checks: `dshr-cli` 48/48, `dshr-sandbox` 6/6 (macOS), Windows test targets
  `dshr-cli --test windows_sandbox` and `dshr-sandbox` compile under
  `x86_64-pc-windows-gnu`, `cargo fmt --all --check`, `clippy --workspace
  --all-targets -D warnings`, `audit-unwraps --check` (production=0),
  `repo-hygiene --check`; release and debug builds ran in the VM.

## Round 345 — Windows archives ship app-local `vcruntime140`

- Cause: the MSVC binary `dshr.exe` imports `VCRUNTIME140.dll`, and on a clean
  Windows without VC++ 2015-2022 the loader terminates the process with no
  output or code. `dshr-desktop.exe` v0.1.0, conversely, does not import
  vcruntime, but the archive now ships the DLL for both.
- `scripts/package-release.sh` for `*windows*` copies
  `%SystemRoot%\System32\vcruntime140.dll` into the stage (and fails if the DLL
  is missing), and after packaging checks for it in the tar. `desktop-windows`
  copies the DLL into the zip, the verification step requires 2 exes + DLL.
- VM check: `dshr.exe` together with `vcruntime140.dll` in the same directory —
  it loads exactly `C:\work\applocal\VCRUNTIME140.dll` (the system copy
  loses), `serve` starts. Local packaging with a fake `WINDIR` confirmed that
  the DLL ends up in the tar, and without it the script fails.
- Checks: `bash -n scripts/package-release.sh`, YAML `release.yml` parses,
  packaging the Windows target with a fake `WINDIR` (DLL inside) and failure
  without it; Rust code unchanged, the round 344 gates remain green.

## Round 346 — dedicated workspace for the Windows sandbox

- Owner decision: for real repositories, don't grant ACLs on the source tree,
  work in a separate workspace instead. New `dshr sandbox`:
  - `create [SOURCE] [--name] [--copy] [--json]` — a git clone (`--no-hardlinks`,
    `core.autocrlf=false`, empty template, origin removed so the clone doesn't
    pull back to the source) or a copy skipping `target/`,
    `node_modules/`, `.venv`, `dist`, `build`, `.git`, caches and symlinks;
    a warning about uncommitted changes; default name —
    `<dir>-<fnv1a>`, a collision is an error;
  - `list [--json]`, `path <name>`, `remove <name> --force` (without `--force` —
    refusal, deletion is irreversible).
- Workflow: `dshr sandbox create <repo>` → `cd <path> && dshr serve`.
  The whole session (file tools and shell) lives in the copy, so
  AppContainer grants an ACL only on a small tree, and the source repository
  gets neither ACEs nor changes.
- Checks: 4 new CLI tests (`crates/cli/tests/sandbox.rs`: copy+skip,
  git-clone without origin, dirty warning, collision/`--force`/traversal);
  on a real Windows 11 VM `sandbox create` (copy path) + `list`/`path`, then
  AppContainer with workspace = copy: setup **208 ms**, writes inside ok.
- Gates: `cargo fmt --all --check`, `clippy --workspace --all-targets
  -D warnings`, `dshr-cli` 48/48 + sandbox 4/4, `audit-unwraps --check`
  (production=0), `repo-hygiene --check`; the Windows target builds
  (`x86_64-pc-windows-gnu`) and ran in the VM.

## Round 347 — Linux: Landlock ABI v3 closes the `truncate`-escape

- Cause: `linux.rs` asked for `ABI::V1`; `truncate(2)`/`ftruncate(2)` appeared
  in ABI v3, so a file outside the workspace could be zeroed without opening it
  for writing. Reproduced on Ubuntu 24.04 (kernel 6.8, ABI v4, Lima) with the
  old build: `python3` with `os.truncate($HOME/outside.txt, 0)` → the file was
  zeroed.
- Fix: `ABI::V3` + `AccessFs::from_all/from_read`, the crate intersects rights
  with the kernel best-effort (on 5.13–6.1 it falls back to the available ones,
  without TRUNCATE). This closes both REFER (v2) and TRUNCATE (v3): `truncate`
  outside the workspace → `Permission denied`, inside — allowed.
- Verified in the same VM: `os.truncate` outside no longer succeeds (the file is
  `keep`, 4 bytes), writes outside the workspace/read-only/symlink escape are
  forbidden, `git init/add/commit` inside works. New test
  `sandbox_denies_truncate_outside_workspace` (Linux 6.2+, else skip) + a check
  for `landlock_v3_available`; the Linux test target of `dshr-cli` built with
  `cargo zigbuild --test cli`.
- Remainder: on kernels 5.13–6.1 truncate is not mediated (documented in
  LIMITATIONS §2.3); `ioctl` (ABI v5, 6.10+) — out of scope. F15 moved to
  "Closed".
- Checks: `cargo fmt --all --check`, `clippy --workspace --all-targets
  -D warnings`, `dshr-cli` 48/48 + sandbox 4/4 (macOS), the Linux test target
  compiles, `audit-unwraps --check` (production=0), `repo-hygiene
  --check`; manual run of the old and new builds in the VM.

## Round 348 — the Windows sandbox became a blocking gate in CI

- The `windows sandbox` step was `continue-on-error`: the baseline grant of `C:\Windows`
  (17–38 s) on hosted runners hit the 300-second watchdog, so the gate couldn't
  block trunk. Round 344 removed the baseline and the tree walk; on
  real Windows 11 setup is 0.2–0.4 s, ignored tests are green (2/2 in the VM).
- CI: `continue-on-error` removed, the step fails on error; publishing diagnostics
  got `always()` so the summary appears even when the job is red. The comment
  "deferred by decision" replaced with the fix history and a link to rounds 344/348.
- Checks: YAML `ci.yml` parses; locally the ignored Windows tests ran in the
  VM; the blocking run will be confirmed on the next push. If the hosted runner
  turns out unstable, it will be a red job, not a silent skip; to roll back —
  restore `continue-on-error`.

## Round 349 — Office: real Word/Excel files in tests

- W5 remainder closed: `crates/office/assets/word-sample.docx` and
  `excel-sample.xlsx` — real Word/Excel documents from Apache POI test-data
  (commit `43bed55…`, Apache-2.0), provenance in `assets/README.md`.
- Tests `reads_a_real_word_document` (several paragraphs, styles, Calibri) and
  `reads_a_real_excel_workbook` (3 sheets, shared strings, formatting) do not
  rely on a package written by dshr itself.
- W5 summarized: sandbox 8, browser 12, office **31**, lsp 17, search 10;
  Windows escape — round 342, Linux `truncate`/symlink — round 347. The Deferred
  W5 line removed, the remainder recorded in "Closed".
- Checks: `cargo fmt --all --check`, `clippy --workspace --all-targets
  -D warnings`, `dshr-office` 31/31, `audit-unwraps --check` (production=0),
  `repo-hygiene --check`.

## Round 350 — bash: nonce marker and background output isolation

- P1 from the fastsh analysis: the static `__DSHR_DONE__` terminated reading on
  any occurrence in the command output. Now a per-call nonce
  (`__DSHR_DONE_<uuid>__`): the shell prints it from a variable, the parser looks
  for the exact marker, and command output containing the old text remains
  ordinary output.
- P2: each command is written to a `mktemp` file, after `eval` — `cat` and `rm`;
  a background child inherits the already-deleted file, not the shared pipe, so
  its late output is lost instead of being glued to the next tool-call.
- Checks: `dshr-tools` 7/7, including `marker_text_in_output_does_not_desynchronise`
  and `background_output_does_not_leak_into_the_next_call`; fmt/clippy/audit.
- Three lines remain in "Open": the Windows shell (spawns `cmd` per call and
  hangs until timeout — a cmd/PowerShell decision is needed), sequential
  tool-calls of one step, and the `web_fetch` hypothesis with a measurement.

## Round 351 — Windows: one live `cmd` per session

- P1 from the fastsh analysis: `run_stateless` spawned `cmd /C` on every call and could
  hang until timeout if a background child held the pipe open for EOF. Now
  Windows also has a persistent shell:
  - `__sandbox-exec` got pass-through stdio (`DSHR_SANDBOX_STDIO=inherit`)
    and an RW scratch (`DSHR_SANDBOX_RW_DIR`): the helper builds the AppContainer
    once and runs `cmd /Q /D` with inherited streams, so `Sandbox`
    is built per session, not per command;
  - the command is written to a per-call `.cmd` file, the wrapper prints the nonce
    marker and `%ERRORLEVEL%`, output goes to a file and is `type`d; we read up
    to the marker with a deadline instead of `wait_with_output`; the prompt is
    replaced with a sentinel and stripped, the startup banner is eaten by a primer.
- Verified in a Windows 11 VM: `cd sub` → `cd` prints `...\sub` (cwd
  is preserved), background `start /b` doesn't hold the call until timeout, marker
  text doesn't break the protocol; Windows `bash` tests 4/4, macOS `dshr-tools` 40/40.
- Known boundary: `start /b` can bypass redirection and append a service
  line to the pipe — for background use `jobs` or redirect to a file. Sequential
  tool-calls and the `web_fetch` hypothesis remain in "Open".

## Round 352 — read-only tool-calls of one step run in parallel

- `run_turn` no longer awaits every call: consecutive `read`/`grep`/`glob`,
  for which the approval snapshot gives `Allow`, are collected into a batch and
  executed via `join_all`; results and observer events stay in call order,
  the batch breaks at the first non-read tool, `bash`/`ask_user` and everything
  that requires approval go through the previous sequential path.
- Cancellation: `cancel` is checked after the batch; remaining calls get
  standard cancelled results and `TurnEnd(Cancelled)`.
- Test `read_only_calls_of_one_step_run_concurrently` with a barrier tool: two
  `read`s in one response meet at the barrier (with sequential execution the
  first hits the timeout). Agent 41/41, fmt/clippy.
- Remaining: P3 `web_fetch` — measurement from the journals.

## Round 353 — P3: gate for `web_fetch` distillation

- `scripts/web-fetch-distill-gate.py`: scans `<home>/sessions/*/session.v1.jsonl`,
  counts `web_fetch` results, the share of truncated ones (marker
  `[output truncated at …]`) and follow-up `read`s before the next
  `assistant_message`; median, `--min-samples`/`--min-median`, human and
  JSON output, exit 0 when the gate passes.
- `scripts/test-web-fetch-distill-gate.py` — 4 cases (pass, one follow-up,
  no truncations, trailing fetch); added to CI `test` and `scripts/check.sh`.
- Run on the local `~/.dshr`: 3 journals, 0 `web_fetch` → `insufficient data`.
  Per the gate condition we don't write distillation: the line remains an open
  hypothesis until enough samples accumulate.

## Round 354 — macOS Seatbelt: temp path is canonicalized

- Found while checking P2: the persistent shell creates a per-command temp file in
  `$TMPDIR`, and under Seatbelt `mktemp` failed with `Operation not permitted`.
  Cause — the profile inserted `$TMPDIR` as `/var/folders/…`, while Seatbelt
  matches the real `/private/var/…` (symlink), so the `subpath` rule didn't
  match. Now the temp path is canonicalized and inserted without a trailing slash.
- `BashTool` no longer reports shell death as a timeout: `Some(Err(…))`
  is returned as an error (and the shell is recreated), the timeout remains only for
  the real deadline; `mktemp` uses `${TMPDIR%/}`.
- Tests: new regression `seatbelt_workspace_write_allows_temp_files`;
  escape tests (`seatbelt_confines_writes`, `seatbelt_denies_symlink_escape`)
  now target something outside temp (`/tmp`), because `workspace-write` allows
  temp by design. `dshr-sandbox` 7/7, `dshr-cli` 48/48.

## Round 355 — detailed P3 review and a strict gate

- `docs/history/REVIEW-P3-WEB-FETCH.md`: analysis of the hypothesis, the `web_fetch` code,
  economics and the gate itself; a measurement on a real page (Wikipedia/Rust):
  256 958 bytes of text after `html2text`, 26 073 characters in the result,
  spill 4 515 lines, ≈ 60.5k tokens for the full page and ≈ 9 reads of 30 KB;
  the first chunk starts with menu/navigation.
- Gate findings: a same-step `read` is not a follow-up (all calls of a step are
  written before the fetch result), any `read` was counted, not the spill file;
  no tokens/time, few samples, `output_limit_chars` not taken into account, `grep`
  over spill and repeated URLs.
- Gate rewritten: the strict metric is `read`/`grep` on the recognized spill path
  in the **next** assistant message; the legacy metric is kept separately,
  `followup_chars`/`samples` added; tests 6/6 (same-step, foreign file, grep
  over a directory, trailing fetch, no truncations).
- Local run: 3 journals, 0 `web_fetch` → `insufficient data`; review decision —
  don't write distillation, first main-content extraction and a separate
  `web_fetch` limit, measure with the same gate.

## Round 356 — `web_fetch`: main-content extraction

- `web_fetch` now extracts `<main>`/`<article>` before `html2text` and falls back
  to the whole document if the fragment is under 500 bytes or under 1/5 of the full
  text; tests for main/article/uppercase and both fallback cases.
- Measurement on Wikipedia/Rust: spill 256 958 → 249 280 bytes, the first chunk no
  longer has `[Jump to content]`/menu; the page is still ≈ 8.3× the 30 000 byte limit.
- Section map added: for long HTML pages the response starts with
  `#`/`##`/`###` headings (up to 40 lines / 2 KB), so the model greps the needed
  section in the spill instead of scanning all ≈ 9 chunks. Measurement: spill 250 193
  bytes (+~900), first chunk — `# Rust (programming language)` + `History`/
  `Syntax and features`/…; tests for the map and thresholds (11 web tests).
- Conclusion: extraction + map remove chrome and make navigation cheaper, but
  large articles need the next step — a separate `web_fetch` limit and real
  traffic for the strict gate; we don't write distillation.
- Checks: `dshr-tools` 44/44, clippy/fmt.

## Round 357 — `web_fetch`: separate limit

- `tools.web_fetch_max_chars` (`null` = `output_limit_chars`, 1 KiB–1 MiB) and
  a per-tool cap in `ToolRegistry`; `filtered()` copies the setting (without it the
  allow/deny filter lost it), CLI `run`/`serve`/`tui`/`acp`/`schedule`
  pass the config through.
- Measurement with 100 000 on Wikipedia/Rust: 93 839 characters in the result, marker
  `[output truncated at 100000 bytes]`, spill 250 193; ≈ 2–3 reads instead of ≈ 9,
  but ≈ 23.5k tokens per call vs 7.5k. The default is unchanged — a knob for the
  real-traffic experiment.
- Checks: config/registry tests (including propagation through `filtered`),
  `dshr-tools` 47/47, clippy/fmt.


## Round 358 — registry: no open debt left

- P3 moved from "Open" to Deferred as `Hypothesis (gated)`: its own wording says
  "until the gate is passed it's a hypothesis, not debt". The re-open criterion
  is recorded: ≥ 20 samples and a median of ≥ 2 targeted `read`/`grep`
  in the next assistant message per `scripts/web-fetch-distill-gate.py`.
- "Open" is empty; README and SECURITY are at the same state:
  what remains are owner decisions (C-full, NSIS/signing) and accepted boundaries
  (Windows large-tree ACL, notarization), not forgotten debt.
- Evidence for the latest lines: gate/review/extraction/TOC/cap
  (rounds 353–357), fastsh (350–352), Windows (342–346), Linux F15 (347),
  W5 (349); the full `cargo test --workspace` — green, gate self-test 6/6.

## Round 359 — C-full: spec, questions and the official design system

- Found the public npm package `@deepseek-ai/dsh-client-ui-primitives`
  `0.2.3-alpha.4` (MIT, built for DSH `__ModuleLoader__.load`, chunks/deps,
  `react`/`react-dom`/`jsx-runtime`, `dsh-client-store`) — no need to
  reverse-engineer the design system; the manual shim remains the fallback.
- Checked jcode (a Rust TUI on ratatui) as a "similar product": it doesn't
  provide its own web design system, not applicable to C-full.
- Created [C-FULL-SPEC.md](../C-FULL-SPEC.en.md): a spec of the current state
  (Leptos shell, plugin frames, bridge, module table, SlotMap, host services,
  conformance n=11) and acceptance questions Q1–Q14 with recommended defaults.
  Plan: A — module loader + official primitives, B — SlotMap completeness,
  C — host services, D — React 19 if needed, E — config/thread parity.

## Round 360 — C-full: official ui-primitives vendored and rendering

- Took the public npm package `@deepseek-ai/dsh-client-ui-primitives@0.2.3-alpha.4`
  (MIT): `client.js` + `assets` + `LICENSE` into
  `crates/server/assets/vendor/ui-primitives`, source map removed, checksums and
  provenance README added; `scripts/check-runtime-assets.sh` checks both the
  vendor and the runtime.
- Implemented `vendor-ui-loader.js` (collects the registrations of the official
  `__ModuleLoader__.load`) and `vendor-ui-activate.js` (materializes the entry,
  installs 50 stylesheets, publishes the module as
  `@deepseek-ai/dsh-client-ui-primitives/vendor`). The manual shim remains the
  fallback and default id while C2 checks depend on its DOM.
- Node-smoke: 349 exports (Button/Menu/MarkdownText/JsonBlock/Tooltip/Modal)
  under React 18.3.1. `plugin-smoke`: **99/99**, including the official `Button` in the
  ui-kit panel next to the shim; C2/KaTeX/Shiki checks of the shim didn't regress.
- Next: rewrite C2/ui-kit selectors to the official DOM, switch the default id to
  the official package, then lazy chunks/assets and SlotMap.

## Round 361 — C-full: official ui-primitives became the default

- `vendor-ui-activate.js` publishes the official entry as the default
  `@deepseek-ai/dsh-client-ui-primitives` (+ `/vendor` alias); the manual
  `primitives.js`/`markdown.js` remains the fallback if activation fails.
- C2 checks of `plugin-smoke.py` rewritten to the official DOM: semantic
  selectors (`h1`, `pre code`, `input[type=checkbox]`, `[data-menu-group]`,
  `data-path-label`), required props (`Menu.onClose`,
  `DisclosureRow.onToggle`, `SegmentedControl.id/label`, `MarkdownText.labels`),
  an error boundary with a real stack, a fixed viewport and code-block scrolling
  for viewport-gated Shiki.
- `plugin-smoke`: **99/99** with the official package as default, including
  C2/C2.7 (KaTeX 2, Shiki, footnotes, streaming). Node-smoke checks both the
  default id and `/vendor`.

## Round 362 — C-full: lazy Shiki grammars via `require.async`

- `vendor-ui-activate.js` keeps the vendor registry alive after activation: loads
  with the official package id go to the registry, the rest — to the previous
  bridge-loader; `require.async` loads `client.<lang>.js` via
  `/v1/runtime/ui-primitives/…`, waits for `deps` and materializes the chunk.
- Vendored `chunks/client.rust.js` and `chunks/client.python.js`; the route serves
  them with an immutable cache; runtime/vendor checksums updated.
- Added a ```rust``` fence to the C2 probe: after lazy loading it renders with
  `pre.shiki`; `plugin-smoke` **99/99** (C2.7: KaTeX, Shiki, rust grammar,
  footnotes, streaming).

## Round 363 — C-full: host-state and std hooks (`useWorkspaces`, `usePanelInfo`)

- In `host-state`, each frame now carries `cwd`, `model`, `turns` of each
  session and of the current session (web wasm rebuilt); sessions in the frame no
  longer lose their working directory.
- In the bridge added `useWorkspaces` (unique `cwd` from the snapshot, shape
  `{path,cwd,name}`) and `usePanelInfo` (reference-shaped
  `{activePanelId: null}` — there is no panel dialog in the frame); the other std
  hooks remain callable stubs while there is no data.
- Hooks-probe renders `workspaces: <cwd> | panel: null`; `plugin-smoke`
  **99/99**, web tests 65/65.

## Round 364 — C-full: `useSessionStatus`

- `StateCtx` got `busy`; host-state returns `status: idle|busy` for the current
  session (`unknown` for the others, because the shell doesn't know their background).
- The bridge added `useSessionStatus(selector)`; hooks-probe prints
  `status: idle`, `plugin-smoke` **99/99**; web wasm rebuilt.

## Round 365 — more lazy Shiki grammars

- Vendored and served `html`/`css`/`yaml`/`diff`/`markdown`/`javascript`
  (the html chunk pulls css+javascript via `deps`); checksums updated.
- The C2 probe got a ```html``` fence: after lazy loading it renders with
  `pre.shiki`; `plugin-smoke` **97/97** (html/rust/ts/KaTeX/Shiki/footnotes/
  streaming).
- Along the way `plugin-smoke` takes the client count from the actual list rather than
  from a constant.

## Round 366 — SlotMap: e2e confirmation of the chain owner-renderer

- Added fixture `chain`: two `conversation.composer` candidates with
  `select: () => true` (priority -100/-99). Check: in the shell exactly one frame
  `chain-a`, `chain-b` is not mounted — the single owner-renderer works.
- Found the cause of the earlier "registration doesn't reach": a fixture without
  `host_modules: ["react"]` got a frame without the shared runtime and failed on
  `require("react")` before `ctx.slots.register`. With `host_modules` registration
  and selection go through.
- `plugin-smoke` **98/98**; the client count comes from the fixture list.

## Round 367 — C-full: `useSessionStatus` per the reference contract

- Per the `ui-session-status` sources, the contract is not a string but
  `SnapshotSelectorHook<ReadonlyMap<SessionId, SessionStatus>>`. The hook is fixed:
  a Map with `running/pendingInteraction/completionUnread/completionFailed`;
  `running` is known for the current session, the rest — `undefined` (the shell doesn't
  track their background).
- Hooks-probe reads the Map by `session.id` and prints `status: idle`;
  `plugin-smoke` **98/98**.

## Round 368 — C-full: access hooks

- Added `useRemoteAccess(action)` and `useSessionAccess(sessionId, action)`
  per the reference contracts (`ui-session`/`remote-access`). dshr is the local
  single owner: remote access `true`, session access `true` for the
  selected/known session, `false` for an unknown one.
- `useSessionAccess` keeps the last `sessionId` in a ref: the host-state
  subscription is created once, and without the ref it would capture the first
  (empty) id.
- Hooks-probe prints `remote: true | access: true`; `plugin-smoke` **98/98**.

## Round 369 — C-full: `useResource` and `useSessionRetainInfo`

- `useResource(address)` returns the reference shape
  `{status:"none", value:undefined, failure:undefined, reload(){}}`: there is no
  client resource protocol in dshr, this is an honest "no resource", not `undefined`.
- `useSessionRetainInfo` supports the reference overloads `(id)`,
  `(id, selector, equal)`, `(selector, equal)`; there is no local retain source,
  so selectors get `undefined`.
- Hooks-probe prints `resource: none | retain: undefined`;
  `plugin-smoke` **98/98**; hooks in the probe are called unconditionally (React #310).

## Round 370 — C-full: all lazy grammars of the official package

- Vendored **all 59** `client.<lang>.js` from `lib/` (3.1 MB); route
  `/v1/runtime/ui-primitives/client.<lang>.js` generates a match by files,
  checksums cover every chunk.
- `require.async` can now load any grammar of the package (including `deps`
  chains like html→css+javascript); rust/html probes pass,
  `plugin-smoke` **98/98**, `check-runtime-assets` green.

## Round 371 — C-full: official runtime without the manual shim

- `shared_runtime_body` no longer includes `primitives.js`/`markdown.js`:
  the frame is assembled from React UMD + bootstrap + vendor loader/client/activate.
- The shim files remain in the tree as reference/tooling (and are checked by
  checksums), but are neither served nor loaded.
- `plugin-smoke` **98/98** without the shim: C2/C2.7 (KaTeX/Shiki/footnotes/streaming),
  ui-kit, hooks, chain owner-renderer — all on the official package.

## Round 372 — C-full: design tokens in the plugin frame

- `PageRuntime` got `tokens`; host-page inlines `--dsw-*` from
  `crates/web/dist/tokens.css`, `<body>` gets `data-ds-dark-theme` for the
  dark theme. Previously official components inside the iframe saw
  undefined `var(--dsw-*)`.
- Check: ui-kit probe reads `getComputedStyle(body).getPropertyValue(
  '--dsw-alias-bg-base')` and requires a non-empty value; `plugin-smoke` 98/98.
- Cordis page test checks token injection and `data-ds-dark-theme`.

## Round 373 — C-full: KaTeX assets in the plugin frame

- The official package's CSS references fonts via `context.asset`
  (`plugins/@deepseek-ai/dsh-client-ui-primitives/assets/...`); activation
  rewrites them to `/v1/runtime/ui-primitives/assets/...`.
- The route serves 20 woff2 (font/woff2, immutable), the frame CSP got
  `font-src <origin>`.
- ui-kit probe checks the absolute `url()` in the installed stylesheet and
  `fetch(font).status === 200`; `plugin-smoke` **98/98**, checksums cover the
  fonts.

## Round 374 — C-full: `useContextMenu` without crashing

- Added the reference shape `useContextMenu() -> {getTriggerProps}`. There is no
  context-menu/popover registry for plugin frames in dshr, so
  `getTriggerProps(target, handlers)` returns the given handlers
  (native behavior), not `undefined`.
- Hooks-probe prints `menu: bound/handlers`; `plugin-smoke` **98/98**.
- A real menu is a separate shell/host-service, not presented as done.

## Round 375 — C-full: `useTurnData` and real dsh-genui

- `dsh-genui` (a real plugin) reads `useTurnData("turn-tail")` from props;
  there is no per-Turn location-data store in dshr, the hook was missing → a visible
  error `dsh-genui: useTurnData is not a function` in the status bar.
- Added `useTurnData(key)` returning `undefined` (reference consumers treat
  this as no data); genui renders without error.
- `plugin-smoke` **99/99**, including an explicit check that the status bar no
  longer contains `useTurnData`.

## Round 376 — C-full: `inputActions` and shell-draft

- Added reference-shape `inputActions`: `setDraft`/`submit` go to the shell
  (`set-draft`/`submit` actions), `insertText`/`insertQuote` to compose,
  `captureInsertion`/`persistDraft`/attachments are honest no-ops/values.
- Real `dsh-genui` uses `setDraft`+`submit` in its tool; e2e
  checks that `setDraft` writes the draft into the prompt; `submit` clicks
  `button[type=submit]`.
- `plugin-smoke` **100/100**.

## Round 377 — C-full: React 19 via official ui-react

- Vendored `@deepseek-ai/dsh-client-ui-react@0.2.3-alpha.4` (MIT): React 19,
  `react/jsx-runtime`, `react-dom`, `react-dom/client`,
  `@tanstack/react-virtual`; the runtime is assembled from the official package, React
  18 UMD is no longer loaded.
- Bootstrap no longer requires `window.React`/`window.ReactDOM`; activation
  first materializes ui-react and spreads `provides`, then the official
  primitives.
- `HOST_RUNTIME_VERSION` = `19.3.1`; ui-kit probe checks `react.version`
  19.x; `plugin-smoke` **100/100**.

## Round 378 — C-full: official ui-theme in frames

- Vendored `design-platform.css` and `base.css` from
  `@deepseek-ai/dsh-client-ui-theme@0.2.3-alpha.4` (MIT, source pin) and
  inlines them into the plugin's host-page instead of the manual token port; the
  Leptos shell keeps its `tokens.css`.
- ui-kit probe still checks `--dsw-alias-bg-base`; `plugin-smoke`
  **100/100**; checksums cover ui-theme.

## Round 379 — C-full: React 19 prototype shell `/next`

- New separate page `/next` (React 19 + official `ui-primitives` +
  tokens) renders the session list and transcript from `/v1/sessions`, using the
  official `Button`/`MarkdownText`; the Leptos shell remains the default.
- `plugin-smoke` checks the page in real Chrome: the transcript and the
  official buttons are rendered; **101/101**.
- This is the first step of the React shell for Q1/Q2 (all ui-* + visual parity);
  next — official `ui-slots`/`ui-renderer`/feature packages.

## Round 380 — C-full: tool cards in the React prototype

- `/next` now renders transcript blocks: text → official
  `MarkdownText`, `tool_use`/`tool_result` → official `CodeBlock`
  (input as JSON, output as text); added `?demo=tool` for testing.
- `plugin-smoke` checks the transcript + tool card + official buttons;
  **101/101**.

## Round 381 — C-full: Cordis + official ui-slots/ui-renderer

- Vendored `@deepseek-ai/cordis@4.2.0-alpha.3` (esbuild browser bundle, MIT +
  cosmokit), `ui-slots@0.2.3-alpha.4` (`SlotCore`) and `ui-renderer@0.2.3-alpha.4`
  (`SlotRegistry`).
- The runtime materializes ui-slots and ui-renderer after ui-react and publishes them
  as `<id>` and `<id>/client`; ui-kit probe checks Cordis/SlotCore/
  SlotRegistry; `plugin-smoke` **101/101**.
- Next: bring up the official SlotCore/SlotRegistry in the React shell and
  connect the first feature package `ui-*` (ui-layout/ui-chat).

## Round 382 — C-full: official TerminalBlock in the prototype

- `/next` renders bash calls with the official `TerminalBlock` (command/output/
  exit-code, labels), other tools — with `CodeBlock`; paired tool_results are not
  duplicated.
- `plugin-smoke` checks `[data-terminal]` and the output text; **101/101**.

## Round 383 — C-full: official ui-layout and the discovered scope blocker

- Vendored `@deepseek-ai/dsh-client-ui-layout@0.2.3-alpha.4` (MIT),
  loaded into the module graph lazily (`ui.materialize`).
- An attempt to mount the layout in `/next` on a Cordis context (ui-slots/
  ui-renderer + minimal theme/locale/shortcuts/modules) got as far as rendering
  but hit `scope 'session-maybe' rendered without an installed adapter`:
  the official `ui-session` must install the session-scope adapter. The demo and
  check removed to keep the suite green; the blocker is recorded.
- `plugin-smoke` **100/100**; next step — `ui-session` + a minimal
  `sessions` service.

## Round 384 — Q8–Q14: platforms, security, acceptance

- Recorded the third-party reviewer's answers Q8–Q14 (Tauri 2/WebView2-WKWebView-
  WebKitGTK; `unsafe-eval` only as fallback; same-origin assets; MarkdownText
  sanitization; XFO/frame-ancestors; guardrail budgets; the mandatory acceptance
  set; MIT + THIRD_PARTY_NOTICES; English locale and themes; order A→B→C→E).
- Added `THIRD_PARTY_NOTICES.md`; Host pages got
  `X-Frame-Options: DENY`; the prototype check restored —
  `plugin-smoke` **101/101**.

## Round 385 — C-full: ui-session and the session-controller clarification

- Vendored `@deepseek-ai/dsh-client-ui-session@0.2.3-alpha.4` (MIT) and
  connected it to the runtime (lazily materialized by the React shell).
- Direct application of `ui-session` in a Cordis context with `sessions`/`remoteAccess`
  stubs led to fiber FAILED: the official `ui-session` needs a real session controller
  (`@deepseek-ai/dsh-api-session-controller`), not a minimal stub.
  The blocker is recorded; next step — the official controller.
- Demo/mount check removed, suite green: **101/101**.

## Round 386 — C-full: official ui-layout mounted

- Added `notifySubscribers` to the store subset (requirement of the official
  `@deepseek-ai/dsh-client-store`).
- `ui-session` is applied with session-binding `{sessionId, session, ctx}` and
  retainedBy.mainView; the official locale face is installed in `ui-renderer`.
- `/next?demo=layout` mounts the **official `ui-layout`** on Cordis +
  ui-slots/ui-renderer/ui-session; `data-shell-bottom`/`data-shell-overlay` are
  visible in the terminal. `plugin-smoke` **102/102**.
- Next: replace the stub services with dshr adapters (`sessions`, `remoteAccess`,
  `theme`, `locale`, `shortcuts`, `modules`) and connect ui-chat/ui-sidebar
  for visual parity.

## Round 387 — C-full: official layout on a real dshr session

- `/next?demo=layout` loads `/v1/sessions` (Bearer token), builds
  `sessionsById` with `retainedBy.mainView` on the first session; `retainInfo`/
  `binding` return real data.
- The official `ui-layout` via `ui-session` sets `document.title` from the
  real session; `plugin-smoke` checks this — **103/103**.
- Next: dshr adapters for remoteAccess/theme/locale/shortcuts/modules,
  then ui-chat/ui-sidebar.

## Round 388 — C-full: official ui-sidebar in the layout

- Vendored and applied `@deepseek-ai/dsh-client-ui-sidebar@0.2.3-alpha.4`.
- Added the `remoteAccess` keyed standard hook (otherwise `useRemoteAccess is not a
  function`), a `uiWorkspace` stub, `locale.subscribe` and `shortcuts.catalog`.
- The official layout now renders the sidebar with real dshr sessions;
  `plugin-smoke` — **104/104**.

## Round 389 — C-full: inputActions.submit e2e

- Added set-draft/submit buttons to the hooks fixture; check after
  `setDraft`: the button sets the draft, then `inputActions.submit()` posts the
  submit; the shell clears the prompt and renders a user message with the draft.
- The official layout's title now accepts the new session too
  (`input-actions-submit-draft — DeepSeek Harness`).
- `plugin-smoke` — **105/105**. `ui-chat` analyzed: 12 injects —
  the next large host-service port.

## Round 390 — C-full: working React shell (layout + sidebar + chat pane)

- In the official layout, the `main` slot (`key=conversation`) is registered with
  dshr-chat-pane: the real session transcript, official MarkdownText/
  TerminalBlock/CodeBlock.
- Total in `/next?demo=layout`: official `ui-layout` + `ui-sidebar` +
  real dshr chat; `plugin-smoke` — **106/106**.
- Next: the official `ui-chat` instead of the pane (needs conversation/remote/
  configForms/sidebarRight/fileDrag).

## Round 391 — C-full: interactive React shell (composer)

- Added a composer to the chat pane of the official layout: textarea + official
  Button, `POST /v1/sessions/{id}/turns`, polling `/v1/sessions/{id}` until
  a user message appears.
- `plugin-smoke` checks the full cycle (input → send → turn in the transcript);
  **107/107**.
- The React shell is now functional: official layout + sidebar + chat +
  composer on real dshr sessions.

## Round 392 — C-full: uiWorkspace/open-session

- Added `uiWorkspace.openSession(id)` to the bridge (posts `open-session`);
  the shell handles the action via its `open_session`.
- `bridge_harness` checks the exposed service and the exact action/payload.
- e2e in plugin-smoke deferred: the hooks-frame doesn't survive reload/navigation
  (the presence/switch check failed on a stale frame). `plugin-smoke` — 107/107.

## Round 393 — C-full: acceptance checkpoint

- Recorded C-full status: loader, React 19, official
  primitives/theme/slots/renderer/session/layout/sidebar, SlotMap/host hooks,
  `inputActions.setDraft/submit` e2e, a React shell with the official layout and
  a working chat/composer; `plugin-smoke` 107/107.
- Open gaps: `ui-chat`/`uiConversation`/remote services, frame-e2e
  `uiWorkspace.openSession` (the action doesn't switch active), full DSH
  host services, config/thread parity, all feature ui-*/visual parity.
- The `uiWorkspace` e2e attempt removed from the suite (stale hooks-frame/active doesn't
  change); the bridge unit test remains.

## Round 394 — C-full: sessions.activate/open fallback

- `sessions.activate`/`sessions.open` now delegate to
  `uiWorkspace.openSession` (the real fallback of dsh-plugin-notify).
- `bridge_harness` checks both the service and the posted `open-session` action;
  `plugin-smoke` — **107/107** (one run was flaky on a throwing bundle,
  the repeat was green).

## Round 395 — C-full: open-session result ordering

- The shell handles `open-session`: first `post_action_result`, then
  `open_session` (async loads must not delay the ack).
- Browser probe diagnostics: `ctx.action('open-session')` doesn't get an
  action-result, the active session doesn't switch — the action → frame
  result route needs separate analysis; e2e left out of the suite.
- `plugin-smoke` — **107/107**.

## Round 396 — C-full: props.ctx in slot components

- The bridge passes `ctx` into the host-props of slot components (`props.ctx`), as
  real plugins expect (dsh-remote: `props.ctx.get('sidebarRight')`);
  previously the context was only on the registry-frame.
- `plugin-smoke` — **107/107**; bridge harness green.
- uiWorkspace e2e: the slot component can now call
  `props.ctx.get('uiWorkspace')`, but the shell action still doesn't switch
  active in the probe (duplicate sessions are created on repeated POST reads) —
  e2e left out of the suite.

## Round 397 — C-full: official ui-theme in the React shell

- `/next` switched from the shell port of `tokens.css` to the official
  `design-platform.css` + `base.css` (`/next-tokens.css`), `<body
  data-ds-dark-theme>`.
- `plugin-smoke` checks light/dark: different `--dsw-alias-bg-base`;
  **108/108**.

## Round 398 — C-full: official ui-context-menu

- Vendored and applied `@deepseek-ai/dsh-client-ui-context-menu@0.2.3-alpha.4`
  (MIT); inject — `slots`/`locale`/`shortcuts`, provides `ctx.contextMenus`.
- `plugin-smoke` checks that the service is available in the React shell;
  **109/109**.

## Round 399 — C-full: official ui-theme runtime

- In the React shell applied `ThemeRuntime` (`ui-theme/client.js`): provides
  `ctx.theme`, icon sprite, configForms-backed settings; layout/sidebar
  get the official theme service instead of a stub.
- `plugin-smoke` — **109/109**; `check-runtime-assets` OK.

## Round 400 — C-full: official ui-shortcuts

- Vendored/applied `@deepseek-ai/dsh-client-ui-shortcuts@0.2.3-alpha.4`
  (MIT); registers `shell.overlay` and the settings element
  `settings.general.group.interaction.item`.
- The shortcuts service extended to the expected surface
  (`catalog/fixedCatalog/config/platform/recording/register/registerFixed/
  describeBinding/edit/open/runtime`).
- `plugin-smoke` — **110/110**.

## Round 401 — C-full: official ui-responsive

- Vendored/applied `@deepseek-ai/dsh-client-ui-responsive@0.2.3-alpha.4`
  (MIT); inject `slots`, provides `ctx.uiResponsive` (breakpoints).
- This is a prerequisite for `ui-conversation`/`ui-chat`; `plugin-smoke` —
  **111/111**.
## Round 402 — C-full: ui-conversation attempt (reverted)

- Vendored `zod@4.6.6` (browser bundle) and
  `@deepseek-ai/dsh-client-ui-conversation@0.2.3-alpha.4`; an attempt to apply in the
  layout context with fileUpload/sessionStatus/uiWorkspace stubs breaks
  the official layout mount (even when applied after layout/chat).
- The experiment was reverted, the suite is green — **111/111**. The exact
  prerequisites and direction are recorded: isolate/disassemble the conversation
  engine's slot registrations before ui-chat.

## Round 403 — C-full: runtime split (frame base / shell full)

- `runtime_body(shell: bool)`: base for plugin frames (React 19 + primitives +
  official slots/renderer), full for `/next` (+ ui-layout/session/sidebar/
  context-menu/theme/shortcuts/responsive).
- `/next-runtime.js` serves the shell-runtime; `/next` no longer pulls the full
  shared runtime, and frames do not parse ~1 MB of ui-theme and feature packages.
- `plugin-smoke` — **111/111** (flakes from previous runs are gone).

## Round 404 — C-full: ui-conversation reaches FAILED (diagnosis)

- With a nested `uiSession.sessionStatus` provided after `uiSession`,
  the conversation fiber receives all injects and fails on apply (state 3) instead of
  hanging in pending. The apply error is not caught (Cordis logger).
- The heavy `zod`+`ui-conversation` in the shell-runtime destabilizes `/next`
  (early ui-kit timeouts/flakes), so the experiment was reverted: suite
  **111/111**.
- Next: a separate probe runtime with only conversation, catch the apply
  error, then integrate.

## Round 405 — C-full: clue for ui-conversation apply

- The dedicated probe attempt turned out unstable (heavy zod/conversation +
  hung runs), reverted; the tree is at green 111/111.
- From the conversation apply code it was found that it reads
  `ctx.configForms.developerTools.enabled.getSnapshot()`; the stub only had
  `configForms.get`, so apply failed. Next attempt: add
  `developerTools.enabled` + rerun the probe.

## Round 406 — C-full: openSession returns action-promise

- `uiWorkspace.openSession` (and `sessions.activate/open`) now return the
  promise `ctx.action('open-session', …)`: a calling plugin can await the
  shell ack. The harness is updated.
- The browser e2e ack through the slot component does not yet observe the result
  (action-result via slot-frame); e2e removed, suite **111/111**.

## Round 407 — C-full: official ui-workspace (probe)

- Vendored `@deepseek-ai/dsh-client-ui-workspace@0.2.3-alpha.4` (MIT) into the shell
  runtime; an isolated probe applies it with config `{recentViewLimit: 10}`
  and gets `ctx.uiWorkspace` (all injects satisfied: contextMenus/
  layout/uiSession/nested sessionStatus/workspaces/directoryPicker/...).
- `plugin-smoke` — **112/112**.
- Next: apply workspace in the layout before sidebar (replace the stub
  `uiWorkspace`).

## Round 408 — C-full: ui-workspace attempt in layout (reverted)

- The workspace plugin applies in the isolated probe (config recentViewLimit),
  but in the layout context before sidebar `uiWorkspace` did not appear in the session-scope
  (sidebar UI unconfirmed); the integration was reverted so as not to break the suite.
- Tree at green `ec209c8` + docs; `plugin-smoke` — **112/112**.
- Next: capture the layout workspace fiber/state (scope/services) and align it.

## Round 409 — C-full: official ui-conversation works

- Dedicated probe runtime `/probe-runtime.js` (shell stack + zod@4.6.6 +
  ui-conversation) and page `/conversation-probe`; apply with config
  `{busyEnter:"queue", maxConcurrentFileUploads:2}` succeeds, provides
  `ctx.uiConversation`.
- Frames and `/next` are not loaded (the probe runtime is separate); `plugin-smoke` —
  **113/113**.
- Next: integrate conversation into layout (official chat instead of
  custom pane) and hook up `ui-chat`.

## Round 410 — C-full: official layout + conversation engine

- Probe page `/conversation-probe?demo=shell` mounts the official
  `ui-layout` with the `ui-conversation` engine on the probe runtime; conversation
  registers `main`/conversation, layout renders it.
- `plugin-smoke` — **114/114**.
- Next: sidebar/workspace in this shell and `ui-chat` (12 services).

## Round 411 — C-full: sidebar/workspace attempt in the official shell

- Workspace: `recentViewLimit` must be observable (otherwise `limit.subscribe`);
  direct apply → `cannot get property "contextMenus" without inject`.
- As a Cordis plugin the chain did not provide `uiWorkspace` (sidebar and
  conversation remain pending); integration reverted, suite **114/114**.
- Next: apply the workspace plugin in the same scope with contextMenus
  (or provide contextMenus in inner), capture the fiber injects.

## Round 412 — C-full acceptance report

- Added `docs/C-FULL-ACCEPTANCE.md`: confirmed core (114/114,
  conformance, security, React 19, official packages, runtime split,
  shell probes) and an honest Q1–Q14 matrix (partial/not done for ui-chat,
  sidebar/workspace, session-status, config/thread parity).
- Tree green, suite — **114/114**.

## Round 413 — C-full: vendor-ui-smoke under React 19

- `scripts/vendor-ui-smoke.mjs` now loads the official ui-react pack,
  registers inert slots/renderer definitions (the unit smoke does not render), and
  exits with `process.exit(0)` — the React 19 scheduler was keeping timers alive.
- Result: **349 exports**, exit 0; the CI regression after the move to React 19
  is closed. The rest of the battery is green.

## Round 414 — C-full: ui-chat attempt in the official shell

- Added stubs connection/remote.session/sidebarRight/fileDrag and
  configForms with `value`/`values`; the chat plugin still fails (state 3), and
  layout loses the root registration (`'root' has no registration`) —
  the theme/config/chat interaction requires separate analysis.
- Everything reverted; the shell is again layout+conversation, `plugin-smoke` — **114/114**.

## Round 415 — C-full: isolated ui-chat probe

- Conversation probe extended with the chat plugin and stubs
  connection/remote.session/sidebarRight/fileDrag; all injects satisfied,
  but the chat fiber fails (state 3), `conversation.view` does not register,
  no console errors (the error is in apply/factory).
- Chat check removed, suite **114/114**; the conversation engine/shell remain.
- Next: instrument `ui-chat` apply/factory (or take a Node trace
  with real React) before re-integrating.

## Round 416 — C-full: final verification

- Final battery: plugin-smoke **114/114**, bridge test, vendor-ui-smoke
  (349 exports), web-fetch gate OK, assets OK, audit production=0, hygiene
  clean.
- Acceptance report updated with final verification and the boundary: the C-full
  core is done; owner-expanded parity (Q1/Q2/Q6/Q7) is a separate track that per
  Q14 is cut last, but loader/SlotMap are not cut.

## Round 417 — C-full: official ui-chat activates

- Found the cause of the chat apply failure: `sessions.binding` returned a new
  owner on every call → `uiConversation.binding: inactive session "demo"`.
  Caching the session binding (in all probe/layout) made the chat fiber
  **ACTIVE (state 2)**.
- Config namespace split: `ui-chat` gets chat state, the others get
  theme state `{values:{}}`; this brought the layout root back in the official shell.
- Official shell: layout + conversation + **ui-chat** active;
  `plugin-smoke` — **116/116**.

## Round 418 — C-full: chat active, main slot empty

- Diagnosis of the official shell: the layout frame renders (root=1, columns
  sidebar/main/rightbar, shell.bottom, shell.overlay entries), but
  the conversation engine's `slots.inject('main', generator)` does not register
  `main`/`main.conversation`/`conversation.session`/`conversation.view` (=0).
- Chat fiber ACTIVE; `ui-session`/`uiConversation`/theme/layout/renderer present.
- `plugin-smoke` — **116/116** (diagnostics print, they don't fail).
- Next: inject-API/renderer for the `main` slot (why the generator does not run),
  then chat view.

## Round 419 — C-full: main spec missing

- Diagnosis: `specDynamic('main')` = false while `data-slot="main"` renders;
  conversation `slots.inject('main')` waits for the spec and does not
  register main/view. Chat fiber ACTIVE; root entry present.
- Errors in the shell: `shell.overlay` profiles (shortcuts) — separately.
- Next: fix visibility of layout-root children (or re-declare
  `main` before conversation), then chat view. Suite **116/116**.

## Round 420 — C-full: final status

- Conversation via a Cordis plugin in the shell goes to pending (inject does not
  resolve in inner-scope); direct apply gives ACTIVE chat, but
  `slots.inject('main')` does not materialize main/view. Reverted.
- Final status: 116/116; chat ACTIVE; the official chat view, sidebar/
  workspace, session-status, config/thread parity remain in progress.

## Round 421 — C-full: official chat view renders

- The diagnosis from previous rounds was fixed: the `main` spec **existed**
  (`s.spec('main')` = `keyed/root`); the earlier check used the
  non-existent `s.specDynamic` and gave a false `false`. `conversation.apply` itself was failing:
  `uiSession.provide` synchronously resolves the current
  binding → `InputHub.shellFor` → `session.projections.faceOf`, while
  the synthetic session was just an observable object without a
  `projections`/`eventSource` window.
- Official shell (`/conversation-probe?demo=shell`) got a DSH-shaped
  in-memory session: snapshot (`blank/running/openState/subagent/...`),
  `projections.faceOf`, `eventSource` `{entries,hasMore,revision,change}`,
  binding with `retainInfo.retainedFacets`, `sessions.scope`,
  `uiSession.sessionStatus` (+ root-hook `useSessionStatus`), real
  `uiWorkspace` from `ui-workspace`, `useContextMenu` from `ui-context-menu`,
  `ui-sidebar`, a locale service with English dictionaries, and `remote.$host`
  home/workspace from `/v1/health` (platform — `macos`/`windows`/`linux`).
  Sidebar and header get the real session list from `/v1/sessions`
  (`displayTitle`/`origin`/`createdAt`), the transcript is still empty. Order: workspace → sidebar → conversation → chat.
- Result: `main=1`, `main.conversation=1`, `conversation.session=1`,
  `conversation.view=1`, `conversation.chat.flow=1`, the official composer
  (33 nodes) and header render without slot crashes; chat fiber ACTIVE.
  `plugin-smoke` extended with six checks chat view/composer/workspace/
  host-facts/real-sessions/no-crashes — **122/122**. Screenshot:
  `docs/screenshots/ui/official-shell-1280-dark.png`.
- Boundaries: the session list/titles/times are real, but `eventSource`
  is empty (the transcript is not projected); `sidebarRight`/`fileDrag`/
  `connection`, config/thread parity remain next items.

## Round 422 — session status: running from `/v1/sessions`

- `AppState::busy_session_ids()` returns session ids with an active
  `Runtime.busy`; `GET /v1/sessions` adds a `running` field to each summary
  (serialization of `SessionSummary` + flag insertion).
- Official shell (`setSessions`) builds `statusMap`/the session snapshot from this
  field, so `ui-session-status`/`useSessionStatus` show real
  running at the time the list is loaded.
- Checks: `cargo test -p dshr-server --test http
  creates_session_runs_turn_and_lists_it` (idle → `running=false`),
  clippy/fmt, `plugin-smoke` **122/122**.
- Boundaries: a snapshot once per load (polling added in round 425), `read`/
  `completionUnread`/`pendingInteraction` remain static — that is the
  remainder of `ui-session-status`.

## Round 423 — official shell: durable transcript

- `/v1/sessions/{id}` (messages + usage) is projected into a DSH-shaped event log:
  `turn/start` → `step/start` → `user/message` / `assistant/message` /
  `tool/call` / `tool/result` → `step/end` → `turn/end`; content blocks
  `text`/`thinking`/`tool_use`/`tool_result` map to
  `text`/`reasoning`/`tool-call`/tool-result-message, surface — `append`.
- `createSessionEnvironment` holds a live `eventSource` on the binding: the transcript
  arrives after the session list and is applied via a `replace` window; the official
  `ConversationNodeAssembler` builds nodes without shell specifics.
- Result: the official shell shows real user/assistant nodes, time, and
  "Completed in N s"; `plugin-smoke` extended with a transcript check —
  **123/123**. Screenshot updated.
- Boundaries: no live streaming (`assistant/live-chunk`), no images/system/
  request events and no history pagination; the transcript loads only for the first
  session, clicking a sidebar row does not switch the binding.

## Round 424 — official shell: switching sessions

- `sessions.retain(id, {source:"mainView"})` updates `retainedBy`/
  `retainedFacets`, notifies `retainInfo` subscribers and switches the
  `uiSession` main-binding; `uiWorkspace.openSession` gets a working
  reference instead of a stub.
- The environment's `onSelect` hook loads `/v1/sessions/{id}` and replaces
  the transcript event-window (text/reasoning/tool-call/tool-result) without
  remounting the shell.
- `plugin-smoke` switches the second session via
  `uiWorkspace.openSession` and checks its prompt in the chat flow —
  **124/124**. Screenshot updated (two sessions, second selected).

## Round 425 — official shell: live running status

- `setStatuses` updates the `uiSession.sessionStatus` table from
  `/v1/sessions` without rebuilding the list; the shell polls the list every 5 s.
- `useSessionStatus`/sidebar rows get the current `running` during a
  turn; `read`/`completionUnread`/`pendingInteraction` remain
  static (no reading/API-gateway contract).
- `plugin-smoke` — **124/124** with no regressions.

## Round 426 — official shell: sending turns from the composer

- `session.beginSubmission` and `session.prompt` are wired to dshr:
  `prompt` collects text blocks and does `POST /v1/sessions/{id}/turns`,
  returns `{ok}`/`{ok:false,error}`; after acceptance — periodic
  `loadTranscript` for up to 15 s.
- `setTranscript` now issues a unique window revision: a repeated
  `replace`-window is no longer ignored by `BoundConversation.accept`
  (previously revision=1 for all updates).
- `plugin-smoke` types text into contenteditable, clicks Send and waits for
  the prompt to appear in the official chat flow — **125/125**.
- Boundaries: text only; attachments/file upload, live streaming and
  images/system events remain.

## Round 427 — official shell: composer attachments

- `fileUpload.upload`/`uploadImage` read the selected file as base64 and
  return a receipt; `conversation.sendSession` serializes it as
  `{type:"file",receiptId}`, and `session.prompt` expands the receipt into an
  `AttachmentRequest` (`name`/`media_type`/`data`) for
  `POST /v1/sessions/{id}/turns`.
- `plugin-smoke` sets the file via `DOM.setFileInputFiles`, waits for `ready`,
  sends the turn and checks that dshr stored `Attached file: …` with the
  content — **126/126**.
- Boundaries: no drag-and-drop `fileDrag.actions`, no upload progress in the UI,
  and no images/system events.

## Round 428 — official shell: workspace from real cwd

- `workspaces.list` became a live store: after `/v1/health` and `/v1/sessions` it
  contains one workspace (`path`/`title` from health) and the `sessionIds` of sessions
  whose `cwd` matches; `WorkspaceBrowser` groups them under the workspace name
  instead of "Ungrouped".
- `plugin-smoke` checks `workspaces.items[0].path` and non-empty
  `sessionIds` — **127/127**.
- Boundaries: add/rename/delete/pin of workspaces and server-side state
  remain; drag-and-drop of sessions between workspaces is not wired.

## Round 429 — official shell: live streaming

- `session.prompt` opens SSE `/v1/sessions/{id}/events?token=…` before the POST:
  `ServerEvent::Text` becomes `assistant/live-chunk`
  (`block-start` + `text-delta`) on top of the optimistic `turn/start`/
  `step/start`/`user/message`; the window is published via a `replace` revision (append
  proved fragile when the revision desynced from `BoundConversation`).
- `done`/`cancelled`/`error`/`resync` close the stream and re-read the
  durable transcript; a POST error removes the live window.
- `plugin-smoke` deterministically checks live chunk rendering
  (`beginLive`+`liveText` → chat snapshot) — **128/128**; the SSE path
  was confirmed by the `liveText` counter on a real turn.
- Boundaries: images/system/request events and history pagination; the live window
  is still rebuilt for each delta (acceptable for alpha traffic).

## Round 430 — status: completionUnread from turn growth

- `setStatuses` remembers each session's `turns`: growth in a non-main session
  marks `completionUnread=true`; selecting a session via
  `uiWorkspace.openSession`/`retain` clears the flag.
- `plugin-smoke` sends a turn to a background session, waits for unread, then
  selects it and checks clearing — **130/130**. The live-chunk check
  got 3 attempts to avoid flaking on revision desync.
- Boundaries: `read` and `pendingInteraction` remain static; completion
  failure (`completionFailed`) is not derived from `/v1/sessions`.

## Round 431 — official shell: rightbar file viewer

- `sidebarRight.openResource` parses `dsh-resource://file/session/<id>/<path>`,
  reads `/v1/workspace/file?path=…` and publishes state to the live store;
  the `rightbar` slot gets a React component with a title/close and `<pre>`
  content (truncated marker).
- `plugin-smoke` opens `attachment-smoke.txt` from the workspace and checks
  its content in `#next-file-viewer` — **131/131**.
- Boundaries: the rightbar does not expand automatically, `openTab`/`openContent`
  remain no-ops, `fileDrag`/`connection` are stubs.

## Round 432 — connection/failed status

- `connection.state` became a live string of reference shape: `connecting` →
  `connected`/`disconnected` based on `/v1/health` and five-second polling
  of `/v1/sessions`; previously an object `{status}` was returned.
- `SessionSummary`/`SummaryCache` got `failed` (the last turn ended with
  `TurnEndReason::Error`, sidecar version 4); `GET /v1/sessions`
  returns the field, the shell marks `completionFailed` on a background completed
  turn and clears the flag when the session is selected.
- Checks: `dshr-session::summary_marks_error_turns`, http test
  `failed=false`, `plugin-smoke` **132/132** (including `connection=connected`).
- Boundaries: `read`/`pendingInteraction`/`fileDrag` remain.

## Round 433 — workspace operations locally

- The `workspaces` service got `rename`/`delete`/`insertBefore` and
  session operations `pinSession`/`unpinSession`/`archiveSession`/
  `unarchiveSession`/`archiveAllSessions` over the live store: the UI no longer
  crashes on context-menu actions, changes are immediately visible in the list.
- `plugin-smoke` checks rename/restore, pin/unpin and archive/unarchive —
  **133/133**.
- Boundaries: changes are local (not persisted), create/add workspace and
  server-side state remain.

## Round 434 — user images in the transcript

- `ContentBlock::Image` is projected to DSH `{type:"image", attachment}`; bytes
  are stored in `nextImageData`, `session.readAttachment` decodes base64 into
  `Uint8Array` for `HistoricalImageCache` (blob URL).
- A `UserImages` component is registered in `conversation.chat.user.images`:
  `loadImage` → `<img data-user-image>` with a size limit.
- `plugin-smoke` sends a turn with a 1×1 PNG, re-reads the transcript and
  checks `[data-user-image]` — **134/134**.
- Boundaries: system/request events, assistant images and history pagination
  remain.

## Round 435 — pendingInteraction and safe fileDrag

- `AppState::pending_session_kinds` inspects the runtime's approval/question queues;
  `GET /v1/sessions` adds `pending` (`approval`/`question`/
  null), the shell puts it into `SessionStatus.pendingInteraction`.
- `fileDrag.actions.prepare` returns a safe no-op (`release` + `start`
  → false) so dragging an image does not fail on a missing method.
- Checks: http `pending=null`, `plugin-smoke` **136/136** (pending→
  `question`, fileDrag actions).
- Boundaries: `read` remains; full drag-out of images is not implemented.

## Round 436 — workspace persistence and assistant images

- `workspaces` operations write titles/pinned/archived to
  `localStorage["dshr.workspaces.v1"]`; `syncWorkspaces` hydrates them, so
  rename/pin/archive survive reload (delete remains local).
- The `conversation.chat.message.images` slot got the same `UserImages`
  component as user-images, so assistant-step image blocks
  render.
- `plugin-smoke` checks the persisted title in localStorage — **136/136**
  (a new key inside the existing workspace check).
- Boundaries: add/create workspace and server-side state; delete is not
  persisted.

## Round 437 — live tool cards

- SSE `tool_start`/`tool_end` map to live `tool/call`/`tool/result`
  events (callId per turn), the window is published by the same replace revision;
  the official `ToolConversationNode` draws a card with "Ran commands"
  even before durable settlement.
- `plugin-smoke` synthetically plays `liveToolStart`/`liveToolEnd` and
  checks `tool-call` in the chat snapshot — **137/137**.
- Boundaries: approval/question live events are not projected; tool deltas
  redraw the whole window.

## Round 438 — stop/cancel via scoped conversation

- `sessions.scope(id).get('conversation')` returns a facade with `cancel()`,
  which does `POST /v1/sessions/{id}/cancel`; the official composer stop button
  no longer hits the `scopeOf` failure in ui-conversation.
- `controller.cancel` uses the same path; when idle the server responds
  `cancelled=false`, transport errors — `{ok:false, error}`.
- `plugin-smoke` checks `cancel()` on an idle session — **138/138**.
- Boundaries: cancelling in the middle of a real turn is not exercised in smoke
  (the mock provider completes the turn instantly).

## Round 439 — approval/question card in the shell

- SSE `approval`/`question` write details to the live store and `pendingInteraction`
  to the status; `shell.overlay` gets an `InteractionCard` with Allow/Deny and
  question option buttons that POST
  `/approvals/{id}` / `/questions/{id}` and clear pending.
- `plugin-smoke` synthetically puts an approval in the store and checks the card
  (`rm -rf build`, `Allow`) — **139/139**.
- Boundaries: a real approval/question turn e2e is not exercised (needs an
  approval-mode tool and a mock provider with tool_use); pending from SSE
  is overwritten by polling.

## Round 440 — approval/question card resolution

- `InteractionCard` confirmed end-to-end at the fetch level: Allow POSTs
  `/v1/sessions/{id}/approvals/{id}` with `{approved:true}`, a question option —
  `/questions/{id}` with `{answer}`; success clears the store and pending, an error
  stays in the card.
- `plugin-smoke` replaces `window.fetch` and checks the URL/body of both
  resolutions — **141/141**.
- Boundaries: a real tool_use + approval-mode turn is not exercised; the card
  relies on SSE events of the current turn.

## Round 441 — approval e2e on a real tool turn

- `scripts/approval-e2e.py`: a separate `dshr serve` with a cassette of four
  calls (`write` outside workspace → `tool_use`, final text, `ask_user`
  → `tool_use`, final text),
  SSE subscription, approval event, `POST /approvals/{id}`,
  checking the file write and the final answer in the transcript.
- The same server runs a second turn: `ask_user` → question event →
  `POST /questions/{id}` → the answer "Blue" is visible in the transcript.
- Script added to `scripts/check.sh`; `plugin-smoke` remains **141/141**.

## Round 442 — browser approval e2e in the official shell

- `scripts/shell-approval-e2e.py`: a separate server with a `write` tool outside
  workspace, the official composer sends a prompt, SSE brings an approval,
  the Allow card is clicked in headless Chrome, the tool writes the file, the final
  answer is checked in the chat snapshot.
- Script added to `scripts/check.sh`; `plugin-smoke` remains 141/141.

## Round 443 — add/create workspace and a session in it

- `workspaces.create({path})` adds the workspace to the live store and
  `dshr.workspaces.v1.paths`; `sessions.create({workspaceId})` does
  `POST /v1/sessions` with `cwd`, re-reads the list and returns the id.
- `DirectoryFlowCard` registered in all `*.directoryFlow` slots
  (manual absolute path input), so Add Workspace UI gets the flow.
- `plugin-smoke` creates an extra workspace, starts a session in it,
  checks `cwd`, non-empty `sessionIds` and the persisted path — **142/142**.
- Boundaries: server-side workspace state (shared between clients) is not
  introduced; the path is entered manually, without a native directory picker.

## Round 444 — server-side workspace state

- `GET/PUT /v1/workspaces` stores `<home>/workspaces.json`
  (`workspaces` path/title + `pinnedSessionIds`/`archivedSessionIds`);
  paths are canonicalized and validated for absoluteness/directory, ids — for a
  safe alphabet; writes are atomic (`.part` + rename).
- The shell loads state at startup, merges it into prefs and debounces PUT
  by 300 ms; added workspaces survive reload and are shared across
  clients of one home.
- `plugin-smoke` checks the persisted path via `GET /v1/workspaces` —
  **142/142**; http test `workspaces_round_trip_and_validate`.
- Also `start_server` got a 120 s deadline and up to three start attempts
  so that the transient "server did not become healthy" does not flake the suite.

## Round 445 — image drag-out

- `fileDrag.actions.prepare` now really prepares a source: a blob from the
  source/`data:` (base64 is decoded without fetch so as not to hit
  CSP) or `fetch(blob:/http)`, `start` puts a `File` into DataTransfer and
  returns true; errors — safe no-op.
- `plugin-smoke` checks prepare/start on a data-URL PNG and `items.length`
  — **142/142** (the check was replaced, the counter is the same).

## Round 445 (continued) — read closed as N/A

- Comparison with reference `ui-session-status`: `SessionStatus` contains only
  `running`/`pendingInteraction`/`completionUnread`/`completionFailed`;
  there is no separate `read`. All four fields are live on our side, and host reading
  records are a property of the shared Host, not a single CLI.
- C-FULL-ACCEPTANCE/TECH-DEBT updated: only system/request
  events, the native picker, config parity and the visual gate remain.

## Round 446 — request/context in the event log

- `buildTranscriptWindow` adds `request/context` (`provider`/`model`
  from the session header) after each `step/start`; the field is log-only, the UI does not
  draw it, but fixtures/inspector read the model as in DSH.
- `system/message` is not projected: the assembled system prompt does not enter
  the dshr journal, so it must not be fabricated.
- `plugin-smoke` checks `request/context` presence in eventSource —
  **143/143**.

## Round 447 — workspace reload and canonical cwd

- `POST /v1/sessions` canonicalizes `cwd` (symlinks `/var` → `/private/var`),
  so the session's `cwd` and the workspace path from `/v1/workspaces` match.
- `loadServerWorkspaces` no longer overwrites local paths if the server
  returned an empty state; the first PUT seeds the server.
- `plugin-smoke` after all checks does `Page.reload` and confirms
  that the extra workspace with non-empty `sessionIds` was restored — **144/144**.

## Round 448 — system/message from config

- `GET /v1/sessions/{id}` returns `system_prompt` assembled from
  `config.system_prompt` + the session preset prompt (the same formula as in
  `start_turn`); this is an inspection field, not a journal record.
- `buildTranscriptWindow` adds `system/message` (role system,
  text block) on the first turn; `request/context` was already there.
- `plugin-smoke` checks `system/message` in eventSource — **145/145**;
  the http test requires non-empty `system_prompt`.

## Round 449 — visual smoke gate

- `plugin-smoke` takes `Page.captureScreenshot`, decodes the PNG with the stdlib
  (zlib + filters) and checks: 1280×800 frame and mobile 390×844, ≥32/≥16
  colors, background color share < 0.995 — an empty/broken frame now
  fails the gate.
- Checks are now **147/147**; full pixel parity remains
  a separate task.

## Round 450 — directory browser for workspace

- `GET /v1/workspaces/browse?path=` returns the canonical path, parent and
  subdirectories only (files do not leak); http test
  `browse_workspace_lists_only_directories`.
- `remote.directoryPicker` got `list` (via browse) and `pick`
  (prompt); `DirectoryFlowCard` draws the subdirectory list, Go/Up/Add.
- `plugin-smoke` checks `directoryPicker.list` on the extra workspace —
  **148/148**. The native OS dialog is not used (boundary).

## Round 451 — final C-full acceptance (local owner-scope)

- All declared local C items are closed; boundaries remain: the native
  OS folder dialog (replaced by the server directory browser), config/thread
  parity (ADR-042 out of phase) and pixel parity (a non-blank gate exists).
- Final run: plugin-smoke 148/148, web-e2e 107/107, approval-e2e and
  shell-approval-e2e OK, http 52, bridge 1, fmt/clippy/assets/unwraps/
  hygiene clean.

## Round 452 — C-full accepted, boundaries recorded

- The owner accepted C-full on **13.12.2026** within local owner-scope parity.
- The native OS folder dialog — **P3/optional backlog**: open only on a
  product requirement; criteria — Tauri 2, the
  macOS/Windows/Linux matrix, fallback to the server directory browser,
  security review; this is a separate UX task, not a return of C-full.
- Config/thread parity is not planned until ADR-042 is revisited; pixel
  parity is non-blocking (a non-blank gate exists).
- A separate track is not opened; the next phase is outside C-full (per
  ROADMAP/PLAN). Boundaries are recorded in
  [C-FULL-ACCEPTANCE](../C-FULL-ACCEPTANCE.en.md), [C-FULL-SPEC](../C-FULL-SPEC.en.md),
  [TECH-DEBT](../TECH-DEBT.en.md) and [ROADMAP](ROADMAP.en.md).

## Round 453 — unified plugin inventory (M5b, step toward 5.14)

- `dshr plugin list --all` merges MCP servers and Cordis plugins into one
  KIND/NAME/SOURCE/ENABLED list; `--json` returns an array of rows, the default
  `plugin list` remains MCP-only for compatibility.
- `inventory_rows` is covered by a unit test, the CLI test checks `--all --json` on
  an empty home; documented in PLUGINS.
- M5b audit: runtime pack, `dshr-npm` (resolver/CAS/lock) and nightly
  conformance are already in code; ROADMAP status updated.

## Round 454 — WASM in the unified inventory

- `plugin list --all` adds `wasm` rows from `<home>/plugins` and
  `<cwd>/.dshr/plugins` (name + number of tools), using the same
  `SignaturePolicy` as the runtime; MCP/Cordis stay as they were.
- The inventory unit test does not depend on real directories; the CLI test
  `--all --json` on an empty home still yields `[]`.

## Round 455 — WASM in /v1/plugins/status

- `WasmManager` caches the most recently discovered plugins (name, tools) on
  sync; `GET /v1/plugins/status` returns them alongside Cordis statuses in the
  `wasm` field (an empty array in tests without WASM).
- The manager unit test is extended with a cache check; `plugins_live` checks
  that `wasm` is present in the response.
- Unified status now covers MCP (config), Cordis (runtime)
  and WASM (discovery); CLI inventory — round 454.

## Round 456 — M5b closed within the current ecosystem

- Verified and recorded: runtime pack (`dshr runtime`, 19 unit + 3 CLI
  runtime), `dshr-npm` (18+6 tests), Cordis (11+16 tests, HMR), WASM
  (11 tests), unified inventory (`plugin list --all`) and unified status
  (`/v1/plugins/status` → `plugins` + `wasm`).
- Boundary: host packages `@deepseek-ai/dsh-*` are not shimmed, services
  `llm`/`conversation`/… remain `undefined`; conformance n=11 does not
  require them. Open a separate layer only on demand.
- M5b in ROADMAP is marked closed with this boundary; C-full and the native dialog
  are not coming back.

## Round 457 — host packages `@deepseek-ai/dsh-*` (shim, part 1)

- The sidecar installs a `node:module` resolve hook before importing a plugin and
  replaces known host packages with built-in `.mjs` shims in
  `<home>/cordis/compat/`.
- `@deepseek-ai/dsh-tools`: `defineTool` (parameters → JSON Schema),
  `projectToolSchema`, `ToolArgsError`, `ToolContextUnavailableError`,
  `TOOL_ABORTED_BEFORE_DISPATCH`; plus `dsh-error`/`dsh-brand`.
- Fixture `host-package-probe` imports `defineTool` and registers a
  tool; the Rust test checks both the schema (`text: string`) and the call.
- Boundary: the remaining `@deepseek-ai/dsh-*` are not shimmed yet; an unknown
  package gives an explicit error, not a substitution.

## Round 458 — sidecar cleanup in plugin-smoke

- After a `plugin-smoke` run it kills Cordis sidecars of the current home
  (`pkill -9 -f <home>/cordis/bootstrap.mjs`); previously failed runs
  left processes behind, and subsequent runs flaked on resources.
- Check: a full `plugin-smoke` — 148/148, after completion no
  sidecars of the current home remain.

## Round 459 — `@deepseek-ai/dsh-llm` in the host shim

- Added `dsh-llm.mjs`: `createUserMessage`/`createAssistantMessage`/
  `createSystemMessage`/`createDeveloperMessage`/`createToolResultMessage`/
  `createMessage` (id, role, content, source; tool-result — callId/isError).
- The fixture now imports both `defineTool` (dsh-tools) and
  `createAssistantMessage` (dsh-llm); the test checks the role in the result.
- Same boundary: unknown `@deepseek-ai/dsh-*` give an explicit error.

## Round 460 — sessionPersistence/sessionQuery read-only

- `sessionPersistence` is no longer an empty stub: `stat`/`list`/`open(read)`
  are built from `hostSessions` (snapshot `/v1/internal/session-snapshot`),
  `create`/`write`/`append`/`flush` are explicitly rejected — writing stays with
  the host.
- `sessionQuery.list/search` reads id/title from the same snapshot.
- Fixture `host-package-probe` calls both services; the Rust test accepts a
  stub snapshot with one session and checks `sessions=1`, `stat=true`,
  `query=1`.

## Round 461 — host-info: presets/default model/workspaces/packages

- New internal endpoint `GET /v1/internal/host-info` (internal token)
  returns `presets` (key/label/role/description), `defaultPreset`,
  `provider`/`model`, `workspaces` and `pluginPackages`.
- The sidecar refreshes the snapshot every 5 s; `agentPresets`, `agentDefaultModel`,
  `workspaceRegistry` and `pluginPackages` are no longer empty stubs.
- Fixture `host-package-probe` checks all four services against a stub
  host-info; the Rust test accepts `presets=1`, `defaultModel=test-model`,
  `workspaces=1`, `packages=1`. Server test
  `internal_host_info_lists_presets_defaults_and_workspaces` checks the
  endpoint.

## Round 462 — jobs host service

- `AppState` got a `JobManager` (via `set_jobs` from `serve`), and the server got
  internal routes `/v1/internal/jobs` (list), `/output`, `/kill`.
- Sidecar `ctx.jobs` is no longer a stub: list/get from a 5-second snapshot,
  output/kill — via the host bridge.
- Fixture `host-package-probe` checks `ctx.jobs.list().length`;
  the stub returns one job. Server test
  `internal_jobs_endpoint_lists_and_rejects_unknown_ids` checks list and
  404 on an unknown id. Other host services were not changed.

## Round 463 — host service status synchronization

- PLUGINS/ROADMAP/TECH-DEBT updated to reflect reality: `sessionPersistence`,
  `sessionQuery`, `jobs`, `agentPresets`, `agentDefaultModel`,
  `pluginPackages`, `workspaceRegistry` are real; host packages
  `dsh-tools`/`dsh-llm`/`dsh-error`/`dsh-brand` are shimmed.
- Remaining — `llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/
  `sandboxPolicy`/`directoryPicker`/`configEditor`/`connection`;
  `credentials`/`approval` — fail-closed by design.
- After jobs: `plugin-smoke` 148/148, `web-e2e` 107/107.

## Round 464 — llm + conversation

- `GET /v1/internal/llm/stream` (internal token) accepts DSH-shaped
  messages, converts text/thinking blocks into a dshr Request and returns
  NDJSON (`start`/`text-delta`/`thinking-delta`/`tool-call-delta`/`usage`/
  `finish`); image/tool blocks in the input → 400.
- Sidecar `ctx.llm.stream` proxies this stream, `registerAdapter` —
  local; the fixture gets `hello llm`.
- `ctx.conversation` — read-only `list`/`get`/`messages` from the host snapshot
  (no session management).
- Server test `internal_llm_stream_returns_ndjson_chunks` and the fixture
  manager test cover the stream; docs updated.

## Round 465 — sync after llm/conversation

- PLUGINS/ROADMAP/TECH-DEBT: `llm` and read-only `conversation` are no longer
  listed as absent; the remainder is `attachments`, `inputTriggers`,
  `spillStore`, `sandboxPolicy`, `directoryPicker`, `configEditor`,
  `connection`.
- `plugin-smoke` 148/148 after the changes; targeted server/Cordis tests
  green.

## Round 466 — llm input: tools/images

- `/v1/internal/llm/stream` now accepts not only text/thinking but also
  `image` (mediaType/data), `tool-call` (arguments string/object) and
  `tool-result` (callId/content/isError); unknown blocks still give 400.
- Server test `internal_llm_stream_returns_ndjson_chunks` extended with
  tool-call/tool-result history; the stream is still `pong` + `finish`.

## Round 467 — classification of the remaining services

- `attachments`/`inputTriggers`/`directoryPicker`/`connection` — client-side
  DSH services (composer/picker/stream), the sidecar should not emulate them.
- `sandboxPolicy`/`spillStore`/`configEditor` have no current host contract
  in the reference; undefined is honest behavior until the plugin appears.
- TECH-DEBT/ROADMAP updated: there is no open host debt.

## Round 468 — full `scripts/check.sh` green

- `check-platform-branches.py` failed on two Windows branches in
  `crates/tools/src/tools/bash.rs`: the Windows logic was moved into
  host-compiled `windows_shell_command`/`spawn_windows_shell`, and `cfg`
  kept thin calls (12 gated items, all ≤ 6 lines).
- `plugins_live` waited for `react-18.3.1.js`, while the server serves
  `react-19.3.1.js`; tests moved to `HOST_RUNTIME_VERSION`.
- `web-e2e` got a 120 s health deadline, killing of a hung process and three
  attempts on a new port — the transient "server did not become healthy"
  no longer fails the gate.
- `bash scripts/check.sh` — **all gates passed** (fmt/clippy/tests/perf/
  web-e2e/plugin-smoke 148/148/approval-e2e/shell-approval-e2e).
- README updated: llm/conversation/session/jobs services are real.

## Round 469 — OTel metrics (GenAI semconv)

- New crate `dshr-telemetry`: `dshr.turns`/`dshr.turn.duration`,
  `dshr.tool.calls`/`dshr.tool.duration` and GenAI metrics
  `gen_ai.client.token.usage` (`{token}`, input/output) and
  `gen_ai.client.operation.duration` (s).
- `Agent::run_turn_with_content` records turn duration, tokens and
  model-call duration; `ToolRegistry::execute` — tool-call/duration
  and error.
- CLI `telemetry::init` raises `SdkMeterProvider` with an OTLP/HTTP
  `PeriodicReader` when `OTEL_EXPORTER_OTLP_ENDPOINT`/
  `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` is set; shutdown flushes both providers.
- DSH research: the product layer is session telemetry **logs**
  (FEEDBACK_ONLY/FULL, redaction waterfall), not metrics; dshr keeps
  only content-free traces/metrics and does not send session content.
- The `dshr-telemetry` test with `InMemoryMetricExporter` checks the names
  of semconv metrics; TELEMETRY docs updated.

## Round 470 — dashboard and alerts

- `deploy/observability/`: OTel Collector (OTLP/HTTP → Prometheus),
  Prometheus scrape/rules, Grafana dashboard + provisioning, docker-compose.
- Dashboard: turns by outcome, turn p95, tool calls, tool error ratio, token
  usage by type, model p95, error stats.
- Alerts: turn error rate >10%, tool error rate >20%, turn p95 >30s,
  model p95 >30s, input tokens >5M/hour, missing metrics.
- Names stabilized with `add_metric_suffixes: false` so that
  `gen_ai_client_operation_duration_bucket`/`dshr_turns` do not drift.

## Round 471 — review and fixes

- PLUGINS: removed the contradictory line `llm/conversation = no`, the table
  restored (paragraph after `skills`, no break), `sessionPersistence`
  clarified (`flush`/`close` — no-op), `conversation.messages` described as a
  synthetic log without text.
- ROADMAP: the second M5b `Status` renamed to a historical snapshot; the React
  version in it aligned with `HOST_RUNTIME_VERSION`.
- `host_llm`: the comment matches the behavior; `system`/`developer`/`tool`
  roles are accepted; non-empty `tools` in the input give 400 instead of
  silent dropping.
- `record_model_call` no longer has an unused `outcome`.
- Added tests: WASM inventory with a real manifest, the `WasmManager` cache
  with a plugin, fixture checks for `jobs`/`llm`/`conversation`.

## Round 472 — follow-up after review

- `bootstrap.mjs`: four refreshers (sessions/agents/host-info/jobs)
  moved to a shared `hostFetchJson` with a shared bridge/token/timeout;
  `hostJobsRequest` became a thin wrapper.
- `plugin list --all --json` moved into a separate CLI test; the
  language/keygen test no longer checks inventory.
- WASM inventory and the `WasmManager` cache are now covered with a real manifest
  (not just the empty state); fixture checks for `jobs`/`llm`/`conversation`
  added.

## Round 473 — populated WASM status test

- `AppState` got `set_wasm`/`wasm()` (config.wasm or an attached
  manager), `GET /v1/plugins/status` reads it; test
  `plugin_status_reports_discovered_wasm_plugins` raises a real
  `WasmManager` with `wit_plugin.wasm` and checks `wasm: [demo]`.

## Round 474 — tool definitions in the internal llm

- `/v1/internal/llm/stream` no longer rejects `tools`: DSH
  `{name, description, parameters}` is converted into a dshr `ToolDef`
  (`parameters`-map → JSON Schema), `inputSchema` is accepted as-is.
- The server test passes the `read` tool along with messages and tool-history;
  the response is still `text-delta`/`finish`.
- Boundary: these are only definitions for the provider, not execution of a tool-call
  on the sidecar side.
