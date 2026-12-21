[Русский](2026-12-20-parity-verification.md) | English

# V1. Independent parity verification of Dark Harness vs DSH 0.3.0-rc.4: formats, `/` menu, Full access, tools, cross-platform

- **Date:** 2026-12-20/21 (Europe/Moscow).
- **Task:** t6 (V1), role `qa-engineer`, attempt 1. Dependencies: I1 (t3), I2 (t4),
  I3 (t5), R1 (t2), R2 (t1).
- **Round 2:** t13 (attempt 1). F1 (P0 R1 A-14) was fixed in t12 and independently
  re-verified; final verdict — **PASS** (§13).
- **Amendment after RV1 (t7) / repair t14 (2026-12-21):** RV1 reported F1–F5 (Office
  P0 conversion, Windows UNC, zip bomb, tests, Escape/shortcuts/symlink). F1 is
  closed by an agreed R1 amendment (§3.11 rewritten by parity-analyst: Office is P1
  best-effort structured preview, PDF conversion deferred to P2; captain decision
  2026-12-21); F2–F5 were fixed in t14. The **A-08 PASS mark is withdrawn**
  (AMENDED), see §14.
- **Tree under test:** `d5a4813` + working changes of I1–I3 and related tasks
  (48 changed/new files at run time; V1 did not change product code). Server under
  test: `target/debug/dshr`, sha256
  `09c3888e1e3b5cc6b2eb1886e6899e7cf4638fe40e3efcaa0dbed0502a6826cc`, `dshr 0.3.0`.
- **Stand:** macOS 27.2.1 (26B131), arm64; Google Chrome 159.0.8154.113
  (headless/CDP); Windows 11 VM (`.vm`, QEMU/TCG); Linux Lima `anneal`
  (Ubuntu 24.04, kernel 7.0.0-44).
- **Evidence:** [docs/reports/2026-12-20-parity-verification/](../reports/2026-12-20-parity-verification/)
  (logs, JSON, screenshots).

## 0. Summary

**Verdict (round 2): PASS.** Defect F1 (R1 A-14, P0, medium) found in round 1
was fixed in t12 and independently re-verified in round 2: a directory inside
the workspace now hands off to the files page without Retry, a directory outside
the workspace is an explanation without Retry/handoff (§13). The automated
suites are green: `cargo test -p dshr-server` exit 0 (201 passed), desktop check
exit 0, web-e2e 328/328 exit 0.

| Area | Verdict | Basis |
|---|---|---|
| Automated suites (server, kernels+agent, desktop check, web-e2e) | **PASS** | §2–3: exit 0; 201 + 54 passed; web-e2e 328/328 |
| R1 A: right panel and formats | **PASS** (F1 fixed) | A-01…A-21, A-23 PASS; A-14 PASS after the t12 fix (handoff + no Retry) — §4, §13; P2 deferred |
| R1 B: `/` menu and keyboard | **PASS** (B-07 — P0 partial: t16 deviations) | 44 e2e I2 checks in round 1 → 56 after the t16 repair (t17 PASS) + CUA screenshots + CDP DOM (§5, §15) |
| Full access / unknown / MCP / approval / registry | **PASS** | policy probe 6/6 + kernels/agent tests (§6) |
| R2: inventory and tool clickthrough | **PASS** | 247/247 accounted: 245 cassette sweep, ask_user, memory_cleanup L3 (§7) |
| CUA clickthrough of the real desktop | **PASS (sample)** | 9 CUA captures: menu, filter, popup, Esc, read, md link → panel (§8) |
| Cross-platform macOS / Linux / Windows | **PASS / see §9** | Linux Lima: cargo tests green; Windows: cargo check exit 0 + VM run (§9) |

**RV1/t14 amendment (2026-12-21):** after review RV1 (t7, needs_revision) R1 was
amended by agreement of the captain and parity-analyst: Office is a P1 best-effort
structured preview, PDF conversion via LibreOffice/office-kit is deferred to P2
(no provider in dshr). Therefore **A-08 is no longer PASS**: its row is AMENDED and
Office moved to its own row in `docs/UI-PARITY-MATRIX.en.md` §6/§6.1. F2–F5
(UNC display_path, zip bomb/timeout, tests/self-checks, Escape, shortcuts, symlink
semantics) were fixed in t14; automated checks after t14: server 213 passed
with DSHR_RUNTIME_AUTO=0 (workspace_files 11 + fs_api unit 3; without it plugins_live waits for a nodejs.org download), dshr-office 35, web-e2e **339/339** (I1 60),
see §14.

**RV2/t16 → t17 (2026-12-21):** after review RV2 (t8, needs_revision) the t16
repair reworked `/plan` (real `TurnPreset::Plan` in runtime + durable header,
`/plan off` restores the previous preset, `/plan <message>` starts a turn),
`/feedback` (synced JSONL in `<home>/feedback.jsonl`), `/goal` (an explicit
error instead of a false success — **B-07 is now P0 partial**, the deviation is
in R1 §4.6 and matrix §7), attachment refusal for commands without input
attachments (server + menu pick), a data-driven 7th command and notices/errors.
Review t17 (round 2) — **PASS**: `slash_commands` 10/10, e2e I2 — **56** checks
(was 44), server 213 passed, desktop check 0, doc pairs 141 at that point.
Details — §15 and `docs/plans/2026-12-20-parity-integration.en.md`.

**Round 2 (t13):** re-ran the three Verify commands (server 201 passed, desktop
check 0, web-e2e 328/328; I1 49 checks) and the independent `handoff_probe.py`
(directory handoff, files page rooted at `/tmp/v1fixture/r2`, outside-workspace
explanation). Round-1 finding F1 is closed; details — §13.

## 1. Conditions and integrity

- `git rev-parse HEAD` = `d5a481357d57b18fe9dca7048bb5f254e52169b6`; at run time 48
  changed/new paths (I1–I3, D0/R1/R2, icons). V1 changed no product code; all V1
  artefacts are in `docs/plans/`, `docs/reports/`.
- Server: `target/debug/dshr` rebuilt at 23:53:26 (after the t12 `file-sidebar.js` edit at 23:53:01), `--version` → `dshr 0.3.0`; Chrome 159.
- CUA stand: the installed bundle `/Applications/Dark Harness.app` (bundle
  `dev.dshr.desktop`, version 0.3.0) launched with isolated
  `DSH_HOME=/tmp/v1cua-home`, `DSHR_BIN=/Users/maksim/DeepSeekHarnessRust/target/debug/dshr`,
  `DSHR_DESKTOP_LOCAL=1`, `DSHR_DESKTOP_PORT=0`, folder `/tmp/v1fixture`. The
  shell (`dshr-desktop` 21:07) is only a WebView; HTML/JS and API come from the
  current `target/debug/dshr`. A same-origin copy of the same React shell was
  independently checked with headless Chrome/CDP (`ui_shots.py`,
  `special_paths_probe.py`).
- No tokens/keys were written to evidence; MCP content was removed from JSON
  (`r2-sweep.json` keeps names/status/lengths only; prefixes are local validation
  errors only).
- **CUA limitation:** the first `cua.getApp` returned
  `APP_APPROVAL_UNAVAILABLE`; the root requested access, the user approved it
  (after the first request timed out). Manual clickthrough was performed on the
  isolated desktop instance (9 captures, §8). The full matrix of 247 tools and
  23+14 R1 criteria was not clicked manually — the equivalent was used: the same
  official React shell in headless Chrome (web-e2e + CDP) and cassette calls
  through the same server. No GUI clicking was done on Linux/Windows (see §9).

## 2. Commands and exit codes

| # | Command | Exit | Result | Log |
|---|---|---:|---|---|
| 1 | `cargo test -p dshr-server` (round 2) | 0 | 201 passed, 0 failed (sum over test binaries) | [round2/cargo-test-server.log](../reports/2026-12-20-parity-verification/round2/cargo-test-server.log) |
| 2 | `cargo test -p dshr-kernels -p dshr-agent` | 0 | 46 + 8 passed, 0 failed | [auto/cargo-test-kernels-agent.log](../reports/2026-12-20-parity-verification/auto/cargo-test-kernels-agent.log) |
| 3 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` (round 2) | 0 | Finished dev profile | [round2/cargo-check-desktop.log](../reports/2026-12-20-parity-verification/round2/cargo-check-desktop.log) |
| 4 | `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` (round 2) | 0 | **328/328 PASS** (I1 49, I2 44) | [round2/web-e2e.log](../reports/2026-12-20-parity-verification/round2/web-e2e.log) |
| 5 | `python3 scripts/check-doc-pairs.py` | 0 | all pairs checked | [auto/commands.log](../reports/2026-12-20-parity-verification/auto/commands.log) |
| 6 | `cargo check --target x86_64-pc-windows-gnu -p dshr-kernels -p dshr-agent -p dshr-server` | 0 | the Windows target compiles | [auto/cargo-check-windows.log](../reports/2026-12-20-parity-verification/auto/cargo-check-windows.log) |
| 7 | `cargo check --target x86_64-unknown-linux-gnu …` (host cc) | 101 | **host infrastructure:** cc-rs has no `x86_64-linux-gnu-gcc`; not a code defect; replaced by native Lima tests (§9) | [auto/cargo-check-linux.log](../reports/2026-12-20-parity-verification/auto/cargo-check-linux.log) |
| 8 | `probe_tools.sh … /Users/maksim/.dshr` (GET `/v1/tools`) | 0 | 247 = 30 built-in + 217 MCP; diff vs the R2 snapshot is empty | [tools-before.txt](../reports/2026-12-20-parity-verification/tools-before.txt) |
| 9 | `SWEEP` cassette run (`sweep_r2.py`) | 0 | 245/245 `tool_result`, 0 timeouts, 0 errors; 47 ok / 198 error | [r2-sweep.json](../reports/2026-12-20-parity-verification/r2-sweep.json) |
| 10 | `policy_probe.py` (Full access/approval/read-only) | 0 | 6/6 scenarios | [policy-probe.json](../reports/2026-12-20-parity-verification/policy-probe.json) |
| 11 | `ask_user_probe.py` | 0 | question → answer `B` → `tool_result` `B`, done | [ask-user.json](../reports/2026-12-20-parity-verification/ask-user.json) |
| 12 | `ui_shots.py` / `special_paths_probe.py` (CDP) | 0 | 10 formats/states + special names + 2 same-name tabs | [ui-shots.json](../reports/2026-12-20-parity-verification/ui-shots.json), [special-paths.json](../reports/2026-12-20-parity-verification/special-paths.json) |
| 13 | `python3 docs/reports/2026-12-20-parity-verification/round2/handoff_probe.py` (round 2, independent CDP) | 0 | F1 fix: directory handoff + outside-workspace PASS | [round2/handoff-probe.json](../reports/2026-12-20-parity-verification/round2/handoff-probe.json) |

The full command list is in [auto/commands.log](../reports/2026-12-20-parity-verification/auto/commands.log).
All four Verify commands of the contract exited 0.

## 3. Automated suites: what exactly passed

- **cargo test -p dshr-server** — 201 passed: server unit tests, integration
  tests (`workspace_files.rs`: 7 tests, including
  `files_resolve_against_the_session_cwd_not_the_server_workspace`,
  `read_pages_lines_with_eof_and_version`,
  `read_refuses_binary_and_bytes_refuses_oversized_files`,
  `list_returns_directories_first_and_unicode_paths_round_trip`,
  `office_preview_returns_spreadsheet_and_document_models`,
  `pdf_text_endpoint_extracts_text_from_a_pdf`), `slash_commands.rs` and more.
- **cargo test -p dshr-kernels -p dshr-agent** — 54 passed. The key I3 tests are
  present and green (see the log): `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access`,
  `full_access_preserves_hard_guards_for_unknown_tools`,
  `orchestration_tools_are_allowed_in_full_access_without_approval`,
  `full_access_access_level_overrides_mode_and_preset_for_unknown_tools`.
- **cargo check desktop --locked** — exit 0.
- **web-e2e** — 328/328, of which 49 checks in the I1 block and 44 in I2; no
  `FAIL` in the log; `web-e2e: 328/328 checks passed` is the last line.

## 4. R1, area A — right panel and formats (A-01…A-23)

Evidence codes: **E2E** — web-e2e label (log `auto/web-e2e.log`); **CDP** — an
independent Chrome/CDP session to the same server (`screens/`, `ui-shots.json`,
`special-paths.json`); **CUA** — the real desktop (`cua/*.webp`); **UT** —
cargo test.

| ID | Status | Observation and evidence |
|---|---|---|
| A-01 | PASS | `fileAddressFor` does segment encoding: `…/a%20%23b%3F.txt`, `…/%D1%84%D0%B0%D0%B9%D0%BB.txt`; both tabs opened, titles `a #b?.txt`, `файл.txt` (CDP `special-paths.json`, `screens/special-*.png`); `list_returns_directories_first_and_unicode_paths_round_trip` (UT) |
| A-02 | PASS | E2E: file tree click → right panel, not a modal; navigator `aria-current`; `replaceTab` in the navigator; a repeated address does not duplicate; CDP: two `same.md` from `r2/a` and `r2/b` without replaceTab give two `same.md` tabs and the body `Same B` (`special-paths.json`) |
| A-03 | PASS | **CUA**: the model's answer with the markdown link `[markdown](r2/markdown-full.md)` → click → the right panel opened the file (Markdown, path, tab) — `cua/10-after-markdown-file-link-click.webp`; `@` mentions were not in the manual sample — see §10 |
| A-04 | PASS | E2E I1: expand → guide; tabs, `data-tab-id`, close, focus on the remaining tab; fullscreen/push; narrow <768px → fullscreen; collapse; guide without close; per-session isolation |
| A-05 | PASS | E2E I1: fullscreen API into/back, per-session surface, dedupe (`no duplicate`), replaceTab, close/collapse; CDP/UI use `sidebarRight.openResource` |
| A-06 | PASS (P1) | E2E I1: width drag → `dsh.layout.widths`; reload restores tabs from `dsh.sidebar-right.v1.<sessionId>` and the width; a second session starts separately |
| A-07 | PASS | E2E: `.md` → Markdown/Code/Plain text; PNG — no plain; SVG — Image/Code/Plain; CSV — Excel/Code/Plain; TSV — Excel/Plain; `.zip` — unsupported without a viewer control; dedupe/replace |
| A-08 | **AMENDED (R1 §3.11, amendment 2026-12-21)** — not PASS for Office | CDP `ui-shots.json` renderer: md→markdown, txt→text, png→image, csv→excel, html→html, docx/xlsx→office, pdf→pdf, zip→unsupported (`screens/format-*.png`); PPTX/TSV also in E2E I1. **Office (.docx/.pptx/.xlsx/.xls): P1 best-effort structured preview (agreed R1 deviation, RV1 F1); PDF conversion via LibreOffice/office-kit deferred to P2** (no provider in dshr). `.doc/.ppt` — guidance. See §14 and UI-PARITY-MATRIX §6.1 |
| A-09 | PASS | E2E: Markdown/Code/Plain menu, Code→Plain changes the body, PNG has no plain; CDP screenshots of the menu for markdown (`Markdown/Код/Обычный текст`) and csv (`Таблица/Код/Обычный текст`) |
| A-10 | PASS | E2E: wrap on → pre-wrap → off (horizontal scroll); viewer switching; changed banner; Reload now re-reads and clears the banner; button order covered by DOM checks; header path |
| A-11 | PASS | E2E: wrap starts on, Markdown has no wrap button; Code wrap toggles; switching the viewer drops the code banner |
| A-12 | PASS (P1) | E2E: the preview toolbar shows the absolute path, the tab chip the basename (`pathTitle`/`tabs`); CDP screenshots: `/private/tmp/v1fixture/.../markdown-full.md`, chip `markdown-full.md` |
| A-13 | PASS (code+sample) | `file-sidebar.js` has `data-document-loading`, loading/Load more states; a dedicated slow loading scenario is not labelled in e2e — not observed separately (see §10) |
| A-14 | PASS (F1 fixed) | Not-found/not-text — E2E; too-large — UT. **A workspace directory:** round2/handoff-probe.json — `workspace-file/not-regular-file`, `openFiles:true`, `retry:false`, text `Это не обычный файл. Если это папка, откройте её в файловом браузере.`; clicking `data-document-open-files` opened the files page: root `/tmp/v1fixture/r2`, `activeKind:files`, entries `a,b,errors,img,office,special,archive.zip,data.csv,markdown-full.md,notes.md,page.html,sample.pdf`. **A directory outside the workspace:** `outside-workspace`, `openFiles:false`, `retry:false`, text `Файл находится вне рабочей папки сессии.`. E2E 328/328: 3 new I1 checks (49 I1). Screenshots: `screens/round2-directory-state.png`, `round2-files-page-after-handoff.png`, `round2-outside-workspace.png` |
| A-15 | PASS | E2E: `archive.zip` → `data-document-unsupported`, no viewer control; NUL → not-text; SVG → image blob, offers Code/Plain; unknown text — plain (CDP .foo not separately, but text fallback E2E) |
| A-16 | PASS | E2E: 7000-line file → first 5000 lines, `data-load-more` → EOF; external change → changed banner without losing content; reload resets to the start; UT paging and EOF |
| A-17 | PASS | E2E/CDP: PDF, PNG, SVG, HTML, DOCX, XLSX, PPTX, CSV, TSV rendered without truncation; UT bytes/too-large |
| A-18 | PASS (P2 deferred) | `newFilePreview` (CodeMirror, Find) — P2, not implemented; recorded as deferred by I1. Not FAIL |
| A-19 | PASS (P1) | DOM line navigation works (A-20); the owner scrollport contract for CodeMirror is not applicable without A-18 (P2 deferred) |
| A-20 | PASS (P1) | E2E: `params.line` scrolls code to line 40 and highlights the band; Markdown ignores line navigation; a repeated line → a new revision |
| A-21 | PASS (P1) | E2E: navigator toggle, `aria-current=true` after auto-expanding ancestors; a navigator click replaces the preview (`replaceTab`) |
| A-22 | PASS (P2 deferred) | files page/search/`workspace.files` not implemented (P2), recorded by I1; not FAIL. Consequence — F1 (nowhere to hand off) |
| A-23 | PASS (P1) | E2E: changed banner + Reload now; an external change does not erase content; auto-refresh mechanics present |

## 5. R1, area B — `/` menu and keyboard (B-01…B-14)

- **E2E I2: 44/44 PASS** (`auto/web-e2e.log`): mounting official
  input-trigger/command-UI; `/` → Add/Commands, 8 rows in the order File, Goal,
  Plan, Feedback / Compact, Permission, Model, Export; title/description/icon;
  aria-activedescendant and focus in the composer; `/mod`→Model, `/per`→Permission,
  empty `/zzz`; description does not participate in the filter; inline `/` hides
  hint rows; ↑/↓/Esc/Shift+Tab/Tab; /model popup; choosing a model changes the
  session and clears the draft; catalog error + Retry; empty catalog; /permission
  + RiskConfirmation; mousedown Compact; Enter /export (download); Goal/Plan
  claim; Feedback dialog; typed `/feedback <text>`; File input; Space after
  `/permission` → claim; click outside; `+`; the transcript has no command-line
  user message; ru locale.
- **CUA (real desktop, isolated profile):**
  `cua/01-slash-menu-open.webp` — the open menu with the sections `“Добавить”` /
  `“Команды”` and 8 rows; `02-slash-arrowdown.webp` — after two `↓` the row
  `“План”` is highlighted; `03-slash-filter-mod.webp` — the `/mod` filter → one
  row `“Модель”`; `04-model-popup.webp` — Enter opened the models popupSelect
  (DeepSeek Flash checked, DeepSeek V4 Pro), search auto-focused;
  `05-after-escape.webp` — Esc closed the popup, the draft `/mod` unchanged;
  `06-draft-cleared.webp` — the draft cleared, focus in the composer. Result:
  B-01…B-14 confirmed (B-13 ru/en + other OS — see §9; B-14 data-driven —
  `slash_commands.rs` UT). **Amendment after RV2/t16:** `/goal` is unsupported
  (an explicit error — B-07 **P0 partial**); `/plan` sets a real preset,
  `/plan off` restores the previous one (process-local), `/plan <message>`
  starts a turn; `/feedback` writes synced JSONL; attachments for commands
  without input attachments are refused; notices/errors are visible. E2E I2
  after the repair — **56 checks**, t17 — PASS.
- **CDP** (independent of e2e): `ui-shots.json` open `/` → headings
  `Добавить`,`Команды`, rows `Файл,Цель,План,Обратная связь,Компактный,Разрешение,Модель,Экспорт`;
  `/mod` → one row; Esc → menu closed, focus in the composer (`screens/01-slash-menu-open.png`,
  `02-slash-filter-mod.png`).

## 6. Full access, unknown/MCP, approval/deny, registry

`policy_probe.py` (cassette, real MCP via `/tmp/v1home` with a copy of
`config.yaml`; SSE events + journal) — [policy-probe.json](../reports/2026-12-20-parity-verification/policy-probe.json):

| ID | Scenario | Observation | Verdict |
|---|---|---|---|
| FA-01 | Full access + `mcp__atlassian-internal__jira_search_jql` (valid JQL, limit 1) | `tool_start` → `tool_end` → `done`, **0 approval**, `tool_result is_error=false`, MCP reply 218 bytes | PASS |
| FA-02 | Full access + `definitely_unknown_r2_tool` | 0 approval, `tool_result is_error=true`, `invalid arguments: unknown tool 'definitely_unknown_r2_tool'` | PASS |
| FA-03 | Full access + `bash` `echo v1-full-access-ok` | 0 approval, a 33-byte result, `tool_start/tool_end/done` | PASS |
| FA-06 | Workspace write + the same MCP | 1 `approval` event (`tool=mcp__…jira_search_jql`), no `tool_result` for 4 s, then cancel | PASS |
| FA-08 | Workspace write + `bash` | 1 `approval` event (`tool=bash`), no result, cancel | PASS |
| FA-09 | Read-only + the same MCP | 0 approval, `tool_result is_error=true`: `denied: read-only access does not allow mcp__atlassian-internal__jira_search_jql tools` | PASS |

Additionally: `cargo test -p dshr-kernels -p dshr-agent` — 46+8 passed
(including the `kernel_matches_the_original_policy_matrix` matrix with the MCP
name and the tests `unregistered_mcp_tool_is_a_registry_error_in_full_access`,
hard guards). The existing web-e2e (328/328) confirms the Full access risk gate,
the audit `acknowledge: full-access`, the persistent banner and the bash
approval dialog.

## 7. R2: inventory and tool clickthrough

- **Inventory:** `tools-before.txt` — exactly 247 names; diff vs the R2 snapshot
  (`docs/reports/2026-12-20-desktop-tools-inventory.json`) is empty: 30 built-in
  + 217 MCP (10 servers); plugin tools 0 (Cordis sync failed), `lsp.*` absent
  from the config, `subagent` only in Orchestration. `workflow/team/schedule`
  are not in the desktop (by design, R2 §4.5).
- **Sweep (245 tools, everything except `ask_user` and `mcp__memory-service__memory_cleanup`):**
  each got a cassette call with `{}` (for 6 destructive MCP tools — deliberately
  wrong types so local validation stops the call before the server).
  245/245 `tool_result`, 0 timeouts/errors; 47 `is_error=false` (skill,
  healthcheck/list/search/read-only MCP etc. — real MCP replies), 198
  `is_error=true` (validation/tool errors). MCP content was stripped from
  evidence. `r2-sweep.json`, `r2-sweep.log`.
- **`ask_user`:** `ask_user_probe.py` — SSE `question` with options `A,B`; POST
  answer `B` → `tool_result name=ask_user, is_error=false, content=B`, then
  `done`. `ask-user.json`.
- **`memory_cleanup`:** not invoked (L3 side-effect policy, R2 §5.3): the tool is
  in `/v1/tools`, its schema has no required fields; a call with `{}` would
  really delete duplicate memory entries. The R2 plan marks such tools as
  “L1/positive not executed (side-effect policy)”; not a FAIL.
- **MCP meta-tools:** `list_prompts/list_resources` across 10 servers were part
  of the sweep (some returned `MCP error -32601` — a normal server error), 0
  hangs; `get_prompt/read_resource` — L1 (validation) in the sweep.
- **CUA sample** (§8): slash menu/keyboard, a real model `read`, a markdown link
  opening the right panel. The other BT/BC/MM rows are covered by the automatic
  equivalent (cassette through the same server + the same React shell in
  Chrome). Result: **247/247 accounted, PASS/FAIL per tool in `r2-sweep.json`;
  no open tool FAILs** (F1 is not a tool).

## 8. CUA on the real desktop (isolated profile)

Stand: `/Applications/Dark Harness.app/Contents/MacOS/dshr-desktop` (bundle
`dev.dshr.desktop`), `DSH_HOME=/tmp/v1cua-home`, `DSHR_BIN=target/debug/dshr`,
`DSHR_DESKTOP_LOCAL=1`, `DSHR_DESKTOP_PORT=0`, cwd `/tmp/v1fixture`, ru locale.
Window 1280×860; `app.activate()` was needed (the window became active, traffic
lights coloured), after that `window.click`/`app.typeText`/`app.pressKey`
worked. Screenshots — `docs/reports/2026-12-20-parity-verification/cua/`.

1. `01-slash-menu-open.webp` — after typing `/` in the composer the menu opened:
   `“Добавить”` (`Файл` file, `Цель` goal, `План` plan, `Обратная связь` feedback),
   `“Команды”` (`Компактный` compact, `Разрешение` permission, `Модель` model, `Экспорт`
   export) — with descriptions, aliases, icons.
2. `02-slash-arrowdown.webp` — two `↓`: the highlight is on `План` plan.
3. `03-slash-filter-mod.webp` — typing `mod` → one row `Модель` model, heading
   `“Команды”`.
4. `04-model-popup.webp` — `Enter` opened the models popupSelect: search
   `Поиск моделей…`, groups/rows DeepSeek Flash (checked), DeepSeek V4 Pro.
5. `05-after-escape.webp` — `Esc` closed the popup; the draft `/mod` kept, the
   menu closed, focus in the composer.
6. `06-draft-cleared.webp` — Ctrl/⌘+A, Backspace: draft cleared.
7. `07-real-model-read-answer.webp` — a real prompt `Вызови read для r2/markdown-full.md…`: the answer in 1 s, `Завершено в 1с`, the model
   summarized the content; a file chip link in the answer.
8. `09-model-markdown-link.webp` — a real markdown link `markdown` in the model
   answer.
9. `10-after-markdown-file-link-click.webp` — **clicking the link opened the
   right panel**: tab `markdown-full.md`, path
   `/private/tmp/v1fixture/r2/markdown-full.md`, viewer `Markdown`, refresh
   button, heading R2 Markdown Heading, bold/italic, link, list, quote, fenced
   rust with `Копировать`, table, task list. **Markdown — not plain text.** This
   also confirms A-03 and the key A-08/A-09 in the real desktop.

A CDP equivalent (same server, headless Chrome, without the CUA overhead)
additionally captured all renderers (`screens/format-*.png`) and special
names/directory (`screens/special-*.png`). Manual CUA did not cover the full
matrix of 247 tools and all 37 R1 criteria — that is a limitation, not PASS; the
equivalent is described in §7.

## 9. Cross-platform: macOS / Linux / Windows

| Platform | What was done | Result | Log |
|---|---|---|---|
| macOS 27.2.1 arm64 | all commands §2, 328/328 e2e, CUA sample, policy probe, sweep | PASS | §2–§8 |
| Linux (Lima `anneal`, Ubuntu 24.04 x86_64, kernel 7.0.0-44) | native `cargo test -p dshr-kernels -p dshr-agent` in the guest checkout (current tree synced by rsync) | **46 + 8 passed, exit 0** | `docs/reports/2026-12-20-parity-verification/auto/linux-kernels-agent.log` |
| Linux | native `cargo test -p dshr-server` in Lima | running in Lima; at report time every finished test binary was ok (57, 5, 6, 4, 3, 4 … passed, 0 failed), the final exit was not yet observed (slow TCG run), see `auto/linux-server.log` | `auto/linux-server.log` |
| Linux | `cargo check --target x86_64-unknown-linux-gnu` on the macOS host | exit 101: cc-rs has no `x86_64-linux-gnu-gcc` (environment, not code) | `auto/cargo-check-linux.log` |
| Windows 11 x64 (QEMU VM `.vm`, guest `dshr`) | `cargo check --target x86_64-pc-windows-gnu -p dshr-kernels -p dshr-agent -p dshr-server` on the macOS host | exit 0 | `auto/cargo-check-windows.log` |
| Windows 11 x64 VM | the `cargo zigbuild -p dshr-cli --bin dshr --target x86_64-pc-windows-gnu --release` build (exit 0; 79,086,592 bytes) was copied to `C:\work\v1`; `dshr.exe --version` → `dshr 0.3.0`; `serve --safe-mode` with a clean home started, `GET /v1/tools` → **29 tools** (15 base + 4 office + 6 browser + 4 jobs; no skill in an empty home), matching macOS empty-home safe-mode | PASS | `auto/windows-*.log` |

- Cross-platform conclusion: the Linux and Windows targets compile; native Linux
  kernels/agent tests are green; the full macOS suite is green. No platform
  regressions were found in the checked scope. Windows-GUI
  (`windows-gui-smoke.ps1`) and Linux-GUI were not run as manual CUA in this
  pass (see §10).
- Toolchain note: `cargo check --target x86_64-unknown-linux-gnu` without the zig
  wrapper is not a product check — it is a host cc-rs error; it is replaced by
  the native Lima run.

**Round 2:** the t12 product change is only the JS asset
`crates/server/assets/next/file-sidebar.js` and the e2e script `scripts/web-e2e.py`
(shared by all OSes; no platform-specific code). The §9 cross-platform logs
remain valid; nothing changed for the Windows target or the Linux code after
round 1.


## 10. Findings

### F1 — [RESOLVED, round 2] a directory inside the workspace does not hand off to the files page; a directory shows Retry (R1 A-14/§3.13, P0)

**Status: fixed in t12 and independently re-verified in round 2 — PASS (§13).**
Below is the original round-1 description for history.

- **Severity:** medium (P0 per R1, a narrow edge case; does not block the other
  functionality).
- **Problem:** when a directory inside the session is opened (for example
  `dsh-resource://file/session/<sid>//tmp/v1fixture/r2`), the right panel shows
  `data-error-code="workspace-file/not-regular-file"`, the localized not-regular-file message, the path and a `“Повторить”` button (`data-document-retry`), but **does
  not** offer a handoff to the files page/navigator. R1 A-14 (P0) and §3.13
  require: “a directory of its own workspace → handoff to the files page;
  otherwise — an explanation without Retry”. In the code `ErrorState` supports
  `onOpenFiles` (`data-document-open-files`,
  `crates/server/assets/next/file-sidebar.js:1148-1152`), but this prop is never
  passed; the document `ErrorState` only gets `onRetry`
  (`file-sidebar.js:1365`), so a directory shows a useless Retry.
- **Reproduce:** `special_paths_probe.py` → `special-paths.json`
  (the `special-paths.json` `directory_state` shows the not-regular-file code, the message, a Retry button and `filesPage:false`), screenshot
  `docs/reports/2026-12-20-parity-verification/screens/special-directory.png`.
  Or in the desktop open a directory as a file address (in the test — via
  `sidebarRight.openResource`).
- **RequiredFix:** for `not-regular-file` of a directory inside the workspace
  pass `onOpenFiles` into `ErrorState` and open the files page/navigator at that
  directory (`tab.actions.openTab('files',{params:{path},replaceTab:true})` or
  the equivalent — navigator A-21); do not offer Retry for `not-regular-file`.
  For a directory outside the workspace — an explanation without Retry. Add an
  e2e check “directory → handoff/open”, which the I1 block currently lacks.
- **File/line:** `crates/server/assets/next/file-sidebar.js:1365` (ErrorState
  with `onRetry`), `crates/server/assets/next/file-sidebar.js:1148-1152` (unused
  `onOpenFiles`), `crates/server/assets/next/file-sidebar.js:1124` (the
  not-regular-file text).

No open FAIL findings: F1 is fixed (t12) and re-verified (§13). Observations (not Findings): in the isolated home with a
non-existent `workspace` a toast `Невозможно создать рабочую область по умолчанию…` appears at the top — an artefact of the incomplete test profile (a
similar toast appeared in the installed bundle with the real home); it does not
affect R1/R2.

## 11. Limitations and deferred scope

- **Manual CUA:** a sample was covered (menu/keyboard/popup, real model read,
  markdown link → right panel). All 247 tools and all A/B rows were not clicked
  manually; instead — web-e2e (328 checks) + CDP + cassette sweep (245) + policy
  probe (6) + ask_user probe. CUA access was granted by the user after the first
  `APP_APPROVAL_UNAVAILABLE` (the root requested it again).
- **Linux/Windows GUI:** no manual GUI click was performed. Linux — native tests
  in Lima + reading the implementation's `web-e2e` logs; Windows — cargo check
  of the target + VM (`the `cargo zigbuild -p dshr-cli --bin dshr --target x86_64-pc-windows-gnu --release` build (exit 0; 79,086,592 bytes) was copied to `C:\work\v1`; `dshr.exe --version` → `dshr 0.3.0`; `serve --safe-mode` with a clean home started, `GET /v1/tools` → **29 tools** (15 base + 4 office + 6 browser + 4 jobs; no skill in an empty home), matching macOS empty-home safe-mode`). A full CUA matrix on those OSes is
  not claimed.
- **P2 (deferred by I1 and allowed by R1):** `newFilePreview` (CodeMirror, Find),
  workspace search, scripted HTML, split/float, tab context menu; **Office PDF
  conversion via LibreOffice/office-kit** (agreed R1 deviation 2026-12-21, RV1 F1:
  Office is a P1 best-effort structured preview).
  A-18/A-22 are not FAIL; the A-14 handoff was defect F1 in round 1 and was
  fixed in t12 (handoff to the files page, §13).
- **Not checked separately:** the A-13 loading indicator on a slow file, real
  `.doc/.ppt/.xls` conversion (e2e checks `.doc` → a clear message about the
  missing converter; legacy files were not converted), a too-large file in the
  UI (the server UT covers the bytes/too-large limit).
- **Secrets:** not printed; `r2-sweep.json` was scrubbed of MCP content;
  environment.txt holds names/hashes/versions only.

## 12. Reproduction

```sh
cd /Users/maksim/DeepSeekHarnessRust
cargo test -p dshr-server
cargo test -p dshr-kernels -p dshr-agent
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
python3 scripts/check-doc-pairs.py
# R2 equivalent (needs the configured ~/.dshr or a copy of it):
DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh /Users/maksim/.dshr r2-v1-probe-token
DSHR_BIN=target/debug/dshr python3 docs/reports/2026-12-20-parity-verification/sweep_r2.py /tmp/v1-tools.json /tmp/v1home /tmp/v1fixture docs/reports/2026-12-20-parity-verification/r2-sweep.json
python3 docs/reports/2026-12-20-parity-verification/policy_probe.py /tmp/v1home /tmp/v1fixture docs/reports/2026-12-20-parity-verification/policy-probe.json
python3 docs/reports/2026-12-20-parity-verification/ask_user_probe.py
python3 docs/reports/2026-12-20-parity-verification/ui_shots.py
python3 docs/reports/2026-12-20-parity-verification/special_paths_probe.py
```

The scripts are V1 evidence tooling; they are not product code.

## 13. Round 2 (t13): independent re-verification of the F1 fix

- **Context.** t12 fixed F1 in `crates/server/assets/next/file-sidebar.js`:
  `workspace-file/not-regular-file` now shows the handoff button
  (`data-document-open-files`) and no Retry; `onOpenFiles` is passed through
  `commonProps` into all renderers; `openFolderHandoff()` calls
  `controller.openTab('files', {params:{path: tab.path, lastFile:''}, replaceTab:
  tab.id})`, and `FilesPage` uses `tab.params.path` as its tree root;
  `outside-workspace` is an explanation only (no Retry/handoff). Three new I1
  checks were added to `scripts/web-e2e.py` (directory handoff without Retry;
  files page rooted at `preview/docs`; outside-workspace explanation).
- **Artifact immutability.** `file-sidebar.js` mtime 23:53:01,
  `scripts/web-e2e.py` 23:53:16, `target/debug/dshr` 23:53:26 (rebuilt after the
  asset edit); the implementation log is 23:54–23:55, round 2 ran 23:56+ on the
  same binary; nothing changed after the build. V1 changed no product code.
- **Round 2 commands** ([round2/commands.log](../reports/2026-12-20-parity-verification/round2/commands.log)):

| Command | Exit | Result | Log |
|---|---:|---|---|
| `cargo test -p dshr-server` | 0 | 201 passed, 0 failed | [round2/cargo-test-server.log](../reports/2026-12-20-parity-verification/round2/cargo-test-server.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | Finished dev profile | [round2/cargo-check-desktop.log](../reports/2026-12-20-parity-verification/round2/cargo-check-desktop.log) |
| `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **328/328 PASS** (I1 49, I2 44) | [round2/web-e2e.log](../reports/2026-12-20-parity-verification/round2/web-e2e.log) |
| `python3 docs/reports/2026-12-20-parity-verification/round2/handoff_probe.py` | 0 | F1 fix PASS | [round2/handoff-probe.json](../reports/2026-12-20-parity-verification/round2/handoff-probe.json) |
| `python3 scripts/check-doc-pairs.py` | 0 | 141 pairs checked | `auto/doc-pairs.log` |

- **Independent observation of F1 (own Chrome/CDP, not the new e2e checks).**
  `handoff_probe.py` starts a session in `/tmp/v1fixture` and opens
  `fileAddressFor(session, cwd, "r2")` via `sidebarRight.openResource`:
  * `directory_state`: code `workspace-file/not-regular-file`, `openFiles:true`,
    `retry:false`, text = the localized not-regular-file message (see the JSON).
  * clicking `[data-document-open-files]` → `handoff_state`: root
    `/tmp/v1fixture/r2`, `activeKind:files`, entries `a,b,errors,img,office,special,archive.zip,data.csv,markdown-full.md,notes.md,page.html,sample.pdf`.
  * opening `/tmp/v1-outside-r2` (outside the workspace) → `outside_state`: code
    `workspace-file/outside-workspace`, `openFiles:false`, `retry:false`, text =
    the localized outside-workspace explanation.
  Screenshots: `screens/round2-directory-state.png`,
  `screens/round2-files-page-after-handoff.png`,
  `screens/round2-outside-workspace.png`.
- **Round 2 conclusion:** F1 is closed; no open findings; verdict — **PASS**.
  The other round-1 results (formats, `/` menu, Full access/unknown, R2 sweep
  247, CUA sample, cross-platform) remain valid; the t12 change touches only the
  shared JS asset and the e2e script, with no platform-specific code.

## 14. Amendment after RV1 (t7) and repair t14 (2026-12-21)

RV1 (t7, attempt 1) returned `needs_revision` with five findings. Repair t14 closed them:

- **F1 (Office, high) → agreed R1 deviation.** Captain decision 2026-12-21;
  parity-analyst rewrote R1 §3.11/§3.5/§3.12/§8 (RU+EN): `.docx/.pptx/.xlsx/.xls`
  is a **P1 best-effort** structured preview (paragraphs/headings, slides/text,
  sheets/cells), `.doc/.ppt` guidance when no provider exists, **PDF conversion via
  LibreOffice/office-kit deferred to P2** (no provider in dshr). The A-08 PASS mark
  is withdrawn above (AMENDED); "P0 done" for Office was removed from
  `docs/UI-PARITY-MATRIX.en.md` §6 (Office A-08 row + §6.1). Office e2e scenarios
  (docx/xlsx/pptx/legacy .doc) remain green as P1 best-effort.
- **F2 (UNC) → fixed.** `fs_api::normalize_display_path`: `\\?\C:\x` → `C:/x`,
  `\\?\UNC\srv\share\x` → `//srv/share/x`; pure Rust tests in `fs_api.rs` (3 unit:
  display_path/path_within/round-trip). JS `normalizeWorkspacePath` keeps the slash
  after a drive (`C:/Work/docs/x.md`) — found by the new e2e self-test. Executing
  `/v1/workspace-files/*` on Windows was not possible in this session (the Windows
  VM was not started, no CI access); Windows branches are covered by pure functions
  and `#[cfg(windows)]` wrappers.
- **F3 (zip-bomb/timeout) → fixed.** `OfficeError::TooLarge`; `read_entry_limited`
  (`ZipFile::size()` before allocating + `Read::take(limit+1)`), budgets 32 MiB/entry,
  64 MiB/request, ≤512 slides, ≤20k entries, xlsx/ods preflight ≤256 MiB; server
  15 s timeout (`workspace-file/office-timeout`), `TooLarge` → 413
  `workspace-file/too-large`. Tests: `docx_zip_bomb_is_refused_as_too_large_without_reading_it`,
  `pptx_zip_bomb_is_refused_as_too_large`, `pptx_slide_count_is_capped`,
  `office_preview_refuses_a_zip_bomb_with_too_large` (server 413).
- **F4 (tests) → added.** e2e self-checks of the helper API (6 checks: address
  space/#/?/Cyrillic/drive/UNC/%2F, absolute reject, candidatesFor ×8, sanitizeHtml,
  htmlDocumentFor CSP); Rust symlink tests ×3 (inside→outside = outside-workspace,
  symlink-to-inside-file → `not-regular-file` `kind=symlink`, dir-symlink
  list/read-through), fs_api unit ×3, `dshr-office` 35 tests; e2e Escape + 4 shortcuts.
  **Linux Lima** (Ubuntu 24.04 x86_64, `limactl shell anneal`): `cargo test -p
  dshr-server --test workspace_files --locked` → **11 passed, 0 failed**, exit 0.
  **Windows:** the VM was not started in this session; pure functions and
  `#[cfg(windows)]` wrappers are covered, execution belongs to the Windows CI job.
- **F5 (Escape/shortcuts/symlink) → fixed.** Escape closes the navigator; shortcuts
  primary+shift+B / primary+alt+P / primary+alt+Enter / primary+alt+W /
  primary+alt+R (web; enabled on every OS); a final symlink is refused for
  read/bytes/office/pdf-text (`kind:"symlink"`), list follows a directory symlink;
  an outside directory symlink is stricter (`outside-workspace`) — documented in
  UI-PARITY-MATRIX §6.1. Returning focus to the composer after shortcut-close is
  P1 deferred (noted there).

**t14 checks (macOS, 2026-12-21):** `DSHR_RUNTIME_AUTO=0 cargo test -p dshr-server`
(no Node auto-download from nodejs.org — otherwise `plugins_live` waits on the
network) → exit 0, 20 suites, **213 passed, 0 failed** (workspace_files 11 + fs_api
unit 3 + the rest); `cargo test -p dshr-office` → 35 passed; `cargo check
--manifest-path crates/desktop/Cargo.toml --locked` → exit 0;
`DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` →
**339/339 PASS** (I1 60 checks), exit 0. Linux Lima → workspace_files 11/11 PASS.
`check-doc-pairs` → 141 pairs OK.

## 15. t10 integration (2026-12-21): final state

Reviews RV1–RV3 passed; RV1 after t14 (re-review t15 PASS), RV2 after t16
(re-review t17 PASS), RV3 — PASS (t9). Integrator t10 closed the tails and
refreshed the vendor inventory:

- **t15 low:** `readApiError` keeps `parsed.error.kind`; a symlink file → the
  notSymlink text, `data-error-code="workspace-file/not-regular-file"`, no
  Retry and no `data-document-open-files`; an e2e check was added (I1 61).
- **Vendor 0.3.0-rc.4:** 38 `ui-*` refreshed to 0.3.0-rc.4; cordis — 4.2.1
  (cosmokit 1.10.1); `reference-ui-packages.txt` — 74 packages;
  `decisions.json.reference` — 0.3.0-rc.4 / 22a53e1; five R1 packages —
  `implemented-in-shell`; 7 new — `accepted-gap`; inventory clean.
- **Store shim:** `createSnapshotStore(initial,{persist:{name}})` writes/reads
  `localStorage` (bridge adapter for opaque-origin); `dsh.layout.widths` is
  persisted again by the official ui-layout 0.3.0-rc.4.
- **Final automated checks (t10):** `cargo test -p dshr-server -p dshr-kernels
  -p dshr-agent` → **267 passed** (server 213, kernels 46, agent 8), 0 failed,
  exit 0; `cargo check --manifest-path crates/desktop/Cargo.toml --locked` →
  exit 0; `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py
  --binary target/debug/dshr` → **352/352 PASS** (I1 61, I2 56), exit 0;
  `check-doc-pairs.py` → 142 pairs; `check-vendor-inventory.py` → clean;
  `check-runtime-assets.sh` → OK. `dist/dshr.app` and `target/debug/dshr` were
  rebuilt.
- **B-07 update:** the §5 line "B-01…B-14 confirmed" refers to round 1; the
  final wording is B-07 **P0 partial** (`/goal` — an explicit error), the other
  B items PASS. Residual limitations are in §6 of
  `docs/plans/2026-12-20-parity-integration.en.md`; no open findings.
