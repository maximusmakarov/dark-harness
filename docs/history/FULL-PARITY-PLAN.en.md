[Русский](FULL-PARITY-PLAN.md) | English

# Full-parity plan: "Where full ends"

An actionable and verifiable matrix produced by the t1 audit (2026-12-17) from
the list of boundaries in the section "Where full ends". No code was changed by
t1. Related documents: [COMPATIBILITY-GAPS.en.md](../COMPATIBILITY-GAPS.en.md),
[LIMITATIONS.en.md](../LIMITATIONS.en.md), [PLUGINS.en.md](../PLUGINS.en.md),
[CONFIG.en.md](../CONFIG.en.md), [DESKTOP.en.md](../DESKTOP.en.md),
[SIGNING.en.md](../SIGNING.en.md), [C-FULL-ACCEPTANCE.en.md](../C-FULL-ACCEPTANCE.en.md),
[SECURITY.en.md](../../SECURITY.en.md), [QUALITY.en.md](../QUALITY.en.md).

Rules: a row is closed only by evidence — a test, a gate, a CI run, a
stand report or a recorded owner decision. Moving an item to another document
does not close it. Every row has a type, a track `t2`–`t15`, a readiness
criterion and a verification.

## 1. Row types

| Type | Meaning | Closure criterion |
|---|---|---|
| code | The gap is closed by a code/test/pipeline change | A test, gate or live run is green; documentation is synchronized |
| owner decision | A recorded owner decision is required; the code follows it | The decision is recorded in a document and does not contradict code/tests |
| permanent boundary | An external product boundary that is not planned to be removed | The boundary is recorded, confirmed by a test/check, and not reopened without a new decision |

## 2. Owner decisions

| ID | Decision | Status | Recorded in |
|---|---|---|---|
| OR-1 | No official DeepSeek index for the plugin market exists; DSH does not ship one. The default is the third-party index `https://cdn.dsh.so/market/index.json`, which the user can remove or replace via `plugins.market_indexes` | recorded | [CONFIG.en.md](../CONFIG.en.md), [PLUGINS.en.md](../PLUGINS.en.md), [LIMITATIONS.en.md](../LIMITATIONS.en.md) |
| OR-2 | B1/B2 are not reopened: Windows signing is not planned (SignPath Foundation rejected the application; a paid certificate is not needed for personal use), Apple Developer ID/notarization is not planned (ad-hoc). The optional pipeline stays; integrity relies on `SHA256SUMS`, provenance and building from source | recorded | [SIGNING.en.md](../SIGNING.en.md), [DESKTOP.en.md](../DESKTOP.en.md), [LIMITATIONS.en.md](../LIMITATIONS.en.md) |
| OR-3 | Plugin-market HTTP indexes and lifecycle scripts are allowed only with explicit opt-in: `plugins.allow_insecure_market_indexes: true` and install confirmation; scripts only after explicit approval (`allow_lifecycle_scripts: true`, `allowBuilds`, `--allow-lifecycle-scripts`); denied by default | recorded | [CONFIG.en.md](../CONFIG.en.md), [PLUGINS.en.md](../PLUGINS.en.md), `crates/server/src/plugin_index.rs`, `crates/npm/src/build_policy.rs` |
| OR-4 | MCP servers and the Cordis sidecar are trusted user code. Track t9 runs them in the platform sandbox by default (Seatbelt/Landlock/AppContainer), and t17 added Node/Cordis startup in AppContainer; outside the sandbox only with explicit opt-out and a warning | recorded; t9/t17 done | `SECURITY.md`, [MCP.en.md](../MCP.en.md), [PLUGINS.md](../PLUGINS.en.md), [LIMITATIONS.en.md](../LIMITATIONS.en.md) |
| OR-5 | The earlier whole-disk read-scope acceptance (2026-12-16) is revisited; t10 implemented `sandbox.read_scope: protected` by default (secrets denied, caches/tools/workspace readable) and an explicit `unrestricted` opt-out; residual boundaries — [LIMITATIONS.en.md](../LIMITATIONS.en.md) §2.3 | revisited by t1; t10 done | [LIMITATIONS.en.md](../LIMITATIONS.en.md), [SECURITY.en.md](../../SECURITY.en.md) |
| OR-6 | Model keys are an external boundary: `dshr` contains no model and no keys, real calls need a provider key or budget; keys are read from the environment and never enter cassettes, logs or the repository | recorded | [LIMITATIONS.en.md](../LIMITATIONS.en.md), [CONFIG.en.md](../CONFIG.en.md) |

## 3. Tracks

| Track | Owner | Task |
|---|---|---|
| t2 | client-engineer | Vendor the 24 official feature ui-* packages |
| t3 | client-engineer | Full SlotMap/owner-renderer/builtin-capture semantics |
| t4 | client-engineer | Official React shell as the default on `/` and in desktop |
| t16 | client-engineer | Plugin frames and slots in the official shell (t4 remainder) |
| t17 | platform-engineer | Windows: Cordis/Node sidecar in AppContainer (t9 remainder) |
| t18 | client-engineer | Full SlotCore semantics of the official-shell plugin host (chain/anchor/builtin capture, t16 remainder) |
| t5 | plugin-engineer | Mutating configEditor and the full config engine |
| t6 | plugin-engineer | Projection units, event log and thread RPC |
| t7 | plugin-engineer | Server error localization without breaking the protocol |
| t8 | package-engineer | pnpm-compatible manager and package resolution |
| t9 | platform-engineer | Sandbox for MCP servers and the Cordis sidecar |
| t10 | platform-engineer | Read-scope restriction for secrets |
| t11 | platform-engineer | User-initiated updates on Windows/Linux |
| t12 | client-engineer | Plugin-frame locale and native window language |
| t13 | plugin-engineer | Official bundle compatibility after closing the gaps |
| t14 | qa-reviewer | Full verification and live parity checks |
| t15 | architect | Documentation refresh and final parity report |

## 4. Coverage matrix

| ID | "Where full ends" item | Type | Current state as of 2026-12-18 | Track | Readiness criterion | Verification |
|---|---|---|---|---|---|---|
| FP-1 | 24 feature `@deepseek-ai/dsh-client-ui-*` packages | code | Closed by t2 (2026-12-17): 14 core packages and all 24 feature packages are vendored (38 of the 67 reference packages; version, checksum, LICENSE, README, provenance in `decisions.json`); the remaining 29 are owner decisions (28 equivalent-in-shell, 1 external boundary AB-2); `vendor-ui-smoke` materializes all 38 packages, including the 24 feature packages | t2 | All 24 packages are either vendored (version, checksum, LICENSE, entry in `THIRD_PARTY_NOTICES.md`) or each has an owner decision with a reason; `decisions.json` and the inventory gate are updated; `plugin-smoke` or a render test covers every vendored feature package | `python3 scripts/check-vendor-inventory.py`; `bash scripts/check-runtime-assets.sh`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test --manifest-path crates/web/Cargo.toml` |
| FP-2 | Leptos vs the official React shell | code | Closed by t4 (2026-12-17): `/` and desktop serve the official React shell (`ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat` on real sessions plus dshr Settings/Plugins/Market panels, `#settings`); Leptos remains the fallback at `/legacy` with the plugin bridge and owner-renderer; `/next` is an alias/probe. The t4 remainder is closed by t16 (2026-12-17): external Cordis client halves, plugin slots, ownerProps/store seats/callback bridge and official slots mount in the official React shell on `/` and in desktop; t18 (2026-12-17) closed the t16 remainder — chain election, nested children/anchors and builtin capture in the official plugin host | t4, t16, t18 | The official React shell is the default on `/` and in desktop; chat, sessions, sidebar, Settings, Plugins and Market flows work; Leptos remains a fallback; ADR-040/042, the route map and `C-FULL-ACCEPTANCE` are updated; e2e checks the default route | `python3 scripts/web-e2e.py`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test --manifest-path crates/desktop/Cargo.toml`; `python3 scripts/check-doc-pairs.py` |
| FP-3 | SlotCore, builtin-capture, mounted-model | code | Closed by t3 (2026-12-17): built-in SlotMap entries of the frame (`conversation.chat.node` — 16 kinds at priority 0, `conversation.chat.reasoning.body` — priority 100) are visible in `slots.entries()` in reference shape (`component`/`inject`/`children`, live), `entriesOfSlot()` returns shadowing heads; `dsh-genui` shadows and captures the builtin assistant-step and renders it. The 122-slot catalog, `SlotCore` rules, shadowing, `children`/deferred `inject`, chain owner-renderer, ownerProps callback bridge, store seats and `hoc` anchors exist; the mounted model is an event-driven adapter over `/v1/sessions` + SSE, not the full DSH SlotMap; t18 (2026-12-17) brought chain election, nested children/anchors and builtin capture into the official-shell plugin host | t3, t18 | The full DSH SlotMap semantics, including builtin capture; probe tests for core-node shadowing, builtin capture and mounted-model updates over events; conformance n=11 without regressions; ADR-040/042 and `C-FULL-ACCEPTANCE` updated | `cargo test -p dshr-cordis --test bridge`; `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/conformance.py` |
| FP-4 | Mutating `configEditor` | code | Closed by t5 (2026-12-17): `configEditor` is a mutating profile engine (`entries`/`configuration`/`edit`/`editRow`/`insert`/`remove`, `watch`/`revision`); the `<home>/cordis/profile.json` v2 document with layers defaults → base → profile → user, fail-closed schema validation, revision fence, cross-process lock and v1 → v2 migration; 5 `config_editor_*` tests and the updated probe are green; documentation synchronised | t5 | Mutating `configEditor` operations (read/write/patch/watch) work through the reference contract; full schemas, layers, revisions and migrations; concurrency safety and revision fence; fail-closed on an invalid schema; tests with real plugins; `supported: false` is no longer a current boundary in the docs | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `rg "supported: false" crates/cordis/src/bootstrap.mjs docs/PLUGINS.md` |
| FP-5 | Projection-unit registry, event log, thread RPC | code | Closed by t6 (2026-12-17): `register(definition)` registry with `stateOf`/`readerFor`/`dispose`, persisted cache `<home>/cordis/projection-cache.json`, `checkpoint`/`restore`/`hydrate`, synchronous `onChanged`/`onEventChanged`; redacted event log and thread RPC (`session.events`/`thread`/`fork`/`rewind`, side/rewind origins, stable TurnIds); sidecar/server tests green | t6 | An arbitrary projection-unit registry and persisted projection cache are implemented; full event-log/thread RPC (side/rewind origins, stable TurnId); synchronous `onChanged` at event time; privacy boundaries are preserved (prompts/messages/tool results do not leave); tests with real plugins and updated `PLUGINS`/`API` | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `cargo test -p dshr-cordis --test bridge` |
| FP-6 | pnpm manager, transitive git dependencies, top-level file/git | code | **Closed by t8 (2026-12-17):** the own pnpm-compatible resolver installs `file:`/`link:`/`portal:`/local `.tgz`, git specs (`git+https`/`git+ssh`/`git+file`, `github:` etc., `#ref`/`#semver:`, `::path:`), transitive git dependencies and `workspace:` in a local monorepo (`pnpm-workspace.yaml`/`package.json#workspaces`); the lock records the source, `--offline` reads lock+store+git cache; legacy `npm` is limited to `http(s)://…tgz` and root `workspace:`; `pluginManager` remains a CLI facade (upstream pnpm manager not ported — recorded boundary) | t8 | A pnpm-compatible resolver; transitive git dependencies resolve; top-level file/git work through the own engine; CAS/offline/lock have no regressions; fixture tests and updated `PLUGINS`/`TECH-DEBT` | `cargo test -p dshr-npm` (27+18); `cargo test -p dshr-cli --test cli`; `cargo test -p dshr-server --test plugins_market`; `dshr plugin npm add` on fixtures |
| FP-7 | Native addons | code | **Closed/confirmed by t8 (2026-12-17):** the sidecar starts Node with `--no-addons`; opt-in is `plugins.cordis[].allow_native_addons: true`, `--allow-native-addons` or `DSHR_ALLOW_NATIVE_ADDONS=1`; `.node` files are detected with a warning; the policy did not change | t8 | The policy stays: native addons are denied by default and require explicit opt-in with a risk warning; tests for blocking/loading `.node`; documentation does not contradict code | `cargo test -p dshr-cli`; `cargo test -p dshr-npm`; `cargo test -p dshr-cordis --test sidecar`; `python3 scripts/check-doc-pairs.py` |
| FP-8 | Plugin-frame locale | code | Closed by t12 (2026-12-17): the plugin-frame `ctx.locale`/`ctx.get('locale')` follows the active `ui.language` through `host-state.language` (ru/en, fallback en); `getSnapshot`/`subscribe` are live, `register`/`bind`/`t()` switch without a reload; the shell broadcasts the language when Settings changes it | t12 | `ctx.locale`/`ctx.get('locale')` in plugin frames follows the active `ui.language` (ru/en) with a fallback; switching the language in Settings changes the frames without contradictions; `plugin-smoke`/`web-e2e`/bridge tests | `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/web-e2e.py`; `cargo test -p dshr-cordis --test bridge` |
| FP-9 | Server error texts | code | Closed by t7 (2026-12-17): localization middleware adds stable `code`/`message_key` and ru/en `message` by `ui.language` to HTTP/API JSON while preserving the English `error` and `--json`; status-only responses get a localized body; the SSE turn error and JSON-RPC are localized with unchanged codes; `dshr-server --test localization` and `dshr-i18n` tests cover ru/en and no token leak | t7 | User-facing server error texts are localized ru/en by `ui.language` (or a message key with a fallback); stable machine-readable codes and `--json` are unchanged; HTTP/API, SSE/turn errors, plugin installation and market are covered; ru/en tests and no secret leaks; docs updated | `cargo test -p dshr-server`; `cargo test -p dshr-i18n`; `cargo test -p dshr-cli`; `cargo test -p dshr-web` |
| FP-10 | MCP/Cordis outside the sandbox | code | **Closed by t9 (2026-12-17), refined by t17 (2026-12-18):** stdio MCP, Cordis sidecar and ACP stdio MCP run through Seatbelt/Landlock/AppContainer by default (`workspace-write`; network allow on macOS/Linux, deny on Windows), `sandbox.mode`/`sandbox.network`, `danger-full-access` is an explicit opt-out with a warning, an unavailable backend fails closed; Cordis writes `<home>/cordis` and `grants.write`. t17: Node 24.21.0 and Cordis `plugin.mjs` start in AppContainer (private window station/desktop + metadata ACE); residual boundaries: Windows deny-only, `network: allow` on Unix unrestricted, trusted code OR-4, full Cordis run on a QEMU/TCG VM — B8 (t14: standard 30 s MCP timeout; retry on a stable VM) | t9, t17 | MCP/Cordis run in the platform sandbox by default with policy-appropriate rights, fail-closed; explicit warnings remain where confinement is impossible; tests on macOS/Linux/Windows, including live VM checks; residual boundaries documented | `cargo test -p dshr-sandbox`; `cargo test -p dshr-cli`; `cargo test -p dshr-cordis`; reports [reports/mcp-cordis-sandbox-2026-12-17.en.md](../reports/mcp-cordis-sandbox-2026-12-17.en.md), [reports/full-parity-2026-12-18.json](../reports/full-parity-2026-12-18.json) |
| FP-11 | Whole-disk read-scope | code | **Closed by t10 (2026-12-17), confirmed by t14 (2026-12-18):** `sandbox.read_scope: protected` by default; `sandbox.deny_read`/`deny_names`/`allow_read`; secrets (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, `secrets.*`, `/etc/shadow`, …) are denied while caches/tools/workspace stay readable; macOS (Seatbelt deny + regex), Linux (Landlock allow-list with splitting), Windows (AppContainer allow-list + deny ACL); `unrestricted` is an explicit opt-out. t14 fixed a bypass with explicit `--readable` inside `/tmp` (regression test). Residual boundaries — [LIMITATIONS.en.md](../LIMITATIONS.en.md) §2.3 | t10, t14 | A configurable read policy protects secrets while preserving caches/tools; macOS/Linux/Windows; fail-closed and explicit opt-out; escape and legitimate-path tests; `LIMITATIONS`/`SECURITY` updated | `cargo test -p dshr-sandbox`; `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-sandbox`; live report [reports/read-scope-2026-12-17.en.md](../reports/read-scope-2026-12-17.en.md) |
| FP-12 | Auto-update on Windows/Linux | code | **Closed by t11 (2026-12-17):** the updater selects the platform asset, verifies SHA256SUMS/signature, installs setup.exe (`/S`), `.deb` (`xdg-open`) or the portable tar (helper), types errors, and works from the tray/Settings without auto-replacement. State before t11: the updater checks GitHub Releases, downloads the macOS `.zip`, verifies `SHA256SUMS` and installs the `.app`; on Windows/Linux `install_downloaded_update` returns `silent install is implemented for macOS .app only`; Windows/Linux status and installation are absent | t11 | The Windows/Linux update flow reaches macOS parity: release check, download, `SHA256SUMS`/signature verification, install/launch the installer or replace the artifact, typed statuses and errors, tray/Settings; no automatic replacement without user action; unsigned builds handled; tests/simulation and updated `DESKTOP`/`RELEASE`/`LIMITATIONS` | `cargo test --manifest-path crates/desktop/Cargo.toml`; `powershell scripts/windows-gui-smoke.ps1`; `python3 scripts/check-doc-pairs.py` |
| FP-13 | i18n of native windows and tray | code | Closed by t12 (2026-12-17): `ui_lang()` chooses `DSHR_DESKTOP_LANG` (override) → `ui.language` from `<home>/config.yaml` → the system locale; the tray is rebuilt live on a language change (~1 s) and new Settings/recovery windows use the new language; the tray, Settings, recovery, updates and notifications are translated | t12 | Native windows and the tray follow `ui.language` (live switch or window/tray restart), while `DSHR_DESKTOP_LANG`/system locale remain an override; desktop window tests and `web-e2e`; `docs/DESKTOP.md` updated | `cargo test --manifest-path crates/desktop/Cargo.toml`; `python3 scripts/web-e2e.py`; `python3 scripts/check-doc-pairs.py` |
| FP-14 | Official bundles (1 of 30 compatible) | code | **Closed by t13 (2026-12-18):** all 30 entries re-verified against 0.3.0-rc.1; `compatible: true` only for `@deepseek-ai/dsh-experimental-badge-skill-bundle` → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1` (real install + sidecar smoke `__dshr_skills` → `dsh-badge`); 29 entries `compatible: false` with a concrete `reason`, `missing` and `owner` (`dshr-host`/`dshr-runtime`/`dshr-desktop`); the stale client-UI (C-full) reason is gone, `installable` only with a non-empty target; report [reports/official-bundles-2026-12-18.en.md](../reports/official-bundles-2026-12-18.en.md) | t13 | After t2/t4/t5/t8/t9 all 30 entries are re-evaluated: each either really installs and passes smoke with updated `compatible`/install targets, or stays `compatible: false` with a concrete reason and owner; no false `compatible: true`; tests/UI/docs updated | `cargo test -p dshr-server --test official_bundles`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test -p dshr-server --test plugins_live` |
| FP-15 | Plugin market: no official DeepSeek index | permanent boundary | **Recorded by t15 (2026-12-18):** DSH does not ship a market index; dshr uses the third-party `https://cdn.dsh.so/market/index.json` by default, removable/replaceable via `plugins.market_indexes`; there is no central review service (peer-to-peer federation); OR-1 does not contradict `dshr-config`/`plugin_index`/`reviews_federation` tests | t15 | Owner decision OR-1 is recorded and does not contradict code/tests: `CONFIG`/`PLUGINS`/`LIMITATIONS`/`API` describe the absence of an official index; tests check default/empty/replaced `market_indexes`; no "official" index is added | `cargo test -p dshr-config`; `python3 scripts/check-doc-pairs.py`; `rg` over documentation |
| FP-16 | Plugin market: untrusted indexes | owner decision | **Recorded by t15 (2026-12-18):** third-party indexes are untrusted sources; DSH.SO is the default; installation goes through preview and mandatory `confirm: true`, an `engines.dsh` check and the format-1 validator; reviews are peer-to-peer feeds; code and tests already confirm this | t15 | Decision OR-1/OR-3 is fixed: only indexes trusted by the user are used; preview/confirm are mandatory; there is no auto-install; preview/confirm, incompatible `engines.dsh`, review federation tests and documentation confirm this | `cargo test -p dshr-server --test plugin_index`; `cargo test -p dshr-server --test reviews_federation`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-17 | Plugin market: HTTP indexes opt-in only | owner decision | **Recorded by t15 (2026-12-18):** `http://` indexes are rejected by default (`Config::validate` and market endpoints); allowed only with `plugins.allow_insecure_market_indexes: true`; the UI warns and blocks adding without opt-in; config/endpoint tests are green | t15 | Decision OR-3 is recorded: HTTP only with explicit opt-in, denied by default; config/endpoint tests and documentation confirm; there is no silent HTTP allowance | `cargo test -p dshr-config`; `cargo test -p dshr-server --test plugin_index`; `python3 scripts/check-doc-pairs.py` |
| FP-18 | Plugin market: git indexes | code | **Closed/confirmed by t14 (2026-12-18):** `git+https`/`git+ssh`/`git+file` with `?path=&ref=` (branch or 40-hex SHA): shallow fetch, timeouts, 16 MiB limit, 5-minute cache, `GIT_*`/credential cleanup; local HTTP/git tests, the public index and negative cases are green in the final run | t14 | The behavior is confirmed by the final t14 run: git-index tests and negative cases are green, limits/cache/security are preserved, documentation is synchronized, no regressions | `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-server --test plugin_index`; `python3 scripts/check.sh` |
| FP-19 | Plugin market: lifecycle scripts opt-in only | owner decision | **Recorded by t15 (2026-12-18):** every path sets `npm_config_ignore_scripts=1` by default; scripts run only after explicit approval (`allow_lifecycle_scripts: true` + confirm, `build-policy.json`/`approve-builds`, `--allow-lifecycle-scripts`); preview warns about lifecycle scripts; tests confirm | t15 | Decision OR-3 is recorded: lifecycle only with explicit opt-in; tests "marker not created without confirmation, created with confirmation", `pendingBuilds`/`approvedBuilds`, UI warning; documentation synchronized | `cargo test -p dshr-npm`; `cargo test -p dshr-server --test plugin_index`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-20 | Signing: B1/B2 not planned | owner decision | **Recorded by t15 (2026-12-18):** B1 was removed on 2026-12-17 — Windows artifacts are unsigned (SignPath rejected, no paid certificate planned); B2 was removed — Apple ad-hoc without Developer ID/notarization; the optional pipeline remains; integrity relies on `SHA256SUMS`/provenance/source; drivers/docs synchronized | t15 | Decision OR-2 is recorded in `SIGNING`/`WINDOWS`/`RELEASE`/`DESKTOP`/`LIMITATIONS`/`README`; B1/B2 are not reopened; the optional pipeline passes dry-run; the release process verifies integrity; blocker rows do not return | `bash scripts/test-signing.sh`; `powershell scripts/test-sign-windows.ps1` (Windows host); `python3 scripts/check-doc-pairs.py` |
| FP-21 | Model keys | permanent boundary | **Recorded by t15 (2026-12-18):** `dshr` is a harness, not a model; real calls require a provider key or budget; keys are read from the environment and never enter cassettes, logs or the repository; tests run on cassettes/mock; `repo-hygiene` and `audit-unwraps` are green | t15 | Decision OR-6 is recorded in `LIMITATIONS` §2.2/`CONFIG`/`README`; there are no secrets in the repository, cassettes or logs; tests do not require real keys; log redaction is verified | `python3 scripts/repo-hygiene.py --check`; `cargo test` on cassettes; documentation review |

## 5. Coverage of the source list

| Source section item | Matrix rows | Track |
|---|---|---|
| 24 feature `ui-*` packages | FP-1 | t2 |
| Leptos vs the official React shell | FP-2 | t4, t16, t18 |
| SlotCore, builtin-capture, mounted-model | FP-3 | t3 |
| Mutating `configEditor` | FP-4 | t5 |
| Projection-unit registry, event log, thread RPC | FP-5 | t6 |
| pnpm manager, transitive git, top-level file/git, native addons | FP-6, FP-7 | t8 |
| Plugin-frame locale | FP-8 | t12 |
| Server error texts | FP-9 | t7 |
| MCP/Cordis outside the sandbox | FP-10 | t9 |
| Whole-disk read-scope | FP-11 | t10 |
| Auto-update on Windows/Linux (closed by t11) | FP-12 | t11 |
| i18n of native windows and tray | FP-13 | t12 |
| Official bundles (1 of 30) | FP-14 | t13 |
| Plugin market: no official index, untrusted indexes, HTTP opt-in, git, lifecycle | FP-15…FP-19 | t14, t15 |
| Signing (B1/B2 not planned) | FP-20 | t15 |
| Model keys | FP-21 | t15 |

Coverage result: 16 source-list items → 21 rows FP-1…FP-21; no item is lost and
every row has a type, a track and a verifiable criterion.

## 6. Dependencies and order

- t2 (feature ui packages) and t3 (SlotMap) feed t4 (official shell by default) and t13 (official bundles); t16 closes the t4 remainder — plugin frames/slots in the official shell.
- t5 (configEditor/config engine), t8 (pnpm/native addons) and t9 (MCP/Cordis sandbox) also feed t13.
- t6, t7, t10, t11 and t12 are independent and can run in parallel.
- t14 is the final verification after t2–t13 close; t15 is the documentation refresh and final report after t14.

## 7. Verification of t1

The t1 audit changed no code: only the documents
`docs/history/FULL-PARITY-PLAN.md`, `docs/history/FULL-PARITY-PLAN.en.md`,
`docs/COMPATIBILITY-GAPS.md` and `docs/COMPATIBILITY-GAPS.en.md` were changed.
The bilingual pair and links are checked by the gate:

```bash
python3 scripts/check-doc-pairs.py
```

t1 acceptance criteria: the coverage table is complete (16/16 items, FP-1…FP-21),
every row has a type, a track `t2`–`t15`, a readiness criterion and a
verification; `check-doc-pairs` is green; owner decisions OR-1…OR-6 are recorded
and do not reopen B1/B2.

## 8. t15 result and real residuals (2026-12-18)

t15 closed the documentation: all 21 rows FP-1…FP-21 are closed or recorded as
an owner decision/permanent boundary. The final report with the full list of
runs is [reports/full-parity-final-2026-12-18.en.md](../reports/full-parity-final-2026-12-18.en.md);
the machine-readable t14 report is [reports/full-parity-2026-12-18.json](../reports/full-parity-2026-12-18.json):
36 gates, 35 green, 1 external stand blocker. The external blocker is B8 (full
Cordis sidecar in Windows AppContainer on a QEMU/TCG VM: standard 30 s MCP
timeout; Node 24.21.0 and Cordis `plugin.mjs` work in AppContainer). Residual
boundaries are not open code:

| ID | Boundary | Owner/condition |
|---|---|---|
| B8 | Windows Cordis AppContainer on a QEMU/TCG VM: the full integration run with helper ACEs and batch shims did not finish because of the stand timeout | platform-engineer/QA: a stable hypervisor VM or an increased timeout; direct Node/Cordis startup is verified |
| AB-T14 | The Linux ABI v3 downgrade path does not switch live on kernel 7.0 (ABI v8); v5 `IOCTL_DEV` is verified live, the ABI mapping is covered by t10 | stand/environment; on ABI v3/v4 `ioctl` is not mediated — boundary |
| Official bundles | 29 of 30 `compatible:false` with `reason`/`missing`/`owner` (`dshr-host`/`dshr-runtime`/`dshr-desktop`) | plugin-engineer; separate tasks when required |
| Plugin host | a chain slot with plugin candidates does not use a stock fallback when all decline; `panel`/dshr slots without an official region do not render | accepted t18 boundary |
| Read-scope | new files in split Linux directories, skipped `node_modules`/`target`/`.git`, whole caches, Windows `unrestricted` does not open the disk; secrets under other names | accepted t10 boundary; use a VM/container for untrusted content |
| MCP/Cordis sandbox | `network: allow` on Unix is unrestricted; Windows `deny-only`; trusted code OR-4; batch shims `npx.cmd`/`cmd /c` outside the workspace were not checked separately | accepted t9/t17 boundary |
| Updater | helper errors after the application exits do not reach the status; Windows portable is installed into `%LOCALAPPDATA%`; Linux `.deb` needs `xdg-open`; no aarch64 `.deb` is published | accepted t11 boundary; [reports/desktop-updater-2026-12-17.en.md](../reports/desktop-updater-2026-12-17.en.md) |
| B1/B2, market, model keys | signing is not planned; no official index; HTTP/lifecycle explicit opt-in only; model keys are external | owner decisions OR-1…OR-3, OR-6; not reopened |

t15 checks: `python3 scripts/check-doc-pairs.py`, `python3 scripts/repo-hygiene.py --check`,
`python3 scripts/audit-unwraps.py --check` are green; t15 changed no code.
