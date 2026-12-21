English | [Русский](2026-12-21-filelink-integration.md)

# INT. Integration: a single click on file links opens the file in the right sidebar

- **Date:** 2026-12-21 (Europe/Moscow); rebuild and install — 13:38–13:42 MSK.
- **Task:** t5 (INT), role `link-integrator`, attempt 1
  `2a741237-bfb1-4d3a-ac29-38200dd47248`.
- **Status:** complete; no open findings or blockers.
- **Inputs:** R0 ([2026-12-21-filelink-repro.en.md](2026-12-21-filelink-repro.en.md)),
  I1 ([2026-12-21-filelink-e2e.en.md](2026-12-21-filelink-e2e.en.md)), repair r2
  ([2026-12-21-filelink-r2.en.md](2026-12-21-filelink-r2.en.md)), V1 round 2
  ([2026-12-21-filelink-verification.en.md](2026-12-21-filelink-verification.en.md)),
  RV1 PASS (t4). HEAD = `514b7ebcce281399f4612d7ebfb45a76170b42b2` (`514b7eb`);
  no commit was made.

## 1. Summary

The regression is closed and integrated into a release-ready state:

- **Root cause (R0):** the complaint reproduced only on the stale installed
  `/Applications/Dark Harness.app` (binary from 2026-12-20 21:07, sha256
  `e2256f53…`, built before 514b7eb). The old `next.js` did not call
  `layout.openRightbar`: the `.pI_x6G_rightbarCol` column had width 0 and the
  viewer was rendered at `x=1440`, beyond the 1440 px window edge. Fresh
  514b7eb builds open the link in the right sidebar (9/9 R0 scenarios). The fix
  is to rebuild `dist/` and replace the installed app; t5 did that (§4).
- **V1 round 1 / repair r2 findings (F1, F2) are closed and confirmed by RV1:**
  the fixed `#dshr-official-toolbar` no longer covers
  `[data-collapse-sidebar]`/`[data-fullscreen-toggle]` (`OfficialPanels` in
  `crates/server/assets/next/next.js` reserves the tab strip's `padding-right`
  from the actual overlap); the e2e closes the panel and toggles fullscreen
  with a real CDP click instead of JS `.click()`. Both fixes were re-verified
  by V1 round 2 (t7) and accepted by RV1 (t4).
- **No product code changed in t5:** the final tree equals the RV1-reviewed one
  (`crates/server/assets/next/next.js` +56, `scripts/web-e2e.py` +709). t5
  added documentation (§3) and artifacts (§4).
- **The installed application is updated:** `/Applications/Dark Harness.app` was
  replaced with the rebuilt `dist/dshr.app` (bundle byte-identical, codesign
  verify OK). R0 probe on the installed binary — **9/9**, V1 probe — **87/87**,
  `--only-filelink` — **40/40** (§5).
- **Final gates on the current tree:** web-e2e **392/392**, `cargo test -p
  dshr-server` **213 passed / 0 failed**, desktop check exit 0, check-doc-pairs
  **148 pairs** (§5). No open findings or blockers; limitations — §6.

## 2. RV1 remark disposition

RV1 (t4) — **verdict=pass**, no formal findings. The reviewer's non-blocking
observations and their disposition:

| # | RV1 observation (non-blocking) | Status in t5 |
|---|---|---|
| 1 | I1 report name is `2026-12-21-filelink-e2e.md` instead of `…-filelink-fix.md` from the t2 text | Accepted as equivalent back in RV1; names unchanged, all links consistent. |
| 2 | `padding-right` (217 px at 1440) squeezes 7 file tabs to one-letter labels | Low, cosmetic; controls are visible and clickable, one tab shows its full name. Not changed in t5 (no product edits after RV1); recorded in §6 as a follow-up. |
| 3 | The `useEffect` keeps a body `MutationObserver` + 400 ms interval; cleanup disconnects observers/interval but does not remove `<style id="dshr-official-toolbar-inset">` on unmount | Low hygiene; no behavioural effect/leak observed. Not changed in t5 so the final tree equals the reviewed one; recorded in §6. |
| 4 | `dist/dshr` (`3fa267…`) and installed `e2256f…` are pre-fix; t5 must rebuild/install and re-check installed | **Closed:** `dist/dshr`, `dist/dshr.app`, `target/debug/dshr`, `target/release/dshr` rebuilt/fresh, `/Applications/Dark Harness.app` replaced; installed probe 9/9 and 87/87, installed e2e 40/40 (§4, §5). |

The earlier V1 round 1 findings **F1** (toolbar covered the close/fullscreen
buttons) and **F2** (e2e closed the panel via JS `.click()`) were fixed in t6,
re-verified by V1 round 2 (87/87, `--only-filelink` 40/40, full e2e 392/392) and
confirmed by RV1 — they are closed in the final tree.

## 3. Final tree

`git status --short` (no commit was made; everything is in the working tree):

```text
 M CHANGELOG.en.md
 M CHANGELOG.md
 M crates/server/assets/next/next.js
 M docs/STATUS.en.md
 M docs/STATUS.md
 M scripts/web-e2e.py
?? docs/plans/2026-12-21-filelink-e2e.en.md
?? docs/plans/2026-12-21-filelink-e2e.md
?? docs/plans/2026-12-21-filelink-integration.en.md
?? docs/plans/2026-12-21-filelink-integration.md
?? docs/plans/2026-12-21-filelink-r2.en.md
?? docs/plans/2026-12-21-filelink-r2.md
?? docs/plans/2026-12-21-filelink-repro.en.md
?? docs/plans/2026-12-21-filelink-repro.md
?? docs/plans/2026-12-21-filelink-verification.en.md
?? docs/plans/2026-12-21-filelink-verification.md
?? docs/reports/2026-12-21-filelink-e2e/
?? docs/reports/2026-12-21-filelink-integration/
?? docs/reports/2026-12-21-filelink-r2/
?? docs/reports/2026-12-21-filelink-repro/
?? docs/reports/2026-12-21-filelink-verification/
```

Product code changes (the same ones RV1 reviewed):

- `crates/server/assets/next/next.js` (+56): `OfficialPanels` mounts
  `<style id="dshr-official-toolbar-inset">`; `measure()` uses the rects of
  `[data-sidebar-right-tabstrip]` and `#dshr-official-toolbar` to set
  `padding-right: ceil(strip.right - toolbar.left) + 8px !important`, only
  while the toolbar vertically overlaps the strip; recomputed on `resize`,
  `ResizeObserver(toolbar)`, `MutationObserver(body, childList/subtree)` and a
  400 ms poll. `file-sidebar.js` is untouched.
- `scripts/web-e2e.py` (+709): `run_filelink_click_e2e` and the
  `--only-filelink` flag — a real CDP click `Input.dispatchMouseEvent
  clickCount:1` on `button[class*=fileLink]` in an assistant markdown reply;
  checks the visible `[data-sidebar-right]` and viewer inside the viewport, the
  active file tab/renderer/line band, the independently computed `openResource`
  address, a repeated click, real fullscreen/collapse clicks (`elementFromPoint`
  hit-test) and a hard reload; 40 checks.

Documentation updated in t5:

- `CHANGELOG.md` / `CHANGELOG.en.md` — a new Unreleased subsection "Chat file
  links (2026-12-21)": root cause, the toolbar inset for closing the panel,
  the regression e2e, check results.
- `docs/STATUS.md` / `docs/STATUS.en.md` — a summary bullet and a "Recent
  acceptance" row linking to this report.
- `docs/plans/2026-12-21-filelink-integration.md` (+ `.en.md`) — this report.

## 4. Artifacts and installation

Before/after hashes — [pre-state-sha256.txt](../reports/2026-12-21-filelink-integration/pre-state-sha256.txt),
[post-state-sha256.txt](../reports/2026-12-21-filelink-integration/post-state-sha256.txt).

| Artifact | Before (sha256) | After (sha256) | mtime (MSK) |
|---|---|---|---|
| `target/debug/dshr` | `7f9f7459…` | `7f9f7459…` (unchanged; `cargo build` up-to-date) | 2026-12-21 13:25 |
| `target/release/dshr` | `3fa26733…` | `2289aaec…` | 13:39 |
| `dist/dshr` | `3fa26733…` | `2289aaec…` | 13:39 |
| `dist/dshr.app/Contents/MacOS/dshr` | `0edeb55c…` | `5919e013…` | 13:39 |
| `dist/dshr.app/Contents/MacOS/dshr-desktop` | `86080f1d…` | `c321fa02…` | 13:39 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` | `e2256f53…` | `5919e013…` | 13:39 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr-desktop` | `9f4ac3a0…` | `c321fa02…` | 13:39 |

- `cargo build -p dshr-cli` (debug) — `Finished dev profile … in 0.54s`, exit 0:
  `target/debug/dshr` (built after t6 at 13:25, sha `7f9f7459…`) already
  contained the fix and stayed unchanged; `find crates -name '*.rs' -newer
  target/debug/dshr` and `find crates/server/assets -newer target/debug/dshr`
  are empty.
- `./scripts/package-desktop.sh 0.1.0` — exit 0: release `dshr-cli` 41.28 s +
  `dshr-desktop` 0.31 s, `dist/dshr.app` rebuilt (`Info.plist` — Dark Harness
  0.1.0, `CFBundleIdentifier=dev.dshr.desktop`), ad-hoc `codesign --force
  --deep --sign -`, `codesign --verify --deep --strict` OK
  ([package-desktop.log](../reports/2026-12-21-filelink-integration/package-desktop.log)).
  The ad-hoc-signed copies inside `.app` have a different sha than
  `target/release/*` (normal); `target/release/dshr` itself was copied to
  `dist/dshr` without re-signing (`2289aaec…`).
- Installation: the old `/Applications/Dark Harness.app` is kept at
  `/tmp/DarkHarness-app-old-e2256f.app` (rollback); `dist/dshr.app` was put in
  its place with `ditto`. `diff -rq dist/dshr.app "/Applications/Dark
  Harness.app"` — identical; `codesign --verify --deep --strict` — OK; the app
  was not running during the replacement.
- Markers: `dshr-official-toolbar-inset` — 2 occurrences in
  `target/debug/dshr`, `target/release/dshr`, `dist/dshr`,
  `dist/dshr.app/.../dshr` and the installed binary (before t5: 0 in
  `dist/dshr` and installed); file-sidebar marker (`Dark Harness right-side
  file sidebar (parity with DSH 0.3.0-rc.4)`) — 1 in all listed binaries.

## 5. Final checks

All runs on the current tree (HEAD `514b7eb` + working copy), 2026-12-21
13:39–13:47 MSK. Logs are in
[docs/reports/2026-12-21-filelink-integration](../reports/2026-12-21-filelink-integration/).

| Command | Exit | Result | Log |
|---|---|---|---|
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server` | 0 | **213 passed, 0 failed, 0 ignored** (20 test result lines, incl. doc-tests) | [cargo-test-dshr-server.log](../reports/2026-12-21-filelink-integration/cargo-test-dshr-server.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile … in 0.39s` | [desktop-check.log](../reports/2026-12-21-filelink-integration/desktop-check.log) |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **web-e2e: 392/392 checks passed** (≥ 352) | [web-e2e-full.log](../reports/2026-12-21-filelink-integration/web-e2e-full.log) |
| `… scripts/web-e2e.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink` | 0 | **40/40** | [filelink-only-installed.log](../reports/2026-12-21-filelink-integration/filelink-only-installed.log) |
| `… --binary dist/dshr --only-filelink` | 0 | **40/40** | [filelink-only-dist.log](../reports/2026-12-21-filelink-integration/filelink-only-dist.log) |
| `… --binary dist/dshr.app/Contents/MacOS/dshr --only-filelink` | 0 | **40/40** | [filelink-only-distapp.log](../reports/2026-12-21-filelink-integration/filelink-only-distapp.log) |
| `python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --out …/filelink-probe-installed-new.json` | 0 | **9/9** R0 scenarios, `sidebarPresent=true`; JSON: `binary_sha256=5919e013…` | [filelink-probe-installed-new.log](../reports/2026-12-21-filelink-integration/filelink-probe-installed-new.log) |
| `python3 docs/reports/2026-12-21-filelink-verification/filelink_verify_probe.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --out …/verify-probe-installed.json --screens …/screens-installed` | 0 | **87/87**, `ok=true` | [verify-probe-installed.log](../reports/2026-12-21-filelink-integration/verify-probe-installed.log) |
| `python3 scripts/check-doc-pairs.py` | 0 | **148 pairs checked** | [check-doc-pairs.log](../reports/2026-12-21-filelink-integration/check-doc-pairs.log) |
| `codesign --verify --deep --strict "/Applications/Dark Harness.app"`; `diff -rq dist/dshr.app "/Applications/Dark Harness.app"` | 0 | OK; bundle-identical | [post-state-sha256.txt](../reports/2026-12-21-filelink-integration/post-state-sha256.txt) |

Environment note: `cargo test -p dshr-server` without `DSHR_NODE` does not
finish in reasonable time in this environment — `plugins_live.rs` looks for
Node (`DSHR_NODE` → node pack → downloading pinned Node from nodejs.org,
~600 s per test). The green run used `DSHR_NODE=$(command -v node)` (Node
v26.13.0), as in I1/t6/t7; this is an environment limitation, not code.

## 6. Limitations (non-blocking)

- **Link surface:** markdown links in assistant replies (including links after
  a tool call) are verified and clickable. `@`-mentions and links inside tool
  results are not rendered on this build (`ui-reference`/`ui-tool` are not
  loaded) — not a 514b7eb regression, out of scope (R0 §9, V1 §6).
- **Low, cosmetic (RV1 item 2):** the reserved `padding-right` (217 px at 1440)
  squeezes 7 file tabs to one-letter labels; the `+`/fullscreen/collapse
  controls are visible and clickable, and with one tab the name `readme.md` is
  shown in full. A candidate for a separate layout task.
- **Low hygiene (RV1 item 3):** the injected `<style>` is not removed when
  `OfficialPanels` unmounts; observers and the interval are disconnected in
  cleanup. No observed effect; product code was not changed after RV1 so the
  final tree equals the reviewed one.
- **Installed check method:** the probes/e2e run on the installed binary
  (`/Applications/Dark Harness.app/Contents/MacOS/dshr`) as a headless
  `dshr serve` + CDP 1440×900, not through an interactive WKWebView/CUA. The
  desktop is a webview over the same `dshr serve`; the installed bundle is
  byte-identical to `dist/dshr.app` and passes codesign. The interactive CUA
  desktop check was not repeated in this round (its scope is as in
  `docs/STATUS.md`).
- **No commit was made** per task: the changes and new reports are in the
  working tree. The old installed build is at
  `/tmp/DarkHarness-app-old-e2256f.app` (temporary rollback backup).
- Earlier accepted parity limitations (R1/Office/`@`-mentions etc.) are
  unchanged — see [2026-12-20-parity-integration.en.md](2026-12-20-parity-integration.en.md).

## 7. Evidence

Everything is in [docs/reports/2026-12-21-filelink-integration](../reports/2026-12-21-filelink-integration/):

- `pre-state-sha256.txt`, `post-state-sha256.txt` — artifact hashes/mtime/
  markers before and after, source freshness check, codesign, bundle diff.
- `package-desktop.log`, `cargo-build-debug.log`, `desktop-check.log` — build/
  packaging and desktop check logs.
- `cargo-test-dshr-server.log` — `cargo test -p dshr-server` (213 passed).
- `web-e2e-full.log` — the full run (392/392); `filelink-only-installed.log`,
  `filelink-only-dist.log`, `filelink-only-distapp.log` — `--only-filelink`
  40/40 on the installed/`dist`/bundle binaries.
- `filelink-probe-installed-new.json` + `.log` — R0 probe (9/9) on the
  installed binary; `verify-probe-installed.json` + `.log` — V1 probe (87/87)
  on the installed binary; `screens-installed/` — 11 V1 screenshots (10
  `click-*.png` + `collapsed.png`).
- `check-doc-pairs.log` — the final documentation pairs run.

Related reports: [R0](2026-12-21-filelink-repro.en.md),
[I1 e2e](2026-12-21-filelink-e2e.en.md),
[repair r2](2026-12-21-filelink-r2.en.md),
[V1](2026-12-21-filelink-verification.en.md),
[t10 parity integration](2026-12-20-parity-integration.en.md).
