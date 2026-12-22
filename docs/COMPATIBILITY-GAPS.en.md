[Русский](COMPATIBILITY-GAPS.md) | English

# Compatibility gaps between Dark Harness and DeepSeek Harness

> **Status 2026-12-19:** B8 is closed by native acceptance — strict Cordis B8
> and 18/18 Windows sandbox tests passed on a self-hosted VMware Windows Server
> 2019 x64 VM under a non-elevated Medium token. See
> [b8-native-2026-12-19.en.md](reports/b8-native-2026-12-19.en.md). Historical
> status sections below that still call B8 an external remainder are kept as
> history.

## Status 2026-12-21: 0.3.0-rc.4 parity (t10 INT)

R1/I1–I3 parity against 0.3.0-rc.4 is closed: the file right sidebar and
previews, the "/" menu, Full access/unknown/MCP; reviews RV1–RV3 and V1 passed;
the vendor inventory is refreshed (74 reference packages, 38 vendored `ui-*`
0.3.0-rc.4, cordis 4.2.1, five R1 packages `implemented-in-shell`, 7 new
`accepted-gap`). Report:
[plans/2026-12-20-parity-integration.en.md](plans/2026-12-20-parity-integration.en.md).
The 67-package / 0.2.3-alpha.4 numbers in the historical sections below describe
the state before t10; the current state is
`crates/server/assets/vendor/decisions.json`.

Accepted limitations (not open gaps): Office `.docx/.pptx/.xlsx/.xls` — P1
best-effort, `.doc/.ppt` — guidance, PDF conversion via LibreOffice — P2;
`newFilePreview` (CodeMirror 6/Find in file) and workspace search — P2; `/goal` —
an explicit error (B-07 P0 partial), `/plan off` process-local, `/plan` with
attachments refused, `/feedback` — its own synced JSONL store; 36 reference
packages are not vendored by owner decision (23 `equivalent-in-shell`,
5 `implemented-in-shell`, 7 `accepted-gap`, 1 `external-boundary` AB-2); the
Windows GUI was not re-checked in this session (target compilation and CLI smoke
are green).

A register of gaps, limitations and non-best practices collected by the audit of
2026-12-16 over `docs/TECH-DEBT.md`, `docs/LIMITATIONS.md`, `docs/PARITY.md`,
`docs/COMPATIBILITY.md`, `docs/C-FULL-SPEC.md`, `docs/C-FULL-ACCEPTANCE.md`,
`docs/PLUGINS.md`, `docs/QUALITY.md`, `docs/CONFIG.md`,
`docs/history/EXTERNAL-REVIEW-2026-12-10-flash.md`, `docs/history/ROUNDS.md` and the code
(`crates/cordis`, `crates/server`, `crates/npm`, `crates/cli`, `crates/sandbox`,
`crates/acp`, `crates/web`, `crates/desktop`). No code was changed by this audit.

This is the working sheet of the `compat-hardening` team: every row has a
verifiable readiness criterion and an owner track. A row is closed only by
evidence (a test, a gate, a CI run, an owner decision), not by moving it to
another document.

## How to read

- **Open gaps** — work to close with code, a test or a document.
- **Accepted boundaries** — deliberate decisions or external dependencies; the
  criterion here confirms the boundary (document, test, owner decision) rather
  than a code change.
- **Type:** `compat` — deviation from the DSH contract; `security` — security;
  `UX` — user experience; `process` — process/gates/documentation.
- **Owner track** — team task (`t2`–`t15`); the "t1 refresh" section and the
  FP-1…FP-21 matrix use the current `full-parity-hardening` numbering, while
  historical tables and status sections use the `compat-hardening` numbering.
- **External blocker** — a reference to the "External blockers" section
  (`B1`–`B7`) or "—".

### t1 refresh: full-parity matrix (2026-12-17)

The audit of the section "Where full ends" opened residual gaps FP-1…FP-21; the
actionable and verifiable matrix and owner decisions are in
[FULL-PARITY-PLAN.en.md](history/FULL-PARITY-PLAN.en.md). Overlapping rows CF-1, CF-2,
CF-3, CF-5, HS-1, TM-1, PK-1…PK-4, MK-3, PL-4, AB-6, AB-12 and UX-2 are
reopened until closed with evidence by tracks t2–t13. The historical "Closure
status…" sections below are kept as the history of the `compat-hardening` team
and use its previous track numbering.

**Owner decisions:**

| ID | Decision |
|---|---|
| OR-1 | No official DeepSeek index exists; DSH does not ship one; the default is the third-party `https://cdn.dsh.so/market/index.json`, removable/replaceable via `plugins.market_indexes` |
| OR-2 | B1/B2 are not reopened: Windows unsigned, Apple ad-hoc; the optional pipeline stays; integrity relies on `SHA256SUMS`, provenance and building from source |
| OR-3 | HTTP indexes and lifecycle scripts require explicit opt-in only; denied by default (`allow_insecure_market_indexes: false`, `npm_config_ignore_scripts=1`) |
| OR-4 | MCP/Cordis are trusted user code; t9 runs them in the platform sandbox by default (closed 2026-12-17), outside only via an explicit opt-out with a warning; residual boundaries — AB-6 |
| OR-5 | The earlier acceptance of whole-disk read-scope is revisited: t10 implemented a read policy protecting secrets (`sandbox.read_scope: protected` by default, explicit `unrestricted` opt-out); residual boundaries in LIMITATIONS §2.3 |
| OR-6 | Model keys are an external boundary: a provider key is needed for real calls and never enters cassettes, logs or the repository |

**full-parity-hardening tracks (current numbering):**

| Track | Owner | Task |
|---|---|---|
| t2 | client-engineer | Vendor the 24 official feature ui-* packages |
| t3 | client-engineer | Full SlotMap/owner-renderer/builtin-capture semantics |
| t4 | client-engineer | Official React shell as the default on `/` and in desktop |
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

**Coverage of the t1 audit items:**

| Item | FP rows | Track |
|---|---|---|
| 24 feature `ui-*` packages | FP-1 | t2 |
| Leptos vs the official React shell | FP-2 | t4 |
| SlotCore, builtin-capture, mounted-model | FP-3 | t3 |
| Mutating `configEditor` | FP-4 | t5 |
| Projection-unit registry, event log, thread RPC | FP-5 | t6 |
| pnpm manager, transitive git, top-level file/git, native addons | FP-6, FP-7 | t8 |
| Plugin-frame locale | FP-8 | t12 |
| Server error texts | FP-9 | t7 |
| MCP/Cordis in the sandbox (closed by t9) | FP-10 | t9 |
| Secret read-scope (closed by t10) | FP-11 | t10 |
| Auto-update on Windows/Linux (closed by t11) | FP-12 | t11 |
| i18n of native windows and tray | FP-13 | t12 |
| Official bundles (1 of 30) | FP-14 | t13 |
| Plugin market: no official index, untrusted indexes, HTTP opt-in, git, lifecycle | FP-15…FP-19 | t14, t15 |
| Signing (B1/B2 not planned) | FP-20 | t15 |
| Model keys | FP-21 | t15 |

**Rows FP-1…FP-21: criteria and final status (2026-12-18):**

| ID | Item | Type | Track | Readiness criterion | Verification |
|---|---|---|---|---|---|
| FP-1 | 24 feature `@deepseek-ai/dsh-client-ui-*` packages | code | t2 | All 24 packages are vendored (version, checksum, LICENSE, `THIRD_PARTY_NOTICES`) or each has an owner decision with a reason; the inventory gate and `decisions.json` are updated; a render check covers every vendored package | `python3 scripts/check-vendor-inventory.py`; `bash scripts/check-runtime-assets.sh`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-2 | Leptos vs the official React shell | code | t4 | The official React shell is the default on `/` and in desktop; chat, sessions, sidebar, Settings, Plugins and Market work; Leptos remains a fallback; ADR-040/042, the route map and `C-FULL-ACCEPTANCE` are updated; e2e checks the default route | `python3 scripts/web-e2e.py`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test --manifest-path crates/desktop/Cargo.toml` |
| FP-3 | SlotCore, builtin-capture, mounted-model | code | t3 | Full DSH SlotMap semantics, including builtin capture; probe tests for core-node shadowing, builtin capture and mounted-model updates over events; conformance n=11 without regressions; ADR-040/042 and `C-FULL-ACCEPTANCE` updated | `cargo test -p dshr-cordis --test bridge`; `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/conformance.py` |
| FP-4 | Mutating `configEditor` | code | t5 | Mutating `configEditor` operations work through the reference contract; schemas, layers, revisions, migrations; concurrency safety and revision fence; fail-closed on an invalid schema; tests with real plugins; `supported: false` is no longer a current boundary | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `rg "supported: false" crates/cordis/src/bootstrap.mjs docs/PLUGINS.md` |
| FP-5 | Projection-unit registry, event log, thread RPC | code | t6 | An arbitrary projection-unit registry and persisted cache are implemented; full event-log/thread RPC (side/rewind origins, stable TurnId); synchronous `onChanged`; privacy boundaries preserved; tests with real plugins and docs updated | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `cargo test -p dshr-cordis --test bridge` |
| FP-6 | pnpm manager, transitive git, top-level file/git | code | t8 | A pnpm-compatible manager; transitive git dependencies resolve; top-level file/git work through the own engine or a minimal documented fallback; CAS/offline/lock have no regressions; tests and docs | `cargo test -p dshr-npm`; `cargo test -p dshr-cli --test cli`; `cargo test -p dshr-server --test plugins_market` |
| FP-7 | Native addons | code | t8 | The policy is preserved: denied by default, explicit opt-in with a risk warning only; tests for blocking/loading `.node`; documentation does not contradict code | `cargo test -p dshr-cli`; `cargo test -p dshr-npm`; `cargo test -p dshr-cordis` |
| FP-8 | Plugin-frame locale | code | t12 | `ctx.locale`/`ctx.get('locale')` follows the active `ui.language` (ru/en) with a fallback; switching the language changes the frames; bridge/`plugin-smoke`/`web-e2e` tests | `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/web-e2e.py` |
| FP-9 | Server error texts | code | t7 | User-facing server error texts are localized ru/en by `ui.language` (or a message key with a fallback); codes and `--json` stay stable; HTTP/API, SSE, plugin/market are covered; ru/en tests and no secret leaks | `cargo test -p dshr-server`; `cargo test -p dshr-i18n`; `cargo test -p dshr-cli`; `cargo test -p dshr-web` |
| FP-10 | MCP/Cordis in the sandbox (closed by t9) | code | t9 | **Closed by t9 (2026-12-17):** stdio MCP, the Cordis sidecar and ACP stdio MCP go through Seatbelt/Landlock/AppContainer by default (`workspace-write`; network allow on macOS/Linux, deny on Windows); policy `sandbox.mode`/`sandbox.network`; `danger-full-access` is an explicit opt-out with a warning; an unavailable backend fails closed; Cordis may write `<home>/cordis` and `grants.write`. Tests `mcp_server_runs_in_the_platform_sandbox`, `cordis_sidecar_runs_in_the_platform_sandbox`, `confined_fails_closed_without_a_backend`; live report [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.en.md). Residual boundaries: t10 protected read-scope, unrestricted network allow on Unix, Windows deny-only, trusted code OR-4. t17 (2026-12-18): Node 24.21.0/Cordis run in AppContainer (private window station/desktop + metadata ACE); the full integrated Cordis run with helper-added ACEs and batch shims still need a repeat check | `cargo test -p dshr-sandbox`; `cargo test -p dshr-cli`; `cargo test -p dshr-cordis`; reports under `docs/reports/` |
| FP-11 | Secret read-scope (closed by t10) | code | t10 | **Closed by t10 (2026-12-17):** `sandbox.read_scope: protected` by default; `sandbox.deny_read`/`deny_names`/`allow_read`; secrets (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, `secrets.*`, `/etc/shadow`, …) are unreadable while system caches/tools/workspace stay available; macOS (Seatbelt deny + regex), Linux (Landlock allow-list with directory splitting), Windows (AppContainer allow-list + deny ACL); `unrestricted` is an explicit opt-out. Tests `protected_read_policy_denies_common_secret_names_and_home_secrets`, `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`, `seatbelt_protected_read_scope_denies_secrets`, `seatbelt_protected_read_scope_denies_extra_path_through_symlink`, `landlock_protected_read_scope_denies_secrets_and_allows_workspace`, `appcontainer_protected_read_scope_denies_workspace_secrets`, `config_read_scope_denies_and_allows_secrets`; live report [reports/read-scope-2026-12-17.md](reports/read-scope-2026-12-17.en.md). Residual boundaries: new files in a split Linux directory, skipped `node_modules`/`target`/`.git`, whole caches, Windows `unrestricted` does not open the disk | `cargo test -p dshr-sandbox`; `cargo test -p dshr-config`; `cargo test -p dshr-cli`; `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-sandbox`; live reports |
| FP-12 | Auto-update on Windows/Linux (closed by t11) | code | t11 | **Closed by t11 (2026-12-17):** the updater selects `setup.exe` (Windows) / portable tar or `.deb` (Linux); mandatory `SHA256SUMS` with built-in SHA-256; `SHA256SUMS.sig`/`.pub` and strict `DSHR_UPDATE_PUBLIC_KEY`; the helper waits for the app to exit, runs NSIS `/S` (Windows), `xdg-open .deb` or replaces `dshr-desktop`/`dshr` (Linux portable); typed errors `network|disk|checksum|signature|asset|install|other`; tray/Settings (Settings exits the app after a successful Install); the background check only notifies. Tests `cargo test --manifest-path crates/desktop/Cargo.toml` (62+3, including asset selection, checksum/signature, Linux helper simulation); report [reports/desktop-updater-2026-12-17.md](reports/desktop-updater-2026-12-17.en.md). Residual boundaries — LIMITATIONS §2.9 | `cargo test --manifest-path crates/desktop/Cargo.toml`; `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets -- -D warnings`; live Windows/Linux helper simulation in the report |
| FP-13 | i18n of native windows and tray | code | t12 | Native windows and the tray follow `ui.language` (live switch or window/tray restart), `DSHR_DESKTOP_LANG`/system locale remain an override; desktop and `web-e2e` tests; `DESKTOP` updated | `cargo test --manifest-path crates/desktop/Cargo.toml`; `python3 scripts/web-e2e.py` |
| FP-14 | Official bundles (1 of 30; closed by t13) | code | t13 | **Closed by t13 (2026-12-18):** all 30 entries re-verified against 0.3.0-rc.1; only the badge entry is compatible (real install + smoke `__dshr_skills` → `dsh-badge`); 29 are `compatible: false` with `reason`, `missing`, `owner`; stale client-UI reasons removed; see "t13 refresh" and [reports/official-bundles-2026-12-18.en.md](reports/official-bundles-2026-12-18.en.md) | `cargo test -p dshr-server --test official_bundles`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test -p dshr-server --test plugins_live` |
| FP-15 | Plugin market: no official DeepSeek index | permanent boundary | t15 | OR-1 is recorded: `CONFIG`/`PLUGINS`/`LIMITATIONS`/`API` describe the absence of an official index; tests check default/empty/replaced `market_indexes`; no official index is added | `cargo test -p dshr-config`; `python3 scripts/check-doc-pairs.py` |
| FP-16 | Plugin market: untrusted indexes | owner decision | t15 | OR-1/OR-3: only indexes trusted by the user are used; preview and `confirm: true` are mandatory; no auto-install; preview/confirm, `engines.dsh` and review federation tests confirm | `cargo test -p dshr-server --test plugin_index`; `cargo test -p dshr-server --test reviews_federation`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-17 | Plugin market: HTTP indexes opt-in only | owner decision | t15 | OR-3: HTTP only with `plugins.allow_insecure_market_indexes: true`, denied by default; config/endpoint tests and docs confirm; no silent HTTP allowance | `cargo test -p dshr-config`; `cargo test -p dshr-server --test plugin_index` |
| FP-18 | Plugin market: git indexes | code | t14 | The final run confirms git-index tests and negative cases, limits/cache/security preserved, documentation synchronized, no regressions | `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-server --test plugin_index`; `python3 scripts/check.sh` |
| FP-19 | Plugin market: lifecycle scripts opt-in only | owner decision | t15 | OR-3: lifecycle only with explicit opt-in; tests "marker not created without confirmation, created with confirmation", `pendingBuilds`/`approvedBuilds`, UI warning; docs synchronized | `cargo test -p dshr-npm`; `cargo test -p dshr-server --test plugin_index`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-20 | Signing: B1/B2 not planned | owner decision | t15 | OR-2 is recorded in `SIGNING`/`WINDOWS`/`RELEASE`/`DESKTOP`/`LIMITATIONS`/`README`; B1/B2 are not reopened; the optional pipeline passes dry-run; release integrity is verified | `bash scripts/test-signing.sh`; `powershell scripts/test-sign-windows.ps1`; `python3 scripts/check-doc-pairs.py` |
| FP-21 | Model keys | permanent boundary | t15 | OR-6 is recorded in `LIMITATIONS` §2.2/`CONFIG`/`README`; no secrets in the repository, cassettes or logs; tests do not require real keys; secret redaction is verified | `python3 scripts/repo-hygiene.py --check`; `cargo test` on cassettes; documentation review |

t15 result (2026-12-18): no FP row remains open. FP-1…FP-14 are closed by
tracks t2–t13 (FP-10 refined by t17, FP-11 and FP-18 confirmed by t14); FP-15…FP-17,
FP-19 and FP-20 are owner decisions, FP-21 is a permanent boundary. Evidence is
in the status sections below; the free-standing matrix is
[FULL-PARITY-PLAN.en.md](history/FULL-PARITY-PLAN.en.md); the final report is
[reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).
B8 is closed by the native acceptance run of 2026-12-19 —
[b8-native-2026-12-19.en.md](reports/b8-native-2026-12-19.en.md); the QEMU/TCG
run remains historical.

### t8 refresh: pnpm-compatible resolver and package installation (2026-12-17)

Track t8 closed FP-6 and confirmed FP-7. The own `dshr-npm` resolver is no longer
limited to the registry: `file:`/`link:`/`portal:`/a local path (a directory or
a `.tgz`), git specs (`git+https://`, `git+ssh://`, `git+file://`,
`git@host:path`, `github:`/`gitlab:`/`bitbucket:`, `https://…repo.git`, `#ref`,
`#semver:<range>`, `&path:/…`/`::path:…`) and transitive git dependencies are
installed by the own engine; `workspace:` inside a local monorepo
(`pnpm-workspace.yaml`/`package.json#workspaces`) resolves to a sibling package;
the lock records the source (registry/git/local) and is reused, while `--offline`
reads lock+store+git cache without the metadata cache. The legacy `npm` fallback
is narrowed to `http(s)://…tgz` and a root `workspace:`.

| ID | Status | Evidence |
|---|---|---|
| FP-6 | closed | `crates/npm` (`git.rs`, `workspace.rs`, `install.rs`); `cargo test -p dshr-npm` (27 unit + 18 integration): a local directory/`link:`/`.tgz`, a relative `file:` graph, `workspace:*`/`workspace:^2.0.0` in a monorepo, a transitive git dependency of a registry package, a top-level git spec with a pinned commit, a git subdirectory `::path:`, a tag chosen by `#semver:^1.0.0`, an offline replay from lock+store+git cache, range pinning and a fresh dist-tag; CLI tests `plugin_npm_add_installs_a_local_file_package_without_npm`, `plugin_npm_add_runs_local_lifecycle_scripts_only_with_approval`, `plugin_npm_add_installs_a_git_spec_without_npm` (with `DSHR_NPM=/nonexistent/npm`); `cargo test -p dshr-cli --test cli`; `cargo test -p dshr-server --test plugins_market` |
| FP-7 | confirmed | the policy is unchanged: the sidecar runs `--no-addons` by default, opt-in via `plugins.cordis[].allow_native_addons`/`--allow-native-addons`/`DSHR_ALLOW_NATIVE_ADDONS=1`; `cargo test -p dshr-cordis --test sidecar` (blocking/loading `.node`), `cargo test -p dshr-cli`, `cargo test -p dshr-npm` |
| PK-1 | closed by t8 | (historical row) aliases, `workspace:`/`file:`/`link:`/`portal:` and git specs resolve, including transitive git dependencies |
| PK-2 | confirmed by t8 | lifecycle is opt-in only: the own resolver never runs scripts during installation; `build-policy.json`/`pendingBuilds`/`approvedBuilds`/`--allow-lifecycle-scripts`; the legacy fallback passes `npm_config_ignore_scripts=1` |
| PK-3 | closed by t8 | top-level `file:`/`link:`/`portal:`/git are served by the own engine; `npm` is needed only for `http(s)://…tgz` and a root `workspace:`; a git spec needs the system `git` with a clear error |
| PK-4 | confirmed by t8 | native addons are denied by default and load only with explicit opt-in and a warning; documentation matches code |

Residual acceptable differences (they do not block FP-6/FP-7 and are recorded in
`PLUGINS`, npm resolver section, and in `TECH-DEBT`): the legacy `npm` fallback
for `http(s)://…tgz` and a root `workspace:`; a proprietary lock format instead
of `pnpm-lock.yaml`; `allowBuilds` in the JSON `build-policy.json` instead of
pnpm YAML; git submodules are not fetched; `peerDependencies` are best-effort;
`workspace:`/`link:`/`file:` in published registry dependencies are rewritten to
the registry; `link:`/`portal:`/workspace packages are materialized as hard-link
copies, not symlinks; `devDependencies` are not installed; the upstream pnpm
manager (bundle patches, registry plans, version exemptions) remains unported
(that is not the package resolver; see `PLUGINS`, the `pluginManager` service).

### t5 refresh: `configEditor` and the config engine (2026-12-17)

Track t5 closed row FP-4: `configEditor` is no longer a stub. `crates/cordis/src/bootstrap.mjs`
now implements the profile engine: the `<home>/cordis/profile.json` document
(version 2, patch items `insert`/override) with a v1/`entries`/`rows`/item-list
migration at boot; the `entries()`, `configuration()`, `edit()`, `editRow()`,
`insert()`, `remove()` contract plus `watch()`/`revision`; layers schema defaults →
composition base → profile → settings user (`settings.json`), with the `profile`
layer visible in settings provenance; full schema validation before persistence
(fail-closed), refusal of an edit shadowed by the higher user layer, a
cross-process lock `<profile>.lock` with atomic writes, and a revision fence on
the entry snapshot or `options.expectedRevision`; `insert` only for the
sidecar's module (a foreign-module row cannot start), `remove` only for a row
listed by `insert`, a `disabled` row stores its config through `editRow`. The
sidecar receives `DSHR_CORDIS_ENTRY_ID` (`plugins.cordis[].name`). Tests:
`config_editor_mutations_layers_and_revisions`,
`config_editor_rows_migration_and_switched_off_rows`,
`config_editor_invalid_schema_fails_closed`,
`config_editor_refuses_newer_profile_documents`,
`config_editor_concurrent_writers_preserve_both_rows`,
`settings_clone_preserves_live_config_references`, the updated
`host_services_probe_matches_reference_contracts`; `cargo test -p dshr-cordis --test sidecar`.

Acceptable differences (they do not block FP-4): one module per sidecar (rows
belong to the sidecar's module), `profile.json` is the JSON equivalent of
`cordis.patch.yml` without JS expressions, the user settings layer is above the
profile layer; migrations are own document versions (the reference has no
migration API). Synchronised documents: `PLUGINS`, `TECH-DEBT`, `LIMITATIONS`,
`PARITY`, `COMPATIBILITY`, `README`.

| ID | Status | Evidence |
|---|---|---|
| FP-4 | closed | `crates/cordis/src/bootstrap.mjs` (`configEditor` profile engine instead of `supported: false`), `crates/cordis/src/lib.rs` (`DSHR_CORDIS_ENTRY_ID`), `crates/cordis/tests/sidecar.rs` (5 `config_editor_*` tests + the updated probe); the full `cargo test -p dshr-cordis --test sidecar` is green; `rg "supported: false" crates/cordis/src/bootstrap.mjs docs/PLUGINS.md` is empty |
| HS-1 | closed (t5 clarification) | `configEditor` is a mutating engine (see above); `sandboxPolicy`/`spillStore` and the explicit client-only service list are unchanged; the service matrix in `docs/PLUGINS.md`/`.en.md` is updated |
| CE-1 | closed (t5 clarification) | `settings` gained the `profile` layer between base and user and validates writes with it; DSH profile-patch rows and migrations are implemented by `configEditor`; the sidecar `settings.*` tests are green |

### t6 refresh: projection units, event log and thread RPC (2026-12-17)

Track t6 closed row FP-5. `crates/cordis/src/bootstrap.mjs` now implements the
reference `SessionProjectionRegistry`: `register(definition)` with
`key`/`stateSchema`/`stateVersion`/`init`/`apply`/`wire {viewSchema, view,
summary}`, `stateOf`/`readerFor`/`dispose` handles, key/version sharing and
rejection of incompatible versions/`summary`; built-in `sessionStats`/
`tokenUsage`/`turnOutline` units register through the same contract; reads
`snapshot`/`snapshotData`/`cachedSnapshot`/`summaryKeys`/`checkpoint`/
`restoreFloor`/`viewCheckpoint`/`restore`/`hydrate`. `onChanged`/
`onEventChanged` fire synchronously while the next live event is processed (a
feed frame or snapshot update): `apply` and the `Object.is` gate run before the
handler returns. The persisted projection cache writes checkpoint rows
`(ver, seq, val)` atomically to `<home>/cordis/projection-cache.json` v1 with
the lifecycle `createdAt`/`cwd`/`isSeeded`; a cold read starts from a valid row
and folds only the event suffix; the `sessionProjectionCache` service serves
`cachedSnapshot(header, keys?)`/`invalidate(id)`.

The server serves the redacted event log (`events` in the snapshot and the
`session.events` RPC: `seq`, DSH-like `type`, `at`, stable `turn_id`, ordinal,
bounded previews ≤50/120, tool/result metadata without content) and the full
thread RPC: `session.thread` (ancestors/children/lineage with every session's
events), `session.fork {origin}` (`side`/`rewind`) and `session.rewind` (a child
session with `origin: "rewind"`). The sidecar additionally serves
`sessions.eventLog`/`events`/`readEvents`/`thread` and
`session.readEvents`/`eventAt`/`snapshotEvents`/`seq`/`lastSeq`/
`inheritedEventCount`.

Tests: sidecar `projection_registry_drives_units_and_persists_cache`,
`session_thread_and_event_log_surface`, the updated
`session_projections_expose_turn_outline_threads_and_change_feeds` and
`real_deepseek_balance_usage_route_reads_session_projections`; server
`session_rpc_exposes_redacted_event_log_thread_and_origins` and the updated
`internal_session_snapshot_*` (privacy: no full prompts/messages/tool results
in the snapshot or RPC). Documents: `PLUGINS`, `API`, `LIMITATIONS`, `PARITY`,
`COMPATIBILITY`, `TECH-DEBT`, `FULL-PARITY-PLAN`.

| ID | Status | Evidence |
|---|---|---|
| FP-5 | closed | `crates/cordis/src/bootstrap.mjs` (projection registry, persisted cache, event-log/thread surface, synchronous `onChanged`), `crates/server/src/sessions_api.rs`/`turn_api.rs` (redacted `events`, `session.events`/`thread`/`fork`/`rewind`), `crates/session-jsonl/src/lib.rs` (`fork_with_origin`); sidecar/server tests are green; `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; conformance n=11 |
| TM-1 | closed (t6 clarification) | Full event-log/thread RPC (side/rewind origins, stable TurnIds), an arbitrary projection-unit registry, persisted projection cache and synchronous `onChanged` are implemented; privacy boundaries are preserved (bounded previews/metadata only) |

Acceptable differences: the sidecar receives edited events from the server
(full messages never exist in the sidecar); built-in `sessionStats`/`tokenUsage`
are summary keys and `turnOutline` is not; `session.rewind` creates a child
session with `origin: "rewind"` while the CLI `sessions rewind` still truncates
the journal in place.

### t7 refresh: server error localization (2026-12-17)

Track t7 closed row FP-9. `crates/server/src/errors.rs` adds the localization
middleware: the request language comes from the live `ui.language` (the same
merged config `/v1/config/ui` reports), the request is wrapped in a task-local
language; HTTP 4xx/5xx JSON keeps its legacy English `error` and gains stable
`code`/`message_key` plus a localized `message`; status-only responses get a
localized JSON body; nested market index errors get the same fields. The SSE turn
error now carries `{type:"error", code, message_key, message}` with localized
text; JSON-RPC keeps its numeric code and gains localized `error.message` and
`error.data.message_key`/`fallback`. The catalog in
`crates/i18n/src/server.rs` covers HTTP/API, plugin installation, market,
settings/models and turn errors; known messages are fully translated, unknown
validator details remain a fallback after the localized status prefix.
`DshrError`/`ToolError` and `--json` are unchanged. Web helpers
`get_json`/`post_json`/… display `message` with an `error` fallback; the Market
UI displays the localized source message.

Tests: `cargo test -p dshr-i18n` (ru/en catalog, stable codes, English
fallback); `crates/server/tests/localization.rs` (HTTP/API, plugin installation,
market, rate limit, JSON-RPC, SSE turn error; ru/en, stable `error`/codes, no
server-token leak); existing server/cli/web tests green. Documents: `API`,
`COMPATIBILITY`, `PARITY`, `TECH-DEBT`, `FULL-PARITY-PLAN`.

| ID | Status | Evidence |
|---|---|---|
| FP-9 | closed | `crates/server/src/errors.rs`, `crates/server/src/turn_api.rs`/`turn_runtime.rs` (SSE), `crates/i18n/src/server.rs`, `crates/web/src/ui/net.rs`; `cargo test -p dshr-server --test localization`; `cargo test -p dshr-i18n`; full `cargo test -p dshr-server` |
| AB-12 | closed (t7 clarification) | User-facing server errors are localized ru/en with a fallback; `DshrError`/`ToolError` and `--json` stay stable English machine formats |
| UX-1 | closed (t7 clarification) | Server error bodies are no longer an English boundary: `message` is localized, `message_key`/`code` are stable |

### t13 refresh: official bundles (2026-12-18)

All 30 entries of `@deepseek-ai/dsh-official-bundles` 0.3.0-rc.1 were
re-verified after t2/t4/t5/t6/t8/t9/t12/t16/t18. The client UI is no longer a
boundary (official shell + plugin frames/slots), so reasons now name the actual
residue: host services, session writes and `connection`, bundle-patch,
native/external runtimes and desktop-only frame forwarding. The catalog gained
`verified`, `verified_against`, `owner` and per-entry `verified`; `installable`
is true only with a non-empty install target; the API and Web UI show `owner`
and never show Install for an incompatible entry. The only compatible entry is
`@deepseek-ai/dsh-experimental-badge-skill-bundle` →
`@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`: real install into a clean home,
`serve` with `running: true`, MCP call `__dshr_skills` returned `dsh-badge`.
For the other 29 entries, pinned npm metadata and entry code were inspected;
timeline actually installs and, with the host adapters, reaches `apply` but
stops at `tools.guard` and then needs plugin-record writes and `connection`
RPC. Host adapters: real `@deepseek-ai/dsh-*` packages are preferred over
shims, `dsh-brand.brandNumber`, `@deepseek-ai/cordis` `Service` bridge,
`loader.entries()`, `ctx.reflect.provide`; conformance 11/11, `dshr-cordis` 30.

The full matrix with owners and `missing` is in
[reports/official-bundles-2026-12-18.en.md](reports/official-bundles-2026-12-18.en.md).
Tests: invariants for all 30 entries and refused installs in
`crates/server/tests/official_bundles.rs`, catalog unit tests in
`plugin_control.rs`; ru/en UI labels (`official_owner`), `dshr-i18n`, web
tests.

### compat-hardening team tracks (historical numbering)

| Track | Owner | Task |
|---|---|---|
| t2 | plugin-engineer | Safe installation from plugin market (preview, confirmation, http, lifecycle) |
| t3 | plugin-engineer | Full DSH compatibility of plugin market indexes (git indexes, validator, sorting) |
| t4 | plugin-engineer | DSH official bundles/recommendations |
| t5 | plugin-engineer | DSH host services and config engine |
| t6 | plugin-engineer | DSH thread model and sessionProjections |
| t7 | plugin-engineer | pnpm-compatible resolver, lifecycle scripts and native addons |
| t8 | client-engineer | Full DSH client runtime (C-full) |
| t9 | harness-engineer | Platforms, sandbox and signing |
| t10 | harness-engineer | Unified merged config for quality and ACP compaction |
| t11 | harness-engineer | Web/Desktop in clippy/fmt/CI gates |
| t12 | ui-engineer | Market UI: confirmation, filters, pagination, versions |
| t13 | ui-engineer | ru/en localization and screenshot refresh |
| t14 | architect | Documentation and compatibility matrix refresh |
| t15 | qa-reviewer | Final verification and integration acceptance |

### Coverage of the captain's previous audit items

| Item | Rows | Tracks |
|---|---|---|
| C-full / design-system / React context | CF-1…CF-6 | t8 |
| Host services / config engine / thread model | HS-1…HS-4, CE-1…CE-2, TM-1 | t5, t6 |
| pnpm resolver and lifecycle scripts | PK-1…PK-3 | t7 (UI confirmation — t2, t12) |
| Native addons | PK-4 | t7 |
| Market: git indexes | MK-1, MK-2 | t3 |
| Market: official bundles | MK-3 | t4 |
| Market: safety | MK-4, MK-5, PK-2 | t2, t12, t7 |
| Platforms / sandbox / signing | PL-1…PL-8; AB-4…AB-8 | t9 |
| Quality settings | QS-1…QS-3 | t10 |
| i18n / screenshots | UX-1…UX-3 | t13 |
| Web/Desktop gates | GT-1, GT-2 | t11 |
| Documentation | DOC-1…DOC-5 | t14 |
| Final verification | VF-1, PR-1 | t15 |

## Gap register: statement and criteria

t15 refresh (2026-12-16): every row CF-1…DOC-5 is closed by tracks t2–t14, and PR-1
and VF-1 are closed by t15 — evidence is in the "Closure status…" sections below;
no register row remains open. No external blockers remain: B1/B2 were removed by owner decisions, B3/B4/B7 are closed (the
"External blockers" table). The tables below preserve the original audit statement
of 2026-12-16 (dshr behavior at audit time); current behavior and evidence are in
the status sections and the dedicated documents
(LIMITATIONS/PLUGINS/COMPATIBILITY/TECH-DEBT/PARITY).

t1 refresh (2026-12-17): the audit of the section "Where full ends" opened rows
FP-1…FP-21 (the "t1 refresh" section above and
[FULL-PARITY-PLAN.en.md](history/FULL-PARITY-PLAN.en.md)). Overlapping rows CF-1, CF-2,
CF-3, CF-5, HS-1, TM-1, PK-1…PK-4, MK-3, PL-4, AB-6, AB-12 and UX-2 are
considered reopened until closed by tracks t2–t13; the status sections below
remain valid only as compat-hardening history.

### C-full, design-system and React context

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| CF-1 | Incomplete official design-system `@deepseek-ai/dsh-client-ui-*` | Every screen of the stock UI is built on official ui packages: primitives, theme and feature packages form one layer | 14 ui packages are vendored (`ui-chat`, `ui-context-menu`, `ui-conversation`, `ui-layout`, `ui-primitives`, `ui-react`, `ui-renderer`, `ui-responsive`, `ui-session`, `ui-shortcuts`, `ui-sidebar`, `ui-slots`, `ui-theme`, `ui-workspace`) plus `cordis`/`zod`; feature packages (`ui-settings`, `ui-plugin-manager`, `ui-models`, `ui-approval`, `ui-user-questions`, `ui-tool`, …) are missing; the main `/` is the Leptos shell, the official stack only runs at `/next` and `/conversation-probe?demo=shell` | compat/UX | `crates/server/assets/vendor/`, `crates/server/src/plugin_web.rs`, `crates/server/src/next_shell.rs`, `crates/web/src/main.rs`, `crates/cordis/src/client/bridge.js`, `docs/C-FULL-ACCEPTANCE.md`, `docs/PLUGINS.md` | A script/test compares the reference `packages/client/ui-*` list with `crates/server/assets/vendor/`: the difference is either empty or every missing entry has a recorded owner decision; every vendored package has a LICENSE, a checksum and an entry in `THIRD_PARTY_NOTICES.md`; `plugin-smoke` renders one representative screen per vendored feature package | — | t8 |
| CF-2 | No shared React context or shell state; plugin composition is limited | The DSH React shell holds shared context (theme, session, slots, services); plugins compose in one React tree and observe each other's updates | The main shell is Leptos; each plugin iframe runs its runtime in its own JS realm; only host-state (`theme`, `wide`, `session`, `sessions`), ownerProps and store seats cross the boundary; React Context is not shared between frames and plugins | compat | `crates/web/src/ui/slots.rs`, `crates/cordis/src/client/bridge.js`, `crates/server/src/next_shell.rs`, `crates/web/src/main.rs`, `docs/adr/040-react-client-half.md`, `docs/adr/042-c-full-phase.md` | The official React shell is the default; `plugin-smoke`: two plugins and an official slot observe one shell-context update from a single source (no local state copy in a frame); conformance n=11 without regressions; ADR-040/042 updated | — | t8 |
| CF-3 | Remaining SlotMap / owner-renderer / mounted-model work | The builtin renderer is a SlotMap entry; a plugin can shadow and capture builtin entries; the session mounted model is event-driven | Implemented: the 122-slot catalog, `SlotCore` rules, shadowing winners, `children`/deferred `inject`, the chain owner-renderer, the ownerProps callback bridge, store seats, `hoc` anchors; builtin capture is implemented by t3 (2026-12-17): built-in SlotMap entries of the frame (`conversation.chat.node` — 16 kinds at priority 0, `conversation.chat.reasoning.body` — priority 100) and capture via `slots.entries()`; the shell renders two core chat nodes as builtin while the cell is not shadowed; the mounted model is a DSH-shaped adapter over `/v1/sessions` + SSE, not the full DSH SlotMap | compat | `crates/cordis/src/client/bridge.js`, `crates/cordis/src/client/slot-catalog.json`, `crates/web/src/ui/slots.rs`, `crates/server/src/sessions_api.rs`, `docs/PLUGINS.md`, `docs/adr/042-c-full-phase.md` | Probe tests for every remaining item: core-node shadowing, builtin capture (implemented or explicitly accepted by the owner), mounted-model updates over events; the residual list in ADR-042 is empty or every line has an accepted decision; `plugin-smoke` and the `bridge` harness are green | — | t8 |
| CF-4 | The `dsh.client.runtime` and `dsh.client.host_modules` contracts are experimental | The client-half module contract is versioned and stable | Classic script (not ESM), the runtime executes in every frame, 8 MiB limit, no separate signature; two paths (own runtime or shared host runtime), React version pinned by the server (19.3.1) | compat/security | `crates/cordis/src/client/bridge.js`, `crates/server/src/plugin_web.rs`, `docs/PLUGINS.md`, `docs/adr/040-react-client-half.md` | The contract is versioned and described; compatibility tests for both paths; size, checksum and (where present) signature checks of the runtime artifact; a deprecation plan for the old path; `plugin-smoke` covers both paths | — | t8 |
| CF-5 | The official shell is not the stock one | The stock `apps/web`/desktop of DSH is the official React shell | Closed by t4 (2026-12-17): `/` and desktop serve the official React shell (layout/sidebar/workspace/conversation/chat plus dshr Settings/Plugins/Market panels); Leptos is the `/legacy` fallback; `/next` is an alias/probe; plugin frames/slots in the official shell — t16 (2026-12-17) | compat/UX | `crates/server/src/next_shell.rs`, `crates/web/src/main.rs`, `crates/server/src/lib.rs`, `crates/desktop/src/`, `docs/C-FULL-ACCEPTANCE.md` | `/` and the stock desktop routes serve the official stack; e2e on `/` (not on a probe route) checks official slots, chat view, composer and approval; or an owner decision with a route map and deadline | — | t8 |
| CF-6 | No automated visual parity gate | DSH has a visual reference; UI regressions are caught by comparison against it | `plugin-smoke` only has a non-blank 1280/mobile gate; reference comparison is a manual review; there is no screenshot regression gate | UX/process | `scripts/plugin-smoke.py`, `scripts/web-e2e.py`, `docs/screenshots/ui/`, `docs/UI-PARITY-MATRIX.md`, `docs/C-FULL-ACCEPTANCE.md` | Golden screenshots of the agreed screens in `docs/screenshots/ui/` and an automatic diff with a threshold (or a diff report) in `plugin-smoke`/`web-e2e`; or an owner decision with a manual checklist | — | t8 (baseline — t13) |

### Host services, config engine and thread model

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| HS-1 | Missing host services `sandboxPolicy`, `spillStore`, `configEditor`; `attachments`, `inputTriggers`, `directoryPicker`, `connection` are not provided by the sidecar | Plugins resolve these services via `ctx.get` and expect the reference contract | `crates/cordis/src/bootstrap.mjs` has no `sandboxPolicy`, `spillStore` or `configEditor` (no current contract); `attachments`/`inputTriggers`/`directoryPicker`/`connection` are client/shell services, the sidecar does not expose them | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/lib.rs`, `crates/server/src/plugin_control.rs`, `crates/server/src/sessions_api.rs`, `docs/PLUGINS.md` | For every service: the reference contract is implemented with a test on a real/probe plugin, or it is explicitly declared unsupported with a reason and without a TypeError; the service matrix in `docs/PLUGINS.md` is updated; conformance n=11 without regressions | — | t5 |
| HS-2 | Bridge services are a subset of the reference ones | The full DSH host-service set; plugins rely on their methods and events | `loader`/`profileContext` are honest stubs; `credentials`/`approval` are fail-closed; `subagents` is a registry only (no `start`/`startActivation`); `conversation` is a read-only synthetic log; `sessionPersistence`/`sessionQuery` are read-only; `skills`: `control.signal` is not passed, `invalidate()` is a no-op, per-agent providers are not bridged | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/skills_bridge.rs`, `crates/server/src/sessions_api.rs`, `docs/PLUGINS.md` | A contract test with the reference call shape for every item; where DSH semantics cannot apply (secrets/approval), a recorded policy and a fail-closed test; no conformance-plugin call yields a `TypeError`/missing method | — | t5 |
| HS-3 | Unknown host packages `@deepseek-ai/dsh-*` are not shimmed | Host packages are available to plugins as one contract | Only `dsh-tools`, `dsh-llm`, `dsh-error` and `dsh-brand` are shimmed; the rest give an explicit resolution error | compat | `crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/runtime/`, `crates/cordis/src/lib.rs`, `docs/PLUGINS.md` | An inventory of host packages against the reference and the conformance plugins; every package is either shimmed with a test or listed as "not supported" with a reason; installing a plugin with an unsupported package fails with a clear error before startup | — | t5 |
| HS-4 | `pluginManager` is a CLI facade, not a port of the pnpm manager | Upstream `PluginManager` is a pnpm engine: bundle patches, registry plans, `allowBuilds`, version exemptions | A facade `list`/`listBundles`/`status`/`setPluginEnabled`/`installBundle`/`removeBundle` over CLI operations; bundle patches, registry plans, `allowBuilds` and version exemptions are not reproduced | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/plugin_control.rs`, `crates/server/src/plugin_index.rs`, `crates/server/src/plugin_registry.rs`, `docs/PLUGINS.md` | The `pluginManager` contract is covered by tests: list/status/install/remove/toggle; `allowBuilds`/`pendingBuilds` go through the policy (see PK-2); bundle patches and registry plans are either implemented or explicitly declared an equivalent with a test; the `plugin-manager-probe` conformance is green | — | t5 (build policy — t7) |
| CE-1 | DSH config engine semantics are not reproduced | The DSH settings engine: schemas, layers, revisions, migrations; a plugin's `Config` is a namespace | `Config` registers as a settings namespace; layers defaults → base → user; numeric revision; legacy `settings.yaml` import; no full schema/layer/migration semantics or provenance | compat | `crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/manager/settings.rs`, `crates/cordis/src/settings_import.rs`, `crates/server/src/settings_api.rs`, `docs/PLUGINS.md`, `docs/CONFIG.md` | Contract tests for `register`/`describe`/`get`/`update`/`replace`/`mutate`/`watch`, the named `Config` export and migrations (or a documented equivalent with a test); layers and revisions match the reference; the `dsh-plugin-studio`/`dsh-plugin-debugging` UIs work | — | t5 |
| CE-2 | Browser `configForms` are in-memory; host forms are file-based; no live settings mirror | Settings forms and settings share one store with a revision | In a frame the form is in-memory (edits do not survive a reload); host halves use the file `<home>/cordis/config-forms/<entry>.json`; there is no live RPC settings mirror | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/config_forms.rs`, `crates/server/src/settings_api.rs`, `docs/PLUGINS.md` | Browser forms persist and survive a reload, or have a live mirror of the server store; two-writer, lock and revision-fence tests (409 on a stale revision) are green; conformance of settings plugins has no regressions | — | t5 |
| TM-1 | There is no full DSH thread model or full `sessionProjections` | DSH keeps a thread/turn model: `turnOutline`, thread history, projections for parent and child sessions, live updates | `sessions`/`sessionProjections` are built from a server snapshot (≤ 5 s) and the live `session-events` feed; only `sessionStats`/`tokenUsage` are exposed; there is no thread history or `turnOutline`; message content and prompts never leave the server; subagent sessions are independent | compat | `crates/server/src/sessions_api.rs`, `crates/cordis/src/bootstrap.mjs`, `crates/web/src/ui/sessions_sync.rs`, `docs/PLUGINS.md`, `docs/API.md` | Reference projection forms (`turnOutline`, thread history) are implemented/ported and pass conformance with a real plugin; parent/child history is available; live updates are event-driven; a privacy test confirms prompts/content do not leave beyond the allowed set; `docs/API.md` and `docs/PLUGINS.md` updated | — | t6 |

### t7 status: pnpm-compatible resolver, lifecycle and native addons (16.12.2026)

| ID | Status | Evidence |
|---|---|---|
| PK-1 | closed by an equivalent | The own resolver understands npm aliases (`alias@npm:target@range`, dependency `"alias": "npm:target@range"`; alias folder, target packument/tarball), rewrites `workspace:*`/`workspace:range` and transitive `link:`/`file:`/`portal:` to the registry; `PackageSpec::parse`/`manifest_spec`/display preserve the alias in the lock/wrapper. Top-level `file:`/`link:`/`git+` go to the legacy npm fallback (recorded contract). Tests: `installs_npm_aliases_under_their_dependency_name`, `installs_workspace_ranges_from_the_registry`, unit `npm_aliases_split_install_name_from_registry_target`, `workspace_specs_are_downgraded...`, `local_path_dependencies_fall_back...`; existing CAS/integrity/lock/offline tests are green. A transitive git dependency of a registry package returns an explicit error. |
| PK-2 | closed | Every path defaults to `npm_config_ignore_scripts=1`; the own resolver runs no install scripts. `dshr-npm::build_policy` keeps `<home>/cordis/build-policy.json` (`allowBuilds`: true/false/undecided), scans `preinstall`/`install`/`postinstall`, CLI `pending-builds`/`approve-builds`/`--approved-build`/`--allow-lifecycle-scripts`; approved scripts run directly with an npm-like env and `node_modules/.bin`, denied never run. `POST /v1/plugins/install` and market install return `pendingBuilds`/`approvedBuilds`, and `pluginManager.installBundle` forwards `approvedBuilds` (the old `allowBuilds` is an alias). Tests: `build_policy_records_pending_then_runs_only_approved_postinstall`, `legacy_file_fallback_is_safe_and_runs_only_approved_builds`, build_policy unit, server market command tests; the UI warning from t2/t12 is preserved. |
| PK-3 | closed by an equivalent | The legacy fallback checks `npm`/`git` (`ensure_tool`, clear missing-tool error), keeps `npm_config_ignore_scripts=1` and sets `npm_config_offline=true` for `--offline`, and derives the installed package name from the actual `package.json` (`installed_package_name`); `--name` is required only when the name cannot be derived. Tests: `legacy_file_fallback_is_safe_and_runs_only_approved_builds`, `missing_fallback_tool_has_a_clear_error`, `git_specs_keep_the_legacy_delegation_contract`; the own-resolver offline path is pinned by `offline_install_reuses_cached_metadata_and_store`. Offline contract: root git/file/link need npm/git and work offline only with a warmed npm cache; own resolver uses cached metadata/store. |
| PK-4 | closed | The sidecar starts Node with `--no-addons` by default; opt-in is `plugins.cordis[].allow_native_addons: true`, `--allow-native-addons` on `npm add` (writes the field), or `DSHR_ALLOW_NATIVE_ADDONS=1`. Installation detects `.node` files with a risk warning and enabled opt-in is logged. Tests: `native_addons_are_blocked_by_default_and_require_opt_in` (real Node codes `ERR_DLOPEN_DISABLED` vs attempted load), `native_addon_scan_detects_node_binaries`; `docs/LIMITATIONS`/`docs/PLUGINS` corrected. |

### t6 status: thread model and sessionProjections (16.12.2026)

| ID | Status | Evidence |
|---|---|---|
| TM-1 | closed by an equivalent with recorded boundaries (t6 clarification: the boundaries are lifted, see "t6 refresh") | `SessionHeader` gained optional `parent_session`/`origin`/`delegation_depth` (backward compatible via serde default); `SessionStore::create_child` links server/CLI subagent sessions (`origin: "subagent"`, depth = parent+1), and a fork references its source. The internal snapshot exposes `cwd`, `turn_outline` (reference `{turn, seq, prompt, response}` shape, ≤50/120 previews, response committed at `turn/end`), `last_seq`, `parent_session`, `origin`, `delegation_depth`, `root_session`; full prompts/messages/tool results never leave the server. Sidecar: `sessions.list/get` carry `header.parentSession/origin/delegationDepth` and `thread {parentSession, rootSession, origin, delegationDepth, children}`; `sessionProjections` implements `getProjections`/`snapshot`/`snapshotData`/`getProjectionsFromCache` → `{asOfSeq, values, meta}`, `summaryKeys()` (excluding `turnOutline`), `onChanged((session,key,value,seq))`, `onEventChanged((session,changes,seq))`; live `session-events` updates refresh projections and notify listeners. Tests: `internal_session_snapshot_exposes_turn_outline_and_thread_lineage` (including privacy), `session_projections_expose_turn_outline_threads_and_change_feeds`; `docs/API.md`/`.en.md` and `docs/PLUGINS.md`/`.en.md` updated. At compat-hardening time the boundaries were: arbitrary projection-unit registry/persisted projection cache, full event-log/thread RPC, and synchronous `onChanged` during the event are not ported; live updates arrive on the nearest feed event (≤ feed interval). Those boundaries are lifted since t6. |

### t5 status: host services and config engine (16.12.2026)

| ID | Status | Evidence |
|---|---|---|
| HS-1 | closed (t5 clarification: `configEditor` is now a mutating engine, see "t5 refresh") | `bootstrap.mjs` provides `sandboxPolicy` (`defaultMode`/`workspaceRoot`/`additionalWritableRoots`, `resolve`, `registerWritableRoot`, `overrideOf`; enforcement stays in the Rust host), `spillStore` (`saveText` → private file, `locator`/`bytes`/`retrievalHint`), and `configEditor` (contract methods and a reason-carrying rejection instead of a TypeError at compat-hardening time; a full profile engine since t5). Client-only `attachments`/`inputTriggers`/`directoryPicker`/`connection` are named in `ctx.dshr.unsupportedServices`/`ctx.unsupportedServices`; `ctx.get` → undefined and `ctx.inject` skips. Service matrix updated in `docs/PLUGINS.md`/`.en.md`; test `host_services_probe_matches_reference_contracts`. |
| HS-2 | closed within t5 scope with recorded boundaries | The `skills` control now passes `signal` and a working `invalidate()` (drops the cached provider; `skills_control_passes_signal_and_invalidate_rebuilds_provider`); `loader`/`profileContext` remain stubs, `credentials`/`approval` are fail-closed, `subagents` is a registry without `start` (by design), and read-only `conversation`/`sessionPersistence`/`sessionQuery` plus per-agent skill providers are documented in the matrix; existing sidecar/manager conformance tests are green. |
| HS-3 | closed | Shims: `dsh-tools`, `dsh-llm`, `dsh-error`, `dsh-brand`, `dsh-skill` (the last is tested by import in `host_services_probe...`); the reference 0.3.0-rc.1 inventory and reasons for unshimmed families (`client*`, `mcp*`, `host*`, `api*`, `typert*`, management packages) are recorded in `docs/PLUGINS.md`; an unknown package produces an explicit resolution error and incompatible official entries are blocked by the catalog. |
| HS-4 | closed by an equivalent (build policy — t7) | `pluginManager.list`/`listBundles({names})` return a BundleInfo-compatible array with the `names` filter and `name/package/official/availability/version/enabled/installed/optional/removable/rows` fields; HTTP errors preserve `error`/`body`; `plugin-manager-probe` checks list/toggle/listBundles. The DSH pnpm manager (bundle patches, registry plans, version exemptions) is replaced by the `dshr plugin npm add` CLI path — the equivalent is documented; `allowBuilds` is only forwarded and `pendingBuilds`/script policy belong to t7 (PK-2). |
| CE-1 | closed by an equivalent (t5 clarification: the `profile` layer and a working `configEditor` were added) | `settings`: `register/describe/get/update/replace/mutate/watch`, layers schema defaults → base → profile → user, numeric revision, provenance (`value/base/profile/user/revision/applies`), full-schema validation before persistence, legacy `settings.yaml`; tests `settings_service_resolves_and_persists`, `settings_control_tool_lists_and_updates`, `settings_reject_invalid_schema_writes_and_support_replace_mutate`, `plugin_config_is_a_settings_namespace`. DSH profile-patch rows and migrations are the `configEditor` equivalent (TECH-DEBT); the reference has no migration API. |
| CE-2 | closed (confirmed by tests) | Browser `configForms` is a view of the server store relayed through the shell (`config-form-read/mutate`), files `<home>/cordis/config-forms/<entry>.json`, shared lock and revision fence; tests `config_forms_persist_with_a_revision_fence`, `config_forms_wait_for_the_writer_lock`, `config_forms_address_scoped_entries`, sidecar `config_forms_adopt_external_writes_and_share_the_lock`, bridge harness configForms. |
| TM-1 | outside t5 — t6 | The thread model and full `sessionProjections` remain the t6 task. |

### pnpm resolver, lifecycle scripts and native addons

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| PK-1 | The resolver does not support all npm/pnpm specs | pnpm/DSH resolve `npm:` aliases, git specs, `workspace:`, `file:`/`link:` and ranges in transitive dependencies | The own resolver understands registry names, ranges and dist-tags; rewrites `workspace:*`/`^`/`~` and `link:`/`file:`/`portal:` to registry latest with a WARN; rejects `npm:` aliases and git specs in dependencies | compat | `crates/npm/src/lib.rs`, `crates/npm/src/install.rs`, `crates/npm/src/registry.rs`, `crates/cli/src/plugin_cmd.rs`, `docs/PLUGINS.md` | Install tests with fixture specs: an `npm:` alias, a git dependency, `workspace:<range>`, `file:`/`link:`; the resolver resolves them (or explicitly delegates under a recorded contract); CAS/integrity/lock have no regressions; `dshr plugin npm add` is green for these specs without manual edits | — | t7 |
| PK-2 | Lifecycle scripts are not silenced on every install path; no `pendingBuilds`/`approvedBuilds` policy | pnpm/DSH does not run build scripts without explicit approval (`allowBuilds`/`pendingBuilds`) | The own resolver runs no scripts; the legacy `npm install` path (`file:`/git+/npm-string) runs them by default; there is no build-script approval policy | security | `crates/cli/src/plugin_cmd.rs`, `crates/npm/src/install.rs`, `crates/server/src/plugin_index.rs`, `crates/web/src/plugin_market_index.rs`, `docs/PLUGINS.md` | On every install path (own resolver, legacy npm, market) `npm_config_ignore_scripts=1` is the default; scripts run only after an explicit opt-in with a warning; a test: a package with a `postinstall` marker does not create the file without confirmation and creates it with confirmation; the market UI shows the warning | — | t7 (UI/confirmation — t2, t12) |
| PK-3 | `file:`/`git+` and npm-string specs depend on the system `npm`/`git` | pnpm/DSH installs git/file specs with its own engine, no system npm | `PackageSpec::parse` hands these specs to `npm_add_legacy`, which invokes the system `npm` (`DSHR_NPM`) in `install_dir` | compat | `crates/cli/src/plugin_cmd.rs`, `crates/npm/src/install.rs`, `docs/PLUGINS.md` | The resolver handles git/file specs itself, or the fallback stays under a recorded contract: `npm`/`git` presence checks, a clear error, a safe environment (see PK-2), a test for a missing `npm` and a successful-install test; offline behavior documented | — | t7 |
| PK-4 | Native addons: there is no policy for loading `.node`/N-API modules | pnpm/DSH allows native addons through approved builds; unapproved ones do not run | The sidecar launches Node without restrictions: `.node`/N-API loads by default; the documentation still says "dlopen is closed" | security | `crates/cordis/src/lib.rs`, `crates/cordis/src/manager/mod.rs`, `crates/cordis/src/runtime/`, `crates/cli/src/plugin_cmd.rs`, `docs/LIMITATIONS.md`, `docs/PLUGINS.md` | An explicit policy: native addons are denied by default or require an opt-in with a risk check; a `.node` fixture test (blocked without opt-in, loaded with it); conformance n=11 without regressions; documentation fixed | — | t7 |

### Plugin market: indexes, official bundles, safety and UI

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| MK-1 | Market indexes have no git-source support | DSH format-1 sources allow `git+https`/`git+ssh` (fetching JSON from a repository with ref/path, timeouts, cache) | `normalize_index_url` accepts only `http://`/`https://`; git+https/git+ssh index addresses are rejected | compat | `crates/server/src/plugin_index.rs`, `crates/server/tests/plugin_index.rs`, `crates/server/src/lib.rs`, `docs/PLUGINS.md`, `docs/API.md` | Tests: a local HTTP index, a local git index (ref + path), a real public format-1 index, negative cases; git-index fetching with a timeout and cache, no credential leakage; API/UI can add a git source | B5 (no official index; a live test needs a public/local stand) | t3 |
| MK-2 | The validator/format and sorting are not complete against every reference rule | Format 1: localized fields, metadata (`categories`/`labels`/`sortKeys`), sources, engines, `publishTimestamp`, icons, limits; sorting by `sortKeys`, filters, installing any version | The validator covers format/title/plugins/versions/source/engines/publishTimestamp/icons/metadata; `engines.dsh` is checked only as a non-empty string; `sortKeys` are validated but not used for sorting; category/label filters exist in the API but not in the UI; there is no live public index or a full negative-case suite | compat | `crates/server/src/plugin_index.rs`, `crates/server/tests/plugin_index.rs`, `crates/web/src/plugin_market_index.rs`, `docs/PLUGINS.md`, `docs/API.md`, `crates/server/ui/openapi.json` | Sorting by declared `sortKeys`, filters and pagination in the API/UI; `engines.dsh` checked as advisory against the DSH API profile (never blocks install; a capability block is a clear `400` refusal without `force`); tests on a real public format-1 index and a negative suite (error paths named); `docs/PLUGINS.md`/`API.md`/OpenAPI updated | B5 | t3 |
| MK-3 | No compatibility with DSH official bundles and recommendations | DSH ships official optional/on-demand bundles and `plugin-recommendations`; installation checks compatibility | dshr has no official bundle/recommendation list; the API/UI neither shows nor installs them | compat | `crates/server/src/plugin_index.rs`, `crates/server/src/plugin_control.rs`, `crates/web/src/plugins_dialog.rs`, `crates/web/src/plugin_market_index.rs`, `docs/PLUGINS.md`, `docs/API.md` | The API/UI expose the official optional/on-demand records, show compatibility and install compatible npm packages; incompatible C-full bundles are explicitly marked with a reason; tests for listing/installing/marking; known-incompatible packages are not installed | — | t4 |
| MK-4 | Market install has no preview/confirmation; http indexes are allowed without opt-in | DSH shows the selected package/version/source and warns about lifecycle scripts; installation requires confirmation; http sources are a deliberate choice | `POST /v1/plugins/market/install` immediately starts the install (invokes `dshr plugin npm add`); there is no `preview` or mandatory confirmation flag; http indexes are accepted like https; the UI installs the default version with no dialog | security/UX | `crates/server/src/plugin_index.rs`, `crates/server/tests/plugin_index.rs`, `crates/web/src/plugin_market_index.rs`, `crates/cli/src/plugin_cmd.rs`, `docs/PLUGINS.md`, `docs/API.md` | A new preview endpoint with `name`/`version`/`source`/`spec`/`registry`/`commit` and a lifecycle warning; install is rejected without an explicit confirmation flag (test); http indexes are disabled by default with an explicit `plugins.allow_insecure_market_indexes` and a warning; the UI shows a confirmation dialog | — | t2 |
| MK-5 | The Market UI does not match the DSH scenario | DSH UI: category/label filters, pagination, version picker, loading/error states | The UI only has search and an Install button for `defaultVersion`; no filters, pagination, version picker, confirmation or error states | UX | `crates/web/src/plugin_market_index.rs`, `crates/web/src/plugins_dialog.rs`, `scripts/web-e2e.py`, `docs/screenshots/ui/`, `docs/PLUGINS.md` | Category/label filters and pagination work; version selection from the list; a confirmation dialog with source/version/script risk; http warning/blocking; `web-e2e`: click Install → confirm → install/error; the web build is green | — | t12 |

### Platforms, sandbox and signing

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| PL-1 | Windows: `--network allow` is rejected fail-closed | The sandbox policy supports explicit network permission | `WindowsBackend::confine` and `__sandbox-exec` answer `network access is not supported …` (exit 125) before building the AppContainer | compat/security | `crates/cli/src/sandbox_exec/windows.rs`, `crates/sandbox/src/lib.rs`, `crates/cli/src/sandbox_cmd.rs`, `docs/LIMITATIONS.md`, `docs/WINDOWS.md` | Either `--network allow` is implemented on Windows (AppContainer capability) and verified on a Windows host, or an owner decision is recorded with an explicit refusal test and reflected in `doctor`; `LIMITATIONS`/`WINDOWS` synchronized | B7 (a Windows host is needed for network verification; a local VM exists) | t9 |
| PL-2 | Windows AppContainer: ACL setup cost grows with the tree | The sandbox runs commands in the working tree with no dedicated copy | A direct run on a repository with `target/` costs ~1.2–1.7 ms/file on every call; `dshr sandbox create` (a clone/copy without heavy directories) is recommended; no persistent helper | compat | `crates/cli/src/sandbox_exec/windows.rs`, `crates/cli/src/sandbox_cmd.rs`, `docs/LIMITATIONS.md`, `docs/WINDOWS.md` | Either a persistent helper/other mechanism keeps setup within a budget (e.g. < 1 s on 2000 files) and is verified by a test/benchmark, or the boundary is explicitly accepted with a reproducible measurement and the `sandbox create` instruction | B7 | t9 |
| PL-3 | Linux: Landlock ABI v3 is required; `ioctl` is uncovered | The DSH sandbox uses the available Landlock/seccomp rights | On kernels 5.13–6.1 the helper returns a fail-closed error; ABI v3+ (REFER/TRUNCATE) is mandatory; `ioctl` (ABI v5, 6.10+) is out of scope; `network: deny` additionally blocks io_uring | compat/security | `crates/cli/src/sandbox_exec/linux.rs`, `crates/sandbox/src/lib.rs`, `docs/LIMITATIONS.md`, `docs/TECH-DEBT.md` | Tests for ABI v3+ on an Ubuntu host (truncate/symlink escape, DENIED inside), a fail-closed test on an old ABI; `ioctl` coverage is implemented or documented as a boundary; `LIMITATIONS` updated | B7 (for `ioctl` a host with ABI v5 is needed) | t9 |
| PL-4 | Secret read-scope (closed by t10) | DSH restricts reads with its sandbox policy | **Closed by t10 (2026-12-17):** `sandbox.read_scope: protected` by default; Seatbelt — `(allow file-read*)` plus explicit `deny` for paths and name regexes; Landlock — allow-list of system/caches/workspace with directory splitting; AppContainer — allow-list plus deny ACLs in granted roots; `unrestricted` is an explicit opt-out. Secrets (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, …) are closed; caches/tools/workspace stay readable. Residual boundaries — LIMITATIONS §2.3; report [reports/read-scope-2026-12-17.md](reports/read-scope-2026-12-17.en.md) | security | `crates/sandbox/src/lib.rs`, `crates/config/src/lib.rs`, `crates/cli/src/sandbox_exec/{linux,windows}.rs`, `docs/LIMITATIONS.md`, `docs/SECURITY.md` | A read policy protects secrets while preserving caches/tools; macOS/Linux/Windows; fail-closed/opt-out; escape/legitimate-path tests; docs updated | — | t10 |
| PL-5 | Windows Authenticode signing is not performed | Official DSH builds are signed | The pipeline signs exe and NSIS when `WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD` are set; without secrets artifacts are unsigned and SmartScreen warns. SignPath Foundation declined the application on 2026-12-16 (insufficient public visibility); a paid subscription/certificate is not planned (personal use) | process/security | `.github/workflows/release.yml`, `scripts/sign-windows.ps1`, `scripts/package-windows.ps1`, `packaging/windows/dshr.nsi`, `docs/SIGNING.md`, `docs/WINDOWS.md`, `docs/RELEASE.md` | Owner decision 2026-12-17: Windows signing is not planned; the pipeline stays optional; integrity via `SHA256SUMS`, provenance, source build | — (B1 removed) | t9 |
| PL-6 | macOS: ad-hoc signing without notarization | Official DSH builds are Developer ID signed and notarized | `.app` is ad-hoc signed; Developer ID/notarization are not planned (owner decision 2026-12-17, personal use); the optional pipeline (`APPLE_*`/`DSHR_CODESIGN_IDENTITY`, `scripts/notarize-app.sh`) stays for a decision change | process/security | `.github/workflows/release.yml`, `scripts/notarize-app.sh`, `scripts/package-desktop.sh`, `docs/SIGNING.md`, `docs/RELEASE.md` | Owner decision recorded (ad-hoc, not planned); pipeline remains testable via dry-run | — (B2 removed) | t9 |
| PL-7 | Windows: the Node runtime pack (closed in t9) | DSH ships/boots its own Node runtime | `ensure_node` auto-downloads Node 24.21.0 on macOS/Linux/Windows (Windows — a `.zip` with `node.exe` at the root; `win-x64`/`win-arm64` pins); without `curl`/network it warns and falls back to the system `node`; `runtime install` supports zip packs manually | compat | `crates/cordis/src/runtime/node.rs`, `crates/cordis/src/runtime/mod.rs`, `crates/cli/src/runtime_cmd.rs`, `docs/PLUGINS.md`, `docs/WINDOWS.md` | Closed: `pinned_node_covers_desktop_platforms` checks both Windows platforms, `download_pack_installs_a_zip_pack_with_its_own_bin` covers the zip path; no-Node/no-network behaviour described in PLUGINS/WINDOWS; a live Windows check is B7 | B7 | t9 |
| PL-8 | The Windows desktop window is not launched in CI | DSH verifies its desktop on Windows | CI checks installer build, PE header, silent install/uninstall; the Tauri window itself is not launched on Windows in CI | process | `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/package-windows.ps1`, `docs/WINDOWS.md`, `docs/LIMITATIONS.md` | A Windows GUI smoke (window/page launch) in CI or on a dedicated Windows stand with a recorded report; or an explicit owner boundary with a manual checklist in `WINDOWS.md` | B3 | t9 (report — t15) |

### Quality settings

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| QS-1 | Server `effective_quality` reads only the user layer; the CLI reads merged config | DSH applies one effective config (defaults/profile/bundle/user) in the CLI and in the server/UI | `effective_quality` reads only `read_user_config`; `serve` takes `max_steps`/`max_tokens` from CLI arguments and `output_limit` from merged config at startup; `dshr run`/ACP limits come from `agent_limits::resolve` over merged config; with `agent.*` in a profile/bundle, CLI and server values diverge | compat | `crates/server/src/settings_api.rs`, `crates/server/src/lib.rs`, `crates/cli/src/serve_cmd.rs`, `crates/cli/src/agent_limits.rs`, `crates/server/tests/quality_settings.rs`, `docs/QUALITY.md`, `docs/CONFIG.md` | The server `effective_quality` reads merged config (defaults → profile → bundle → user) with revisions; a test: the same config (profile/bundle) yields the same `agent.*`/`tools.output_limit_chars` in the CLI and the server; `docs/QUALITY.md`/`CONFIG.md` updated | — | t10 |
| QS-2 | ACP ignores `config.agent.compaction` | The ACP session applies the configured compaction | `AcpServer` builds `AgentConfig` with `compaction: Some(CompactionConfig::default())`; `AcpConfig` has no compaction field; `config.agent.compaction` is not propagated | compat | `crates/acp/src/lib.rs`, `crates/cli/src/acp_cmd.rs`, `crates/cli/src/agent_limits.rs`, `docs/CONFIG.md`, `docs/API.md` | `AcpConfig` carries `compaction` from `config.agent.compaction`; a test: the configured threshold/keep_last/max_summary reach the ACP agent; ACP e2e/unit tests are green | — | t10 |
| QS-3 | The Quality API has no revision fence | The Models/providers APIs are revision-protected; the UI handles 409 | `GET/POST /v1/config/quality` neither returns a revision nor accepts an expected revision; `set_quality_config` writes the user layer under a lock without a stale-revision check (last-writer-wins) | compat/security | `crates/server/src/settings_api.rs`, `crates/server/src/lib.rs`, `crates/server/tests/quality_settings.rs`, `crates/web/src/quality_settings.rs`, `crates/server/ui/openapi.json`, `docs/API.md` | `GET /v1/config/quality` returns `revision`; `POST` with a stale revision → 409; the UI handles the conflict (refresh/retry); stale/valid fence tests; OpenAPI/API docs updated | — | t10 |

### i18n, localization and screenshots

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| UX-1 | Web UI: the default language is ru, while shell strings are English | The DSH UI is consistently localized | `ui.language` defaults to ru, but `dshr-i18n` covers Models and the CLI/TUI; Quality, Market, Settings, Plugins and errors in `crates/web` are hard-coded English | UX | `crates/i18n/src/lib.rs`, `crates/web/src/quality_settings.rs`, `crates/web/src/plugin_market_index.rs`, `crates/web/src/settings_dialog.rs`, `crates/web/src/plugins_dialog.rs`, `crates/web/src/shell_settings.rs` | All screens/strings touched by this work (Quality, Market, Settings, Plugins, errors) are localized via `dshr-i18n` ru/en; switching the language updates them without a reload; a test/grep for untranslated keys; or an explicit owner decision plus fixing the contradiction with the ru default | — | t13 |
| UX-2 | Desktop: the tray is translated, native windows are not | DSH Desktop is localized | `crates/desktop/src/i18n.rs` translates only tray/menu strings; the Settings window HTML, recovery window and update messages are English | UX | `crates/desktop/src/i18n.rs`, `crates/desktop/src/settings.rs`, `crates/desktop/src/recovery.rs`, `crates/desktop/src/updates.rs`, `docs/DESKTOP.md` | Native desktop windows (Settings, Recovery, updates, errors) use ru/en per `DSHR_DESKTOP_LANG`/locale; a test for key strings; `docs/DESKTOP.md` reflects the languages | — | t13 |
| UX-3 | Screenshots are stale/incomplete | DSH UI documentation shows current screens | Most `docs/screenshots/ui/*` were captured on 2026-12-08 (before Settings → Quality, Market and the new settings; `official-shell` — 2026-12-13); there are no Quality, Market or Connection screenshots; README has no baseline links | UX/process | `docs/screenshots/`, `docs/QUALITY.md`, `docs/DESKTOP.md`, `README.md`, `docs/PLUGINS.md`, `scripts/plugin-smoke.py` | Screenshots of Settings, Quality, Market and Connection are retaken and updated (1440×900 and 1280×800, light/dark per the agreed list), documentation links updated; screenshots match the current UI; `check-doc-pairs` is green | — | t13 |

### Web/Desktop gates

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| GT-1 | `crates/web` is outside the workspace: clippy/fmt do not run | The web part is built and checked by the shared CI | `crates/web` is excluded from the `Cargo.toml` workspace; `scripts/check.sh` runs only tests + a wasm check; the CI `web` job runs tests + a wasm check; clippy/fmt do not run for web, which has 4 clippy warnings and formatting drift | process | `Cargo.toml`, `crates/web/Cargo.toml`, `scripts/check.sh`, `.github/workflows/ci.yml`, `crates/web/src/`, `docs/DEVELOPMENT.md` | `cargo clippy --manifest-path crates/web/Cargo.toml --all-targets -- -D warnings` and `cargo fmt` for web are added to `scripts/check.sh` and CI (macOS/Ubuntu); the 4 existing warnings are fixed; `docs/DEVELOPMENT.md` describes the gate; a regression is caught | — | t11 |
| GT-2 | `crates/desktop` is outside the workspace: clippy/fmt do not run | The desktop part is built and checked by the shared CI | `crates/desktop` is a separate workspace with its own lockfile; `check.sh` runs tests + fmt (macOS only), no clippy; the CI desktop job runs tests only, no clippy/fmt | process | `crates/desktop/Cargo.toml`, `scripts/check.sh`, `.github/workflows/ci.yml`, `crates/desktop/src/`, `docs/DEVELOPMENT.md` | `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets -- -D warnings` and fmt-check are added to `check.sh` and CI (macOS); `docs/DEVELOPMENT.md` describes the gate; zero warnings | — | t11 |

### Documentation and process

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Readiness criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| DOC-1 | `LIMITATIONS` §2.4 contradicts the code and itself | DSH documentation is the source of the contract | `docs/LIMITATIONS.md` §2.4 still says "there is no own npm resolver/CAS or lock file", "native addons: `dlopen` is closed", "`registerUpgrade` is not supported in the sidecar", while the same section above says "supported since C1.5/C4.2" and the code and TECH-DEBT say otherwise | process | `docs/LIMITATIONS.md`, `docs/LIMITATIONS.en.md`, `docs/TECH-DEBT.md`, `docs/PLUGINS.md`, `docs/PARITY.md` | §2.4 is rewritten to "current state"; an `rg` for the listed phrases finds no contradictions; the bilingual pair is updated and `check-doc-pairs` is green | — | t14 |
| DOC-2 | `PLUGINS` describes the npm resolver and C1 routes incorrectly | — | The "npm resolver and content-addressed store" section claims "does not invoke npm" and "`workspace:`/`link:`/`file:` are rejected", although `install.rs` rewrites them and `file:`/`git+` go through legacy `npm`; the C1 section still says "no SSE/WebSocket/streaming", conformance says "`dsh-skills-manager` crashes" and still lists `/v1/runtime/react-18.3.1.js` | process | `docs/PLUGINS.md`, `docs/PLUGINS.en.md`, `docs/LIMITATIONS.md`, `docs/CONFORMANCE.md`, `docs/CONFORMANCE.en.md` | Every statement about the resolver/lock/CAS/lifecycle matches `crates/npm` and `crates/cli/src/plugin_cmd.rs`; the conformance table is synchronized; links and the pair are valid | — | t14 |
| DOC-3 | Divergence on the React version and design-system status | — | `PLUGINS` (the C-lite section, host_modules and the tail) mentions React 18.3.1/a partial shim, while `COMPATIBILITY`/`LIMITATIONS` mention React 19.3.1 and vendored official packages | process | `docs/PLUGINS.md`, `docs/LIMITATIONS.md`, `docs/COMPATIBILITY.md`, `docs/TECH-DEBT.md`, README links | One React/runtime version and one design-system status across all documents; the `/v1/runtime`/manifest is checked against the docs; the EN/RU pair is in sync | — | t14 |
| DOC-4 | Reference version and counter drift | — | `LIMITATIONS` names reference `0.2.3-alpha.4`, `PARITY` — `0.2.2-rc.3`, `C-FULL-SPEC` — `39163dd`; test/commit/ADR counters differ between files | process | `docs/PARITY.md`, `docs/LIMITATIONS.md`, `docs/C-FULL-SPEC.md`, `README.md`, `docs/TECH-DEBT.md` | One source for the reference version (recorded in one place and referenced) and counters; `rg` finds no old values; the README ADR table matches `docs/adr` | — | t14 |
| DOC-5 | The compatibility matrix and references are not updated for the implementation | — | `COMPATIBILITY`/`PLUGINS`/`QUALITY`/`CONFIG`/`API`/OpenAPI/`DEVELOPMENT` contain both stale and ahead-of-code statements (Quality = user layer, old ownerProps limits, npm/i18n/signing statuses) | process | `docs/COMPATIBILITY.md`, `docs/PLUGINS.md`, `docs/QUALITY.md`, `docs/CONFIG.md`, `docs/API.md`, `crates/server/ui/openapi.json`, `docs/DEVELOPMENT.md`, `docs/DESKTOP.md` | After t2–t13 are implemented, documentation does not contradict the code: statuses updated, external blockers and accepted boundaries recorded, OpenAPI matches routes; `check-doc-pairs`, link checks and a targeted `rg` for old wording | — | t14 |
| PR-1 | Local live gates silently skip when Chrome/Node are missing (exit 0) | DSH CI requires live integrations | `scripts/web-e2e.py`/`plugin-smoke.py` exit 0 when Chrome/Node are missing; CI sets `DSHR_REQUIRE_LIVE=1` (skip → fail), while local `check.sh` may pass without a browser | process | `scripts/web-e2e.py`, `scripts/plugin-smoke.py`, `scripts/check.sh`, `.github/workflows/ci.yml`, `docs/DEVELOPMENT.md` | A local skip always prints a clear reason and the list of skipped checks; `DSHR_REQUIRE_LIVE=1` is documented and used by CI; the `check.sh` report distinguishes pass/skip; CI jobs stay blocking | B6 | t15 |
| VF-1 | There is no final verification of the result | — | After t2–t14, the gates have not been run in one pass yet | process | `docs/COMPATIBILITY-GAPS.md`, QA report (task t15) | Run: `cargo test` (workspace/server/cli/config/prompt/agent), clippy/fmt including web/desktop, `check-doc-pairs`, `audit-unwraps`, `web-e2e`/`plugin-smoke`, conformance/real-index tests, preview/confirm/lifecycle checks and quality hot-reload; every red is recorded as an external blocker with an exact cause and owner; results and residual blockers written down | B1–B7 | t15 |

## Closure status of t2, t3, t4 and t12 (plugin market and UI, 2026-12-16)

Gaps MK-1…MK-5 are closed (PK-2 is in the t7 section). External blocker B5 is
removed: t3 ran the public format-1 index `https://cdn.dsh.so/market/index.json`
(16,687 plugins) and local HTTP/git stands.

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| MK-1 | Closed (t3) | Git indexes `git+https`/`git+ssh`/`git+file` with `?path=&ref=` (branch or 40-hex SHA); rejection of credentials/fragment/extra options; `git fetch --depth 1 --filter=blob:none --no-tags` into a temporary bare repo, regular-file-only read (`ls-tree`/`cat-file`), command/operation timeouts, 16 MiB limit, shared 5-minute cache; `GIT_*` scrubbing, protocol allowlist, no prompts/hooks/fsmonitor. Tests: local HTTP, local git ref+path, public index (16,687), negative cases. API/UI accept a git source | — |
| MK-2 | Closed (t3) | The validator mirrors `@deepseek-ai/dsh-plugin-market-index`: localized ids, null semantics, metadata categories/labels/sortKeys, source/commit/URL, icons (`data:` ≤32 KiB, https; on git — https/data only), integer `publishTimestamp` range, `engines.dsh` node-semver. Search/sorting: `sort=index/relevance/published/<sortKey>/key:<id>`, `direction`, `labels`/`all`, `nextOffset`, DSH-shaped metadata; per-version `install`/`compatibility` (DSH API profile `0.3.0-rc.4`, statuses `declared-compatible`/`advisory-mismatch`/`unknown`/`capability-blocked`), `defaultVersion` excludes only blocked versions; an `engines.dsh` mismatch is advisory (not blocking), `400` only for a capability block without `force:true` (updated when the DSH API profile was introduced) | — |
| MK-3 | Closed (t4) | A catalog of 30 official entries from `@deepseek-ai/dsh-official-bundles` 0.3.0-rc.1 (21 optional + 2 on-demand + 7 connectors; en/ru, experimental/hidden); `GET /v1/plugins/official` and `/v1/plugins/recommendations`, `POST /v1/plugins/official/install`; only `@deepseek-ai/dsh-experimental-badge-skill-bundle` → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1` is compatible, the rest are `compatible:false` with `reason`/`missing` and no Install; generic install and `/v1/plugins/official/install` still reject known-incompatible names; market shows them as `capability-blocked` (preview 200, install 400 without `force:true`, with `force:true` it reaches the installer); UI Official DSH bundles section; `official_bundles` tests | — |
| MK-4 | Closed (t2) | `POST /v1/plugins/market/preview` returns name/version/source/spec/npm_spec/registry/commit + a lifecycle warning; `install` without `confirm:true` → 400; http indexes are rejected by default (`Config::validate` and every market endpoint, `insecure` in the list) and enabled only by `plugins.allow_insecure_market_indexes:true`; the npm fallback sets `npm_config_ignore_scripts=1` and runs scripts only with `confirm:true` + `allow_lifecycle_scripts:true`; CLI `--allow-lifecycle-scripts`; UI dialog/checkbox/warning; docs/API/CONFIG/OpenAPI updated | — |
| MK-5 | Closed (t12) | Market UI: preview + confirmation dialog (package/version/source/spec/registry/commit, warning, scripts opt-in), category/label filters, sorting (index/relevance/published/sortKeys + direction), pagination 10/20/50/100 ("Showing X–Y of N"), version selection with advisory `engines.dsh`-mismatch marking (Install stays enabled) and Install blocking only for a capability block with an explicit "Install anyway" (`force:true`), loading/error/empty states, http warning and add blocking; `MarketLabels` ru/en; web-e2e 130/130 (22 Market checks: installing 1.0.0 and the missing-package error); screenshots `dshr-market-*.png`; PLUGINS RU/EN; dist rebuilt | — |

## Closure status of t14 (documentation, 2026-12-16)

| ID | Status | Evidence |
|---|---|---|
| DOC-1 | Closed | `docs/LIMITATIONS.md` §2.4 rewritten to the current state (host half, resolver/CAS/lock, lifecycle/native addons, host services, client half, thread/projections, market) and §10 "Summary"; removed "there is no own npm resolver/CAS or lock file", "native addons: dlopen is closed", "registerUpgrade is not supported", "React 18.3.1", "there is no SSE", "crashes on initialization"; §2.7 clarifies the two reference pins; the EN mirror is in sync |
| DOC-2 | Closed | `docs/PLUGINS.md`: the opening "does not call npm" statement is qualified (registry — own resolver, top-level file/link/git/URL — legacy npm), the C1 section describes SSE/chunked, WebSocket upgrades and fallback, `configForms` — server store with relay/lock/revision, host_modules — React 19.3.1 and contract 1.2, design-system — vendored official packages, conformance — `skills-manager` no longer crashes, runtime route `react-19.3.1.js`, "Limitations" updated; the EN mirror is in sync |
| DOC-3 | Closed | One React 19.3.1 version and one official ui package status in PLUGINS/LIMITATIONS/COMPATIBILITY/TECH-DEBT/README; `rg "React 18.3.1\|react-18.3.1"` over the target documents is empty |
| DOC-4 | Closed | `LIMITATIONS §2.7` and the `PARITY` header explain the two pins (contract reference 0.2.3-alpha.4/`da0d984` and the frozen matrix 0.2.2-rc.3/`39163dd`); README fixed to ADR-000…052 (52 ADRs + README = 53 files) and no longer duplicates live counters; historical "Verification (16.11.2026)" is left dated |
| DOC-5 | Closed | COMPATIBILITY rewritten to the current state; TECH-DEBT (C-full/t8, Open, Deferred, W1, desktop checks), PARITY (market, signing, plugins, priorities, result, blockers), DESKTOP (current view, notarization, DMG), README (status, ADR, C-full, boundaries) updated; QUALITY/CONFIG/API/OpenAPI/DEVELOPMENT updated by tracks t2–t13; `check-doc-pairs` and `repo-hygiene` are green |
| PR-1 | Closed (t15) | Live-gate scripts print `SKIP:` with the reason and check-group list; `DSHR_REQUIRE_LIVE=1` turns a skip into FAIL; `check.sh` distinguishes PASS/SKIP and prints a `gate report`; CI sets `DSHR_REQUIRE_LIVE=1`. Evidence — in "Closure status of t15" |
| VF-1 | Closed (t15) | Final full run of `scripts/check.sh` and targeted gates on 2026-12-16 — in "Closure status of t15" |

## Accepted boundaries

Rows here do not require code closure in this track: the criterion is that the
boundary is confirmed by a document/test/owner decision and does not contradict
the code. Status as of 2026-12-17: AB-1 — closed by federation (2026-12-17); AB-2 —
confirmed by t8; AB-3/AB-4 — closed/confirmed by t8; AB-5/AB-7/AB-8 — closed/confirmed
by t9; AB-9/AB-10 — accepted process risks; AB-11 — confirmed by t5.
t1 refresh: AB-6 is reopened by t9 (MCP/Cordis into the platform sandbox, FP-10);
AB-12 is reopened by t7 (server error localization, FP-9); PL-4 is reopened by t10
(secret read-scope, FP-11).

| ID | Limitation | DSH behavior | dshr behavior | Type | Affected files | Confirmation criterion | External blockers | Track |
|---|---|---|---|---|---|---|---|---|
| AB-1 | No central/federated plugin market reviews database | The DSH ecosystem is centralized | Closed 2026-12-17: each instance exports local reviews (`GET /v1/plugins/reviews/federation`, schema `dshr.plugin-reviews.v1`) and aggregates configured feeds (`plugins.review_federation.sources`) in `/v1/plugins/reviews` and the catalog; the UI shows the combined average/count, `source` attribution, and feed errors in `federation` | compat/process | `crates/server/src/plugin_reviews.rs`, `crates/config/src/lib.rs`, `crates/server/tests/reviews_federation.rs`, `docs/PLUGINS.md`, `docs/API.md`, `docs/CONFIG.md` | Closed: peer-to-peer federation (no central service), HTTPS by default, `token_env`, limits 16 feeds/2 MiB/timeout/cache, dedupe, tests and docs | — | t17 (B4) |
| AB-2 | The native OS folder picker is not implemented | DSH uses the system picker | Server-side directory browser `/v1/workspaces/browse` + `remote.directoryPicker.list/pick`; the fallback works | UX | `crates/cordis/src/bootstrap.mjs`, `crates/web/src/`, `docs/C-FULL-ACCEPTANCE.md` | The owner decision (P3/optional backlog) is recorded; the fallback is covered by e2e; security review when the requirement appears | — | t8 |
| AB-3 | `dsh.client.external` is not supported | DSH loads external modules | The external-module contract is rejected; the bundle is self-contained (`dsh.client.runtime`/`host_modules`) | compat | `crates/cordis/src/client/`, `docs/TECH-DEBT.md`, `docs/PLUGINS.md` | An explicit error on a `dsh.client.external` attempt; the boundary is recorded in TECH-DEBT/PLUGINS; a refusal test | — | t8 |
| AB-4 | The CSP of opt-in frames opens the server origin; `--allow-unsafe-eval` weakens CSP | DSH plugins run in a trusted shell | Frames with `host_modules` get `script-src`/`connect-src` on the server origin; without `host_modules` — `connect-src 'none'`; `'unsafe-eval'` only behind a flag with a warning and `/v1/health.unsafe_eval` | security | `crates/server/src/plugin_web.rs`, `crates/server/src/lib.rs`, `docs/TECH-DEBT.md`, `docs/PLUGINS.md` | The compromise is recorded and covered by tests (`plugin_frame_unsafe_eval_is_opt_in`, CSP checks); frames have no external network; the flag is off by default | — | t8 |
| AB-5 | WASM/plugin signing has no key revocation or transparency log; WASM has no hot reload/grant cache | DSH plugins trust signatures/source | Ed25519 signature over name and sha256, `plugins.trusted_keys`; no revocation/CT log; WASM hot reload only via restart | security | `crates/wasm/`, `crates/cli/src/plugin_cmd.rs`, `docs/PLUGINS.md`, `docs/TECH-DEBT.md` | The signature threat model is described; the revocation/log criterion is a separate owner decision; signature-verification and untrusted-key refusal tests are green | — | t9 |
| AB-6 | MCP servers and the Cordis sidecar run in the platform sandbox (closed by t9) | DSH also runs trusted user code (sidecar/plugins) | **Closed by t9 (2026-12-17):** stdio MCP, the Cordis sidecar and ACP stdio MCP go through Seatbelt/Landlock/AppContainer by default (`workspace-write`; network allow on macOS/Linux, deny on Windows); `sandbox.mode`/`sandbox.network`; `danger-full-access` is an explicit opt-out with a warning; an unavailable backend fails closed; Cordis may write `<home>/cordis` and `grants.write`, and on Windows MCP reads the command/PATH directories. Residual boundaries: t10 protected read-scope, unrestricted `network: allow` on Unix, Windows deny-only (network features and the loopback host bridge need an opt-out), trusted code (OR-4). t17 (2026-12-18): Node 24.21.0/Cordis run in AppContainer (private window station/desktop + metadata ACE); the full integrated Cordis run with helper-added ACEs and batch shims still need a repeat check. Report [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.en.md) | security | `crates/cordis/src/`, `crates/mcp/`, `crates/sandbox/`, `crates/cli/src/sandbox_exec/`, `docs/LIMITATIONS.md`, `docs/SECURITY.md` | MCP/Cordis run in the platform sandbox with policy-appropriate rights, fail-closed; explicit warnings remain where confinement is impossible; tests on macOS/Linux/Windows with live checks | — | t9 |
| AB-7 | Windows bash: `start /b` may append a service line to the pipe | — | One live `cmd` per session, a per-call `.cmd` and an output file; a `start /b` background process may inherit console handles; the marker and the next result stay intact | compat | `crates/cli/src/sandbox_exec/windows.rs`, `crates/tools/`, `docs/LIMITATIONS.md`, `docs/TECH-DEBT.md` | The boundary is recorded; the "marker in output/background does not break the protocol" test is green; `jobs`/redirect are documented for background use | B7 | t9 |
| AB-8 | macOS Seatbelt: the profile format is undocumented | DSH uses its own mechanisms | `sandbox-exec` works; Apple does not document the format and it may change in new OS versions; read scope is described in LIMITATIONS | compat/process | `crates/sandbox/src/lib.rs`, `docs/LIMITATIONS.md`, `docs/SECURITY.md` | The Seatbelt test set (write/read/escape/symlink) runs on the current macOS; the limitation and review procedure are recorded | — | t9 |
| AB-9 | Bus factor = 1; the external review was a one-off | DSH is an active upstream with several maintainers | A single author; the one-off external review of 2026-12-10 (W1) closed only the "no review" fact; there is no second maintainer | process | `docs/TECH-DEBT.md`, `docs/history/ROUNDS.md`, `CONTRIBUTING.md`, `SECURITY.md` | The risk is recorded in TECH-DEBT; the release checklist requires an independent review/second reader; the latest review result is attached | — | t14 (owner decision) |
| AB-10 | DSH changes fast; the reference is pinned | — | Reference 0.2.3-alpha.4 (`da0d984`), PARITY pinned at `39163dd`; updates by capability, quarterly | process | `docs/LIMITATIONS.md`, `docs/PARITY.md`, `docs/PLUGINS.md` | The reference version is recorded in one place; the update procedure and cadence are described; drift is not a regression without a decision | — | t14 |
| AB-11 | Legacy `settings.yaml` is imported once | DSH stores settings in JSON | `settings.yaml` is converted to `settings.json` before the sidecar starts; the source is renamed to `settings.yaml.imported`; existing JSON wins | compat | `crates/cordis/src/settings_import.rs`, `docs/PLUGINS.md`, `docs/CONFIG.md` | The behavior is recorded and covered by tests (import, JSON conflict, broken YAML); a second import does not happen | — | t5 |
| AB-12 | `DshrError`/`ToolError` messages are intentionally English; `--json` is language-independent | DSH localizes the UI, not machine formats | The TUI/CLI/runtime messages are localized; core errors and `--json` are English; reopened by t1 (FP-9), closed by t7: user-facing server error texts are localized ru/en (`message`/`message_key`/`code`) while the English `error` and stable codes/`--json` stay | UX | `crates/i18n/src/lib.rs`, `crates/core/`, `crates/server/`, `docs/TECH-DEBT.md`, `docs/QUALITY.md` | User-facing server errors are localized ru/en by `ui.language` (or a message key with a fallback); codes and `--json` stay stable; ru/en tests; documentation updated | — | t7 |

## External blockers

| ID | Blocker | What is unavailable | Rows affected | Owner/removal condition |
|---|---|---|---|---|
| B1 | Windows Authenticode certificate | Removed by owner decision 2026-12-17: SignPath Foundation declined the application on 2026-12-16 (insufficient public visibility); a paid subscription/certificate is not planned for personal use; artifacts stay unsigned, SmartScreen warns; integrity via `SHA256SUMS`, provenance, source build | PL-5 | Owner; decision recorded, pipeline and optional checklist — [SIGNING.md](SIGNING.en.md) |
| B2 | Apple Developer ID and notarization | Removed by owner decision 2026-12-17: Developer ID/notarization is not planned — personal use only, ad-hoc signing; the pipeline stays optional in case the decision changes | PL-6 (closed) | Owner; decision recorded, checklist — [SIGNING.md](SIGNING.en.md) |
| B3 | Windows GUI stand for CI | Removed 2026-12-17: `scripts/windows-gui-smoke.ps1` + CI job `windows-gui`; Windows 11 VM report — [reports/windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json) (7/7: window/WebView2, Web UI, Settings, Plugins, session, relaunch) | PL-8, VF-1 (removed; tray icon/visuals are a manual checklist) | Closed; stand — local VM or `windows-latest` |
| B4 | Shared market reviews infrastructure | Removed 2026-12-17: peer-to-peer federation (`GET /v1/plugins/reviews/federation` + `plugins.review_federation.sources`); no central service required | AB-1 (closed by federation) | Closed; schema `dshr.plugin-reviews.v1` and config — [PLUGINS.md](PLUGINS.en.md) / [CONFIG.md](CONFIG.en.md) |
| B5 | Official public DSH format-1 index | Removed as a test blocker: t3 ran the public `https://cdn.dsh.so/market/index.json` (16,687 plugins) and local HTTP/git stands; no official DSH index exists — by design | MK-1, MK-2 (removed) | — |
| B6 | Chrome/Node/network on the developer machine | Local `web-e2e`/`plugin-smoke`/conformance skip without Chrome/Node; CI installs them and requires live (`DSHR_REQUIRE_LIVE=1`) | PR-1, VF-1 | Developer environment/CI; a local skip must be explicit |
| B7 | Specialized OS hosts | Removed 2026-12-17: Windows live checks and Linux ABI v5 `ioctl` were run on VMs; reports — [reports/](reports/); ABI v3/v4 `ioctl` remains a boundary | PL-1, PL-2, PL-3, PL-7, AB-7 (removed except ABI v3/v4 `ioctl`) | Closed; stands — Windows 11 VM (`.vm/`) and Linux 7.0.0 VM (Lima) |
| B8 | Full Cordis sidecar in Windows AppContainer | **Closed 2026-12-19**: strict Cordis B8 and 18/18 Windows sandbox tests passed on native Windows Server 2019 x64 (VMware, non-elevated Medium token), `manual_aces_before=[]`, default 30s, ACL restored; the temporary admin `WDAC` precondition was removed afterwards. [Report](reports/b8-native-2026-12-19.en.md) | FP-10, AB-6, D-10 | Closed by native acceptance; QEMU/TCG remains diagnostics |

Current as of 2026-12-18: no code rows remain open; B1 is removed by owner
decision (SignPath Foundation declined on 2026-12-16; paid signing/certificate
not planned for personal use, artifacts unsigned), B2 is removed (Apple
Developer ID not planned, personal use/ad-hoc), B3/B4 are removed (GUI
smoke/stand and review federation), B5 is removed (public index), B6 is the
local environment (CI requires live), B7 is closed (except the ABI v3/v4
`ioctl` boundary), B8 is the external stand remainder (Windows Cordis
AppContainer on QEMU/TCG, see the t14 report).

## t9 closure status (16.12.2026)

The t9 code, tests and pipeline close everything that does not require external
secrets or a specialized host; B1 was removed by owner decision, B2/B3/B7 are closed (2026-12-17) and
have checklists in [SIGNING.md](SIGNING.en.md) and
[WINDOWS.md](WINDOWS.en.md).

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| PL-1 | Closed by owner decision | Windows stays network deny-only: `ensure_network_supported` + `appcontainer_refuses_network_allow_on_every_host`, Windows `the_helper_rejects_network_allow`, `doctor` prints `network: deny-only`; LIMITATIONS/WINDOWS/SECURITY synchronized | B7 only for a future allow (Windows host + `internetClient` capability); not needed now |
| PL-2 | Boundary accepted | `scripts/bench-windows-sandbox.ps1 -Files 0\|2000`, `dshr sandbox create`, LIMITATIONS §2.3 and WINDOWS.md | persistent helper not implemented (not required) |
| PL-3 | Closed | ABI v3: `landlock_v3_requires_linux_6_2_and_the_landlock_lsm`, `partial_or_missing_enforcement_fails_closed`, `sandbox_denies_truncate_outside_workspace`, `landlock_denies_symlink_escape`, `landlock_read_scope_is_whole_disk`; ABI v5+ (Linux 6.10+): `IOCTL_DEV` + test `landlock_v5_denies_ioctl_on_device_outside_workspace` (Linux 7.0.0 VM, ABI v8), unit `selects_landlock_abi_from_kernel_release`; LIMITATIONS/TECH-DEBT/SECURITY updated | On ABI v3/v4 kernels `ioctl` is not mediated — an old-kernel boundary |
| PL-4 | Closed (t10) | read-scope: `protected_read_policy_denies_common_secret_names_and_home_secrets`, `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`, `seatbelt_protected_read_scope_denies_secrets`, `seatbelt_protected_read_scope_denies_extra_path_through_symlink`, `landlock_protected_read_scope_denies_secrets_and_allows_workspace`, `appcontainer_protected_read_scope_denies_workspace_secrets`, `config_read_scope_denies_and_allows_secrets`; SECURITY.md and LIMITATIONS §2.3; report reports/read-scope-2026-12-17.md | new files in a split Linux directory, skipped heavy directories, whole caches, Windows `unrestricted` |
| PL-5 | Closed by owner decision | Windows signing not planned (SignPath Foundation declined 2026-12-16; paid subscription/certificate not planned, personal use); pipeline (`sign-windows.ps1`, `package-windows.ps1`, `release.yml`, `test-sign-windows.ps1`) stays optional; integrity via SHA256SUMS/provenance/source | — |
| PL-6 | Closed by owner decision | Apple Developer ID/notarization is not planned (personal use), ad-hoc signing; `package-desktop.sh`, `notarize-app.sh --dry-run`, `test-signing.sh` in macOS CI remain an optional pipeline; release.yml stays fail-closed on partial secrets | — |
| PL-7 | Closed | Windows zip pack in `ensure_node`, `windows` `x86_64`/`aarch64` pins in `node_pack_spec`, `pinned_node_covers_desktop_platforms`, no-Node/no-network behaviour in PLUGINS/WINDOWS | B7 only for a live Windows check (the code path is unit-tested) |
| PL-8 | Owner boundary + checklist | manual checklist in WINDOWS.md; CI checks the installer/signature, not the window | B3 |
| AB-5 | Threat model recorded | PLUGINS.md/SECURITY.md, `rejects_*` signature tests; revocation/CT is a separate decision | — |
| AB-6 | Closed (t9) | default sandbox for MCP/Cordis/ACP MCP, `sandbox.mode`/`sandbox.network`, fail-closed behaviour and opt-out warnings; tests `mcp_server_runs_in_the_platform_sandbox`, `cordis_sidecar_runs_in_the_platform_sandbox`, `confined_fails_closed_without_a_backend`; MCP.md/PLUGINS.md/SECURITY.md/TECH-DEBT/LIMITATIONS §2.3; report reports/mcp-cordis-sandbox-2026-12-17.md | t10 protected read-scope; residual boundaries (Windows deny-only, network allow on Unix) recorded |
| AB-7 | Closed | `windows_tests::marker_text_in_output_does_not_desynchronise`, `background_output_does_not_leak_into_the_next_call`; background `jobs`/redirect in LIMITATIONS/WINDOWS/TECH-DEBT | B7 (Windows CI run) |
| AB-8 | Closed | seatbelt suite (write/read-only/escape/symlink/temp/read-scope) in macOS CI with `DSHR_REQUIRE_LIVE=1`; review procedure in LIMITATIONS/SECURITY | — |

Note: AB-4 (CSP for opt-in frames) belongs to t8, not t9.

## t10 closure status (16.12.2026)

Gaps QS-1…QS-3 are closed by code, tests and documentation; there are no
external blockers.

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| QS-1 | Closed | `effective_quality` reads the merged config through `ConfigLoader` (`defaults → bundles → profile → user → patches`); explicit `serve --max-steps/--max-tokens` travel in `QualityOverrides`; `GET /v1/config/quality` returns the same `agent.*`/`tools.output_limit_chars` as the CLI; tests `effective_quality_reads_the_merged_profile_and_bundle_config` (server) and `resolve_uses_the_same_merged_layers_as_the_server` (CLI); docs/QUALITY.md and CONFIG.md updated | — |
| QS-2 | Closed | `AcpConfig.compaction` carries `CompactionConfig` from `config.agent.compaction` (`agent_limits::resolve`) and `run_prompt` passes it into `AgentConfig.compaction`; e2e `applies_the_configured_compaction` checks a real session compaction (COMPACTION event) with threshold/keep_last/max_summary | — |
| QS-3 | Closed | `GET /v1/config/quality` and `/v1/config/ui` return `revision` (shared monotonic revision in `<home>/config.revision`), `POST` accepts `expected_revision` in body/query and answers `409` on a stale one without writing; Quality/General UI reload values on 409; tests `quality_and_ui_writes_share_a_revision_fence`, `ui_writes_are_revision_fenced`; OpenAPI/API docs updated | — |

## t11 closure status (16.12.2026)

Gates GT-1/GT-2 are wired into the local check and CI; there are no external
blockers.

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| GT-1 | Closed | `crates/web`: `cargo fmt --manifest-path crates/web/Cargo.toml -- --check` and `cargo clippy --manifest-path crates/web/Cargo.toml --all-targets -- -D warnings` are green (`too_many_arguments` in `palette::run`/`fetch_entries`/`market_index_path` allowed per the existing UI pattern, redundant rebinding removed from `session_new`/`session_open`/`sessions_sync`, formatting fixed); both steps are in `scripts/check.sh` (`web_check`), the CI `web` job (Ubuntu) and the macOS `test` leg; `docs/DEVELOPMENT.md`/.en.md describes the four gates | — |
| GT-2 | Closed | `crates/desktop`: `cargo fmt --manifest-path crates/desktop/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets --locked -- -D warnings` and tests are green; wired into `scripts/check.sh` (`desktop_check`) and the macOS `desktop check` CI step; docs/DEVELOPMENT updated | — |

## t13 closure status (16.12.2026)

Gaps UX-1…UX-3 are closed within the listed screens; there are no external
blockers.

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| UX-1 | Closed | The new screens read their strings from `dshr-i18n`: Quality (`quality_labels` + helpers), Settings (`settings_labels`, `access_label`, `preset_*`, `settings_status_*`), Plugins (`plugins_labels`, official bundles, Discover cards, Plugin detail, `plugin_*` statuses/errors), Plugin settings (`plugin_settings_labels`) and Market (t12). `lang` is a signal: choosing the language in Settings → General switches all these strings without a reload. `crates/web/src/i18n_audit_tests.rs` forbids the English literals from returning and checks the label accessors; `dshr-i18n::web` tests check ru/en completeness. `web-e2e` (130/130) and `plugin-smoke` (155/155) are green; both pin `ui.language: en` for their English selectors | Shell strings outside the UX-1 list were localized in a separate pass on 2026-12-17 — see "Shell i18n closure status" below |
| UX-2 | Closed | `crates/desktop/src/i18n.rs`: extended `tr_for` table (tray, LAN/port, recovery, notifications), `settings_strings`/`localize_settings_template` for `ui/settings.html` (all `{{T_*}}`), updater/error helpers; `settings.rs`, `recovery.rs`, `updates.rs`, `tray.rs`, `app.rs`, `main.rs` follow `ui_lang()` (`DSHR_DESKTOP_LANG`/locale). Tests: `russian_shell_strings_differ_from_english`, `settings_template_uses_only_known_translation_keys`, `desktop_windows_follow_the_selected_language`, `updater_messages_are_localized`; `docs/DESKTOP.md`/.en.md updated | — |
| UX-3 | Closed | `python3 scripts/web-e2e.py --screenshots` captures the Settings/General, Connection, Quality and Market matrix at 1440×900 and 1280×800 in dark/light (16 PNG) plus the Market confirmation; files `dshr-{settings,connection,quality,market}-{1440,1280}-{dark,light}.png` and `dshr-market-confirm-1440-dark.png` live in `docs/screenshots/ui/`, README.md/.en.md was rewritten (current matrix + earlier baselines), links were added to README, `docs/QUALITY`, `docs/PLUGINS`; `check-doc-pairs` is green | Earlier shell/chat/slash/access/desktop/official-shell and Plugins/Models baselines were captured before t13 and were not re-shot |

## Shell i18n closure status (17.12.2026)

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| UX-1-shell | Closed | `ShellLabels` (108 fields) and parameterized methods in `crates/i18n/src/web.rs`; the `lang` signal is threaded through `UiState` and the shell components: sidebar/session list, chat area/feed/node, composer, queue dock, modal dialogs (full access, folder, rename, delete), overlays (file, tool call, plugin panel), workspace tree, approval/question dialogs, command palette, and event/session/attachment statuses; `crates/web/src/i18n_audit_tests.rs` covers 19 shell files and forbids English literals from returning; choosing a language in Settings → General switches the whole shell without a reload. Verification: `cargo test -p dshr-i18n` 17, web 74, `web-e2e` 132/132 (including the Russian shell under `ui.language=ru` and live en→ru→en switching), `plugin-smoke` 155/155, `shell-approval-e2e` OK; web+i18n fmt/clippy, doc-pairs 116, repo-hygiene, audit-unwraps green | Server error bodies are localized since t7 (`message`/`message_key`/`code`, the English `error` kept); the plugin-frame locale follows `ui.language` since t12 (fallback en); older screenshot baselines were not re-shot |

## B1, B2, B3, B4, B7 closure status (2026-12-17)

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| B1 | Closed by owner decision 2026-12-17 | SignPath Foundation declined the application on 2026-12-16 (insufficient public visibility); paid SignPath subscription/certificate is not planned for personal use; Windows artifacts stay unsigned and SmartScreen warns; the pipeline (`WINDOWS_CERTIFICATE`, `test-sign-windows.ps1`, `release.yml`) stays optional; integrity via `SHA256SUMS`/provenance/source build | Not a blocker; if the decision changes — checklist in [SIGNING.md](SIGNING.en.md) |
| B2 | Closed by owner decision 2026-12-17 | Apple Developer ID and notarization are not planned (personal use); `.app`/DMG stay ad-hoc; the Developer ID pipeline remains optional, the decision is recorded in [SIGNING.md](SIGNING.en.md), `DESKTOP`, `LIMITATIONS`, `RELEASE` | Not a blocker; if the decision changes — checklist in SIGNING.md |
| B3 | Closed | `scripts/windows-gui-smoke.ps1` + CI job `windows-gui`; Windows 11 VM report: [reports/windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json) — 7/7 (window/WebView2 visible `1028×749`, Web UI, Settings, Plugins, session, relaunch); GNU build as a verification vehicle | Tray icon and visual details remain a manual checklist in [WINDOWS.md](WINDOWS.en.md); a hosted Windows runner does not guarantee an interactive desktop for WebView2, so the CI job is diagnostic (`continue-on-error`), the stand is the VM |
| B4 | Closed | Peer-to-peer federation: `plugin_reviews` (export `GET /v1/plugins/reviews/federation`, aggregation of `plugins.review_federation.sources`, HTTPS by default, `token_env`, 16 sources, 2 MiB, timeout/cache, `source` attribution, dedupe, a failing feed never hides local reviews), `GET /v1/plugins/reviews` and the catalog aggregate; tests `reviews_federation` (2) + config; docs CONFIG/API/PLUGINS/OpenAPI | No central service required; a closed feed needs `token_env` on the peer |
| B7 | Closed | Windows live check 2026-12-17: [reports/windows-live-2026-12-17.json](reports/windows-live-2026-12-17.json) (doctor `appcontainer`, write inside OK, outside `Access is denied`, network deny — DNS does not resolve, `--network allow` exit 125, read-only write denied); Linux: `linux.rs` selects ABI v5 on 6.10+ and ABI v3 on 6.2–6.9, requests `IOCTL_DEV` on ABI v5+; test `landlock_v5_denies_ioctl_on_device_outside_workspace` (Linux 7.0.0 VM, Landlock ABI v8), ABI selection unit tests; ABI v3/v4 kernels remain the `ioctl` boundary | On ABI v3/v4 `ioctl` is not mediated — a documented boundary; macOS Seatbelt remains an undocumented API |

## t8 closure status (16.12.2026)

Gaps CF-1…CF-6 and boundaries AB-2/AB-3/AB-4; details are in
[ADR-042](adr/042-c-full-phase.en.md) section "Compat-hardening t8",
[ADR-040](adr/040-react-client-half.en.md) section "Compat-hardening t8", and
[C-FULL-ACCEPTANCE](C-FULL-ACCEPTANCE.en.md).

| ID | Status | Evidence | Remaining |
|---|---|---|---|
| CF-1 | Closed by criterion; 24 feature packages closed by t2 | `crates/server/assets/vendor/reference-ui-packages.txt` (67 reference packages), `decisions.json` (owner decisions), `scripts/check-vendor-inventory.py` in `check-runtime-assets.sh`, `plugin-smoke`/`vendor-ui-smoke`; all 24 feature packages are vendored (see the t2 status section) | closed by t2: the remaining 29 reference packages are owner decisions (28 equivalent-in-shell, 1 external boundary AB-2) |
| CF-2 | Single shell context implemented; official shell — per CF-5 | bridge harness + `plugin-smoke` (two plugins observe one update from a single source); the cross-realm isolation boundary is recorded in ADR-040 | closed by t4/t16/t18: the official React shell is the stock shell, plugin frames/slots and chain/anchor/builtin capture work in it |
| CF-3 | Closed; builtin capture closed by t3 | web `renderer_tests` (shadowing, default priority), bridge harness (builtin capture in `entries()`), web `probe_mounted_model_updates_from_session_events`, `plugin-smoke` (live session via SSE without reload) | closed by t3: builtin capture implemented (2026-12-17) |
| CF-4 | Closed | contract `1.2` in `/v1/health.client_contract`; `runtime_bytes`/`runtime_sha256` in `/v1/plugins/clients`; `X-DSHR-Runtime-Sha256`; cordis unit tests; server health test; `plugin-smoke` (both branches, checksum) | no separate JS-runtime signature (package+checksum) — recorded boundary |
| CF-5 | Closed by t4 (2026-12-17), plugin frames — t16/t18 | `/` and desktop serve the official React shell, Leptos is the `/legacy` fallback; plugin frames/slots/chain/anchor/builtin capture in the official SlotCore (t16, t18); ADR-040 route map | a chain slot with plugin candidates does not use a stock fallback when every candidate declines; `panel`/dshr slots without an official region do not render |
| CF-6 | Closed by the criterion alternative | owner decision of 13.12.2026 (non-blocking) + manual checklist `docs/UI-PARITY-MATRIX.en.md` §3; non-blank 1280/mobile gate in `plugin-smoke` | no automatic golden diff per the owner decision |
| AB-2 | Boundary confirmed | owner decision (P3/optional backlog) in `C-FULL-ACCEPTANCE.en.md`; the `/v1/workspaces/browse` + `remote.directoryPicker.list/pick` fallback is covered by `plugin-smoke`; security review — when a requirement appears | native OS picker not implemented (not required) |
| AB-3 | Closed | discovery rejects `dsh.client.external` with an explicit error; unit test `rejects_the_unsupported_external_modules_contract`; PLUGINS/TECH-DEBT | — |
| AB-4 | Boundary confirmed | the trade-off is recorded in PLUGINS/TECH-DEBT; `plugin_frame_unsafe_eval_is_opt_in` (flag off by default, `'unsafe-eval'` only in the plugin-frame script-src, `/v1/health.unsafe_eval`), CSP checks for `connect-src`/`script-src`, no external network for frames | — |

## Closure status of t15 of the previous team (final verification, 2026-12-16)

Full run on macOS arm64 (Chrome, Node 26.13.0, network available) on 2026-12-16:
`scripts/check.sh` — **21 passed, 0 skipped**, ending with `all gates passed`; the
available live gates ran instead of being skipped. No external blockers remain: B1/B2 were removed by owner decisions, B3/B4/B7 are closed
remain external; B6 did not materialize on this machine.

| ID | Status | Evidence |
|---|---|---|
| PR-1 | Closed | `scripts/web-e2e.py`, `scripts/plugin-smoke.py` and `scripts/shell-approval-e2e.py` print `SKIP:` with the reason and the list of check groups when Chrome/Node is missing (`report_skip`; verified exit 0 without `DSHR_REQUIRE_LIVE` and 1 with `DSHR_REQUIRE_LIVE=1`); `check.sh` prints `== PASS:`/`== SKIP:` and a final `gate report: N passed, M skipped` (quick — 15 passed, 6 skipped; full — 21 passed, 0 skipped), and a failing step keeps its exit code; CI sets `DSHR_REQUIRE_LIVE=1` on the macOS `test` leg and the `web-e2e` job; `docs/DEVELOPMENT.md`/`.en.md` describe live gates and skips |
| VF-1 | Closed | `scripts/check.sh`: 21 passed / 0 skipped; `cargo test --workspace` 770 passed / 0 failed / 3 ignored (ignored: live DeepSeek eval ×2 and the synthetic benchmark); `web_check` 74 passed (fmt, clippy, host tests, wasm check); `desktop_check` 58 passed (fmt, clippy, tests); `cargo test -p dshr-cli --test evals` 2 passed / 1 ignored; perf budgets 8/8 PASS; `web-e2e` 130/130; `plugin-smoke` 155/155; `approval-e2e` and `shell-approval-e2e` OK; `cargo-deny`, `audit-unwraps`, `repo-hygiene`, `check-doc-pairs` (116 pairs), `vendor-ui-smoke`, `check-runtime-assets` — PASS. Targeted checks: `dshr-server` (quality_settings/plugin_index/plugins_market/ui_config) 16 passed; `dshr-npm` 29 passed (resolver, `build_policy`, lifecycle); `dshr-config`/`dshr-prompt`/`dshr-agent` 81 passed; `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-browser -p dshr-lsp -p dshr-sandbox` 40 passed / 0 ignored; public format-1 index `validates_public_format_one_index_when_online` 1 passed (network, `cdn.dsh.so`, ~12.9 MB); conformance matrix (`scripts/conformance.py`, 11 plugins, Node 26): install=0 and mount=0 for all 11, one WARN for `dsh-mnemon` (`cordis plugin skipped`, sidecar MCP closed); live quality hot-reload on `dshr serve`: GET → POST with `expected_revision` (no restart), stale revision → 409, an external `config.yaml` edit is visible to the next GET; `scripts/test-signing.sh` (macOS dry-run) green; `cargo check -p dshr-cli --target x86_64-pc-windows-gnu` green |

Notes: in the conformance run on Node 26, `dshr-session-superagent` mounted
(16 tools) and `dsh-remote` exposed 28 tools — the `scripts/conformance.py`
matrix is a report-only nightly and reflects upstream drift, not a regression.
The local cross-check build for `x86_64-pc-windows-msvc` is unavailable without a
Windows C toolchain for `zstd-sys` (the Windows CI leg runs it);
`test-sign-windows.ps1` requires a Windows host; GUI smoke and live B3/B7 checks ran on the Windows 11 VM (reports in reports/).

## Closure status of t2 (feature ui packages, 2026-12-17)

Row FP-1 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) and CF-1 are closed by
track t2: all 24 feature packages `@deepseek-ai/dsh-client-ui-*` are vendored
from the pinned reference `0.2.3-alpha.4`.

- `crates/server/assets/vendor/` — 38 of the 67 reference packages (14 core + 24
  feature), each with `client.js`, `LICENSE`, `checksums.txt` and
  `README.dshr.md`; tarball sha256/integrity provenance is in
  `crates/server/assets/vendor/decisions.json` (`schema: 2`, `vendored`); the
  remaining 29 are owner decisions (28 equivalent-in-shell, 1 external boundary
  AB-2) under `missing`.
- `scripts/check-vendor-inventory.py` checks provenance/README/version;
  `scripts/check-runtime-assets.sh` checks the checksums of every vendor
  directory; `scripts/vendor-ui-smoke.mjs` materializes the entry of every
  vendored package; the 24 feature packages were added to the shell/probe
  runtime and are verified in `plugin-smoke` (browser check of presence and
  materialization).
- Checks: `check-vendor-inventory.py` clean (40 vendored, 38/67 ui, 29
  decisions, 40 provenance); `check-runtime-assets.sh` OK;
  `vendor-ui-smoke.mjs` OK (38 packages, 24 feature); `plugin-smoke` 155/155;
  `cargo test --manifest-path crates/web/Cargo.toml` 74 passed.
- Remaining: mounting the feature packages in the default official shell is closed
  by t4/t16/t18 (FP-2); the 29 owner decisions (28 equivalent-in-shell, 1 AB-2) remain.

CF-1 in the tables below remains compat-hardening history; the current state is
this section and row FP-1 of FULL-PARITY-PLAN.

## Closure status of t3 (SlotCore/builtin capture, 2026-12-17)

Row FP-3 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) and the CF-3 residual are
closed by track t3.

- In `crates/cordis/src/client/bridge.js` the built-in chat views became SlotMap
  entries of the frame: 16 `conversation.chat.node` kinds at `priority: 0` and
  `conversation.chat.reasoning.body` at `priority: 100`. They are never reported
  to the shell as plugin slots but are visible in `slots.entries()` and
  `entriesOfSlot()`.
- `slots.entries()` returns the reference shape (`component`, `options`,
  `inject`, `children`, `select`, `store`) and live objects: mutating
  `entry.children` persists (dsh-genui borrows the reasoning body).
  `entriesOfSlot()` returns the shadowing heads per cell and all candidates for
  `chain`.
- A priority-0 conflict with a built-in cell is a SlotCore error; a plugin
  shadows a core node only with `priority < 0`. The captured builtin component
  renders node data from the owner props (React 19); the shell renders its own
  Leptos builtin for unshadowed cells.
- Checks: `cargo test -p dshr-cordis --test bridge` — 1 passed (bridge harness
  probes); `python3 scripts/plugin-smoke.py --binary target/debug/dshr` —
  158/158 (new: genui builtin capture, captured builtin render, core-node
  shadowing, plus the existing mounted-model probe); `cargo test --manifest-path
  crates/web/Cargo.toml` — 74 passed; `python3 scripts/conformance.py --dshr
  ./target/debug/dshr --node-pack ~/.dshr/runtimes` — 11/11, install=0 and
  mount=0 for all, tool/command sets match the baseline matrix (no regressions).
- Remaining: the mounted model stays an event-driven DSH-shaped adapter over
  `/v1/sessions` + SSE (not the full DSH SlotMap); the shell renders two core
  chat nodes while the cell is not shadowed.

## Closure status of t4 (official shell by default, 2026-12-17)

Row FP-2 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) and CF-5 are closed by
track t4.

- `/` and desktop serve the official React shell (`next_shell::page` +
  `/next-runtime.js`/`/next.js`): `ui-layout`/`ui-sidebar`/`ui-workspace`/
  `ui-conversation`/`ui-chat` on real sessions; chat/sessions/sidebar,
  approval/question, file viewer. The dshr Settings/Plugins/Market panels
  (`#dshr-official-toolbar`) use the server APIs; `#settings` opens Settings
  (including the desktop settings window).
- The Leptos shell is preserved as the `/legacy` fallback (previous flows,
  plugin frames, owner-renderer/chain, ownerProps callbacks, store seats, hoc);
  `/next` is an alias of the official shell with probe modes;
  `/conversation-probe` is the probe.
- `plugin-smoke` checks the official shell on the default `/` (including
  Settings and Plugins) and legacy flows on `/legacy`; `web-e2e` checks legacy
  on `/legacy` and on the default `/` the official shell,
  sessions/sidebar/composer, Settings, Plugins, Market (local index + preview)
  and `/#settings`; `cargo test -p dshr-server --test http` checks the `/` and
  `/legacy` routes.
- Checks: `plugin-smoke` — 163/163; `web-e2e` — 138/138;
  `cargo test --manifest-path crates/desktop/Cargo.toml` — 58 passed (55 unit + 3 integration);
  `cargo test -p dshr-server --test http` — 53 passed.
- Remaining: the plugin bridge/owner-renderer/SlotMap live in the Leptos
  `/legacy` fallback; the official shell provides official slots/owner-renderer
  and the dshr-specific panels are its extensions. Regressions in the default
  `/` are not allowed.

## Closure status of t12 (plugin-frame locale and native window language, 2026-12-17)

Rows FP-8 and FP-13 of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) are closed.

- Plugin frames: the Leptos shell sends `host-state.language` = the active
  `ui.language` and re-broadcasts it when Settings changes it; `ctx.locale` /
  `ctx.get('locale')` in `crates/cordis/src/client/bridge.js` return
  `{active, locale}`, support live `subscribe`, `register`/`bind`/`t()`, and
  fall back to `en` for missing keys and before the first context.
- Desktop: `ui_lang()` = `DSHR_DESKTOP_LANG` → `ui.language` from
  `<home>/config.yaml` → the system locale; the tray is rebuilt live (~1 s) and
  new Settings/recovery windows use the new language.
- Checks: bridge harness (locale probes); plugin-smoke — 166/166 (live language
  switch in the legacy Settings changes the plugin frame's `ctx.locale`);
  web-e2e — 138/138 (live en→ru→en and the ru home); desktop — 60 passed (57 unit + 3 integration);
  web crate — 74 passed.
- Remaining: server error texts stay English (t7); an already-open desktop
  Settings window refreshes on reopen/restart.

## Closure status of t16 (plugin frames and slots in the official shell, 2026-12-17)

The t4 remainder is closed: external Cordis client halves and their slots mount
in the official React shell on `/` and in desktop, while Leptos `/legacy`
remains the fallback.

- `next.js`: registry frames for all `/v1/plugins/clients` (`shell=official`)
  and slot frames in the official SlotCore via `scope.slots.inject`/`register`;
  the bridge host handles `ready`/`slots`/`resize`/`error`/`action` (owner
  callbacks)/`store`/config-forms and broadcasts `shell-context` (sessions,
  theme, `language`), `theme` and ownerProps.
- `bridge.js`: the boundary remounts when `owner-props` arrives so a late
  owner share does not leave the slot in an error state.
- `GET /slot-catalog.json` (next_shell.rs/lib.rs) serves the slot catalog for
  separating standard and owner props.
- Checks: plugin-smoke — 172/172 (the external `@smoke/official-probe`:
  shell.overlay, ownerProps in sidebar.session.action, a persistent store seat,
  an owner callback in conversation.chat.turnTail; real plugins in official
  slots); web-e2e — 139/139 (the external `@web-e2e/official-probe` in
  shell.overlay on default `/`); `/legacy`, `/next`, `/conversation-probe`,
  CSP and the Settings/Plugins/Market panels are preserved.
- The t16 remainder is closed by t18 (2026-12-17): chain election, nested
  children/anchor slots and builtin capture work in the official plugin host;
  see the t18 closure status section.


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
  `/legacy` and the Settings/Plugins/Market panels show no regressions.
- Remaining: a chain slot with plugin candidates does not use a stock fallback
  when every candidate declines; `panel`/dshr slots without an official region
  do not render.
## t15 closure status (documentation and final report, 2026-12-18)

t15 refreshed the documentation from t2–t18 and the full t14 verification: all
21 rows FP-1…FP-21 are closed or recorded as an owner decision/permanent
boundary; no code row remains open. t15 changed no code.

| ID | Status | Evidence |
|---|---|---|
| FP-1…FP-14 | Closed | Status sections of t2/t3/t4/t5/t6/t7/t8/t9/t10/t11/t12/t13/t14/t16/t17/t18; FP-10 refined by t17, FP-11 and FP-18 confirmed by t14 |
| FP-15…FP-17, FP-19, FP-20 | Owner decisions (OR-1, OR-3, OR-2) | Recorded in FULL-PARITY-PLAN §2 and the dedicated documents; `dshr-config`/`plugin_index`/`reviews_federation`/`dshr-npm` tests confirm the behavior |
| FP-21 | Permanent boundary (OR-6) | `LIMITATIONS` §2.2, `CONFIG`, `README`; `repo-hygiene` and `audit-unwraps` are green |
| B8 | External stand remainder | Windows Cordis AppContainer on QEMU/TCG: 30 s MCP timeout in t14; direct Node/Cordis startup verified; retry on a stable VM — platform-engineer/QA |
| Documents | Updated | FULL-PARITY-PLAN, COMPATIBILITY-GAPS, TECH-DEBT, PARITY, PLUGINS, LIMITATIONS, COMPATIBILITY, DESKTOP, SECURITY, README, C-FULL-ACCEPTANCE, ADR-040/042; final report [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md) |

t15 checks: `python3 scripts/check-doc-pairs.py` (green),
`python3 scripts/repo-hygiene.py --check` (clean),
`python3 scripts/audit-unwraps.py --check` (production=0).
The machine-readable t14 report is
[reports/full-parity-2026-12-18.json](reports/full-parity-2026-12-18.json)
(36 gates, 35 green, 1 external blocker B8).

## Register verification

Refreshed by t15 (2026-12-18). Verifiability:

```bash
# bilingual pair and links
python3 scripts/check-doc-pairs.py
# repository hygiene
python3 scripts/repo-hygiene.py --check
# production panic sites
python3 scripts/audit-unwraps.py --check
# no stale statements in the target documents
grep -nE "React 18\.3\.1|react-18\.3\.1|не вызывает .npm.|нет SSE|dlopen закрыт|своего npm-резолвера|падает на инициализации" docs/LIMITATIONS.md docs/PLUGINS.md docs/COMPATIBILITY.md docs/PARITY.md docs/DESKTOP.md docs/TECH-DEBT.md README.md
```

The t15 acceptance criteria are met: the documentation does not contradict code
and tests, every item of [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md) is marked
closed or as a justified boundary, and the doc gates are green; the final
report with evidence and the list of runs is
[reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).

1. Every table row has an owner track (`t2`–`t18`) and a verifiable readiness
   criterion.
2. All items of the t1 audit are covered: C-full/design-system/React context;
   host services/config engine/thread model; pnpm resolver and lifecycle scripts;
   native addons; market (git indexes, official bundles, safety);
   platforms/sandbox/signing; quality settings; i18n/screenshots;
   web/desktop gates; documentation and final verification.
3. External blockers are in a separate table and linked to rows; the only
   external remainder is B8 (QEMU/TCG Windows Cordis stand).
4. Implemented items are marked by status sections with evidence; no row remains
   open — B1/B2/B3/B4/B7 are closed, B8 is an external stand.
