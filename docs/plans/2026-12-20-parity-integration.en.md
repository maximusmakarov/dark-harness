[Русский](2026-12-20-parity-integration.md) | English

# DeepSeek Harness ↔ Dark Harness parity integration and final acceptance

**Task:** t10 (INT), 2026-12-21. **Status:** complete; no open blockers.

Related documents: [R1 requirements](2026-12-20-dsh-parity-requirements.en.md),
[V1 verification](2026-12-20-parity-verification.en.md),
[parity matrix](../UI-PARITY-MATRIX.en.md),
[D0 donor refresh](2026-12-20-donor-refresh.en.md),
[R2 clickthrough plan](2026-12-20-desktop-tool-clickthrough.en.md),
[compatibility gaps](../COMPATIBILITY-GAPS.en.md).

## 1. Result

The three implementation tracks (I1 right sidebar and formats, I2 "/" menu, I3
Full access/unknown/MCP) are integrated into a release-ready state. Reviews
RV1–RV3 all passed, their findings were fixed and re-checked; the vendor
inventory is aligned to 0.3.0-rc.4; `dist/` and the desktop bundle are rebuilt
from the current tree; final checks are green (§5). Residual limitations are
listed in §6 — agreed deviations and P2 deferrals, not open defects.

What this task (t10) did on top of the tracks:

1. **Vendor debt D0-I1-6/D0-I1-7 (handed from I1 to INT).** 38 vendored
   `@deepseek-ai/dsh-client-ui-*` packages were refreshed from 0.2.3-alpha.4 to
   0.3.0-rc.4 (npm tarballs; sha256/integrity in `decisions.json`),
   `@deepseek-ai/cordis` was rebuilt from 4.2.1 (cosmokit 1.10.1),
   `reference-ui-packages.txt` lists 74 packages of 0.3.0-rc.4 (checked against
   the installed app.asar), `decisions.json.reference` = `0.3.0-rc.4` /
   `22a53e1`. The false `equivalent-in-shell` decisions for the five R1 packages
   were replaced by `implemented-in-shell` with concrete implementation paths;
   the 7 packages new in 0.3.0-rc.4 are recorded as `accepted-gap`.
   `scripts/check-vendor-inventory.py` now validates `implemented-in-shell`
   (non-empty list of existing paths) and passes: 40 vendored packages (38 of
   74), 36 decisions, 40 provenance records, clean.
2. **Store shim compatibility with 0.3.0-rc.4.**
   `crates/server/assets/runtime/bootstrap.js`: `createSnapshotStore(initial,
   {persist:{name}})` now saves the snapshot to `localStorage` (or the bridge
   adapter for opaque-origin frames) and restores it; `persistKeyOf` understands
   `{name}` as well as `{key}`. This restored the stock width persistence of
   `dsh.layout.widths` from the official ui-layout 0.3.0-rc.4 (the temporary
   0.2.3-alpha.4 patch is gone).
3. **t15 low remark.** `readApiError` in `file-sidebar.js` keeps
   `parsed.error.kind`: a symlink file shows the notSymlink text with
   `data-error-code="workspace-file/not-regular-file"`, no Retry and no
   `data-document-open-files`; directory handoff still works. `scripts/web-e2e.py`
   gained a symlink fixture and an e2e check (I1: 61 checks), and the tab-close
   loop cap was raised to 40 (21 tabs after the new fixture).
4. **Documentation and evidence.** Updated the matrix, the verification report
   (B-07 partial, RV2 round), COMPATIBILITY-GAPS, PARITY, C-FULL-ACCEPTANCE,
   THIRD_PARTY_NOTICES, CHANGELOG, vendor package READMEs; added this report
   (RU+EN). The only edit outside the in-scope list is one `notes` sentence in
   `reference/deepseek-harness.pin.json` (the stale D0 remark about the old
   vendor); disclosed in §6.
5. **Artifacts.** `target/debug/dshr` was rebuilt after the asset changes;
   `dist/dshr.app` (dshr + dshr-desktop) was rebuilt with
   `scripts/package-desktop.sh` from the current tree; `dist/dshr` was updated.

## 2. What the release contains per track

### 2.1. I1 — file right sidebar and previews of all formats (t3; repairs t12, t14)

- `crates/server/assets/next/file-sidebar.js` + registration in `next.js`:
  `ctx.sidebarRight` (openResource/openTab/openContent/close/hide/active/
  isExpanded/toggleExpanded/focus, fullscreen API), the `ctx.sidebarRightTabs`
  registry, tabs, guide, file tree and files page, navigator, renderers
  (semantic Markdown, Code with Shiki/line numbers, Plain text, Image, PDF,
  HTML in sandbox+CSP, Excel/CSV/TSV, best-effort Office), wrap/reload/changed/
  line-band, typed errors, unsupported, persistence
  `dsh.sidebar-right.v1.<sessionId>`.
- `crates/server/src/fs_api.rs`: `/v1/workspace-files/{stat,read,bytes,list,changes,office,pdf-text}`
  with session cwd, containment (canonicalize + starts_with), paging, limits,
  symlink semantics, UNC/drive normalisation.
- `crates/office/src/lib.rs`: docx/pptx/xlsx/xls reading with budgets (32 MiB
  per entry, 64 MiB per request, ≤512 slides, ≤20k entries, 256 MiB xlsx
  preflight), `TooLarge`, a 15 s server timeout (`office-timeout`), `.doc/.ppt`
  guidance.
- Tests: `crates/server/tests/workspace_files.rs` (11), `fs_api.rs` units (3),
  `crates/office` (35), e2e I1 — 61 checks.

### 2.2. I2 — "/" hints and commands menu (t4; repair t16)

- Official 0.3.0-rc.4 bundles `ui-input-trigger`/`ui-commands` are wired from
  `crates/server/assets/next/{input-trigger,commands}.js` (+ LICENSE);
  `inputTriggers`/`commandUi`, session-scope and `remote.commands` are wired.
- Host commands in `crates/server/src/slash_commands.rs` (+
  `tests/slash_commands.rs`): `/goal`, `/plan`, `/feedback`, `/compact`,
  `/permission`, `/export` (ZIP session log), `/file` through the official
  ui-conversation; client contributions `/model` (popupSelect), `/permission`
  (popup + RiskConfirmation), `/feedback` (dialog).
- Deviations (recorded in R1 §4.6 and matrix §7): `/goal` returns an explicit
  error instead of a false success (B-07 — P0 partial); `/plan` really sets
  `TurnPreset::Plan` (durable header), `/plan off` restores the previous preset
  (process-local), `/plan <message>` starts a normal turn; `/feedback` writes
  synced JSONL to `<home>/feedback.jsonl`; attachments for commands without
  input attachments are refused on the server and in the menu (keeping the
  draft+attachments); success/error appear as notice/toast; an unknown command
  does not match.
- Tests: `slash_commands` 10, e2e I2 — 56 checks.

### 2.3. I3 — Full access and unknown/MCP approval (t5)

- `crates/kernels/src/lib.rs::decide_code`: both `OUTCOME_ASK_UNKNOWN` sites
  yield `OUTCOME_ALLOW` when `mode == MODE_DANGER_FULL`; the read-only/preset/
  path/BASH guards are untouched; other modes still ask (read-only denies).
  `ApprovalPolicy` is unchanged: in Full access `Reason::None`, the approver is
  not called.
- An unregistered name fails in `ToolRegistry::execute` with
  `unknown tool '<name>'`.
- Tests: kernels 46 + agent 8 (including
  `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `read_only_access_denies_unknown_and_mcp_tools`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access`, a 7200-combination
  matrix); real-server policy probe FA-01… (V1 §6); the formal models in
  `docs/formal/*` were updated.

### 2.4. R2 — tool inventory and clickthrough (t1, QA t6)

- Inventory: 247 names (30 built-in + 217 MCP from 10 servers); 245 passed the
  cassette sweep (a `tool_result` for each), `ask_user` — a real SSE question,
  `memory_cleanup` was not called by the L3 side-effect policy (documented).
  CUA sample on the real desktop: `/` menu, keyboard, a real model read, a
  markdown link opening the right panel.
- Evidence: `docs/reports/2026-12-20-desktop-tools-inventory.json`,
  `docs/reports/2026-12-20-parity-verification/` (`r2-sweep.json`, `ask-user.json`,
  `cua/`, `screens/`, logs), `docs/plans/2026-12-20-desktop-tool-clickthrough.en.md`.

## 3. Reviews and finding closure

| Round | Task | Verdict | Findings | Closure |
|---|---|---|---|---|
| RV1 | t7 | needs_revision | F1 Office; F2 UNC; F3 zip bomb/timeout; F4 tests/self-checks; F5 Escape/shortcuts/symlink | t14, re-review t15 — **PASS** |
| RV2 | t8 | needs_revision | F1 `/plan`/`/goal`/`/feedback` stubs; F2 attachments; F3 data-driven; F4 notices | t16, re-review t17 — **PASS** |
| RV3 | t9 | **PASS** | — | — |
| V1 | t6 → t13 | PASS (round 2) | F1 directory handoff | t12, re-verified t13 |

- **RV1 F1** — Office became an agreed deviation: P1 best-effort structured
  preview, PDF conversion deferred to P2 (R1 §3.11/§8, matrix §6.1).
- **RV1 F2** — `normalize_display_path` for `\\?\C:` / `\\?\UNC\`, JS
  `normalizeWorkspacePath`, 3 unit tests, e2e UNC/drive round-trip.
- **RV1 F3** — Office limits and a server timeout, 413 `too-large`, tests.
- **RV1 F4** — e2e helper-API self-checks (6), Rust symlink tests ×3, fs_api
  units ×3, office 35, Linux Lima 11/11.
- **RV1 F5** — Escape closes the navigator, 4 shortcut e2e checks (primary+
  shift+B, primary+alt+P/Enter/W/R), a file symlink → 409 `not-regular-file
  kind=symlink` (read/bytes/office/pdf-text), list follows a dir symlink.
- **RV2 F1** — `/plan` sets a real preset in runtime and the durable header,
  `/plan off` restores it, `/plan <message>` starts a turn; `/feedback` writes
  synced JSONL; `/goal` is an explicit error.
- **RV2 F2** — `/commands/execute` refuses non-empty attachments for
  compact/feedback/permission/export/plan before any effect; a menu pick shows
  the localised `attachmentsUnsupported` and keeps draft+attachments.
- **RV2 F3/F4** — added a data-driven 7th command `foo` and notices/errors
  checks; the preset chip refreshes after `/plan`.
- **t15 low** — `readApiError` keeps `kind`; the symlink e2e check (§1 item 3).

## 4. 0.3.0-rc.4 vendor inventory (D0-I1-6/D0-I1-7)

- **`reference-ui-packages.txt`** — 74 names, checked against the installed
  `/Applications/DeepSeek Harness.app/.../app.asar` (74 `dsh-client-ui-*`
  directories); the header names `dsh-v0.3.0-rc.4` / `22a53e1…`.
- **`decisions.json`** — `reference = {tag: dsh-v0.3.0-rc.4, version: 0.3.0-rc.4,
  commit: 22a53e17f6b4c38096bfa655da76c46f2f9887b3, count: 74}`; a `refresh`
  block was added (t10, from 0.2.3-alpha.4, to 0.3.0-rc.4).
- **Vendor (38 ui + cordis + zod = 40):** all 38 `ui-*` are 0.3.0-rc.4 (npm
  tarball + sha256 + npm integrity in provenance; `README.dshr.md` and
  `checksums.txt` recomputed; LICENSE from the tarball). `cordis` is 4.2.1:
  `cordis.js` was rebuilt with esbuild from npm `@deepseek-ai/cordis@4.2.1`
  (sha256 `45b08bbc…d060ec`) and `@deepseek-ai/cosmokit@1.10.1`; the export set
  is unchanged (26). `zod` is unchanged (4.6.6).
- **Local patches after refresh:** `ui-primitives` — the `FishLogo` block is
  replaced with the Dark Harness brand (44×44, gear + woven H, `#D34516`) in
  the new client.js; `ui-sidebar` — two `brand.localBuild` → the literal
  `Dark Harness`; `ui-layout` — the width patch is dropped (official 0.3.0-rc.4
  already writes `dsh.layout.widths`; shim compatibility in §1 item 2). The
  other packages are upstream with the `sourceMappingURL` comment removed.
- **Decision statuses (36):** 23 `equivalent-in-shell` (old owner decisions of
  13.12.2026, not R1 packages), **5 `implemented-in-shell`** (`ui-commands`,
  `ui-input-trigger`, `ui-sidebar-right`, `ui-sidebar-files`,
  `ui-sidebar-documentpreview` — each with a non-empty `implementation` of real
  files), 7 `accepted-gap` (new in 0.3.0-rc.4: connectors, cordis, device-info,
  exec-host, office-frame-forwarding, read-aloud, slot-inspector), 1
  `external-boundary` (directory-picker-native, AB-2).
- **Gate:** `python3 scripts/check-vendor-inventory.py` → `vendor inventory: 40
  vendored package(s) (38 of 74 reference ui packages), 36 recorded owner
  decision(s), 40 provenance record(s), clean`; `scripts/check-runtime-assets.sh`
  verifies the checksums of every package.
- **THIRD_PARTY_NOTICES.md/.en.md** — versions 0.3.0-rc.4 / cordis 4.2.1 /
  cosmokit 1.10.1, final counts 74/38/36.

## 5. Final checks (macOS, 2026-12-21, t10)

| Command | Result |
|---|---|
| `cargo test -p dshr-server -p dshr-kernels -p dshr-agent` (with `DSHR_NODE=$(command -v node)` to avoid the network Node download) | exit 0; server **213 passed**, kernels **46**, agent **8** — **267 passed, 0 failed** in total (24 test binaries) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | exit 0 |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | exit 0; **352/352 PASS** (I1 — 61 checks including the symlink; I2 — 56) |
| `python3 scripts/check-doc-pairs.py` | exit 0; 142 pairs (with this report) |
| `python3 scripts/check-vendor-inventory.py` | exit 0; clean (40 / 36 / 40) |
| `scripts/check-runtime-assets.sh` | exit 0 (checksums of all vendored packages + inventory) |
| `node --check` on `file-sidebar.js`, `bootstrap.js`, `cordis.js` | OK |
| `node scripts/vendor-ui-smoke.mjs` | exit 0; 356 exports, 48 module registrations, 38 packages materialized (24 feature), 33 stylesheets |

Environment note: without `DSHR_RUNTIME_AUTO=0` the e2e server may stall on the
node runtime auto-download from nodejs.org (the same environment stall described
in t14/t15); with it everything is green. `cargo test` uses the system
`DSHR_NODE`. This is not a code defect.

Checks inherited from the tracks and still valid: `cargo test -p dshr-office`
(35), `cargo test -p dshr-server --test workspace_files` (11), Linux Lima
`workspace_files` 11/11 and kernels+agent 46+8, Windows-target `cargo check`
exit 0 and CLI smoke (`dshr.exe --version`, `serve --safe-mode`, 29 tools), the
policy probe 6/6, R2 sweep 245/245, the CUA sample. See the verification report
§6–§9, §14.

Artifacts: `target/debug/dshr` was rebuilt after the edits (sha256 `fea6ec00…878b2b5`,
`dist/dshr` — `3fa26733…05ef8db`, `dist/dshr.app` — `0edeb55c…1b69b4` /
`86080f1d…ebc71e7`; the full list is in
`docs/reports/2026-12-20-parity-integration/sha256.txt`); `dist/dshr.app` was rebuilt with
`scripts/package-desktop.sh` (dshr + dshr-desktop, Info.plist "Dark Harness"),
`dist/dshr` was updated; the artifact SHA256 list and check logs are in
`docs/reports/2026-12-20-parity-integration/`. The old release archives
`dist/*0.1.0*` (dmg/zip/tar.gz) were not rebuilt — they are artifacts of the
previous 0.1.0 release and are not part of this acceptance.

## 6. Residual limitations (agreed, not blockers)

- **Office (RV1 F1):** `.docx/.pptx/.xlsx/.xls` — P1 best-effort structured
  preview (not PDF); `.doc/.ppt` — guidance; PDF conversion via LibreOffice/
  office-kit is deferred to P2 (no provider in dshr).
- **P2 deferred:** `newFilePreview` (CodeMirror 6, Find in file, default off),
  workspace search and the `workspace.files` palette command (the files page/tree
  exists), `DropZone`/HoverCard, workspace search.
- **"/" menu (RV2, t16):** `/goal` is unsupported — an explicit error (B-07 P0
  partial); `/plan off` restores the previous preset only within the process
  (after a restart — `Coding`); `/plan` with attachments is an explicit error
  (the reference steers them); `/feedback` is its own synced JSONL store, not
  the official `feedback/record` RPC; `/model` does not project per-session
  reasoning effort.
- **Vendor:** 36 non-vendored reference packages (23 `equivalent-in-shell` +
  7 `accepted-gap` + 1 `external-boundary` + 5 `implemented-in-shell`); the new
  0.3.0-rc.4 slots (session-panel activity etc.) are outside the R1 scope.
- **Cross-platform:** the full web-e2e and CUA ran on macOS; Linux Lima — native
  `workspace_files` and kernels/agent; Windows — target compilation and CLI
  smoke (the VM was not restarted in round t14; Windows GUI is a CI job).
  Windows UNC is covered by pure functions and an e2e round-trip.
- **`reference/deepseek-harness.pin.json`:** one `notes` sentence (the stale D0
  remark "decisions.json … still describe 0.2.3-alpha.4") was fixed in t10 even
  though `reference/` is formally outside the task's in-scope list — this is the
  only edit outside the list, disclosed in this report.
