[Русский](DEVELOPMENT.md) | English

# Development

## Commands

```sh
cargo build -p dshr-cli
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo deny check
cargo llvm-cov --workspace --summary-only
python3 scripts/check-doc-pairs.py
```

One command runs every gate exactly like CI:

```sh
scripts/check.sh          # everything (fmt, runtime assets, homebrew sync, cargo deny, clippy, tests, doc tests, web UI, evals, perf, browser)
scripts/check.sh quick    # everything except evals, perf budgets and the browser gates
```

Perf budgets are wall-clock: `check.sh` prints the load, waits (up to 180 s) for it
to drop below the CPU count and retries the perf run once — on a loaded host
Spotlight/build/CI neighbors produce a false red, but a real regression fails
both runs. The `event append (fsync on)` budget is platform-specific: 5 ms on Linux,
10 ms on macOS (APFS on a busy volume gives p95 4–8 ms while other budgets have
>10x headroom; the gate still catches a 2x regression — `crates/perf/tests/budgets.rs`).

`cargo deny check` requires a separately installed `cargo-deny` binary
(`cargo install cargo-deny --locked`). `check.sh` runs it if it is present, and
if not — prints how to install it and why the gate is still covered in CI, instead
of failing a clean machine. CI runs the same advisory set via
`cargo-deny-action`.

Never judge a gate by output that went through a pipe. `cargo fmt --all
--check | tail -40` prints the differences, but the process status becomes
`tail`, i.e. 0 — a red gate looks green. The same applies to `nextest`, `clippy` and
any other step: the return code must come from the command itself, not from the last
element of the pipe.

```sh
set -o pipefail                 # bash: конвейер возвращает первый ненулевой статус
cargo nextest run --workspace --no-fail-fast 2>&1 | tee nextest.log
status=${PIPESTATUS[0]}         # или явно, когда нужен именно он
```

Call `check.sh` without a pipe; if the output needs to be saved — `scripts/check.sh
2>&1 | tee /tmp/check.log`, and then look at `${PIPESTATUS[0]}`, not `$?`.
The steps in `.github/workflows/ci.yml` are arranged the same way.

### Platform branches

`#[cfg(windows)]` and `#[cfg(not(unix))]` are compiled only by the matrix leg on
`windows-latest`. A local `cargo clippy` does not see them, so `E0308` in
`crates/npm/src/install.rs` lived for a week: all local runs were green, only Windows
was red.

Rule: the body under a platform `cfg` is a thin wrapper. Logic that needs to be
checked by types is moved into a function compiled on every host, and the `cfg`
is left on a single call. `scripts/check-platform-branches.py` fails the gate
if such a body is longer than 6 lines; it is also the first step in `check.sh` and in
every CI leg, because it does not need a Windows runner.

Bilingual docs (Russian original + English mirror): every first-party `.md` file has a neighbouring `.en.md`; run the parity gate with `python3 scripts/check-doc-pairs.py`. Update both languages in the same change.

Gates that need their own invocation:

```sh
python3 scripts/check-doc-pairs.py                    # RU/EN mirrors, links, heading/code-fence parity
cargo test -p dshr-cli --test evals -- --nocapture   # 10-task eval suite, budgets in target/evals/report.json
cargo test -p dshr-cli --test evals -- --ignored --nocapture  # live DeepSeek Flash quality eval (network, key, report-only)
cargo test -p dshr-perf --release -- --nocapture     # ARCHITECTURE §20 budgets (debug runs print SKIP)
python3 scripts/web-e2e.py                           # chat -> approval -> tool -> journal in headless Chrome; 130 checks (t12/t13 add Market, localization and screenshot matrix checks; round 102 adds the turn ordinal on messages and the mounted composer.actions/message.action owner-props regions; round 148 adds the reasoning-effort selector for the active model)
python3 scripts/plugin-smoke.py                      # client-half bridge: eager registry, regional slot frames, plugin-shipped runtime (`dsh.client.runtime`), shared host runtime (`dsh.client.host_modules`), C-lite React slot components with host hooks/`ctx.get('sessions')` (fixture `hooks`) and the React contract (component types from `React.memo`/`forwardRef`, keyed ids, `ctx.locale.register`/`t()`, `ctx.interval`/`ctx.timeout`), bridge services `ctx.get('slots')`/`ctx.get('locale')`/`ctx.inject` and `__DSHR_LAST_ERROR__`, design-system primitives (fixture `ui-kit`; since round 93 (C2.1) they are ported from the reference sources — `deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src` — with `Button`/`Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`TextShimmer`/`StateDot`/`PathLabel`/`Toast`/`Modal`/`Menu`/`MenuSurface`/`Tooltip` plus all 204 reference `Icon*` exports generated from `icons/artwork.ts` (the `Tooltip` is a full port since round 94 (C2.2): placement engine, `ShortcutKeys` and input modality included; `Menu`/`MenuItemButton` are a reference-core port since round 95 (C2.3): data and component rows, separators/labels, reserve-icon columns, selection check/fill, danger/current, disabled-reason through the reference Tooltip, `ShortcutKeys`, footer group, `children` rows, aria contract, keyboard walk with roving focus, Escape with focus return, Tab semantics, one-level submenu, outside/iframe-blur dismissal and `closeOnPointerLeave` pointer grace; round 96 (C2.4) adds the reference submenu page-layout (side card when it fits, otherwise the single-page layout where child rows replace the parent page behind a non-selecting `data-menu-back` row, with Escape/ArrowLeft returning to the parent row), the focus contract (hover opens without stealing focus, ArrowRight/click focuses the first child row), the 200 ms hover grace between the parent and child cards and `MenuGroup`/`observeStickyMenuGroups` sticky headings; round 97 (C2.5) ports the reference `JsonBlock` (`markdown/JsonBlock.tsx`: collapsible ▾/▸, `label`/`payload`/`defaultOpen`/`truncatedLabel`, 20,000-character cap with a truncated footer, safe `JSON.stringify` fallback) and turns `MarkdownText` into an API-compatible dependency-free GFM subset with the reference prop surface — headings 1–6, paragraphs, ul/ol, fenced code, blockquotes, hr, inline code/bold/italic/strike, links and images restricted to `http(s)`/`mailto` (unsafe protocols and relative destinations dropped), raw HTML rendered as nothing and the `variant="compact"` data attributes (the upstream micromark/mdast, shiki, KaTeX, footnotes and incremental streaming are not bundled); rounds 98–101 close the submenu mechanics (C2.6: the side-card vs single-page decision from the measured child width, fixed positioning with flip/clamp against the parent card, `activeList` keyboard routing, Escape/ArrowLeft returning to the parent row, the 200 ms hover grace between levels, collapse when hovering another row and `data-menu-back`), add store seats (C3.1: `@deepseek-ai/dsh-client-store` — `createSnapshotStore`/`defineStore`/`shallowEqual` — is published in the shared module table, a slot registration may declare `store: handle|factory`, the frame owns one instance per scope key and hands the component `useStore(selector, eq)` plus baked `actions`; the smoke C2 probe asserts the store engine: `defineStore` → `create` → `actions.inc` → snapshot `n === 1`, and since C3.2 (round 220) persistence too — a `persist` store writes through the frame to the shell's page storage, a fresh handle hydrates from it and `clearPersisted()` clears it), proxy the reference fallback seat (C1.5: `webServer.registerFallback`, one seat, dshr proxies only non-reserved unmatched paths; `registerUpgrade` stays explicitly unsupported) and carry ownerProps (`?ownerProps={...}` → `frame.ownerProps` → props after the store/seat share; real shell sites still do not supply data)); `Spinner` and `useAnchoredPosition` remain dshr extensions; the C2 probe renders the whole modelled tree inside a host-React frame with portal Menu/Modal/Toast and asserts structural reference markers — `role=switch` with `aria-label`, `data-tone`, `tablist` tabs, inline `svg` count, `label.dshr-checkbox`, path-label textContent — and checks real plugin contributions in the Plugins dialog), and the eleven real conformance fixtures `@kt11/dsh-deepseek-balance`, `dsh-remote`, `@ruoyang/dsh-plugin-deepseek-balance`, `dsh-genui`, `dsh-session-superagent` (composer dock), `dsh-mnemon` (large multi-region plugin; exercises the reference slots surface `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`), `dsh-plugin-market` (sidebar entry), `dsh-plugin-codegraph-panel` (settings-section panel), `dsh-plugin-notify` (plugins-page rows), `dsh-plugin-debugging` and `dsh-plugin-studio` (primitives-heavy halves that activate cleanly; their settings UI renders since C1.2 — studio shows Settings tabs, debugging a Plugins config card — through seat inject and the in-memory browser `configForms`); C1 host HTTP routes are proxied end-to-end (the real `deepseek-balance` host half answers its own JSON through the plugin frame: 500 `not-configured`, 200 JSON for the usage route with a query string, unknown path → dshr 404; exact and prefix routes; live `routes` table in `GET /v1/plugins/status`; MCP pseudo-tools filtered out; LAN exposure is opt-in via `--allow-lan-plugin-routes`); C1.1 session bridge: the server publishes `<home>/cordis/host.json` (`{url, token}`) and serves `GET /v1/internal/session-snapshot` (recent ≤50 sessions with usage events only, 404 without a token, 401 on a wrong one), the sidecar reads it through `DSHR_HOST_BRIDGE`, rebuilds DSH-shaped `sessions`/`sessionProjections` from a snapshot refreshed every 5 s, and the smoke polls the real balance plugin's usage route for `sessions` ≥ 1 plus totals; C1.2 seat inject, Cordis generators and `configForms`: `ctx.slots.register({name, id, inject: () => ({...})}, Component)` supplies extra component props (a throwing factory degrades the component, not the plugin), `ctx.slots.inject`/`ctx.inject`/`ctx.effect` accept `function*` factories whose yielded disposers run in reverse on teardown, and `ctx.get('configForms')`/`ctx.configForms` returns a form with a stable `getSnapshot`, `subscribe` and a revision-checked `mutate` (in-memory in the frame, file-backed for host halves under `<home>/cordis/config-forms/`); the smoke renders the real studio settings tab (`settings.plugins.tab`, via seat inject) and the debugging config card (`plugins.bundle.config`, toggle + Save through `configForms`); C1.3 slot contract: registrations are now validated against the generated reference slot catalog (122 slots published as `window.__DSHR_SLOT_META__`) with reference `SlotCore` rules — undeclared slots throw, keyed/list/hoc/chain require key/id/id/select, same-cell same-priority duplicates throw, a different priority shadows, registrations may declare `children` slots, `ctx.slots.inject` waits for the declaration, the shell mounts only shadowing winners and props compose as catalog standard kit → seat inject → `ownerProps` → `t` (the synthetic fixtures now supply the required `key` for keyed slots, the vocabulary is 124 keys including 2 legacy) (155 checks)
scripts/check-runtime-assets.sh                      # vendored shared runtime (React/ReactDOM UMD + bootstrap + primitives.js ported from the reference ui-primitives sources, atoms + all 204 icons + the full Tooltip port + the reference Menu core + the submenu page layout/MenuGroup + the reference JsonBlock, the dependency-free MarkdownText GFM subset, the reference submenu mechanics (C2.6) and the `@deepseek-ai/dsh-client-store` module (C3.1/C3.2); 1,247,542 bytes total) matches crates/server/assets/runtime/checksums.txt
```

### Live gates and local skips

`scripts/web-e2e.py`, `scripts/plugin-smoke.py` and `scripts/shell-approval-e2e.py`
require Chrome (the first two also Node). When it is missing, the script exits 0
only in local mode: it prints `SKIP:` with the reason and the list of check groups
that did not run. `DSHR_REQUIRE_LIVE=1` turns such a skip into `FAIL:` and a
non-zero exit code; CI sets it on the macOS `test` leg (Chrome/Seatbelt/rust-analyzer
live integrations) and in the `web-e2e` job, so a skip is blocking in CI. The
`dshr-browser`, `dshr-lsp` and `dshr-sandbox` cargo tests check the same variable
when a live tool is unavailable.

`scripts/check.sh` runs every step through a log, prints `== PASS: <step>` or
`== SKIP: <step>`, and ends with a `gate report: N passed, M skipped` listing the
steps. `check.sh quick` lists evals, perf and the browser gates as `SKIP` (not
run), while a full run marks a step `SKIP` only when the tool itself printed a
`SKIP:` line. Any failing step preserves its exit code and ends `check.sh` without
a success message.

## Web UI

The Leptos CSR app lives in `crates/web` and is excluded from the root workspace
(it targets `wasm32-unknown-unknown`). Build it with trunk:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked        # or a prebuilt release binary
cd crates/web && trunk build --release
```

`crates/web/dist` is committed because `crates/server` embeds it via `include_bytes!`.
Rebuild the UI and commit `dist` whenever the frontend changes; `cargo test -p dshr-server`
checks that the wasm asset is served.

`crates/web` is excluded from the root workspace, so `cargo test --workspace` and a
CI nextest run both miss it while its bundle is compiled into the shipped server.
Four gates cover it instead, in `check.sh`, the CI `web` job (Ubuntu) and the
macOS matrix leg:

```sh
cargo fmt --manifest-path crates/web/Cargo.toml -- --check
CARGO_INCREMENTAL=0 cargo clippy --manifest-path crates/web/Cargo.toml --all-targets --locked -- -D warnings
CARGO_INCREMENTAL=0 cargo test --manifest-path crates/web/Cargo.toml --locked
CARGO_INCREMENTAL=0 cargo check --manifest-path crates/web/Cargo.toml --target wasm32-unknown-unknown --locked
```

Keep `CARGO_INCREMENTAL=0`: the incremental verify path ICEs on this crate.
`crates/desktop` is a separate workspace with its own lockfile, so the same
argument applies there; macOS CI runs fmt, clippy and tests.

The Tauri shell (`crates/desktop`) is also outside the workspace, so Linux CI does not
need WebKitGTK. Build it with
`CARGO_TARGET_DIR=target cargo build --release --manifest-path crates/desktop/Cargo.toml`;
macOS CI runs its gates separately:

```sh
cargo fmt --manifest-path crates/desktop/Cargo.toml -- --check
CARGO_INCREMENTAL=0 cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets --locked -- -D warnings
CARGO_INCREMENTAL=0 cargo test --manifest-path crates/desktop/Cargo.toml --locked
```

## CI

`.github/workflows/ci.yml` runs on macOS/Ubuntu/Windows: fmt, clippy, nextest, doc tests; separate `cargo-deny` and `coverage` jobs, plus `evals`, `perf` (release), `web` (fmt, clippy, host tests + wasm check for the excluded UI crate) and `web-e2e` (headless Chrome + client-half smoke) gates. The macOS test leg additionally runs web fmt/clippy and desktop fmt/clippy/tests (`crates/desktop` is its own workspace). The Linux test job also runs `scripts/check-runtime-assets.sh` (checksum gate for the vendored shared runtime). The `test` job runs `scripts/repo-hygiene.py --check` on every OS (no tracked `target/`, caches, secrets or >20 MiB blobs) and prints the local `target`/`.git`/`dist` sizes; cleaning those is a per-machine decision, not a gate. The same job runs `scripts/check-doc-pairs.py` on Linux (every first-party `.md` has a `.en.md` mirror, with matching headings/fences, a language switcher and valid links) and `scripts/audit-unwraps.py --check`: production code may not use `.unwrap()`/`.expect()` or `panic!`-style macros (test sites are reported, not gated). The Windows AppContainer check runs on `windows-latest` by default and is blocking Failed nextest/clippy output is annotated and uploaded on failure.

`release.yml` builds tag releases (`v*`) for the three OSes.

## Tests

- Unit/integration tests: `cargo test` / `cargo nextest run --workspace`; the authoritative counts are the CI nextest output and `cargo test --manifest-path crates/desktop/Cargo.toml`.
- Plugin host routes: `cargo test -p dshr-server --test plugins_live` — 17 checks: exact/prefix proxying, query/POST/preflight, 404 for unknown and reserved paths, route removal on stop, per-plugin `routes` in `GET /v1/plugins/status`, the MCP pseudo-tool filter (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`), the loopback-only LAN policy (`403` unless `allow_plugin_routes_lan`), the C1.4 reference route rules (a duplicate exact route throws, a trailing-slash path is rejected), the C1.1 internal session snapshot (`internal_session_snapshot_feeds_the_host_bridge`: usage fields, 401 on a wrong token, 404 when no internal token is configured) and the C1.5 fallback seat (`proxies_the_plugin_fallback_seat`: an unmatched non-reserved path reaches the fallback handler, a reserved `/v1/...` path never does); the host-page test also validates the `ownerProps` frame-config field (a JSON object is embedded, a non-object is rejected with 400).
- Client-half bridge: `cargo test -p dshr-cordis` — the bridge harness (107 checks: slot catalog/regions/slot mode, React mode and host-state, bridge services, the round-81 React contract, the round-89 C1.2 seat inject, generator `slots.inject` and generator `effect`, the round-91 C1.3 reference slot contract — undeclared/keyed/chain/duplicate throws, single shadowing, catalog standard kit, `ownerProps` and plain catalog values — the round-92 C1.4 `configForms` contract: reference snapshot shape, stable identity between reads, `set` with a numeric revision fence and `unset` — and the round-98–101 C3.1 store seats: `useStore`/`actions` in props, a baked action mutating the framework-owned instance, and the session-scope inject factory receiving `(sessionId, actions)`, the round-98–101 store seats, and the round-102 C4.1 chain election: a chain registration whose `select(ownerProps)` returns `false` clears the frame, empties the DOM and reports `chain-unselected`, while a `true` election renders the selected entry) plus assets, runtime, shared host runtime and manager tests.
- ownerProps / chain election (C4.1, round 102): the Leptos shell (`crates/web/src/main.rs`) opens a new turn per user message and passes render-site owner props into the frame URL (`&ownerProps=...`; `SlotFrame`/`SlotRegion` take `owner_props`); the real sites are `sidebar.session.action` (`{wide:true}`), `message.action` for user messages (`{source:{role,index}, kind:"user"}`, reference `UserBeforeOwnerProps`) and `composer.actions` (`ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`). The bridge (`crates/cordis/src/bridge.js`) elects chain slots by calling the registration `select(ownerProps)`; `false` clears the frame and posts `chain-unselected`. The server side (`plugins_live` 17) validates the `ownerProps` frame-config field. Limits: owner props carrying functions (e.g. `settings.section.close`) are not delivered (no callback bridge), several `select === true` results render several frames (per-frame filtering, not one owner renderer), and `conversation.chat.node` still needs a full chat view.
- Reference slot catalog: `crates/cordis/src/slot-catalog.json` is a trimmed copy of the reference repository's generated `packages/extensions/cordis-client-runner/src/client/slot-catalog.ts` (`deepseek-ai/deepseek-harness` @ `39163dd`; the JSON `source` field records the repo@commit and path). dshr has **no local generator**: refresh it by re-trimming from a reference checkout when the reference is bumped, then re-run the harness — it checks the catalog metadata, maps every catalog key to one of the 17 regions and exercises the SlotCore registration rules the bridge derives from it.
- Reference host services (C1.4): `webServer` follows the reference `packages/host/webserver/src/index.ts` (independent exact/prefix tables, a duplicate `(kind, path)` throws `webserver: duplicate <kind> route`, an absolute pathname without trailing slash/query/hash, `getOrigin()`/`port`/`protocol` read the dshr server origin from the host bridge file, `registerFallback` is implemented since C1.5 (rounds 98–101: one fallback seat, a second owner throws `webserver: fallback already registered`, the sidecar reports a `fallback` flag and dshr proxies only non-reserved unmatched paths), and `registerUpgrade` tunnels WebSocket upgrades since C4.2 (round 104)); `configForms` follows `packages/client/ui-settings/src/client/config-form-types.ts` (snapshot exactly `{status, value, base, user, revision: number, writable}`, `mutate(ops, expectedRevision?)` with atomic `set`/`unset` and a numeric revision fence, `set`/`unset` helpers); `ctx.baseUrl` mirrors the reference loader context (the `file://` URL of the plugin package root). The bridge harness checks the form contract and the server proxy test the route rules.
- Reference design-system primitives (C2.1–C2.6): `crates/server/assets/runtime/primitives.js` is ported from `deepseek-ai/deepseek-harness` @ `39163dd` (`packages/client/ui-primitives/src`), not an independent shim — atoms keep the reference DOM/ARIA/props/behaviour and styles use the `--dsw-alias-*` tokens with fallbacks; all 204 reference `Icon*` exports are generated from `icons/artwork.ts` (exact SVG paths, regular 1 / medium 1.3 strokes) and inlined instead of using the document sprite, with a Proxy fallback for future names. The smoke probe asserts the structural markers rather than only text, and the synthetic fixtures follow the reference contracts (`StateDot` `state: "done"`, `Tooltip` with an element child). The `Tooltip` is a full reference port since round 94 (C2.2): the label resolver evaluated on show, independent hover/focus triggers with `delayMs`/`focusDelayMs`, `openOnClick` pinning with outside-pointer/Escape/Tab dismissal, `onlyWhenClipped`, `maxWidth`, `portal`, `data-side`/`data-pinned`, nested suppression through context, `aria-describedby` while pinned, pointer modality (focus after a pointer never raises the bubble), touch hover excluded and a forward ref through the cloned anchor; `tooltip-placement.ts` (requested side → opposite → perpendicular, viewport clamp, overflow fallback), `input-modality.ts` and `ShortcutKeys` are ported as-is. `Menu`/`MenuItemButton` are a reference-core port since round 95 (C2.3), ported from `Menu.tsx`/`MenuRow.tsx`: data and component rows, separators/labels, `reserveIcon` columns (contextual), selection `check`/`fill`, `danger`/`current`, disabled-reason through the reference `Tooltip`, `shortcut` + `ShortcutKeys`, `children` rows and a `footer` group, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/`describedby`/`keyshortcuts`/`current`), `dense`/`compact`, portal placement from the anchor rect (`minWidthFromAnchor`/`anchorPoint`/`align`/`side`) and the contextual attribute; keyboard walk (Arrow/Home/End with roving focus, Escape closes and returns focus via `focusWithoutRing`, Tab settles the row / Shift+Tab leaves, `autoFocus`), a one-level submenu on hover/ArrowRight that closes on ArrowLeft/Escape/selection, outside-pointer dismissal plus close-on-iframe-blur, and `closeOnPointerLeave` with a 200 ms pointer grace (`usePointerGrace`); `MenuItemButton`, `MENU_TRANSITION_MS`, `usePointerGrace`, `focusWithoutRing` and `isMobileDevice` are exported. Round 96 (C2.4) closes the rest of the reference `Menu`: submenu placement follows `menu-submenu-position.ts` (a side child card when either side of the parent card fits, otherwise the single-page layout where child rows replace the parent page behind a non-selecting back row — `data-menu-back`, chevron-left, `submenuBackLabel` or the parent label — plus a separator; Escape/ArrowLeft return to the parent page with focus on the parent row), the focus contract (hover opens the submenu without stealing focus, ArrowRight/click focus the first child row), the 200 ms hover grace between the parent and child cards (entering the child cancels the close via `cancelSubmenuClose`) and `MenuGroup` + `observeStickyMenuGroups` ported from `MenuGroup.tsx` (`section[role=group]` with `aria-labelledby`, `data-menu-group`/`data-menu-group-start`/`data-menu-group-heading` attributes and sticky headings driven by a `data-stuck` IntersectionObserver/ResizeObserver pair). Round 97 (C2.5) ports the reference `JsonBlock` from `markdown/JsonBlock.tsx` (collapsible ▾/▸, `label`/`payload`/`defaultOpen`/`truncatedLabel`, a 20,000-character cap with a truncated footer and a safe `JSON.stringify` fallback) and replaces the simplified `MarkdownText` with an API-compatible dependency-free GFM subset while keeping the reference prop surface (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/`textInteractionSource`): headings 1–6, paragraphs, ul/ol, fenced code, blockquotes, hr, inline code/bold/italic/strike, links and images restricted to `http(s)`/`mailto` (unsafe protocols — `javascript:`/`data:` — are dropped and relative images are not rendered), raw HTML rendered as nothing and the `variant="compact"` data attributes — the upstream micromark/mdast, shiki highlighting, KaTeX, footnotes and incremental streaming are not bundled. Round 98–101 (C2.6) closes the remaining submenu mechanics: the side-card vs single-page decision now measures the natural child width before choosing (the panel is measured while hidden), the side card is placed `fixed` and flipped/clamped against the parent card, the keyboard is routed to the `activeList` (parent list vs child page), Escape/ArrowLeft return focus to the parent row and close the submenu, and hover follows `menuHoverAllowed` (no touch, `any-hover: hover`). Store seats are real since C3.1 (rounds 98–101): the shared runtime publishes `@deepseek-ai/dsh-client-store` (`createSnapshotStore`/`defineStore`/`shallowEqual`; a plain deep-copied draft stands in for immer and a `persist` store keeps its snapshot in the shell's page storage through the frame bridge (C3.2, round 220)) and the frame hosts one store instance per scope key. Renderer semantics, chain dispatch/hoc nesting and ownerProps from real shell sites remain C-full (ownerProps plumbing exists: `?ownerProps={...}` → `frame.ownerProps` → props after store/seat share). The shared runtime artifact is 1,247,542 bytes; verify the bytes with `scripts/check-runtime-assets.sh`.
- Ignored/live: DeepSeek smoke, Chrome CUA, search benchmark.
- Eval suite and perf budgets are separate CI jobs; the eval report is uploaded as an artifact.
- Windows ACP duplex tests are skipped because they hang on the GitHub Windows runner; the code still builds there.
- Windows AppContainer tests run by default and are a blocking CI gate on `windows-latest`.

## Layout

See README “Layout”. New crates are `dshr-*` and added to the root `[workspace] members`; Windows-only vendored code lives under `vendor/` and is excluded from the workspace.

## Debugging

- `dshr doctor` — config/provider/tool checks.
- `RUST_LOG=debug` — JSON logs to stderr.
- `OTEL_EXPORTER_OTLP_ENDPOINT=...` — OTLP traces.
- Windows AppContainer is enabled by default; it fails closed when the helper cannot create the profile.
