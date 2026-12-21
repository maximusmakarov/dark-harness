[Русский](UI-PARITY-MATRIX.md) | English

# UI parity with DSH: screen and component matrix

**Stage:** 0 of the [UI-PARITY-PLAN](history/UI-PARITY-PLAN.en.md) plan; final
0.3.0-rc.4 parity integration — [2026-12-20-parity-integration.en.md](plans/2026-12-20-parity-integration.en.md).
**Visual reference:** installed DeepSeek Harness `0.3.0-rc.4`
(client UI packages are MIT licensed).
**Important:** the upstream parity pin in the repository — `dsh-v0.3.0-rc.4` / `22a53e1`
(`reference/deepseek-harness.pin.json`) — matches the installed `0.3.0-rc.4`;
for appearance we use the installed UI, for semantics — the reference sources.

## 1. Base geometry and tokens

| Parameter | DSH value | Where |
|---|---|---|
| Sidebar default / min / max | 280 / 264 / 420 px | `dsh-client-ui-layout/src/client/columns.ts` |
| Sidebar collapsed | 56 px | same file |
| Sidebar auto-collapse | < 1024 px | same file |
| Sidebar drawer | < 768 px | same file |
| Center min | 400 px | same file |
| Chat content width | `min(100% − 32px, 920px)` | `ConversationRoot.module.css` |
| Composer max width | `chat + 32px` | same file |
| Composer side clearance | 16 px (8 px narrow) | same file |
| Radius scale | 4 / 8 / 12 / 16 / 20 / 28 px | `dsh-client-ui-theme/src/styles/base.css` |
| Dark theme hook | `body[data-ds-dark-theme]` | `design-platform.css` |
| Fonts | system sans + code stack; Montserrat brand only | `base.css` / `brand-font.css` |

Tokens: official `--dsw-static-*` and `--dsw-alias-*`; the shell uses them
directly, the transitional `--dshr-*` layer is only for legacy classes.

## 2. Screen matrix

| Area | DSH reference | Current dshr | Main gap | Stage |
|---|---|---|---|---|
| App frame | `dsh-client-ui-layout/AppFrame` (grid sidebar/center/rightbar, drag handles) | `header` + `main` + `aside#sessions` + `section#chat` | no grid tracks, rightbar, drag/collapse | 2 |
| Sidebar | `dsh-client-ui-sidebar/SidebarRoot` (brand, new session, sessions, footer) | `aside#sessions` with a list of buttons | no brand, grouping, active state, collapse | 2 |
| Header | `conversation/ConversationHeader` (title/actions) | global `header` with token/connect/theme | wrong structure; controls are in the wrong place | 2 |
| Status bar | `ConversationHeader`/footer status | `#status` in header | no dedicated status | 2 |
| Empty hero | `conversation/skeleton/EmptyHero` | empty `#messages` + composer | no hero | 3 |
| Chat scroller | `chat/ChatView` (`scroll`, column 920, auto-follow) | `#messages` | no auto-follow, column width, turn nav | 3 |
| User message | `chat/MessageItem` + `conversation/UserText` | `.chat-node.message.user > .bubble` | plain text, no actions/layout | 3 |
| Assistant markdown | `chat/AssistantMarkdown` | `.assistant-text` (plain) | no markdown/code/math | 3 |
| Reasoning | `chat/ReasoningRow` | `.reasoning` details | styles/behavior are close, official look needed | 3 |
| Tool process | `chat/TurnProcessNodeView`, `ui-tool` | `.tool-card` with summary/result | no official card/diff/statuses | 3 |
| Stats/usage | `chat/StatsPills`, `TurnUsagePanel`, `TurnNavigator` | none | no components | 3 |
| Turn tail | `chat/TurnTailNodeView` | `.turn-tail` + slots | close, needs styling | 3 |
| Composer | `conversation/InputBar`, `ContextMeter`, editor | `textarea` + row of buttons | no card, toolbar, model picker, auto-resize | 4 |
| Queue dock | `conversation/QueueDock` (`conversation.input.dock`) | `.queue-dock` above the composer (round 192) | no reorder/edit of the queue; the queue is local, not durable | 7 |
| Plan dock | `conversation/TodoPanel` (`conversation.input.dock`) | `.todo-dock` based on the latest `todo` call (round 192) | no separate plan-mode preview | 7 |
| Approval | `ui-approval` | modal/row in the current shell | style/focus/keyboard | 4 |
| Question | `ui-user-questions` | current question UI | style/focus | 4 |
| Settings shell | `ui-settings`/`settings-shell` | `dialog.settings-dialog` | no official overlay/nav/cards | 5 |
| Account | `settings-account` (cloud balance/sign-in) | Account section with local identity: home/workspace/profile/version/license/permission (round 193) | dshr has no cloud account — documented difference, not debt | 7 |
| General | `settings-general` (`ui-theme`) | theme + `ui.language` + credential-onboarding (193) + `ui.enter_to_send` (198) | desktop channel will arrive with the updater (P0.1) | 7 |
| Agent presets | `ui-agent-preset/AgentPresetSection` (rosters, default, composition) | cards for four roles + `ui.default_preset` (round 194) | no user presets or prompt editor | 7 |
| Connection | `settings-general`/`settings-account` | status text | no server/token/status form | 5 |
| Appearance | `ui-theme` | theme moved to General (round 193) | — | 7 |
| Models | `ui-settings-models` | [models.rs](../crates/web/src/models/mod.rs) | functionally close, needs a new shell | 5 |
| Web search | `ui-settings-web-search` | simple form | styling | 5 |
| Plugins | `ui-plugin-manager`/`ui-plugin-market` | Installed: version from manifest, on-demand update check via npm info, Update via `plugin npm update` (round 195) | no marketplace update catalog or auto-check | 7 |
| Onboarding | `ui-settings-account`/welcome | [onboarding.rs](../crates/web/src/onboarding.rs) | styling for the shell | 5 |
| Theme | `ui-theme` | `data-theme` + localStorage | migrate to `data-ds-dark-theme` + compatibility | 1 |
| Icons | `ui-primitives` (204 `Icon*`) | text/emoji | need a Leptos `Icon` with SVG paths | 1 |
| Markdown | upstream `MarkdownText` in plugin frames | plain text in the shell | need Rust rendering in the shell | 3 |
| Plugin slots | `slot-region`/`slot-frame` | already exists | preserve DOM contracts | all |

## 3. Reference screenshots (manual checklist)

Take them in the installed DSH (or in its `dsh web` with a valid token) at
1440×900 and 1280×800, light/dark:

- [ ] empty screen / hero, sidebar expanded;
- [ ] sidebar collapsed (rail 56 px);
- [ ] active chat with user + assistant + tool card;
- [ ] streaming assistant (cursor/status);
- [ ] reasoning row open/closed;
- [ ] tool card collapsed/expanded + diff;
- [ ] approval dialog;
- [ ] question card;
- [ ] turn usage/stats;
- [ ] settings: Connection / Appearance / Models / Web search / Plugins;
- [ ] onboarding welcome + credential;
- [ ] narrow window 900 px and 700 px (auto-collapse/drawer).

Screenshots go into `docs/screenshots/ui/` (not into `dist`). CI does not
compare them pixel-by-pixel with DSH; for dshr, own baseline screenshots are
recorded after each stage, and geometry/tokens are checked in web-e2e.

## 4. Contracts that must not be broken

- `data-region` on every `SlotRegion` (plugins and e2e).
- `data-provider` on Models rows/editors.
- `data-turn`, `data-chat-flow-key`, `data-renderer-state/token`.
- `.models-row`, `.models-editor-card`, `.models-*`, `.onboarding-modal`,
  `.settings-nav`, `.tool-card`, `.message`.
- `SlotRegion` for `settings.models.provider-card` keyed by route.
- The order of `shell.leading`/`sidebar.*`/`conversation.header`/`chat.*`/`composer.*`/`settings.*`.
- `dshr` API: unchanged.

## 5. Sources in the installed DSH

Paths inside `app.asar` (for reading, not for copying branding):

- `dsh/node_modules/@deepseek-ai/dsh-client-ui-theme/src/styles/*.css`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-layout/src/client/AppFrame.*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-sidebar/src/client/SidebarRoot.*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-chat/src/client/chat/*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-conversation/src/client/skeleton/*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-settings-*`

The official client's CSS modules are not copied as-is: they are tied to
React markup and hashed classes. We port tokens and semantics.

## 6. Parity with DSH 0.3.0-rc.4: the right file sidebar (I1)

**Date:** 2026-12-20. **Reference:** installed DSH 0.3.0-rc.4 (tag
`dsh-v0.3.0-rc.4`, commit `22a53e17…`). **Requirements:**
[2026-12-20-dsh-parity-requirements.md](plans/2026-12-20-dsh-parity-requirements.en.md)
(§3, A-01…A-23); delta — [2026-12-20-donor-refresh.md](plans/2026-12-20-donor-refresh.en.md) §6.

Implementation — the official React shell (`/`): `crates/server/assets/next/file-sidebar.js`
(the `ctx.sidebarRight` controller, the `ctx.sidebarRightTabs` registry, tabs,
file tree, renderers) + wiring in `crates/server/assets/next/next.js` (`rightbar`
slot, expand button in `conversation.session.header.corner`). Server routes —
`crates/server/src/fs_api.rs`: `/v1/workspace-files/{stat,read,bytes,list,changes,office,pdf-text}`;
they resolve against `session.header.cwd` and confine the canonicalized target to
that session root (POSIX case-sensitive, Windows case-insensitive).

| R1 item | Status | Where / evidence |
|---|---|---|
| A-01 file addressing | P0 done | `parseFileAddress`/`fileAddressFor` (per-segment encoding, drive `:` literal, Unicode/`#`/`?`/space, `\`→`/`); e2e + `workspace_files` cargo tests |
| A-02 tree click | P0 done | guide → files page → tree; navigator beside preview replaces the tab (`replaceTab`), the files page opens a new one; repeat focuses (dedupe) |
| A-03 chat file link | P0 done | `ui-chat` calls `ctx.sidebarRight.openResource(fileAddressFor(...))` — our service; `params.line` supported |
| A-04/A-05 right panel, tabs, fullscreen API | P0 done (+D0) | tab strip with close, add-guide, collapse, `isFullscreen/enterFullscreen/exitFullscreen/toggleFullscreen`; auto-fullscreen <768px; openResource/openTab/openContent/close/hide/active/isExpanded/toggleExpanded/focus |
| A-06 persistence | P1 done | `localStorage['dsh.sidebar-right.v1.<sessionId>']` (tabs, active, expanded, presentation, navigator); per-session isolation; `dsh.layout.widths` — `ui-layout` patch (clamp, no-op drag) |
| A-07 type registry | P0 done | `ctx.sidebarRightTabs.register/entries/candidates/claim/get`; builtin `guide`, `files`, fallback `text` (canOpen session only) |
| A-08 renderers (Markdown, Code, Plain text, Image, PDF, HTML, Excel) | P0 done | Markdown (semantic `ui.MarkdownText`), Code (Shiki via `ui.useCodeHighlighter`, line numbers, language, copy), Plain text, Image (8 suffixes, SVG blob in `<img>`), PDF (native page viewer + `pdf-extract` text), HTML (static sandbox + CSP), Excel csv/tsv — e2e I1 per format. **Office is its own row below: agreed R1 deviation.** |
| A-09 candidates/choice | P0 done | `.md` → Markdown/Code/Plain text; `.png` → Image only; `.svg` → Image/Code/Plain text; `.csv` → Excel/Code/Plain text; `.tsv` → Excel/Plain text; `.xlsx` → Office; `.zip` → unsupported; `.dat` → Plain text→not-text |
| A-10/A-11 reload, wrap, viewer menu | P0 done | Reload rereads with scroll preserved; wrap only Code/Plain text, starts on, `aria-pressed`; viewer select only with >1 candidates |
| A-12 title | P1 done | chip = basename; toolbar = path (full path title), directory subdued |
| A-13/A-14 loading/error | P0 done | spinner + "Rendering document…", Load more/`data-load-more`, typed `not-found/too-large/not-text/not-regular-file/outside-workspace` codes, Retry; a later error keeps loaded content |
| A-15 unsupported | P0 done | `document/unviewable.ts` list (zip/mp4/woff2/dmg/bin/office-without-renderer), no file read; `not-text` for NUL/invalid UTF-8 unknown suffix |
| A-16/A-17 paged/bytes | P0 done | server: line pages 5000/2 MiB, `eof`, `totalLines`, `version`; `bytes` never truncates, >32 MiB → `too-large`; e2e 7000 lines → Load more → EOF |
| A-18 `newFilePreview` | P2 not implemented | optional CodeMirror 6 / Find in file (default off) deferred; base Code is independent |
| A-19 scrollport contract | P1 equivalent | `revealLine/restoreScroll` navigation object inside the preview; DOM scroll by default |
| A-20 line navigation | P1 done | Code/Plain text load pages up to the line, scroll and show the band; Markdown ignores it (`sourceLines:false`) |
| A-21 navigator | P1 done | toolbar toggle, 260px width, `aria-current`, ancestor auto-expand, scroll into view, hidden dotfiles; **Escape closes the navigator** (e2e) |
| A-22 files page/search/Mod+P | P2 partial | files page with tree exists; **primary+alt+P** (web; dshr enables it on every OS) opens the files tab (e2e); workspace search and the palette `workspace.files` command deferred (P2) |
| A-23 changed banner | P1 done | `changes` poll (2.5s), "File changed on disk" banner + Reload now; Reload preserves scroll |
| A-08 Office `.doc/.docx/.ppt/.pptx/.xlsx/.xls` | **P1 best-effort — agreed R1 deviation (2026-12-21, RV1 F1); PDF conversion deferred to P2** | R1 §3.11 as amended by parity-analyst: `.docx` paragraphs/headings, `.pptx` slides/text, `.xlsx/.xls` sheets/cells (calamine, stored values); `.doc/.ppt` → `workspace-file/office-provider-unavailable` guidance (no LibreOffice/office-kit provider in dshr). Zip bombs are refused before reading: `ZipFile::size()` ≤32 MiB/entry, ≤64 MiB total, ≤512 slides, ≤20k entries, workbook preflight 256 MiB; 15 s request timeout → `workspace-file/office-timeout`; over-limit → `workspace-file/too-large` (413). Tests: office crate docx/pptx zip-bomb + slide cap, server 413, e2e Office formats. |

D0 delta for I1: fullscreen API — done; the documentpreview equivalent
(`newFilePreview` default off / scrollport) — base done, P2 option deferred;
`ui-layout` width persistence — closed in t10: the official 0.3.0-rc.4 bundle
writes `dsh.layout.widths`, the 0.2.3-alpha.4 local patch is dropped and the
store shim in `crates/server/assets/runtime/bootstrap.js` supports
`persist:{name}` and keeps the snapshot in `localStorage`; the global 74-package
0.3.0-rc.4 vendor inventory — **done in INT (t10)**: 38 vendored `ui-*`
refreshed to 0.3.0-rc.4, cordis rebuilt from 4.2.1 (cosmokit 1.10.1),
`reference-ui-packages.txt` = 74, `decisions.json.reference` = 0.3.0-rc.4 /
22a53e1, five R1 packages are `implemented-in-shell` with implementation paths,
7 new packages are `accepted-gap`; `check-vendor-inventory.py` clean
(40 / 36 / 40).

Automated checks: `crates/server/tests/workspace_files.rs` (11 tests: session cwd,
paging, limits, Unicode/separators, Office model, PDF text, symlink semantics ×3,
office zip-bomb → 413), `fs_api.rs` unit ×3 (display_path/path_within/round-trip),
`crates/office` 35 tests (including docx/pptx zip bombs and the slide cap) and the
`I1:` block in `scripts/web-e2e.py` (61 checks: formats, tree, tabs, wrap, viewer,
reload, changed, line, fullscreen, persistence, per-session, address/candidates/
sanitizer self-tests, Escape and shortcuts). Live run — `DSHR_REQUIRE_LIVE=1
python3 scripts/web-e2e.py --binary target/debug/dshr` → **352/352 PASS** (I1 61, I2 56; t10).


### 6.1. Repair after RV1 (t7), 2026-12-21 (t14)

- **F1 (Office, high) — agreed R1 deviation.** dshr has no installed LibreOffice/office-kit
  provider; captain decision 2026-12-21 and R1 amendment (parity-analyst,
  `2026-12-20-dsh-parity-requirements` §3.11/§8): Office `.docx/.pptx/.xlsx/.xls` is
  **P1 best-effort** structured preview (not PDF), `.doc/.ppt` guidance, PDF conversion
  **deferred to P2**. "P0 done" for Office was removed; the A-08 PASS mark in the
  verification report is AMENDED (see §14 there).
- **F2 (Windows UNC) — fixed.** `fs_api::normalize_display_path`: `\\?\C:\x` → `C:/x`,
  `\\?\UNC\srv\share\x` → `//srv/share/x` (it used to drop `//` and become relative);
  `display_path` uses it. Pure Rust tests in `fs_api.rs` (drive, UNC, ordinary paths,
  `path_within_with` case-sensitive/insensitive, list→address round-trip). JS
  `normalizeWorkspacePath` no longer loses the slash after a drive (`C:/Work/docs/x.md`)
  — found by the new `fileAddressFor` e2e self-test. Executing `/v1/workspace-files/*`
  on Windows was not possible in this session (no Windows VM/CI access): pure functions,
  `#[cfg(windows)]` wrappers and platform-neutral tests are covered; execution belongs
  to the Windows CI job.
- **F3 (zip-bomb/timeout) — fixed.** `crates/office`: `OfficeError::TooLarge`;
  `read_entry_limited` checks `ZipFile::size()` before allocating and reads through
  `Read::take(limit+1)`; budget 32 MiB/entry, 64 MiB/request, ≤512 slides, ≤20,000
  entries, xlsx/ods preflight ≤256 MiB; server: 15 s preview timeout
  (`workspace-file/office-timeout`), `TooLarge` → HTTP 413 `workspace-file/too-large`.
  Tests: docx/pptx with `document.xml`/`slide1.xml` made of 40 MiB repeats (ratio >1000)
  → `TooLarge` without expansion; slide cap; server 413.
- **F4 (tests) — added.** e2e self-checks of the helper API: `parseFileAddress`/
  `fileAddressFor` (space/`#`/`?`/Cyrillic/drive `:`/UNC/`%2F`, absolute → not claimed
  and not opened), `candidatesFor` for `.md/.png/.svg/.csv/.tsv/.xlsx/.zip/.dat`,
  `sanitizeHtml` + `htmlDocumentFor` (CSP). Rust: `workspace_files.rs` 11 tests
  (symlink inside→outside = `outside-workspace`; symlink to an inside file — read/bytes
  → `not-regular-file` `kind:"symlink"`; dir symlink followed by list/read-through;
  office zip-bomb 413), `fs_api.rs` unit ×3, `crates/office` 35 tests. Linux:
  `cargo test -p dshr-server --test workspace_files` natively in Lima (Ubuntu 24.04
  x86_64) — 11/11 PASS; a Windows VM was not available in this session.
- **F5 (Escape/shortcuts/symlink) — fixed and documented.** Escape closes the navigator
  (unless a renderer/input already consumed it). Shortcuts (web layout, primary = Meta
  on macOS / Ctrl otherwise): primary+shift+B toggle the right sidebar; primary+alt+P
  files page; primary+alt+Enter fullscreen; primary+alt+W close the active right-sidebar
  tab (focus inside it); primary+alt+R reload the active preview. Unlike the reference
  (web:macos/windows) they are also enabled on Linux web. Symlink semantics:
  read/bytes/office/pdf-text refuse a final symlink (`workspace-file/not-regular-file`,
  `kind:"symlink"`, even when the target is inside); a link resolving outside →
  `outside-workspace`; list follows a directory symlink inside the workspace; an outside
  directory symlink is stricter in dshr — `outside-workspace` (the reference admits a
  listing by child names) — a deliberate stricter behaviour. Returning focus to the
  composer after closing a tab by shortcut is not implemented (P1, deferred).
- Automated checks after t14: `workspace_files.rs` 11 + `fs_api` unit 3 + `dshr-office`
  35; web-e2e I1 block — 61 checks (including the 3 t12 handoff checks and the t10 symlink check), 352 total (I1 61 + I2 56 + the rest).

## 7. Parity with DSH 0.3.0-rc.4: the `/` command menu (I2)

**Date:** 2026-12-20. **Reference:** installed DSH 0.3.0-rc.4 (tag
`dsh-v0.3.0-rc.4`, commit `22a53e17…`). **Requirements:**
[2026-12-20-dsh-parity-requirements.en.md](plans/2026-12-20-dsh-parity-requirements.en.md)
(§4, B-01…B-14); delta — [2026-12-20-donor-refresh.en.md](plans/2026-12-20-donor-refresh.en.md) §7.

Implementation — the official DSH 0.3.0-rc.4 client packages
`@deepseek-ai/dsh-client-ui-input-trigger` and `@deepseek-ai/dsh-client-ui-commands`,
extracted byte-for-byte from the installed `app.asar` into
`crates/server/assets/next/input-trigger.js` and `commands.js` (included in the
shell runtime by `crates/server/src/plugin_web.rs`; `LICENSE.dsh-client-ui-*`
beside them). `next.js` materializes both packages through the official
`__DSHR_VENDOR_UI__`, installs their CSS modules and applies the plugins on the
root context. The official `ui-input-trigger` (MenuView) and `ui-commands`
(PopupSelectView) self-register in `conversation.input.overlay`; no new slots
were invented (D0-I2-3).

Shell adapters for the 0.3.0-rc.4 contracts: `sessions.scope(id)` returns a
session Cordis context (`ctx.extend()`), `sessions.sessionOf/scopeOf/using` link
it to the binding and `input.for(actx)`; `remote.commands` implements
`list`/`execute`, `remote.$on` a subscription; `binding.ctx` is session-scoped
(queue/composer untouched, D0-I2-4). Client contributions on the official
`commandUi`: `/model` — `popupSelect` over the provider catalog
(`/v1/config/providers` → `/v1/config/model`, active model is the initial
highlight); `/permission` — a `popupSelect` decoration over the host command
(current level active; Full access/Auto review require RiskConfirmation);
`/feedback` — an `action` decoration opening the dialog (bare), while typed
`/feedback <text>` goes to the host command. `/file` is registered by the
official `ui-conversation` itself when `commandUi` appears.

Server: `crates/server/src/slash_commands.rs` —
`GET /v1/sessions/{id}/commands` (six host-command descriptors with the exact
0.3.0-rc.4 `definitionId`, `description`, `input.hint`/`attachments`) and
`POST /v1/sessions/{id}/commands/execute` (line parsing, `/permission <preset>`
through session access/audit, `/compact` through `dshr-compaction::maybe_compact`,
`/export` — result + ZIP download of the existing session log via
`/v1/sessions/{id}/export?format=zip`; `/plan` — real `TurnPreset::Plan` in the
runtime + durable header, `/plan off` restores the previous preset,
`/plan <message>` starts the next turn through `turn_api::start_turn`;
`/feedback` writes the remark to `<home>/feedback.jsonl` before success;
`/goal` returns an explicit "Goals are not supported…" error instead of a false
success; non-empty `attachments` are refused for `compact/feedback/permission/
export`). The old Markdown export without `format=zip` still works.

| R1 item | Status | Where / evidence |
|---|---|---|
| B-01 trigger/boundary/carve-outs | P0 done | official `detect.ts` in `input-trigger.js`; e2e `I2: typing / opens…`, word/URL negatives, inline test |
| B-02 sections and order | P0 done | official `presentation.ts` (`SECTION_ROWS`); e2e `Add`/`Commands` and eight rows in File, Goal, Plan, Feedback, Compact, Permission, Model, Export order |
| B-03 rows, copy, icons, ru/en alias | P0 done | official `locales.ts`/`builtinRowFace` + our model/permission copy; e2e en+ru (`Файл`/`Цель`/…, File has no description, `goal`… aliases, all icons) |
| B-04 fuzzy filter | P0 done | official `TextSearchIndex`; e2e `/mod`→Model, `/per`→Permission, `/zzz`→empty, `history` does not match descriptions, inline hides hint commands |
| B-05 keyboard/highlight | P0 done | official `controller.arbitrate`; e2e ↑/↓, Esc, Shift+Tab, Tab→popup, Enter→popup/execute; focus stays in the composer |
| B-06 ARIA/markup | P0 done | `role=listbox`/`option`, `role=presentation` headings, `aria-activedescendant`, `aria-selected`; e2e menu snapshots |
| B-07 Space/Enter/claim | P0 partial (t16 deviation: `/goal` is an explicit error) | official `ui-commands` dispatch; e2e `/permission `+Space → claimed, `/goal`→claim→host error "not supported" + visible role=alert, `/plan`→claim, `/plan` effect (Plan preset, `off` restores previous, `<message>` starts a turn) — cargo tests; `/compact`/`/export`→host; typed `/feedback`→host + `feedback.jsonl`; `/goal` explicit error instead of false success (R1 §4.6) |
| B-08 popupSelect/action | P0 done (t16 deviation: feedback → JSONL store) | `/model`, `/permission` (popup + RiskConfirmation), `/file` (file input), `/feedback` dialog; e2e model selection changes the session model, preset applies, draft clears; feedback is written to `<home>/feedback.jsonl` |
| B-09 popupSelect keyboard | P0 done | official `PopupSelectView`; e2e search filters, Enter selects, Esc/Shift+Tab close, current item active |
| B-10 overlay/draft/refusal | P0 done | popup in `conversation.input.overlay`, token consumed, catalog error keeps the draft; e2e error/retry, empty, draft after selection; e2e attachments + `/compact`/`/export` → localized `attachmentsUnsupported` (en+ru), draft and 2 attachments preserved, host not called; cargo test refuses execute with non-empty attachments |
| B-11 `+` opens the same menu | P0 done | official `toggleCommandMenu` (`apply.ts:561-575`); e2e `+` → Add/Commands eight rows, focus in the composer |
| B-12 dismiss | P1 done | official controller; e2e Esc keeps draft/focus, new query re-arms, pointerdown outside closes |
| B-13 localization/IME/keys | P0 done | no OS-specific code (event.key, IME pass in the official controller); e2e ru dictionary, platform select-all modifier only in the test |
| B-14 data-driven catalog | P1 done | server catalog + contributions; e2e patches `remote.commands.list`: a 7th `foo` descriptor with input appears in Commands after Export, inline `/` hides it, pick → claim → `/foo bar` through the same execute; unknown `/unknown` → `matched:false`; host catalog in a cargo test |

D0 delta for I2: **D0-I2-1** source is the installed 0.3.0-rc.4 (README/src
91/105 lines, bundle from `app.asar`); **D0-I2-2** focus/caret restored by the
official `focusComposer`/`draftEditor.focus` (e2e Esc/selection/dialog);
**D0-I2-3** no new slots (only the official `conversation.input.overlay`);
**D0-I2-4** `ui-conversation` contract checked: session-scope adapter +
`remote.commands`, QueueDock untouched; **D0-I2-5** no conflict with the right
sidebar/Find in file: `input-trigger` listens only to the composer,
`newFilePreview`/Mod+F from I1 P2 are off, right-panel focus is not stolen.

Deviations and limitations (t16, 2026-12-21):
- **`/goal` is unsupported**: the host returns an explicit `Goals are not
  supported in this build…` error (Dark Harness has no durable goal loop); the
  false success was removed, **B-07 is P0 partial**, and the deviation is
  recorded in R1 §4.6.
- **`/plan` is real**: `TurnPreset::Plan` in `runtime.preset` and the durable
  header; `/plan off` restores the previous preset (process memory; fallback
  `Coding` after restart); `/plan <message>` starts the next turn through
  `turn_api::start_turn` under the plan preset; `/plan` with attachments is an
  explicit error (the reference steers them). The preset chip refreshes.
- **`/feedback`**: the remark is appended to `<home>/feedback.jsonl` with
  `sync_data` before success; a write failure returns `Feedback was not
  recorded: …`; this is a separate durable feedback store, not the official
  `feedback/record` RPC.
- Notices: a host command's success text appears as the composer's
  `role=status` notice, errors as a visible `role=alert` toast; e2e checks
  `/compact` on an empty session and `/permission nope`.
- `/model` uses the existing server model selection and refreshes the session
  snapshot/catalog, without a per-session reasoning-effort projection; the
  74-package 0.3.0-rc.4 vendor inventory was completed in INT (t10), while the
  two I2 official bundles live in `assets/next/`, not in `vendor/`
  (`decisions.json`: `implemented-in-shell`).

Automated checks: `crates/server/tests/slash_commands.rs` (10 tests: catalog,
auth/404, export/ZIP+compact without a user message, permission preset and
audit, `/plan` preset/`off`/`<message>` turn effect, `feedback.jsonl` write and
failure, `/goal` explicit error, attachment refusal for compact/feedback/
permission/export, unknown/unmatched) and the `I2:` block in `scripts/web-e2e.py`
(including attachments en+ru, data-driven 7th command, notices/errors, feedback
store). Live run — `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`.

## 8. Final integration (t10 INT, 2026-12-21)

Full report — [2026-12-20-parity-integration.en.md](plans/2026-12-20-parity-integration.en.md).

- **I1/I2/I3 are integrated.** Reviews RV1–RV3 passed (RV1 after repair t14,
  re-review t15; RV2 after repair t16, re-review t17; RV3 — PASS); V1 — PASS
  (round 2, t13). RV1 F1–F5 and RV2 F1–F4 are closed; the t15 low remark
  (`readApiError` keeps `kind`; symlink → notSymlink text, no handoff) was
  closed in t10.
- **Vendor 0.3.0-rc.4:** 38 vendored `ui-*` refreshed to 0.3.0-rc.4; cordis
  rebuilt from 4.2.1 (cosmokit 1.10.1); `reference-ui-packages.txt` — 74
  packages; `decisions.json.reference` — 0.3.0-rc.4 / 22a53e1; the five R1
  packages are `implemented-in-shell` with implementation paths; 7 new packages
  are `accepted-gap`; `check-vendor-inventory.py` clean (40 / 36 / 40).
- **Store shim:** `createSnapshotStore(initial, {persist:{name}})` in
  `crates/server/assets/runtime/bootstrap.js` writes/reads `localStorage` (or
  the bridge adapter); the `dsh.layout.widths` widths come from the official
  ui-layout 0.3.0-rc.4 with no local patch.
- **Final checks (t10):** `cargo test -p dshr-server -p dshr-kernels -p
  dshr-agent` → 213 + 46 + 8 = 267 passed, 0 failed, exit 0; desktop check
  `--locked` → exit 0; `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 web-e2e` →
  352/352 PASS (I1 61, I2 56), exit 0; `check-doc-pairs.py` — 142 pairs;
  `check-runtime-assets.sh` — OK. `dist/dshr.app` and `target/debug/dshr`
  were rebuilt.
- **Residual limitations:** §6 of the t10 report (Office P1 best-effort / PDF
  P2; `newFilePreview`, workspace search — P2; `/goal` — explicit error;
  `/plan off` process-local; 36 non-vendored packages; the Windows VM was not
  restarted in t14).
