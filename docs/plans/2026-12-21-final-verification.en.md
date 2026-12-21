[Русский](2026-12-21-final-verification.md) | English

# V2. Final verification of the current tree after INT (re-binding verdicts t9/t13/t15/t17)

- **Date:** 2026-12-21 (Europe/Moscow); run 2026-12-20T22:35–22:52Z.
- **Task:** t18 (V2), role `qa-engineer`, attempt 1. Dependencies: t10 (INT),
  t9 (RV3), t13 (V1 round 2), t15/t17 (review round 2), t3/t4/t5 (I1–I3), t2 (R1),
  t1 (R2). Earlier verdicts were bound to the pre-INT revision (before the
  upgrade of 38 `ui-*` to 0.3.0-rc.4, cordis 4.2.1, the store-shim persist, the
  removal of the local ui-layout patch, the readApiError/symlink fix and the dist
  rebuild).
- **V2 verdict: PASS.** Current bytes are green on every gate; the vendor package
  upgrade and store-shim did not break I1/I2/Full access; the symlink
  `notSymlink` fix and persistent widths work; the F1 handoff is preserved. No
  open findings.
- **Bytes under test:** `git rev-parse HEAD` = `d5a481357d57b18fe9dca7048bb5f254e52169b6`
  + 235 modified/new working-tree paths after INT. `target/debug/dshr`,
  mtime 2026-12-21 01:22:31, sha256
  `fea6ec00ef71ad56144959d6fa2f1c4389f7eba41ade85bf48f62d750878b2b5`,
  `--version` → `dshr 0.3.0`. `dist/dshr` mtime 01:30:45, sha256
  `3fa26733feeb61beca0b518908f54db512e55bf87107d06c85d6f5c8205ef8db`,
  `--version` → `dshr 0.3.0`. Assets: `next.js` 00:18:07, `file-sidebar.js`
  01:18:08, `bootstrap.js` 01:22:17, `ui-layout/client.js` 01:16:30, `decisions.json`
  01:16:49, `scripts/web-e2e.py` 01:25:47 — all ≤ the build time of
  `target/debug/dshr` (01:22:31), except the e2e script (test only). Node
  v26.13.0, Chrome 159.0.8154.113; vendored `ui-*` — 38 directories.
- **Evidence:** [docs/reports/2026-12-21-final-verification/](../reports/2026-12-21-final-verification/)
  (`environment.txt`, `auto/`, `screens/`).

## 0. Summary and re-bind

| V2 acceptance criterion | Verdict | Evidence |
|---|---|---|
| Report `docs/plans/2026-12-21-final-verification.md` (+ `.en.md`) with verdict, commands, exit codes, evidence on the current bytes | **PASS** | this file + `.en.md`; `check-doc-pairs` exit 0 |
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server -p dshr-kernels -p dshr-agent` | **PASS** | exit 0; **267 passed** (server 213 + agent 46 + kernels 8), 0 failed |
| `cargo test -p dshr-office` | **PASS** | exit 0; **35 passed**, 0 failed |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | **PASS** | exit 0 |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | **PASS** | exit 0; **352/352 PASS** (I1 61, I2 56, 0 FAIL) |
| `check-doc-pairs` / `check-vendor-inventory` / `check-runtime-assets` / `vendor-ui-smoke` / `node --check` | **PASS** | §2: exit 0; inventory clean; 356 exports, 48 modules, 38 packages |
| Upgrade of 38 `ui-*` to 0.3.0-rc.4 + cordis 4.2.1 + store-shim persist did not break I1/I2/Full access | **PASS** | §3: fresh e2e I1 61/61, I2 56/56, Full access labels + policy probe 6/6 on the current binary |
| The symlink `notSymlink` fix works | **PASS** | §4: e2e label + independent `symlink_probe.py` |
| Persistent widths are native again (`ui-layout` persist → `dsh.layout.widths`) | **PASS** | §4: e2e drag/reload/widths/per-session labels; code `persist:{name:LAYOUT_WIDTHS_STORAGE_KEY}` + bootstrap persist |
| F1 handoff (t12) survived INT | **PASS** | §4: independent `handoff_probe.py` on the current binary |
| Old verdicts t9/t13/t15/t17 re-bound to current bytes; no open findings | **PASS** | this report: all gates re-run 2026-12-20T22:35–22:52Z on the current `target/debug/dshr`; no findings |

**Re-bind:** this report replaces the binding of verdicts t9 (I3 policy), t13 (V1
round 2), t15/t17 (review round 2) to the current revision (HEAD `d5a4813` + 235
working changes after INT). Every check below was executed **after** INT on the
current `target/debug/dshr` / current assets; old logs remain history, but the
logs under `docs/reports/2026-12-21-final-verification/` are the ones for
acceptance of the current bytes.

## 1. Commands and exit codes (current bytes)

| # | Command | Exit | Result | Log |
|---|---|---:|---|---|
| 1 | `DSHR_NODE=$(command -v node) cargo test -p dshr-server -p dshr-kernels -p dshr-agent` | 0 | 267 passed, 0 failed | [auto/cargo-test-server-kernels-agent.log](../reports/2026-12-21-final-verification/auto/cargo-test-server-kernels-agent.log) |
| 2 | `cargo test -p dshr-office` | 0 | 35 passed, 0 failed | [auto/cargo-test-office.log](../reports/2026-12-21-final-verification/auto/cargo-test-office.log) |
| 3 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | Finished dev profile | [auto/cargo-check-desktop.log](../reports/2026-12-21-final-verification/auto/cargo-check-desktop.log) |
| 4 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **352/352 PASS** (I1 61, I2 56) | [auto/web-e2e.log](../reports/2026-12-21-final-verification/auto/web-e2e.log) |
| 5 | `python3 scripts/check-doc-pairs.py` | 0 | 142 pairs before adding this report; 143 after (exit 0) | [auto/check-doc-pairs.log](../reports/2026-12-21-final-verification/auto/check-doc-pairs.log) |
| 6 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 40 vendored (38 of 74 ui), 36 decisions, 40 provenance | [auto/check-vendor-inventory.log](../reports/2026-12-21-final-verification/auto/check-vendor-inventory.log) |
| 7 | `sh scripts/check-runtime-assets.sh` | 0 | LICENSE: OK; vendor inventory clean | [auto/check-runtime-assets.log](../reports/2026-12-21-final-verification/auto/check-runtime-assets.log) |
| 8 | `node scripts/vendor-ui-smoke.mjs` | 0 | 356 exports, 48 module registrations, 38 packages, 24 feature, 33 stylesheets | [auto/vendor-ui-smoke.log](../reports/2026-12-21-final-verification/auto/vendor-ui-smoke.log) |
| 9 | `node --check` next.js / file-sidebar.js / commands.js / input-trigger.js / bootstrap.js | 0 | all 5 — OK | [auto/node-check.log](../reports/2026-12-21-final-verification/auto/node-check.log) |
| 10 | `python3 docs/reports/2026-12-20-parity-verification/policy_probe.py /tmp/v1home /tmp/v1fixture …` | 0 | 6/6 scenarios on the current binary | [auto/policy/policy-probe.json](../reports/2026-12-21-final-verification/auto/policy/policy-probe.json) |
| 11 | `python3 docs/reports/2026-12-20-parity-verification/round2/handoff_probe.py` | 0 | F1 handoff PASS on the current binary | [auto/handoff-probe.json](../reports/2026-12-21-final-verification/auto/handoff-probe.json) |
| 12 | `python3 docs/reports/2026-12-21-final-verification/symlink_probe.py` | 0 | symlink notSymlink PASS on the current binary | [auto/symlink-probe.json](../reports/2026-12-21-final-verification/auto/symlink-probe.json) |

The full exit-code journal is [auto/commands.log](../reports/2026-12-21-final-verification/auto/commands.log).
**Environment note:** e2e ran with `DSHR_RUNTIME_AUTO=0` — the documented (t14/t15)
workaround for the environment stall of the node runtime autoload from nodejs.org;
without it the server may fail to start for network reasons unrelated to code.
On the current bytes with `DSHR_RUNTIME_AUTO=0` — 352/352.

## 2. Details of the automated suites

- **267 passed** in the combined run: `dshr-server` 213 (18 integration test binaries + unit; including
  `workspace_files` 11, `slash_commands` 10, `fs_api` unit 3), `dshr-agent` 46
  (approval/Full access), `dshr-kernels` 8 (mode matrix/hard guards). The key I3
  tests are present: `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access`,
  `full_access_preserves_hard_guards_for_unknown_tools`;
  `read_only_access_denies_unknown_and_mcp_tools`; kernels
  `mode_matrix_for_unknown_and_mcp_tools`. 0 failed.
- **cargo test -p dshr-office** — 35 passed: including zip-bomb/preflight and
  preview models (t14/t15); 0 failed.
- **web-e2e 352/352**, 0 `FAIL`: I1 has 61 checks (including 6 logic self-checks,
  symlink, Escape, 4 shortcuts) and I2 has 56 checks (including attachments
  en+ru, data-driven `foo`, notices/errors, feedback store, plan chip effect,
  ru locale). The last line is `web-e2e: 352/352 checks passed`.
- **Static gates:** `check-doc-pairs` exit 0 — 142 pairs at run time (after adding
  this pair — 143, rerun exit 0); `check-vendor-inventory` — clean: 40 vendored,
  38 of 74 reference ui, 36 owner decisions, 40 provenance; `check-runtime-assets`
  — LICENSE OK + vendor clean; `vendor-ui-smoke` — 356 exports, 48 module
  registrations, 38 vendored packages (24 feature), 33 stylesheets; `node --check`
  5/5 OK.

## 3. UI parity after the vendor and store-shim upgrade

### 3.1. What INT changed (the revision under test)

- 38 `dsh-client-ui-*` upgraded to npm `0.3.0-rc.4`; `@deepseek-ai/cordis` →
  `4.2.1` (`crates/server/assets/vendor/decisions.json` note: “38 vendored
  dsh-client-ui-* bundles moved to npm 0.3.0-rc.4; @deepseek-ai/cordis moved to
  4.2.1; reference list 67 -> 74 packages”); the reference list — 74 ui packages
  (`reference-ui-packages.txt`, 74 `@deepseek-ai/dsh-client-ui-*` lines).
- Store-shim `crates/server/assets/runtime/bootstrap.js` now supports `persist`
  (`{name}`/`{key}`/string) via `window.__DSHR_STORAGE__` or `window.localStorage`:
  `persistKeyOf`, `storeStorage()`, a 120 ms delayed write. Vendored
  `ui-layout/client.js` contains `persist:{name:LAYOUT_WIDTHS_STORAGE_KEY}` and
  the `dsh.layout.widths` key — the local ui-layout patch is gone, the stock
  package saves widths.
- `readApiError` preserves `error.kind` (symlink → `notSymlink`); `file-sidebar.js`
  and `web-e2e.py` were updated; `next.js` — 00:18:07 (before the binary build
  01:22:31).

### 3.2. I1 — right panel/formats (fresh e2e, current bytes)

All of the following are `PASS` in `auto/web-e2e.log` (I1 61/61):

- formats: `Markdown renders semantically … not as plain text`, `Code … line
  numbers, language label, syntax highlighting, copy and wrap`, `PNG opens as an
  image`, `SVG`, `CSV opens as a spreadsheet table`, `TSV`, `HTML renders in a
  fully sandboxed srcdoc iframe`, `DOCX renders its document text`, `XLSX renders
  worksheet tabs`, `PPTX`, `PDF renders through the native page viewer`,
  unsupported zip, NUL not-text, missing not-found;
- panel/tabs: expand/guide, file tree click, dedupe, replaceTab, fullscreen
  into/back, narrow <768px fullscreen, close/last-tab collapse, guide no close,
  per-session isolation, reload restore, `dsh.sidebar-right.v1.<sessionId>`;
- errors/edge: not-regular-file, outside-workspace, symlink notSymlink;
- new/preserved after INT: `A workspace directory shows the files-page handoff
  without Retry`, `directory handoff opens the files page rooted at that folder`,
  `a symlink file shows the notSymlink text with not-regular-file and no files
  handoff`, `a directory outside the workspace is an explanation with neither
  Retry nor handoff`.

### 3.3. I2 — `/` menu (fresh e2e, current bytes)

I2 56/56 PASS. Key labels: `typing / opens Add then Commands with the eight DSH
rows in order`, `typing after / filters to Model`, `/per filters to Permission`,
`an unmatched query yields an empty list`, `ArrowDown moves the highlight`,
`ArrowUp moves the highlight back`, `Escape closes the menu without changing the
draft and returns focus`, `Tab accepts the highlighted row and the popup focuses
its search input`, `Shift+Tab closes the model popup without selecting`, `/model
opens popupSelect…`, `choosing a model changes the session model, clears the
draft`, `/permission opens the preset popup`, `mousedown on Compact executes the
host command`, `Enter on /export executes…`, `picking Goal / Plan / Feedback /
File`, `the composer + button opens the same menu`, `no command line entered the
session transcript as a user message`, `ru locale renders … with the reference
labels, aliases and icons`, attachments ru/en refusals, data-driven `foo`,
notices/errors, feedback store, plan chip effect.

### 3.4. Full access / unknown / MCP (current bytes)

- `cargo test` (agent 46 + kernels 8) on the current bytes — green (see §2).
- Fresh e2e on the current bytes: `official Full access sends acknowledge:
  full-access and is audited`, `persistent session banner shows the active Full
  access consequences`, `Full access permission and its banner persist across
  reload`, `Full access stays effective in Plan mode…`, `returning to Coding
  keeps Full access…`, `leaving Full access is audited…`, `approval dialog is
  shown for bash`, `Allow button resolves the approval`.
- Independent `policy_probe.py` (cassette through the current `target/debug/dshr`,
  real MCP via a copy at `/tmp/v1home`), 6/6:
  * FA-01 Full access + `mcp__atlassian-internal__jira_search_jql` → `tool_start`,
    `tool_end`, `done`, **0 approval**, `is_error=false`, a 218-byte reply;
  * FA-02 Full access + `definitely_unknown_r2_tool` → **0 approval**,
    `is_error=true`, `invalid arguments: unknown tool 'definitely_unknown_r2_tool'`;
  * FA-03 Full access + `bash` → 0 approval, 33 bytes;
  * FA-06 Workspace write + the same MCP → 1 approval event, no result until
    cancel; FA-08 Workspace write + bash → 1 approval event, cancel;
  * FA-09 Read-only + the same MCP → 0 approval, `is_error=true`, `denied:
    read-only access does not allow mcp__atlassian-internal__jira_search_jql tools`.
  JSON: `auto/policy/policy-probe.json`; log `auto/policy/policy-probe.log`.

## 4. Symlink fix, persistent widths, F1 handoff — independently on current bytes

- **Symlink `notSymlink` fix.** Fresh e2e: `I1: a symlink file shows the
  notSymlink text with not-regular-file and no files handoff` — PASS (the symlink
  `preview/link-to-readme.md`). Independent `symlink_probe.py` on the current
  binary: a normal `r2/notes.md` opens as Markdown; the final symlink
  `r2/link-to-notes.md → notes.md` yields `code=workspace-file/not-regular-file`,
  `openFiles:false`, `retry:false`, and the localized notSymlink message (the
  probe JSON shows the exact wording). Screenshot:
  [screens/symlink-state.png](../reports/2026-12-21-final-verification/screens/symlink-state.png);
  JSON: `auto/symlink-probe.json`. There is no handoff/Retry for a symlink.
- **Persistent widths.** Fresh e2e: `I1: dragging the rightbar handle persists
  widths in dsh.layout.widths` — PASS; `I1: reload restores the persisted rightbar
  width (dsh.layout.widths)` — PASS; `the second Session persists under its own
  key without leaking into the first` — PASS. Code: vendored `ui-layout/client.js`
  `persist:{name:LAYOUT_WIDTHS_STORAGE_KEY}` + `dsh.layout.widths`; the store-shim
  `bootstrap.js` writes persist keys to `localStorage` (or
  `window.__DSHR_STORAGE__`). Widths are saved by the stock package again, without
  the local patch.
- **F1 handoff (t12) after INT.** `handoff_probe.py` re-run on the current
  binary: `directory_state` = `workspace-file/not-regular-file, openFiles:true,
  retry:false`; clicking `data-document-open-files` → `handoff_state` =
  `root:/tmp/v1fixture/r2, activeKind:files, entries:[a,b,errors,img,office,
  special,archive.zip,data.csv,markdown-full.md,notes.md,page.html,sample.pdf]`;
  `/tmp/v1-outside-r2` → `outside-workspace, openFiles:false, retry:false`.
  JSON: `auto/handoff-probe.json`; log: `auto/handoff-probe.log`.

## 5. Cross-platform and limits

- Linux Lima (round 1, t13/t14): `cargo test -p dshr-kernels -p dshr-agent`
  46+8 passed, native exit 0; `cargo test -p dshr-server` partially (every
  finished binary ok); Windows: `cargo check --target x86_64-pc-windows-gnu`
  exit 0, zigbuild release exit 0, `dshr.exe` in the Windows 11 VM — `--version
  0.3.0`, `serve --safe-mode`, `/v1/tools` 29 — those logs remain in
  `docs/reports/2026-12-20-parity-verification/auto/`.
- INT changed shared JS/vendor assets, the bootstrap shim, docs and dist; no
  platform-specific code changes were reported. The fresh V2 gates ran on macOS
  (server/kernels/agent/office/desktop check/web-e2e/static). No new runs were
  made for Linux/Windows in this round; their evidence is the t13/t14 logs (the
  same shared JS/assets; the changed code is common, not `cfg` branches).
- **Limits:** manual CUA clickthrough was not repeated in V2 (the 9 round-1 CUA
  captures belong to an older vendor-asset revision and are not used here as
  evidence for the current bytes). Current bytes are confirmed by fresh e2e
  (352), policy probe (6), handoff/symlink probes and cargo tests.
  `DSHR_RUNTIME_AUTO=0` is the workaround for the environment stall of the node
  runtime autoload (documented by t14/t15); without it a “server did not become
  healthy” can happen for network reasons, not code. P2 deviations
  (newFilePreview, workspace search, scripted HTML, split/float, tab context
  menu) and the B-07 partial (`/goal` unsupported) remain documented in R1/matrix.

## 6. Findings

**No open findings.** Every gate and independent probe on the current bytes is
PASS; no INT regression was found. Earlier F1 (t12) and F1–F5 (t14/t16) are closed
and re-verified on the current binary (handoff/symlink/policy probe + fresh e2e).

## 7. Reproduction

```sh
cd /Users/maksim/DeepSeekHarnessRust
DSHR_NODE=$(command -v node) cargo test -p dshr-server -p dshr-kernels -p dshr-agent
cargo test -p dshr-office
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
python3 scripts/check-doc-pairs.py
python3 scripts/check-vendor-inventory.py
sh scripts/check-runtime-assets.sh
node scripts/vendor-ui-smoke.mjs
node --check crates/server/assets/next/next.js
node --check crates/server/assets/next/file-sidebar.js
node --check crates/server/assets/next/commands.js
node --check crates/server/assets/next/input-trigger.js
node --check crates/server/assets/runtime/bootstrap.js
```
