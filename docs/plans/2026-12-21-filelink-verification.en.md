English | [Русский](2026-12-21-filelink-verification.md)

# V1. Verification: a single click on file links opens the right sidebar

- **Date:** 2026-12-21 (Europe/Moscow); runs 12:52–13:17 MSK; round 2 (t7) — 13:30–13:47 MSK.
- **Task:** t3 (V1), role `verification-engineer` (`link-qa`), attempt 1
  `97042d28-1181-487b-98ea-6b58ab8891a2`.
- **Input:** R0 ([2026-12-21-filelink-repro.en.md](2026-12-21-filelink-repro.en.md)),
  I1 ([2026-12-21-filelink-e2e.en.md](2026-12-21-filelink-e2e.en.md)); HEAD =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` (`514b7eb`).
- **Re-verification (round 2, t7, after repair t6):** **PASSED** — F1 and F2
  fixed: the independent V1 probe on the rebuilt `target/debug/dshr`
  (`7f9f7459…`) — **87/87**, exit 0; full web-e2e — **392/392**;
  `--only-filelink` — **40/40**; pre-fix `dist/dshr` (`3fa267…`) — red: 36/40 and
  V1 probe 87/88; old installed `e2256f` — 10/40. Details — §8; §1–§7 is the
  round 1 history (t3).
- **Round 1 verdict (t3):** **FAILED** — the main regression is independently confirmed
  (a single click on a file link opens the file in the visible right sidebar on
  `target/debug/dshr` and `dist/dshr`), but the "closing the panel" criterion
  is **not met**: a real mouse click on the right-sidebar close button
  `[data-collapse-sidebar]` lands on the fixed `#dshr-official-toolbar`
  (**Market** button, `#dshr-open-market`) and opens the Market modal; the
  panel stays open. The cause is the fixed panel with `z-index: 2147483640`
  covering the right edge of the new right sidebar's tab strip. The I1 test
  does not catch this because it collapses the panel via JS `.click()`
  (`scripts/web-e2e.py:1220`). Findings: **F1** and **F2** (§3).

## 1. Binaries and build freshness

| Binary | mtime (MSK) | sha256 | `file-sidebar` marker¹ | V1 probe | I1 e2e |
|---|---|---|---:|---|---|
| `target/debug/dshr` | 2026-12-21 09:59:05 | `df8e722f6c15215c5b862ec1c194adcf426c8cb762e2430037275f81cd24ed35` | 1 | **87/88** (FAIL F1) | **37/37**, full 389/389 |
| `dist/dshr` | 2026-12-21 01:30:45 | `3fa26733feeb61beca0b518908f54db512e55bf87107d06c85d6f5c8205ef8db` | 1 | **87/88** (FAIL F1) | **37/37** |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` (installed, before 514b7eb) | 2026-12-20 21:07:09 | `e2256f533fb9bc855520f267540da69e64eb58bbcc77de88b1a0682fea328e9f` | 0 | — (R0: 0/8) | **10/37** (red, exit 1) |

¹ `grep -c -a -F "Dark Harness right-side file sidebar (parity with DSH 0.3.0-rc.4)" <binary>`: 1 for
`target/debug` and `dist`, 0 for the installed one.

Freshness of `target/debug/dshr`: `find crates -name '*.rs' -newer target/debug/dshr`
and `find crates/server/assets -newer target/debug/dshr -type f` are empty — the
binary was built after the last source change (HEAD 514b7eb was committed at
09:01:22). At V1 time the installed `/Applications/Dark Harness.app` is still
old (`e2256f`, no file-sidebar); its replacement is t5 (INT). All "after" checks
were run on fresh binaries built from 514b7eb: `target/debug/dshr` and
`dist/dshr`.

## 2. Independent click verification (not via the I1 test)

V1 script:
[filelink_verify_probe.py](../reports/2026-12-21-filelink-verification/filelink_verify_probe.py).
It was written for this verification: it does **not** call
`run_filelink_click_e2e` from I1 or `filelink_probe.py` from R0 and only reuses
the generic stdlib-CDP helpers of `scripts/web-e2e.py` (`load_smoke`,
`start_serve_with_retry`, `evaluate`). Own throwaway `dshr serve`, own
home/workspace/cassette/port, own fixtures under `verify/…` with own body
markers (`V1-…-BODY`), own assertion logic.

Method: prompt in `[data-composer-input]` (`Input.insertText` + Enter) → the
assistant reply with a markdown link → find `button[class*=fileLink]` by
`innerText` → `scrollIntoView({block:'center'})` →
`document.elementFromPoint(center)` points at the button itself → a **single**
CDP click `Input.dispatchMouseEvent mousePressed+mouseReleased,
button:"left", clickCount:1`. No JS `.click()` on links.

Per scenario (8–9 checks): exactly one trusted click event (`detail=1`,
`isTrusted=true`) on the fileLink button; `[data-sidebar-right]` exists, rect
`x=792, w=648, h=900` inside the 1440×900 viewport, `display:flex`,
`visibility:visible`, `opacity:1`; `[data-document-preview-root]` is visible in
the viewport (`x=792, w=648, h=855`); active tab `kind=file` with the basename;
renderer `markdown|text|code`; `[data-document-error]` empty; preview text
contains that file's body marker; `sidebarRight.openResource` was called exactly
once with an address **computed independently in Python**
(`dsh-resource://file/session/<sid>/<quote(realpath)>`) and returned the active
tab id; `error`/`unhandledrejection`/`console.error` empty; for line links —
`options.params.line=N`, `[data-line=N]` with `animationName=dshr-line-band`
and the line text; a second single click — same `activeId`, same
`tabCount`/`fileTabCount`, again one `openResource` call.

| id | link | `target/debug` | `dist` |
|---|---|---|---|
| relative | `verify/readme.md` | PASS: `readme.md`, markdown | PASS |
| absolute | absolute path to `verify/nested/abs.md` | PASS: `abs.md`, markdown | PASS |
| space-encoded | `verify/nested/with%20space.md` | PASS: `with space.md`, markdown | PASS |
| hash-question | `verify/nested/hash%23q%3F.md` | PASS: `hash#q?.md`, markdown | PASS |
| cyrillic | `verify/nested/кириллица.md` | PASS: `кириллица.md`, markdown | PASS |
| line-colon | `verify/nested/lines.txt:4` | PASS: `lines.txt`, text, line 4 (`dshr-line-band`) | PASS |
| line-hash | `verify/nested/lines.txt#L9` | PASS: `lines.txt`, text, line 9 | PASS |
| line-code | `verify/nested/code.py:7` | PASS: `code.py`, code, line 7 | PASS |
| after-collapse-relative | after the panel is closed → `verify/readme.md` | PASS: panel visible again, `readme.md`, 7 tabs preserved | PASS |
| after-hard-reload-relative | `Page.reload({ignoreCache:true})` → `verify/readme.md` | PASS: 7 tabs restored, click opens `readme.md` | PASS |

A second single click (in every scenario) — PASS on both binaries.
Total: **87/88** checks passed on `target/debug/dshr` and **87/88** on
`dist/dshr`; the only FAIL is "a real mouse click on
`[data-collapse-sidebar]` closes the visible right sidebar" (F1, §3). Logs:
[verify-probe-main.log](../reports/2026-12-21-filelink-verification/verify-probe-main.log),
[verify-probe-dist.log](../reports/2026-12-21-filelink-verification/verify-probe-dist.log);
JSON:
[verify-probe-main.json](../reports/2026-12-21-filelink-verification/verify-probe-main.json),
[verify-probe-dist.json](../reports/2026-12-21-filelink-verification/verify-probe-dist.json);
screenshots after the click: `screens/click-*.png` and
`screens-dist/click-*.png`.

### 2.1. Closing the panel — a real click does not work

Measurements from the `target/debug/dshr` run (the same numbers on `dist/dshr`):

- `[data-collapse-sidebar]` (aria-label "Collapse right sidebar"): rect
  `[1410, 10, 24, 24]`, centre `(1422, 22)`.
- `#dshr-official-toolbar` (fixed, `top:10px; right:12px`): rect
  `[1231, 10, 197, 24]`: Settings `[1231..1296]`, Plugins `[1302..1363]`,
  **Market `[1369..1428]`**; `#dshr-official-panels-root` — `position:fixed`,
  `z-index: 2147483640`.
- `document.elementFromPoint(1422, 22)` → `BUTTON#dshr-open-market` ("Market").
  `collapseIsTopAtCenter=false`. The close button is covered on 18 of its 24 px
  (its centre lies inside Market); `[data-fullscreen-toggle]`
  `[1383, 10, 24, 24]` is covered completely.
- A real single click (`clickCount:1`) is delivered (`isTrusted=true,
  detail=1`) to the `BUTTON` "Market" → the Market modal opens
  (`#dshr-panel-close` is present, label `Close`), `[data-sidebar-right]` stays
  `x=792, w=648, h=900` (`shown=true`). Screenshot:
  [screens/collapsed.png](../reports/2026-12-21-filelink-verification/screens/collapsed.png)
  — the Market modal over the still-open panel.
- Calling the normal handler directly
  `document.querySelector('[data-collapse-sidebar]').click()` closes the panel
  (`sidebarRect` absent) — the `controller.collapse()` logic is fine; the issue
  is the overlay/hit-testing. After that, a single click on `vclosenotes` opens
  the panel again (`readme.md`, markdown, `fileTabCount=7`, the same
  `activeId`), no errors. So the scenario "panel closed → click on a link opens
  it" works by itself; what does not work is closing via the user's click on
  the button.

## 3. Findings

### F1 — medium — the right-sidebar close button is covered by the fixed `#dshr-official-toolbar`

- **file:** `crates/server/assets/next/next.js:1181` (the
  `#dshr-official-toolbar` panel; the `#dshr-official-panels-root` root with
  `z-index:2147483640` is in the same block, lines 1173–1192) and
  `crates/server/assets/next/file-sidebar.js:2306` (the
  `[data-collapse-sidebar]` button; `[data-fullscreen-toggle]` is at line 2298).
- **problem:** In the 514b7eb build the right sidebar spans the full window
  height, and its tab strip (`data-sidebar-right-tabstrip`, y=0..45) runs under
  the fixed Settings/Plugins/Market toolbar at its right edge
  (`#dshr-official-toolbar`, z-index 2147483640, `top:10px; right:12px`, 197 px
  wide). As a result `[data-collapse-sidebar]` (rect 1410..1434) and
  `[data-fullscreen-toggle]` (1383..1407) are covered in their centres by the
  Market button (1369..1428): a real mouse click on the close button hits
  Market, opens the Market modal and **does not close the right sidebar**.
  Reproduced identically on `target/debug/dshr` (`df8e72…`) and `dist/dshr`
  (`3fa267…`), 87/88 in the independent probe; independent of the tab count
  (one tab is enough — on the `click-relative.png` screenshot the
  close/fullscreen buttons are not visible behind Settings/Plugins/Market).
  The `collapse()` handler works when called directly, i.e. the defect is the
  overlay/hit-testing. The `#dshr-official-toolbar` panel appeared in
  `dae1a2a`, the new right sidebar tab strip in 514b7eb; together they cause
  the "closing the panel" regression.
- **requiredFix:** resolve the overlap: reserve room for the fixed panel in the
  right sidebar tab strip (e.g. `padding-right` on
  `[data-sidebar-right-tabstrip]` ≥ the toolbar width + gap, derived from
  `#dshr-official-toolbar`), or hide/shift `#dshr-official-toolbar` while the
  right sidebar is expanded, or move its buttons into a shared top row. After
  the fix `document.elementFromPoint(centre)` for `[data-collapse-sidebar]` and
  `[data-fullscreen-toggle]` must return those buttons, and a real single click
  must close the panel. Then rebuild `dist/desktop` (t5).

### F2 — medium — the I1 regression test closes the panel via JS `.click()`, not a real click

- **file:** `scripts/web-e2e.py:1220`.
- **problem:** In `run_filelink_click_e2e` the collapse step calls
  `document.querySelector('[data-collapse-sidebar]')?.click()` from JavaScript.
  The check "I1: chat file-link setup collapses [data-sidebar-right] via the
  close control" therefore PASSes on a build where a real mouse click at the
  centre of that button lands on Market and does not close the panel (F1). In
  effect the "closing the panel" criterion is not covered by a real user click;
  the test gives false confidence. JS clicks are also used elsewhere
  (`scripts/web-e2e.py:9966`, `10251`), but the step at line 1220 matters for
  V1.
- **requiredFix:** use the same real single CDP click in the collapse step
  (`Input.dispatchMouseEvent mousePressed+mouseReleased, clickCount:1`) as for
  links: before the click verify that `elementFromPoint(centre)` is inside
  `[data-collapse-sidebar]`, after the click — `[data-sidebar-right]` is absent
  / not visible. Such a test must be red on the current build before fixing F1
  and green after.

## 4. Red/green of the regression test

```bash
# red — the installed binary BEFORE 514b7eb (e2256f…, no file-sidebar)
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink
# filelink-e2e: 10/37 checks passed ; exit 1
# only the 10 openResource address checks PASS; all visible-panel/line/repeat
# checks FAIL (sidebarPresent=false, sidebarVisible=false)

# green — fresh 514b7eb
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary target/debug/dshr --only-filelink      # 37/37, exit 0
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary dist/dshr --only-filelink              # 37/37, exit 0
```

Logs:
[filelink-only-old.log](../reports/2026-12-21-filelink-verification/filelink-only-old.log)
(10 PASS, 27 FAIL, `EXIT:1`),
[filelink-only-debug.log](../reports/2026-12-21-filelink-verification/filelink-only-debug.log),
[filelink-only-dist.log](../reports/2026-12-21-filelink-verification/filelink-only-dist.log).

On "fails on 514b7eb (pre-fix)": per R0 §7 the fresh 514b7eb source is already
fixed (it has the new `file-sidebar.js` with `layout.openRightbar`), so a
rebuild of 514b7eb passes the test (green), while "pre-fix" is the installed
build before 514b7eb (`e2256f`, file-sidebar marker = 0), on which the test
fails (10/37). Red/green is confirmed as `e2256f` → 514b7eb: fail before the
fix, pass after. No other "514b7eb without the fix" exists.

## 5. Gates and commands

| Command | exit | Result | Log |
|---|---:|---|---|
| `cargo test -p dshr-server` (exactly as in verify, without `DSHR_NODE`) | — | did not finish in 21 min: `plugins_live.rs` 26/29 ok, the rest wait for a ~600 s curl for the pinned Node; stopped manually (not a FAIL) | [cargo-test-dshr-server-no-dshr-node.log](../reports/2026-12-21-filelink-verification/cargo-test-dshr-server-no-dshr-node.log) |
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server` | 0 | 213 passed, 0 failed | [cargo-test-dshr-server.log](../reports/2026-12-21-filelink-verification/cargo-test-dshr-server.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile … in 0.80s` | [desktop-check.log](../reports/2026-12-21-filelink-verification/desktop-check.log) |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **389/389 checks passed** (352 previous + 37 I1) | [web-e2e-full.log](../reports/2026-12-21-filelink-verification/web-e2e-full.log) |
| `… --binary target/debug/dshr --only-filelink` | 0 | 37/37 | [filelink-only-debug.log](../reports/2026-12-21-filelink-verification/filelink-only-debug.log) |
| `… --binary dist/dshr --only-filelink` | 0 | 37/37 | [filelink-only-dist.log](../reports/2026-12-21-filelink-verification/filelink-only-dist.log) |
| `… --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink` | 1 | 10/37 (red, pre-fix) | [filelink-only-old.log](../reports/2026-12-21-filelink-verification/filelink-only-old.log) |
| `python3 docs/reports/2026-12-21-filelink-verification/filelink_verify_probe.py --binary target/debug/dshr --out …/verify-probe-main.json --screens …/screens` | 1 | **87/88** (F1) | [verify-probe-main.log](../reports/2026-12-21-filelink-verification/verify-probe-main.log) |
| `… filelink_verify_probe.py --binary dist/dshr --out …/verify-probe-dist.json --screens …/screens-dist` | 1 | **87/88** (F1) | [verify-probe-dist.log](../reports/2026-12-21-filelink-verification/verify-probe-dist.log) |
| `python3 docs/reports/2026-12-21-filelink-repro/surface_probe.py --binary target/debug/dshr --out …/surface-probe-fresh.json` | 0 | @-mention/tool-result surfaces absent (§6) | [surface-probe-fresh.log](../reports/2026-12-21-filelink-verification/surface-probe-fresh.log) |
| `python3 scripts/check-doc-pairs.py` | 0 | 146 pairs checked | — |

In this environment `cargo test -p dshr-server` without `DSHR_NODE` does not
finish in a reasonable time: `plugins_live.rs` (29 tests) starts the Cordis
manager, which looks for Node (`DSHR_NODE` → installed node pack → download of
the pinned Node from nodejs.org); with nodejs.org unreachable each such test
waits ~600 s. After 21 min of running: 154 ok across all crates, 26/29
`plugins_live` ok, 3 tests still "running for over 60 seconds" — the run was
stopped manually (not a FAIL). The same run with
`DSHR_NODE=$(command -v node)` (as in I1) completed fully: **213 passed,
0 failed, 0 ignored**, exit 0 (20 suites + doc-tests). The delay is the
environment (network), not the code; it matches I1's note. So the green cargo
test result is confirmed with `DSHR_NODE`, not with an empty environment.

`web-e2e` — 389/389 ≥ 352/352: it includes the previous 352 checks and the 37
new I1 checks (`filelink-e2e: 37/37` in the full-run log). `DSHR_RUNTIME_AUTO=0`
is needed by web-e2e, `DSHR_REQUIRE_LIVE=1` keeps live scenarios from skipping.

## 6. `@`-mention and tool-result link surfaces

A fresh surface probe run (12:57 MSK, the same `target/debug/dshr`) repeats R0
§9:

- **`@` file mentions:** typed `@` into the composer → `listboxes:0`,
  `options:[]`, `popupText:""`, `loadedHasReference:false` → no UI surface
  (`ui-reference` is not loaded).
- **links in tool results:** cassette with `tool-call`/`tool-result`; the DOM
  has `flowKinds: user, turn-process, tool-call, assistant-step, turn-tail`;
  `bodyHasToolLinkText:false`; `fileLinkButtons: ["toolanswer"]` is only the
  assistant's markdown link after the tool call. There is no `tool-link` text
  in the body — the link-inside-tool-result surface is not rendered in this
  build (`ui-tool` is not connected), so there is nothing to click. This is
  not an I1 regression and not a regression from 514b7eb (R0 §9), outside the
  "single click" scope.
- **the markdown link in the turn after the tool call** ("toolanswer" /
  `notes.md`) — `post_tool_link.found=true`; after the click
  `sidebarPresent=true`, `activeText="notes.md"`, `renderer="markdown"`.

So among the "link surfaces" only assistant markdown links (including links
after a tool call) are clickable in the current build; they are the ones
verified independently in §2 across all path forms, lines, repeat, closing and
reload.

## 7. Evidence, limitations

- V1 probe: [filelink_verify_probe.py](../reports/2026-12-21-filelink-verification/filelink_verify_probe.py),
  [debug_collapse.py](../reports/2026-12-21-filelink-verification/debug_collapse.py),
  [debug-collapse.log](../reports/2026-12-21-filelink-verification/debug-collapse.log)
  (overlap diagnostics: strip scrollWidth=clientWidth=648, controls
  fullscreen `[1383,10,24,24]`/collapse `[1410,10,24,24]`, hit at the centre —
  BUTTON "Market").
- JSON/logs of the runs — tables in §2 and §5; screenshots — `screens/` (main:
  `click-relative.png`, `click-absolute.png`, `click-space-encoded.png`,
  `click-hash-question.png`, `click-cyrillic.png`, `click-line-colon.png`,
  `click-line-hash.png`, `click-line-code.png`, `click-after-collapse-relative.png`,
  `click-after-hard-reload-relative.png`, `collapsed.png`) and `screens-dist/`.
- V1 did not change product code; only `docs/plans/` and `docs/reports/` were
  touched (V1 scope). `scripts/web-e2e.py` (the I1 change) was not edited.
- Limitations: headless Chrome (CDP 1440×900), not the desktop WKWebView; the
  installed `/Applications/Dark Harness.app` stays old until t5 (`e2256f`, red)
  — the final check after installing and rebuilding `dist/desktop` belongs to
  t5 (INT). F1 was observed on the web shell `/`; the desktop serves the same
  HTML/JS (desktop = a WebView over the same `dshr serve`), so the overlap
  should reproduce there as well.

## 8. Round 2 (t7, after repair t6): F1/F2 fixed — PASSED

- **Task:** t7 (verification round 2), attempt 1
  `42a20117-2b7d-4f1f-83bb-bcdae095aa75`; input — t6
  ([2026-12-21-filelink-r2.en.md](2026-12-21-filelink-r2.en.md)).
- **What t6 changed:** `crates/server/assets/next/next.js` (`OfficialPanels`) —
  the `useEffect` mounts `<style id="dshr-official-toolbar-inset">`; `measure()`
  computes the overlap of `[data-sidebar-right-tabstrip]` with
  `#dshr-official-toolbar` and sets `padding-right: ceil(overlap) + 8px
  !important` (the rule is empty without an overlap); `scripts/web-e2e.py` —
  the collapse step now checks `elementFromPoint(centre)` for
  `[data-collapse-sidebar]`/`[data-fullscreen-toggle]`, does a real-click
  round-trip of fullscreen and a real single CDP click on collapse (40 checks
  in the I1 block instead of 37). `file-sidebar.js` was not changed.
- **Binary:** `target/debug/dshr`, sha256
  `7f9f745993c454331a4ac123dfa58823dfdfdcef0daee7c136470e32bcc880c3`,
  mtime 2026-12-21 13:25:08. `find crates -name '*.rs' -newer target/debug/dshr`
  and `find crates/server/assets -newer target/debug/dshr` are empty — the
  binary is newer than the sources. The `dshr-official-toolbar-inset` string in
  the binary: `target/debug` — 2 occurrences, `dist` — 0 (dist is still
  pre-fix; its rebuild is t5).
- **Independent V1 probe (the same one, 10 scenarios, own fixtures): 87/87, exit 0** —
  [r2/verify-probe-main.json](../reports/2026-12-21-filelink-verification/r2/verify-probe-main.json),
  [r2/verify-probe-main.log](../reports/2026-12-21-filelink-verification/r2/verify-probe-main.log).
  (Round 1 had 88 checks: the 88th was a diagnostic fallback check that was
  added only when the real collapse click failed; it is not needed now.)
  All link checks PASS (relative/absolute/%20/%23%3F/Cyrillic, line
  `:4`/`#L9`/code `:7`, repeat click, reopen, hard reload; visible panel
  648×900 in 1440×900). Closing the panel now: `#dshr-official-toolbar`
  `[1231,10,197,24]` (unchanged), `[data-collapse-sidebar]` `[1198,10,24,24]`
  (centre 1210,22), `[data-fullscreen-toggle]` `[1171,10,24,24]`;
  `elementFromPoint(1210,22)` is an `svg` inside the button,
  `collapseIsTopAtCenter=true`; the real click (`isTrusted=true, detail=1`)
  closes the panel: `[data-sidebar-right]` is absent (`sidebarPresent=false`),
  no modal; the fallback branch was not used. After that, one click on
  `vclosenotes` reopens the panel (`readme.md`, 7 tabs preserved); hard reload
  → `vnotes2` works. Screenshots — `r2/screens/`: `collapsed.png` (panel
  closed, Market modal not open), `click-line-code.png` (`+`/fullscreen/collapse
  buttons visible left of the toolbar).
- **Red/green (updated test):** pre-fix `dist/dshr` (`3fa267…`, 514b7eb without
  t6) — **36/40, exit 1**, 4 FAIL: hit-test of collapse and fullscreen
  (`hitId: dshr-open-market`), fullscreen round-trip, real collapse click;
  the V1 probe on it — **87/88** (collapse FAIL, rect `[1410,10,24,24]`,
  hit = `#dshr-open-market`). Old installed `e2256f` (before 514b7eb) —
  **10/40, exit 1**. Green: `--only-filelink` on the new `target/debug` —
  **40/40, exit 0**; full web-e2e — **392/392, exit 0**.
- **Gates:** `DSHR_NODE=$(command -v node) cargo test -p dshr-server` — 213
  passed, 0 failed, 0 ignored, exit 0
  ([r2/cargo-test-dshr-server.log](../reports/2026-12-21-filelink-verification/r2/cargo-test-dshr-server.log));
  `cargo check --manifest-path crates/desktop/Cargo.toml --locked` — exit 0,
  `Finished dev profile … in 0.15s`
  ([r2/desktop-check.log](../reports/2026-12-21-filelink-verification/r2/desktop-check.log)).
  Without `DSHR_NODE` the exact `cargo test -p dshr-server`, as in round 1,
  waits ~600 s for the pinned Node in `plugins_live.rs` (environment, not
  code); the run was done with `DSHR_NODE`, as in I1/t6.
- **Observation (low, non-blocking):** the reserved `padding-right` (217 px at
  1440) squeezes 7 file tabs to one-letter labels (`r...`, `a...`, …;
  `r2/screens/click-line-code.png`); with one tab the `readme.md` label is
  fully visible (`r2/screens/click-relative.png`). The `+`/fullscreen/collapse
  buttons are visible and clickable. If it matters, a separate task can lay the
  toolbar and tab strip out differently.
- **Limitations:** checked on the web shell `/` (Chrome/CDP 1440×900). The
  installed `/Applications/Dark Harness.app` is still old (`e2256f`),
  `dist/dshr` is still pre-fix (`3fa267…`); rebuilding/installing `dist/desktop`
  and the final check of the installed app are t5 (INT).
