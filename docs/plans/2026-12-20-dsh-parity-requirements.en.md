English | [Русский](2026-12-20-dsh-parity-requirements.md)

# R1. Dark Harness parity requirements against DeepSeek Harness 0.3.0-rc.4: right file panel and "/" menu

- **Date:** 2026-12-20 (Europe/Moscow).
- **Task:** t2 (R1), role `parity-analyst`, attempt 1. Dependency: D0 (t11) —
  `docs/plans/2026-12-20-donor-refresh.md` (accepted by the captain).
- **Status:** specification ready; product code (`crates/`, `scripts/`) was not changed.
- **Change log:**
  - **2026-12-21 — RV1 F1 (captain decision):** Office Word/PowerPoint moved from
    P0 PDF conversion to a **P1 best-effort structured view** (`.docx` —
    paragraphs/headings, `.pptx` — text, `.xlsx/.xls` — sheets); `.doc`/`.ppt` —
    guidance when no provider is available; PDF conversion via LibreOffice
    (`office-kit`) — **P2 deferred**: dshr has no office-kit/LibreOffice provider.
    Agreed documented deviation from the 0.3.0-rc.4 reference; the "P0 done"/PASS
    for conversion is withdrawn.
- **Reference:** installed **DeepSeek Harness 0.3.0-rc.4** (the latest donor release;
  D0 confirmed nothing newer exists), tag `dsh-v0.3.0-rc.4`, commit
  `22a53e17f6b4c38096bfa655da76c46f2f9887b3`.

Path shorthand used in citations:

- `A` = `/Applications/DeepSeek Harness.app/Contents/Resources/app.asar/dsh/node_modules/@deepseek-ai`
  (installed 0.3.0-rc.4 packages; sources and README are read from `app.asar`).
- `H` = `crates/server/assets/next/next.js` (official Dark Harness React shell at `/`).
- `W` = `crates/web` (legacy Leptos shell `/legacy`).
- `D` = `crates/server/assets/vendor/decisions.json`.
- Priorities: **P0** — mandatory parity, implementation is rejected without it;
  **P1** — important parity (acceptance desirable, recorded as a defect if missing);
  **P2** — optional/deferred (recorded in the report, does not block P0).
- `MUST` = P0; `SHOULD` = P1; `MAY` = P2.

## 0. Brief summary for implementations

1. The reference is installed DSH 0.3.0-rc.4 (D0-R1-1). The five key packages
   (`ui-sidebar-right`, `ui-sidebar-files`, `ui-sidebar-documentpreview`,
   `ui-input-trigger`, `ui-commands`) exist in `A` but are **not vendored** in Dark
   Harness and are wrongly marked `equivalent-in-shell` (`D:272,321,441,449,457`).
2. The React shell currently has only `FileViewer` in the `rightbar` slot (`H:6026-6031`),
   which fetches `/v1/workspace/file?path=` and renders `<pre>` (`H:4571-4600`,
   `H:4641`). No tabs, tree, Markdown, images, PDF, HTML, Office, spreadsheets,
   viewer choice, reload/wrap, or states. No `remote.workspaceFiles`, `resources`,
   `sidebarRightTabs`, `documentPreviews`, `inputTriggers`, `commandUi` (`H:4550-4560`,
   `H:4927-4931`, `H:4134-4146`).
3. The server only has `/v1/workspace/file` (single read, 64 KiB, UTF-8 lossy, bound to
   `state.config.workspace`) and `/v1/fs/dirs` (directories only) —
   `crates/server/src/fs_api.rs:75-125`, `crates/server/src/lib.rs:694-695`.
   There is no Session-scoped `stat/read(paged)/readBytes/list/search/changes`
   (`A/dsh-api-workspace-files/README.md:32-37`).
4. The React shell has no "/" menu: `ui-input-trigger` and `ui-commands` are not loaded
   (`H:4134-4146`). In legacy `/legacy`, `/` opens a filter of **presets**
   (plan/coding/question/orchestration), not commands (`crates/web/src/main.rs:116-124`,
   `crates/web/src/ui/modes.ts:11-30`) — that is not the reference, just an old
   stopgap.
5. The target 0.3.0-rc.4 "/" menu: for an empty query, sections **Add** (File, Goal,
   Plan, Feedback) and **Commands** (Compact, Permission, Model, Export) in usage
   order (`A/dsh-client-ui-commands/src/client/presentation.ts:19-21`), then unlisted
   catalog commands; typing does a fuzzy search with no section headings; keyboard
   ↑/↓/Enter/Tab/Esc/Shift+Tab; a pick executes an action instead of sending the line
   (`A/dsh-client-ui-input-trigger/README.md:28-34`,
   `A/dsh-client-ui-commands/README.md:12,28-38`).
6. Formats: Markdown `.md/.markdown` — **semantic rendering, not plain text**; code —
   61 languages / 115 extensions (`A/dsh-util-code-language/src/index.ts:34-91`); plain
   text; images PNG/JPEG/GIF/WebP/BMP/ICO/SVG; PDF; HTML; `.csv/.tsv` tables;
   Office — RV1 F1 deviation of 2026-12-21: P1 best-effort structured view
   (`.docx` paragraphs/headings, `.pptx` text, `.xlsx/.xls` sheets), `.doc/.ppt` —
   guidance, PDF conversion via LibreOffice — P2 deferred (dshr has no
   office-kit/LibreOffice provider); fallback for unknown and unsupported for known
   binary containers (see §3.5–3.13).
7. **Full access + unknown/MCP: option A is chosen** — in
   `crates/kernels/src/lib.rs::decide_code`, the outcome `OUTCOME_ASK_UNKNOWN` with
   `mode == MODE_DANGER_FULL` becomes `OUTCOME_ALLOW`. All other modes and safeguards
   (read-only/preset/path) are unchanged; an unregistered name still fails in
   `ToolRegistry::execute` with `unknown tool '<name>'`
   (`crates/tools/src/registry.rs:317-323`). Rationale and exact scope — §5.

## 1. Reference and method

- **UX source of truth:** installed packages `A/dsh-client-ui-sidebar-right`,
  `A/dsh-client-ui-sidebar-files`, `A/dsh-client-ui-sidebar-documentpreview`,
  `A/dsh-client-ui-input-trigger`, `A/dsh-client-ui-commands` (src + README,
  0.3.0-rc.4), and their direct dependencies from the same app.asar
  (`A/dsh-util-code-language`, `A/dsh-api-workspace-files`, `A/dsh-util-workspace-path`,
  `A/dsh-commands`, `A/dsh-client-ui-conversation`, `A/dsh-client-ui-chat`, etc.).
- **Mandatory D0 delta requirements:** §6 below and
  `docs/plans/2026-12-20-donor-refresh.md` §5–§7. In particular: `ui-sidebar-files`,
  `ui-input-trigger`, `ui-commands` **did not change byte-for-byte** relative to
  0.2.3-alpha.4 — there is no "new design" of those surfaces; `ui-sidebar-right`
  gained additive fullscreen methods; `ui-sidebar-documentpreview` — optional
  `newFilePreview` (default `false`) and the new `scrollportRef`; `ui-layout` — width
  persistence; `ui-primitives` — DropZone/icons/HoverCard; `ui-theme` did not change.
- **Supporting:** the sparse clone `reference/dsh-desktop/deepseek-harness` is now at
  `22a53e1` (0.3.0-rc.4), but contains only the 5 R1 UI packages in its sparse set;
  `reference/dsh-desktop/upstream.json` is unrelated to the reference.
- **Forbidden as evidence:** `D:272-278,321-327,441-465` (status
  `equivalent-in-shell`), `crates/server/assets/vendor/reference-ui-packages.txt`
  (67 packages of 0.2.3-alpha.4), `docs/PARITY.md:12`. These are stale (D0-R1-10).
- D0 delta must be in scope: D0-R1-1…10 are listed in §6 and accounted for in §3–§5.

## 2. Current Dark Harness state (checked 2026-12-20)

### 2.1. React shell `/` (`crates/server/assets/next/next.js`)

| Fact | Lines |
|---|---|
| 12 shell packages are loaded: slots, renderer, theme, shortcuts, responsive, session, layout, context-menu, sidebar, workspace, conversation, chat. `ui-sidebar-right`, `ui-sidebar-files`, `ui-sidebar-documentpreview`, `ui-input-trigger`, `ui-commands` are absent from the list | `H:4134-4146` |
| `remote` = `{$host, directoryPicker, session:{}}`; `relay.session` is empty; no `remote.workspaceFiles`, `remote.commands`, `remote.models` | `H:4550-4556` |
| `sidebarRight` is a stub: `openContent: no-op`, `openResource: openFileResource`, `openTab: no-op`; no `sidebarRightTabs`, `documentPreviews`, `inputTriggers`, `commandUi`, `resources` | `H:4927-4931` |
| `openFileResource(address)` accepts only `dsh-resource://file/session/<id>/<...>`, decodes the whole path at once and **ignores sessionId**; fetches `/v1/workspace/file?path=` | `H:4571-4600` |
| `FileViewer` is one global `nextLive`, not per-session; renders a header + × button and a single `<pre>`; only loading/error/truncated states; no tabs, wrap, or renderers | `H:4569`, `H:4602-4665` (in particular `H:4641`) |
| `FileViewer` is registered into the root `rightbar` slot as `dshr-file-viewer` | `H:6026-6031` |
| The composer layer registers only `conversation.input.permission` (AccessControls), images and directory flow; there is no "/" menu/commands | `H:6057-6087` |
| `crates/server/assets/runtime/vendor-ui-loader.js` + `crates/server/src/plugin_web.rs:517-557` shell tier contains 12 base + 24 "feature" packages, but not the five R1 packages | `crates/server/src/plugin_web.rs:519-557` |

### 2.2. Server

| Fact | Lines |
|---|---|
| File routes: only `GET /v1/workspace/file` and `GET /v1/fs/dirs` | `crates/server/src/lib.rs:694-695` |
| `/v1/workspace/file`: `authorize`; path absolute or relative to `state.config.workspace`; canonicalize; require `starts_with(root)`; file only; **64 KiB** limit; `String::from_utf8_lossy` (broken bytes → U+FFFD); response `{path, content, truncated}`; **no sessionId, no offset/limit, no bytes, no version/stat** | `crates/server/src/fs_api.rs:75-125` |
| `/v1/fs/dirs`: immediate subdirectories only, loopback only, up to 500, directories only (files skipped) | `crates/server/src/fs_api.rs:17-72` |
| Session `cwd` is stored in `session.header.cwd` and exposed in the snapshot | `crates/server/src/sessions_api.rs:404`; `crates/server/src/sessions_api.rs:41-60` |
| No `remote.workspaceFiles`/`stat/read/readBytes/list/search/changes` endpoints (grep over `crates/server/src`, `H`, `W` finds none) | confirmed by grep (`workspaceFiles`, `workspace/files`) |

The reference contract to match (or implement equivalently) is in
`A/dsh-api-workspace-files/README.md:32-37,41-70,89-97`:
`remote.workspaceFiles.read(sessionId, path, range, signal)`,
`stat(sessionId, path, signal)`, `readBytes(sessionId, path, options, signal)`,
`list(sessionId, path, signal)`, `search(sessionId, request, signal)`,
`changes(sessionId, path, signal)`; all carry the Session identity; the path is
absolute or relative to that session's workspace root; `read` — line pages (default
`maxLines=5000`, max page 2 MiB), `readBytes` without `range` — full file ≤32 MiB
(otherwise `too-large`, never truncation); `list` ≤2000 entries + `truncated`; errors
`workspace-file/not-found|not-text|too-large|not-regular-file|outside-workspace|
not-directory|search-failed|watch-unsupported|...` (`A/dsh-api-workspace-files/README.md:72-91`).

### 2.3. Legacy `/legacy` (`crates/web`)

- `openFile` owner callback (from chat/plugin) → `panels::open_file` →
  `GET /v1/workspace/file?path=` → `<dialog open class="inspector"><pre class="file-content">`
  (`crates/web/src/panels.rs:27-96`, `crates/web/src/shell_overlays.rs:11-30`,
  `crates/web/src/main.rs:1022-1025`).
- The legacy workspace tree is a directory picker over `/v1/fs/dirs`
  (`crates/web/src/workspace_tree.rs:31-150`), not a file browser.
- `/` in the legacy composer shows a **preset** menu via `slash_query`:
  `strip_prefix('/')`, no whitespace, `preset_options` filters
  `plan|coding|question|orchestration`; ArrowUp/Down/Escape/Enter only choose a preset
  and call `save_permission` (`crates/web/src/main.rs:116-131`,
  `crates/web/src/ui/modes.ts:11-30`, `crates/web/src/ui/composer.rs:250-290`,
  `crates/web/src/chat_area.rs:60`).
- Conclusion: `/legacy` is not the parity reference; the requirements below target `/`
  (React shell). Legacy need not be broken, but it cannot count as parity achieved.

### 2.4. Vendor registry

- `D` — 40 `vendored` (38 `ui-*` + `cordis` 4.2.0-alpha.3 + `zod`), 29 `missing`
  (28 `equivalent-in-shell`, 1 `external-boundary`); the reference block is still
  `0.2.3-alpha.4` (`D:3-8`).
- The five R1 surfaces are in `missing`:
  `commands` (`D:272-278`), `input-trigger` (`D:321-327`),
  `sidebar-documentpreview` (`D:441-447`), `sidebar-files` (`D:449-455`),
  `sidebar-right` (`D:457-463`) — all `status: equivalent-in-shell`.
  This equivalence is false: `ui-commands`/`ui-input-trigger` are not loaded
  (H:4134-4146), and `FileViewer` in `rightbar` implements neither tabs/tree nor
  renderers (H:4602-4665).
- Vendored versions are 0.2.3-alpha.4 (`D:20-...`; `A/dsh-client-ui-*` are 0.3.0-rc.4).

## 3. Area A — opening a file in the right side panel and all formats

### 3.1. Matrix A: reference → Dark Harness → gap → requirement → acceptance criterion

| ID | Reference 0.3.0-rc.4 (file:line) | Dark Harness now | Gap | Requirement | Acceptance criterion |
|---|---|---|---|---|---|
| A-01 | File address: `dsh-resource://file/session/<sessionId>/<encoded path>`; `fileAddressFor`; session scope; `absolute` is not claimed by the text type | `H:4572` — regex matches only `session`, `decodeURIComponent` over the whole tail, sessionId ignored | incomplete address, not per-session | **P0.** Build/parse the address per `A/dsh-util-workspace-path/src/file-address.ts:42-110`: component encoding per segment (`:` literal for drive letters), decode per segment, accept only session scope in the text type; absolute/relative path, `/` and `\` normalized | e2e: file with space/`#`/`?`/Cyrillic/`:` opens; two same-named files in different directories are two tabs; `absolute` address is not opened by the text type; unit for `parseFileAddress`/`fileAddressFor` |
| A-02 | Click on a file in the tree: `FileNavigator` builds `fileAddressFor(sessionId, root, entry.path)` and calls `onOpen`; on the files page — `tab.actions.openResource(address,{paneId:panel.id})`; in the preview navigator — `openResource(...,{replaceTab:true})` | no file tree (legacy `/v1/fs/dirs` is directories only, `crates/web/src/workspace_tree.rs:31-150`); React shell has no `sidebar.files.navigator`/`files` kind | no tree entry point | **P0.** A click on a file in the tree opens it in the right panel (new tab in the active docked pane; next to a preview it replaces the preview tab, `replaceTab:true`); a double/repeated click focuses the existing tab | e2e: expand directory → click `.md`/`.png`/`.pdf`/`.xlsx` opens a tab on the right, title = basename, tab active; repeated click does not duplicate tabs; from a preview the tree replaces the preview tab |
| A-03 | Click on a file link in chat: `ui-chat` `openFile(path,{line})`: `fileAddressFor(sessionId, sessionDirectory, path)` → `openResource(url[,{params:{line}}])` (`A/dsh-client-ui-chat/src/client/apply.ts:285-300`); `ui-reference` — `@` mentions → `openResource` (`A/dsh-client-ui-reference/src/client/index.ts:86,191`) | the `openResource` shim exists (`H:4927-4931`) but leads to the one-off `<pre>` FileViewer; `params.line` ignored | the link opens in the wrong place/way | **P0.** Chat/`@` mentions/relative paths open the same resource in the right panel; `line` travels as `params.line` (not part of the address); reopening the same file delivers a new revision and shows the line | e2e: clicking a file link in a chat reply opens the right panel; a `:line` link opens Code/Plain text and highlights the line (band 0.6 s + fade 1.4 s); a repeated click with another line moves the highlight |
| A-04 | Right panel: one right Sidebar per session, two presentations (`push` default / `fullscreen`), auto-fullscreen <768px; no header row; tab strip with close buttons, add-guide, split, panel controls | `FileViewer` is one global view in `rightbar` with its own header row and × (`H:4602-4665`), not per-session | no tabs/panel/states | **P0.** Right panel as in the reference: one column per session, expanded/collapsed, `push`/`fullscreen`, auto-fullscreen on a narrow window (<768px), top tab strip with close buttons, add-guide; the active tab is kept per session; hiding/closing preserves other sessions' state | e2e/visual: ≥2 tabs, switching, chip close; closing the last ordinary tab collapses the column; guide is the only docked tab and cannot be closed; <768px opens fullscreen; reopening the window does not reopen a closed panel |
| A-05 | `ctx.sidebarRight`: `openResource/openTab/openContent`, dedupe by (kind, contentId), `revealIfOpened:false`, `preferNewPane`, `replaceTab`, `destination:'sidebar'\|'float'`, `close/hide/focus/split/float/dock`, `isExpanded/toggleExpanded`, fullscreen API `isFullscreen/enterFullscreen/exitFullscreen` (`A/dsh-client-ui-sidebar-right/README.md:95-107`, `src/client/service.ts:294-298,654-669,804-809`) | no `ctx.sidebarRight` API: a three-method stub (`H:4927-4931`) | no tab controller/API | **P0.** Implement at least: `openResource`, `openTab`, `close`, `isExpanded`/`toggleExpanded` + fullscreen methods; dedupe and reveal; close/focus/tabs; additive `isFullscreen/enterFullscreen/exitFullscreen`; `toggleFullscreen` delegates to them | unit/e2e: two opens of one address focus one tab and send a new revision; closing a tab clears its state; fullscreen on/off (wide + narrow auto); `isFullscreen` false for collapsed/docked |
| A-06 | Tab state: `localStorage['dsh.sidebar-right.v1.<sessionId>']` — layout/tab ids/selection/ratios/floats/presentation (`A/dsh-client-ui-sidebar-right/README.md:76`); column widths — `localStorage['dsh.layout.widths']` (`A/dsh-client-ui-layout/README.md:65`, `src/client/stores.ts:14,191-207`); fullscreen API — D0 | nothing is persisted; `fileViewer` is one global `nextLive` (`H:4569`) | no persistence/sessions | **P1.** Restore layout/tabs per session from storage (at least: active tabs/selection); persist column widths in `dsh.layout.widths` with clamping (sidebar 264–420 default 280; rightbar min 300, ≤70%, first default 45% not saved); drag without movement is a no-op | reload restores tabs and widths; session switching is independent; unit for restore/clamp/no-op drag |
| A-07 | Type registry `ctx.sidebarRightTabs.register({id,kind,patterns,priority,canOpen,title,guide,keepMounted})`; text type definition: id `@deepseek-ai/dsh-client-ui-sidebar-documentpreview`, kind `text`, pattern `dsh-resource://file/[\s\S]+`, priority `fallback`, canOpen — session only (`A/dsh-client-ui-sidebar-documentpreview/src/client/definition.ts:7-50`) | no registry | no tab types | **P0.** Introduce a tab type registry (or equivalent): the `text` type (documentpreview) claims session file addresses in the fallback band; extension types and longer suffixes win; kind `files` is a separate page (`A/dsh-client-ui-sidebar-files/src/client/definition.tsx:27-44`) | unit: `candidates(address)` returns extension > builtin > fallback, then longest suffix, then registration order; `canOpen` rejects absolute; `files` kind opens without an address |
| A-08 | Document renderers by extension: Markdown `.md/.markdown` (builtin, text-pages, wrap=false); Code `CODE_HIGHLIGHT_EXTENSIONS` (builtin, text-pages, wrap=true, sourceLines=true); plain text (extensions=[], text-pages, wrap=true, sourceLines=true); Image PNG/JPG/JPEG/GIF/WebP/BMP/ICO/SVG (builtin, bytes-complete); PDF; HTML `.html/.htm`; Office — RV1 F1: `.docx/.pptx/.xlsx/.xls` best-effort structured P1, `.doc/.ppt` guidance, PDF conversion P2 deferred (see §3.11/§3.12, change of 2026-12-21); Excel `.csv/.tsv` (see §3.5–3.13) | everything is shown as plain text in `<pre>` (`H:4641`); the only exception is the `truncated` suffix | no renderers | **P0** for Markdown/Code/Plain/Image/PDF/HTML/Excel `.csv/.tsv`; **P1** for Office best-effort structured (docx/pptx/xlsx/xls; the official PDF conversion is **P2 deferred**, §3.11); viewer candidates/selection per `A/dsh-client-ui-sidebar-documentpreview/src/client/document/registry.ts:13-78` and `TextPreview.tsx:92-110` | e2e/fixtures: every P0 format opens in its renderer (not `<pre>`); Markdown is visually rendered; P1 Office: `.docx` paragraphs/headings, `.pptx` text, `.xlsx/.xls` sheets; `.doc/.ppt` — guidance; format table §3.5 confirmed by screenshots/`[data-document-preview]` selector |
| A-09 | Candidates and selection: `matchingDocumentPreviews` sorts (extension/builtin rank, long suffix, registration); if a binaryExtension matches — only matched (plain text not offered); if matched is empty and the suffix is unviewable — empty; else matched + plain-text fallback (`TextPreview.tsx:92-110`, `document/registry.ts:44-58`, `document/unviewable.ts`) | none | no choice/fallback | **P0.** Candidates and default as in the reference; `Plain text` is added only for text-compatible sources; dropdown shown only when >1 candidate; the chosen renderer is kept while available; changing renderer resets/re-reads state | unit/e2e: `.md` → [Markdown, Code, Plain text]; `.png` → Image only (no Plain text); `.svg` → Image, Code?, Plain text; `.csv` → Excel, Code, Plain text; `.xlsx` → Office (spreadsheet) without Plain text; `.unknown` → Plain text; `.zip` → unsupported; renderer switch works and persists per tab |
| A-10 | Preview header controls: viewer dropdown (`aria-label` Open with / current title), wrap (only when `selected.wrap===true`, `aria-pressed`, starts on), document action slot, reload (manual, shortcut-bound), hidden auto-refresh toggle (on by default) (`TextPreview.tsx:359-424`, `A/dsh-client-ui-sidebar-documentpreview/README.md:36,62,68,70`) | not a single button except × (`H:4602-4630`) | no controls | **P0.** Buttons: renderer choice (if >1), wrap (if the renderer wraps), Reload; reload re-reads only the current preview and keeps scroll; auto-refresh on file change is enabled by default (may stay hidden); changed banner + Reload now | e2e: Reload re-reads a changed file; wrap toggles wrapping (`aria-pressed`); dropdown changes the renderer; no wrap button for Markdown (wrap=false); present for Code/Plain text |
| A-11 | `wrap`: on by default; toggled per tab; toggling wrap removes the line mark; `aria-label`, `aria-pressed`; Code/plain text wrap, Markdown/PDF/HTML/Image/Office/Excel do not (`TextPreview.tsx:377-397`, `markdown/index.ts:17`, `code/index.ts:21`, `text/index.ts:16`) | none | — | **P0.** wrap only for Code/Plain text, starts `on`; button with aria-pressed; toggling wraps the text; no wrap button for other renderers | e2e: a long line in .txt/.rs wraps when on and scrolls horizontally when off; no wrap button for .md |
| A-12 | Preview header: absolute path (Host), else requested path; `PathLabel` — directories subdued, tail with left-edge fade, hover shows full path; tab title — decoded basename (`A/dsh-client-ui-sidebar-documentpreview/README.md:36`, `A/dsh-client-ui-sidebar-documentpreview/src/client/definition.ts:30-50`) | title = `title` (basename), no path; × only | incomplete header | **P1.** Tab title — basename; preview header — path (fade/tooltip); Close button in the tab chip (P0 — closing must be available) | e2e: tab is named after the file; header shows the path; hover — full path; chip closes |
| A-13 | Loading: initial reads and renderer preparation (including Office structured P1) — centered 28px `StateDot` + localized "Rendering document..." text, reduced-motion; extra pages — compact inline spinner; initial text preview state may show resource unavailable (`A/dsh-client-ui-sidebar-documentpreview/README.md:70`, `TextPreview.tsx:280-320`) | only the text "Loading…" in `<pre>` (`H:4650-4660`) | no states | **P0.** Before the first content — loading indicator (spinner/StateDot + localized text), accessible name; loading the next page — inline spinner + Load more; metadata error with existing content — banner, content kept | e2e: slow/large file → indicator; "Load more" appears while not EOF; content is kept on a later error |
| A-14 | Read errors: `failureLine` codes `workspace-file/not-found`, `too-large` (with limit), `not-text`, `not-regular-file`, else `error.unavailable`; empty state: icon + line + recourse (`open` → unpreviewable slot; `retry`; `none`); with already loaded content — error line + retry; reload click repeats | `Failed: HTTP N` in `<pre>`; no typed errors (`H:4588-4598`) | no error UX | **P0.** A clear localized line per error; Retry where possible; for `not-text`/`too-large` — empty state with `unpreviewable` (Open in app/external open optional); metadata errors do not wipe loaded content; non-regular file/directory — explanation; workspace directory — handoff to the files page (`README.md:36,60-62`, `failure-line.ts:20-80`) | e2e: missing file → not-found; directory → handoff/open; >maxFileBytes → too-large; NUL/non-UTF8 → not-text with Open; retry after the server recovers |
| A-15 | Unsupported: a known binary container without a renderer (list `document/unviewable.ts:8-30`: mp4…, zip…, odt/ods/odp, exe/dll/so/dylib/bin/o/class/pyc/wasm, ttf/otf/woff/woff2/eot, dmg/iso/img/sqlite/db, psd/ai/sketch/tiff/tif/heic/heif/avif) → **no file read**: type icon, path, unsupported message, `sidebar.right.tab.document.unpreviewable` slot; no viewer control; plain text not offered | binary files are read as UTF-8 lossy 64 KiB and show garbage | no unsupported state | **P0.** Known binary containers → unsupported empty state without reading; unknown suffix → plain text with UTF-8/NUL check; `not-text` on a text renderer → error with Open; SVG is not binary and offers plain text (`document/unviewable.ts`, `TextPreview.tsx:286-300`, `README.md:152`); known Office formats follow §3.11/§3.12 (P1 structured / guidance), not plain text and not an unexplained unsupported | e2e: `.zip`, `.mp4`, `.woff2`, `.dmg` → unsupported, no request reads the file; `.bin` with NUL → not-text; `.foo` text → plain text; `.svg` → image; `.key` text → plain text (not in unviewable) |
| A-16 | Paged text: line pages via `remote.workspaceFiles.read(sessionId, path, {offset}, signal)`; scroll to end or Load more → next; `eof`; a new version past page 1 restarts from the beginning; a later error keeps content | one request to `/v1/workspace/file`; 64 KiB truncation with no paging | no paged reads | **P0.** For text-pages renderers (Markdown/Code/Plain text) — paged reading; "Load more"/scroll to end; an error after content does not erase it; a new version restarts; bytes-complete — full file (≤32 MiB), over the limit → too-large | e2e: file larger than a page → Load more/EOF; file change → reload from start; >32 MiB PDF/image → too-large (not truncation) |
| A-17 | Byte-complete: PDF, HTML, images, `.csv/.tsv` tables and `.xlsx/.xls` (Office→spreadsheet, P1 structured) — full bytes via `readBytes(sessionId,path,{baseFile?},signal)`; carrier/unclassified errors — Retry | none | no bytes API | **P0.** Server/adapter returns complete bytes (Uint8Array) for these formats; `maxFileBytes` (32 MiB) limit → too-large; baseFile (HTML relative assets / Markdown images) — P1 | e2e: PDF/PNG/HTML/xlsx open; >32 MiB file → too-large; HTML with relative css/js (P1) loads |
| A-18 | `newFilePreview` (D0): config `newFilePreview` default `false`; "Enable new file preview" switch in General settings (`settings.general.group.display.item`, id `new-file-preview`, order 35); when on — read-only CodeMirror 6 instead of the Code body; Find in file primary+F (Cmd/Ctrl+F), search over the loaded prefix, regex/case/word, panel, up to 100000 matches; new chunk `client.source-preview.js`, deps `@codemirror/*`, peer `dsh-client-ui-shortcuts` (`A/dsh-client-ui-sidebar-documentpreview/README.md:72-74,159-163`, `src/index.ts:11,23`, `src/client/source/index.ts`) | none | none | **P2 (opt-in, default off).** Not required for baseline parity; if enabled — only default off and with full scope: CodeMirror 6 read-only, Mod+F search, the setting; when off the Code renderer behaves as the default one; do not break the default Code | unit/e2e: the default setting is off; when off the Code body is the default one; when on — editor + search via Mod+F, Enter/Shift+Enter, Esc returns focus; record limitations (reload resets search; regex may stall) |
| A-19 | `DocumentPreviewProps.scrollportRef: (el, navigation?: DocumentScrollNavigation) => void`, `DocumentScrollNavigation {revealLine, restoreScroll}` — for virtualized/CodeMirror renderers; DOM renderers work without the second argument (`A/dsh-client-ui-sidebar-documentpreview/src/client/document/contract.ts:43-58`, `TextPreview.tsx:131-160`) | none | no contract | **P1.** If a renderer owns scrolling (CodeMirror/virtualization) — support the optional second argument; ordinary DOM scrolling — as before | unit: line navigation calls revealLine for an owned scrollport and DOM scrolling otherwise; restoreScroll on remount |
| A-20 | Source line navigation: `openResource(address,{params:{line}})` (1-based) — text pages load until the line/EOF; plain/code declare `sourceLines:true`, Markdown does not; Code scrolls to the line and highlights a band (0.6 s + 1.4 s fade), wrap/resize removes the band; byte renderers ignore it; the same file without `revealIfOpened:false` focuses the tab and sends a new revision (`README.md:136`) | params ignored (`H:4572-4575`) | no line navigation | **P1.** Support `params.line` for Code/Plain text: load pages, scroll, highlight the band; reopening with a new line — a new revision; Markdown/bytes stay put | e2e: a link to line 400 in .rs → scroll and band; .md → no movement; a repeated click on another line moves it |
| A-21 | Files navigator: `sidebar.files.navigator` (Factory) next to the preview; hidden by default; toggle in the preview header (`sidebar.files.navigator.toggle`); width 260px (clamp 180..row-336/120), on narrow (<768px) — fill/overlay; Escape closes the navigator; it marks the current file with `aria-current`, expands ancestors and scrolls to it (`A/dsh-client-ui-sidebar-files/README.md:44-54`, `FileNavigator.tsx`) | none | no navigator | **P1.** Tree next to the preview: toggle in the header, hidden by default, width/toggle, current file `aria-current`, auto-expand; on narrow — fill; Escape closes (unless consumed by a renderer) | e2e: open a file outside the tree root → ancestors expanded, file visible; toggle shows/hides; the file list refreshes |
| A-22 | `files` page (kind `files`): guide card, full-page tree, header path, reload, search, `sidebar.right.tab.files.actions`; command `workspace.files` (Desktop Mod+P; Linux Web unbound by default) — focus search/open page (`sidebar-files/README.md:30-37,78-88`) | none | no files page | **P2.** Full files page + `workspaceFiles.search` (name/path, hidden, gitignore, excludedPaths) may be deferred; minimum P1 — the navigator next to the preview (A-21) | if implemented: e2e search, hidden-eye, rule settings; if deferred — record "deferred P2" in the report |
| A-23 | Auto-refresh/file change: Resource watcher `changes` → version changes on file change; `changed` banner + Reload now; autoRefresh on by default; reload keeps scroll; `changed` does not erase content (`README.md:59-62`, `TextPreview.tsx:325-360`) | none | none | **P1.** Implement version check/change notification (at least `stat` + re-read on reload/focus; full watch — P2); show changed banner/Reload now; reload keeps scroll | e2e: external change of an open file → banner/changed (or auto-refresh); Reload refreshes content, scroll kept |

### 3.2. File addressing (implementation requirements)

1. **Format:** `dsh-resource://file/session/<sessionId>/<path>`. `<path>` is absolute
   or relative to the session workspace root, `/`-separated; segments are
   component-encoded (`encodeURIComponent`, `:` stays literal for `C:`), `#`, `?`,
   space encoded; `sessionId` is encoded as a segment
   (`A/dsh-util-workspace-path/src/file-address.ts:42-70`).
2. **Building:** `fileAddressFor(sessionId, cwd, path)` — an absolute path is kept, a
   relative one is joined to `cwd` (if known) and normalized
   (`A/dsh-util-workspace-path/src/index.ts:130-143`). For tree files `sidebar-files`
   uses `fileAddressFor(sessionId, tree.root, entry.path)`
   (`A/dsh-client-ui-sidebar-files/src/client/FileNavigator.tsx:382-383`).
3. **Parsing:** `parseFileAddress` returns `{scope:'session', sessionId, path}`; the
   `absolute` scope is not accepted by the text type (`definition.ts:22-50`, `rpc.ts:67-72`).
   Decode **per segment**, not by one `decodeURIComponent` over the whole tail
   (otherwise `%2F`/`%23` break boundaries).
4. **Reading:** sessionId from the address leads to that session's workspace root;
   the path is passed to the Host unchanged (the Host resolves `.`/`..` itself) —
   `A/dsh-api-workspace-files/README.md:28,41-49,93-105`; `hostFileOf(address)`
   (`A/dsh-client-ui-sidebar-documentpreview/src/client/rpc.ts:67-72`).
5. **Tab identity:** the whole address is the contentId; two same-named files in
   different directories/sessions are different tabs; title — decoded basename
   (`definition.ts:30-50`).

### 3.3. Open sources and context (click, links)

| Source | How the reference calls it | Dark Harness requirement |
|---|---|---|
| File tree | `FileNavigator` → `onOpen(fileAddressFor(...))` → `FilesBody`/`TextPreview` → `tab.actions.openResource(address, …{replaceTab:true})` (`A/dsh-client-ui-sidebar-files/src/client/FileNavigator.tsx:382-383`, `FilesBody.tsx:49-50`, `README.md:50`) | **P0** (A-02): a click opens a tab in the right panel; next to a preview it replaces the preview; on the files page — into the current/target pane |
| File link in chat/reply | `ui-chat.openFile(path,{line})` → `fileAddressFor(sessionId, sessionDirectory, path)` → `ctx.sidebarRight.openResource(url[,{params:{line}}])` (`A/dsh-client-ui-chat/src/client/apply.ts:285-300`) | **P0** (A-03): works in the React shell through a real `ctx.sidebarRight` (not a no-op) |
| `@` mention | `ui-reference`: `ctx.sidebarRight.openResource(fileAddressFor(sessionId, sessionDirectory, path))` (`A/dsh-client-ui-reference/src/client/index.ts:86,191`) | **P1**: clicking the chip/@-link opens the file in the right panel |
| Tool row / line reference | `openResource(fileAddress, { params: { line } })` (`sidebar-right/README.md:95`) | **P1** (A-20) |
| Directory from documentpreview | `tab.actions.openTab('files', { params: { path }, replaceTab: true })` (`documentpreview/README.md:36`) | **P1**: switch to the files page revealing the folder; without a files page — explanation |
| Command `workspace.files` | Mod+P (Desktop default) / platform defaults; Linux Web unbound (`sidebar-files/README.md:30`) | **P2** (A-22) |

### 3.4. Right panel, tabs, closing (reference → requirement)

- One `rightbar` per session, presentations: `push` (default; the panel takes space,
  the conversation shrinks) and `fullscreen` (covers the viewport, keeps the
  wide-screen columns); `<768px` opening automatically goes fullscreen; widening the
  window does not reopen a closed panel (`sidebar-right/README.md:39-50`).
- Tabs: the tab strip is the whole top edge of the panel (no separate header row); a
  tab = chip with a title and (where allowed) a close button; add control (guide),
  split control, presentation switch and collapse in the top-right pane
  (`README.md:52`). Closing: `close(tabId)`, `hide(tabId)`, middle-click; context
  menu: Close/Close others/Close right (`README.md:118,138`).
- The sole docked guide tab cannot be closed; any other sole tab closes together with
  the column; the next expansion seeds the default page (`README.md:72-74`).
- Dedupe: `openResource` of an already open (kind, contentId) focuses the existing
  tab and sends a new revision (unless `revealIfOpened === false`); glow ~600ms for an
  already visible tab (`README.md:95,105`). `replaceTab` replaces the named tab
  (closes it, invokes its close handler) (`README.md:101`).
- `keepMounted`, `tab.actions` (`openResource`, `openTab`, `close`, `bindCommands`),
  close handlers, `tab.signal` abort on close/plugin unload (`README.md:112-118`).
- **P0:** tabs/closing/dedupe/active tab/right panel + guide (or equivalent), closing
  by keyboard/button, focus restoration; **P1:** split to 2 panes, floating panels,
  context menu Close others/right, glow.
- **P1 (D0):** `isFullscreen()/enterFullscreen()/exitFullscreen()` and
  `toggleFullscreen` (`README.md:105`, `service.ts:294-298,654-669,804-809`); the
  full D0 item is in §6.

### 3.5. All supported formats and renderers (0.3.0-rc.4)

Renderer metadata — `A/dsh-client-ui-sidebar-documentpreview/src/client/*/index.ts`
(registration: `src/client/index.ts:139-147`). Parameters: `priority: builtin`;
`loading`: `text-pages` (paged UTF-8 text), `bytes-complete` (complete bytes),
`renderer` (own loading, Office). `wrap`/`sourceLines` as in the table.

| Format | Extensions | Renderer (id) | Loading | wrap | sourceLines | Mandatory parity scope |
|---|---|---|---|---|---|---|
| Markdown | `md`, `markdown` | `…/markdown` (`markdown/index.ts:16-19`), builtin | text-pages | no | no | **P0:** semantic Markdown rendering (not plain text): headings, paragraphs, inline emphasis/strong/strike, lists, quotes, links, code spans, fenced code with highlighting/copy, GFM tables, task lists, images (external). **P1:** local images via an `/api/file` equivalent, footnotes. **P2:** YAML frontmatter as key/value list, TeX math (`A/dsh-client-ui-primitives/src/client/markdown/parse.ts:21-46`, `MarkdownBody.tsx:38-59`) |
| Code | 115 suffixes / 61 languages `CODE_HIGHLIGHT_EXTENSIONS` (`A/dsh-util-code-language/src/index.ts:34-91`) — full list below | `…/code` (`code/index.ts:12-23`), builtin | text-pages | yes | yes | **P0:** monospace code view with line numbers, language label, copy button (text without numbers), syntax highlighting for known languages; unknown language → plain source; **P2:** the new CodeMirror implementation (A-18) |
| Plain text | `[]` (fallback option for text-compatible; default for unknown text extensions) | `…/text` (`text/index.ts:10-25`), builtin | text-pages | yes | yes | **P0:** plain text with line numbers/line navigation, UTF-8/NUL check; used as fallback and as a viewer menu item for non-binary sources; **P1:** scroll/Load more |
| Images | `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `ico`, `svg` (`image/index.ts:16-21`); binary: all except `svg` (`image/index.ts:9-11`) | `…/image`, builtin | bytes-complete | no | no | **P0:** display in the panel (fit width by default, do not enlarge content smaller than the pane; hover zoom controls — P1): PNG/JPEG/GIF/WebP/BMP/ICO/SVG; SVG via Blob URL in `<img>`, **not** into DOM/iframe; for PNG…ICO do not offer plain text; for SVG — offer; alt/load error; **P1:** zoom 25–400% + pan, animations |
| PDF | `pdf` (`pdf/index.ts:20-24`), binary | `…/pdf`, builtin | bytes-complete | no | no | **P0:** render PDF pages (lazy near viewport), fit width, vertical pages, scroll; **P1:** zoom 25–400% (Fit width, 25/50/100/150/200%), selectable text, lazy chunk `client.pdf.js`, page placeholders; **P2:** full search/copy details |
| HTML | `html`, `htm` (`html/index.ts:19-21`); plain-text fallback allowed | `…/html`, builtin | bytes-complete | no | no | **P0:** static safe rendering: DOMPurify sanitization, iframe without sandbox permissions, CSP blocks scripts/network/forms/frames, remove href/xlink:href/refresh/declarative shadow; inline styles/data-images visible; **P2:** interactive mode (Coding Tools): `sandbox="allow-scripts"` without allow-same-origin, relative .js/.css with limits 4 MiB/32 MiB/64 files; **P1:** top-level sandbox + appearance |
| Word / PowerPoint | `doc`, `docx`, `ppt`, `pptx` (Office `extensions` also include xlsx/xls — `office/index.ts:35-46`) | `…/office`, builtin, loading `renderer`; in dshr — best-effort structured view (RV1 F1) | renderer | no | no | **P1 (RV1 F1, 2026-12-21; agreed deviation):** best-effort structured view without LibreOffice: `.docx` — paragraphs/headings, `.pptx` — slide text; `.doc`/`.ppt` — guidance when no provider is available (not plain text); PDF conversion via LibreOffice `office-kit` — **P2 deferred** (dshr has no office-kit/LibreOffice provider); missing-font warning/cache — P2; native `office-frame-forwarding` — out of scope |
| Excel / spreadsheets | `xlsx`, `xls` (Office, via `sidebar.right.tab.document.office.spreadsheet` → spreadsheet view); `csv`, `tsv` — renderer `…/excel` (`excel/index.ts:17-22`) | office→spreadsheet / excel, builtin | renderer (xlsx/xls) / bytes-complete (csv/tsv) | no | no | **P0:** `.csv/.tsv` — table with delimiters (quotes/escaping/multiline fields) and a Plain text offer; CSV also offers Code; unsupported encoding/broken quotes → error; **P1 (RV1 F1, 2026-12-21):** `.xlsx/.xls` — best-effort structured sheet view (grid of values, formulas as saved results) — part of the agreed Office deviation; **P1:** worksheet tabs, cell selection, copy as HTML table, read-only formula bar, limits `maxBytes=16 MiB, maxCells=250000, timeoutMs=15000`, Worker, notice about charts/images; **P2:** full FortuneSheet rendering/formatting, Office PDF conversion (deferred) |
| Unknown text | any unclaimed suffix not in unviewable | `…/text` (fallback) | text-pages | yes | yes | **P0:** plain text; UTF-8 (BOM UTF-16), NUL → `not-text` empty state with Open/retry policy; warning/banner for non-UTF8 |
| Known binary container without a renderer | `document/unviewable.ts:8-30` (video, audio, archives, odt/ods/odp/pages/numbers, exe/dll/so/dylib/bin/o/class/pyc/wasm, fonts, dmg/iso/img/sqlite/db, psd/ai/sketch/tiff/tif/heic/heif/avif) | — | — | — | — | **P0:** unsupported state **without reading**: file-type icon, path, localized unsupported line, `sidebar.right.tab.document.unpreviewable`; no viewer control and no plain-text option (`TextPreview.tsx:286-300`, `document/unviewable.ts`, `README.md:152`) |
| Too large / not text / not a file | — | — | — | — | — | **P0:** `too-large` (byte limit), `not-text`, `not-regular-file` (directory → handoff to files; otherwise explanation), `not-found` — each with a clear message and retry/open per `failure-line.ts:20-80` |
| special | `dsh-resource://file/...` of kind `compaction-summary` — Markdown from chat, not a file | — | — | — | — | **P2** (outside file parity; only if needed) |

**Full Code extension list (61 languages, 115 suffixes; `A/dsh-util-code-language/src/index.ts:34-91`):**
typescript `ts/tsx/mts/cts`; javascript `js/jsx/mjs/cjs`; shellscript `sh/bash/zsh`;
fish `fish`; json `json/jsonc/jsonl/ndjson/ipynb`; csv `csv`; python `py/pyw/pyi`;
ruby `rb/rake/gemspec`; go `go`; rust `rs`; java `java`; c `c/h`; cpp `cc/cpp/cxx/hh/hpp/hxx`;
csharp `cs`; kotlin `kt/kts`; swift `swift`; php `php`; yaml `yaml/yml`; toml `toml`;
ini `ini/conf/cfg/properties`; dotenv `env`; log `log`; diff `diff/patch`; http `http`;
markdown `md/markdown`; mdx `mdx`; rst `rst`; latex `tex/sty/cls`; bibtex `bib`;
asciidoc `adoc`; html `html/htm/xhtml`; css `css`; scss `scss`; less `less`; sql `sql`;
xml `xml/xsd/xsl/xslt/plist/svg`; lua `lua`; bat `bat/cmd`; powershell `ps1/psm1/psd1`;
r `r`; julia `jl`; dart `dart`; scala `scala`; clojure `clj/cljs/edn`; erlang `erl/hrl`;
elixir `ex/exs`; haskell `hs`; fsharp `fs/fsi/fsx`; vb `vb`; perl `pl/pm`; verilog `v`;
system-verilog `sv/svh`; graphql `graphql/gql`; proto `proto`; hcl `tf/tfvars/hcl`;
nix `nix`; vue `vue`; svelte `svelte`; make `makefile/mk`; cmake `cmake`; groovy `gradle/groovy`.

Note: `md/markdown`, `html/htm/xhtml`, `svg`, `csv` overlap Code/Image/Excel;
candidate sorting follows `document/registry.ts:44-58` and registration order
`src/client/index.ts:139-147` (text → markdown → html → image → pdf → office → excel →
code → source). Therefore `.md` yields [Markdown, Code, Plain text], `.html` —
[HTML, Code, Plain text], `.svg` — [Image, Code, Plain text], `.csv` — [Excel, Code,
Plain text], `.tsv` — [Excel, Plain text]. This behaviour **must be tested** and not
"simplified" to a single renderer.

### 3.6. Markdown — mandatory details (P0)

- Markdown rendering uses `MarkdownText` (`A/dsh-client-ui-sidebar-documentpreview/src/client/markdown/MarkdownBody.tsx:38-59`),
  parser: GFM + `cjkFriendlyStrong` + `windowsPathDestinations`; settled — math
  (`A/dsh-client-ui-primitives/src/client/markdown/parse.ts:21-46`).
- `.md` must not be shown as plain text by default: the default renderer is Markdown.
- Code blocks: highlighting, copy button, language label, wrap control inside the
  code block; links are safe (no executable/embedded protocols), external links —
  `target=_blank rel=noopener` (`render.tsx:344-470`, `MarkdownText.tsx`).
- GFM tables, task-list, strikethrough (singleTilde=false), blockquote, lists.
- Images: `![alt](https://…)` work; local — `/api/file` equivalent (P1). Alt is shown
  on load error.
- Markdown does not support source-line navigation (no `sourceLines`) —
  `params.line` for `.md` does not move the body (A-20).
- **P0 criterion:** a `.md` fixture with heading, **bold**, list, link, fenced
  rust/json code, table and image renders as a formatted document, not as source;
  switching to Plain text is available; Code is available in the viewer menu.

### 3.7. Code and Plain text (P0)

- The Code renderer declares `sourceLines: true`, `wrap: true` (`code/index.ts:12-23`).
- Show: language label (tertiary), copy-icon with tooltip, line numbers (not included
  in copied text), monospace font; on the pane background; banner adjacent to the
  inner scrollport (README.md:70).
- For extensions in §3.5 — syntax highlighting; for an unknown suffix — plain source
  (no crash).
- Plain text: line numbers/lines, wrap; used as fallback and option for text
  candidates; same font-size/line-height as code (README.md:70).
- Paged text: Load more/scroll to the end; EOF; an error after content — below +
  Retry (A-16).

### 3.8. Images (P0 baseline)

- All 8 extensions §3.5 via `<img>` (Blob URL), fit width by default, do not enlarge
  images smaller than the pane; when overflowing — left-drag pan (P1); Ctrl+wheel/
  pinch zoom (P1); 100% = intrinsic CSS-px; SVG not inserted into DOM/iframe.
- P0: display, alt/error, no plain text for binary formats; SVG may switch to
  Code/Plain text.
- P1: zoom control (Fit width, 25/50/100/150/200, 25–400%, incremental), pan, controls
  appear when the pointer enters the bottom 72px.

### 3.9. PDF (P0 baseline)

- Render PDF.js pages; fit width; vertical page sequence with 12px gap/inset; lazy
  `client.pdf.js` (P1); selectable text (P1); bitmap cap 16 777 216 px (P1).
- P0: PDF opens and scrolls in the right panel; errors/retry; pages not empty.

### 3.10. HTML (P0 — static safe; P2 — scripted)

- Static (default, Coding Tools off): DOMPurify + iframe without sandbox permissions;
  CSP blocks scripts/external resources/connections/forms/nested frames; remove
  `href`/`xlink:href`, refresh, declarative shadow roots; inline styles/data images
  remain; related files are not read (README.md:53).
- P2 scripted (Coding Tools on): Blob iframe `sandbox="allow-scripts"` (without
  allow-same-origin), loads direct classic `.js`/`.css` with limits 4 MiB/32 MiB/64
  (`README.md:64`), initial iframe name `dsh-sidebar-html-<tab-id>`.
- P1: HTML displays as a rich document, not source; viewer menu offers Code/Plain text.

### 3.11. Office `.doc/.docx/.ppt/.pptx` (RV1 F1: best-effort structured view P1; PDF conversion P2 deferred)

> **Change of 2026-12-21 (RV1 F1, captain decision).** Accepted as an agreed
> documented deviation from the 0.3.0-rc.4 reference: dshr has no
> office-kit/LibreOffice provider, so mandatory PDF conversion is withdrawn; no
> "P0 done"/PASS applies to it. Instead — a P1 best-effort structured view.

- **P1 (mandatory scope under the deviation):** a best-effort structured view of
  Office files using dshr means (without LibreOffice/PDF): `.docx` — paragraphs and
  headings (document text), `.pptx` — slide text, `.xlsx/.xls` — sheets (see §3.12);
  OOXML can be parsed as zip/XML (`crates/office` already has an OOXML reader for the
  `office_*` tools); a corrupted/unsupported file — a clear error message.
- **`.doc`/`.ppt`** (binary legacy formats) — a **guidance** state: a message that an
  external provider/LibreOffice conversion is needed (P2 deferred), suggesting
  opening in an external application; **not** plain text and not an unexplained
  "unsupported".
- **P2 deferred:** PDF conversion of `.doc/.docx/.ppt/.pptx` via a Host provider
  (`dsh-office-kit` / LibreOffice) and display through the PDF renderer with
  loading/zoom/selectable text; reason — dshr has no office-kit/LibreOffice
  provider. Once a provider exists — return to parity (missing-font warning, cache
  8 entries/64 MiB, cancellation, etc.).
- **P2:** native Desktop preview `ui-office-frame-forwarding` — out of scope.

### 3.12. Spreadsheets `.xlsx/.xls/.csv/.tsv` (P0 — csv/tsv; P1 — xlsx/xls sheets per RV1 F1)

- `.xlsx`/`.xls` (**P1**, best-effort structured view under the RV1 F1 deviation of
  2026-12-21): sheets (worksheet tabs where available), grid of values, saved
  formulas as values, no recalculation; `.xls` — values/formulas/merges/sizes; a
  warning about incomplete results; limits `maxBytes=16 MiB`, `maxCells=250000`,
  `timeoutMs=15000` (`README.md:81-99`); the full FortuneSheet/Office→PDF path is
  P2 deferred.
- `.csv`/`.tsv`: `…/excel` builtin bytes-complete: delimiters `,`/`\t`; quotes,
  escaped quotes, multiline fields, empty fields, unequal row lengths; the first row
  is data (not a header); values are literal strings (leading zeros/dates/booleans/
  formulas); UTF-8/BOM UTF-16; broken quotes → error; a Plain text offer; CSV also
  Code (`README.md:85`).
- P0 criterion: representative `.csv`/`.tsv` open as a table, not `<pre>`; CSV/TSV
  Plain text available; CSV Code available. P1 criterion (RV1 F1): `.xlsx` (2
  sheets) and `.xls` open in a best-effort structured sheet/grid view (not `<pre>`);
  the official FortuneSheet/PDF path is P2 deferred.

### 3.13. Unsupported / fallback

- Known binary containers → unsupported, **without reading** (list §3.5).
- Unknown extension → plain text; NUL/non-UTF8 → `not-text` (empty state + Open or
  Retry per `emptyFailureRecourse`).
- `too-large` — when `maxFileBytes`/page/table limits are exceeded.
- `not-regular-file`: workspace directory → handoff to the `files` page
  (`tab.actions.openTab('files',{params:{path},replaceTab:true})`); otherwise — an
  explanation without Retry.
- Metadata errors do not wipe already loaded content (banner + reload now).

### 3.14–3.15. Loading / error / reload / wrap / renderer choice

Summary in A-10…A-15, A-23; key rules:

- `Reload` — header button (and a shortcut bound through `tab.actions.bindCommands`)
  re-reads only the current tab, preserves the scroll preference, cancels past
  requests; stale answers are ignored (`README.md:62,129`).
- Auto-refresh on by default; the toggle may be hidden, but logic/state are retained;
  `changed` banner + Reload now (`TextPreview.tsx:325-360`, `README.md:36,62`).
- Wrap: only when `selected.wrap===true`, per-tab, on by default; button
  `aria-pressed`, `aria-label`; toggling wrap removes the line mark
  (`TextPreview.tsx:377-397`).
- Viewer dropdown: only if `candidates.length > 1`; aria-label `Open with`; title —
  current renderer; items — `candidate.title()`; selection — `selectViewer` (resets/
  re-reads content); the chosen renderer is kept while available
  (`TextPreview.tsx:359-374`, `README.md:36,39`).
- Header: path label, viewer menu, wrap, document action slot, navigator toggle;
  reload at the end; order — as in `TextPreview.tsx:359-424`.

### 3.16. Navigator/tree/search (P1/P2)

- P1: `sidebar.files.navigator` next to the preview, toggle, 260px clamp,
  `aria-current`, auto-expand ancestors, tree reload, `.`-files hidden by default
  (eye — P2).
- P1: file/directory list via `list(sessionId, path)`; `kind: file|directory|other`;
  `other` greyed; a file without an openable type is greyed; listing errors
  `not-found/outside-workspace/not-directory` (`sidebar-files/README.md:59-67`).
- P2: search (name/path, excludedPaths, includeHidden, respectGitignore, limits),
  search settings, the files page, the `workspace.files` command (A-22).
- P2: `DropZone`/new icons/HoverCard (D0); `sidebar.footer.action` etc. — not part
  of R1.

### 3.17. Keyboard and focus (P0 — menu; P1 — panel)

- `/` menu: see §4.4 (keyboard is critical).
- Right panel: `sidebarRightTabs`/shortcuts: toggle right sidebar, split, panel
  fullscreen, close tab, refresh; `workspace.files` — Mod+P on Desktop, platform
  defaults Web, Linux Web unbound (`sidebar-right/README.md:57`,
  `sidebar-files/README.md:30`). Focus after opening/closing — on the visible panel/
  composer; Esc closes the navigator/menu; Find in file — primary+F only with
  `newFilePreview`.
- **P1:** support basic shortcuts: `Mod+P`/`Cmd+P` open files, `Esc` close the
  preview navigator (unless consumed), Close tab shortcut; focus returns to the
  composer after closing a tab/menu.

### 3.18. Persistence

- P1: `dsh.sidebar-right.v1.<sessionId>` (layout/tabs/selection/presentation) — see
  A-06; `dsh.layout.widths` — widths (D0); restore before rendering tab bodies; a
  corrupted key clears only its own session.
- P2: `dsh.sidebar-files.workspace-search.v1` search settings.

### 3.19. D0 delta for I1 (take into scope from D0 §6)

- **D0-I1-1:** vendor only `@deepseek-ai/dsh-client-ui-*@0.3.0-rc.4` (npm `next`), record
  tarballs/hashes in `docs/plans/2026-12-20-ui-implementation.md`.
- **D0-I1-2:** `ui-sidebar-right` 0.3.0-rc.4 with the fullscreen API (`setFullscreen`).
- **D0-I1-3:** `ui-sidebar-documentpreview` 0.3.0-rc.4 (`newFilePreview` default false,
  `client.source-preview.js`, `@codemirror/*`, peer `dsh-client-ui-shortcuts`).
- **D0-I1-4:** `ui-layout` widths persist + no-op drag.
- **D0-I1-5:** `ui-primitives` 0.3.0-rc.4 exports (`DropZone`, 6 icon exports,
  HoverCard props); check removed CSS variables.
- **D0-I1-6:** all `dsh-client-ui-*` on one version `0.3.0-rc.4`; cordis `4.2.1`.
- **D0-I1-7:** update `reference-ui-packages.txt` to 74 packages of `0.3.0-rc.4`,
  `decisions.json.reference` → 22a53e1, remove false `equivalent-in-shell` — or hand
  this explicitly to INT (t10).
- **D0-I1-8:** `ui-office-frame-forwarding` and the other 6 new packages — outside I1.

## 4. Area B — "/" menu in the composer

### 4.1. Matrix B: reference → Dark Harness → gap → requirement → acceptance criterion

| ID | Reference 0.3.0-rc.4 (file:line) | Dark Harness now | Gap | Requirement | Acceptance criterion |
|---|---|---|---|---|---|
| B-01 | Trigger: `detectTrigger` scans backwards from the caret to whitespace; `/` lives only on a boundary: start of draft, after whitespace, after punctuation; not after a word char; carve-outs: `//` and `:` after a non-space (URL) do not trigger; the `claimed` tier suppresses `/`; `frozen` — nothing; `query` = slice from `/` to the caret; `position: leading\|inline` (`A/dsh-client-ui-input-trigger/src/core/detect.ts:20-75`) | in the React shell `/` is plain text; `ui-input-trigger` is not loaded (`H:4134-4146`); in legacy `/` is a preset filter (`crates/web/src/main.rs:116-131`) | no trigger | **P0.** Typing `/` in the composer on a boundary opens the menu; `query` updates on every keystroke; `/` in a URL/after a letter does not open; `claimed` suppresses; after `@`/plain text it does not interfere with input | e2e/unit: `/` at the start → menu; `hello/world` → none; `https://x` → none; `/mod` filters; Esc/pick close; retyping the same token after dismiss does not reopen until a new query/token |
| B-02 | Sections for an empty query: `SECTION_ROWS` add=[file,goal,plan,feedback], commands=[compact,permission,model,export] (usage order); Add rows, then Commands: the listed rows first, then the other catalog rows in catalog order; each row gets `section` = localized Add/Commands (`A/dsh-client-ui-commands/src/client/presentation.ts:19-86`) | no menu | no sections/rows | **P0.** Exactly two sections and row order as in the reference; unlisted commands — in Commands after the listed ones; a row missing from the catalog is skipped | e2e: `/` → sections Add (File, Goal, Plan, Feedback) and Commands (Compact, Permission, Model, Export) in that order; with an extra mock host command — after Export; snapshot/screenshot |
| B-03 | Rows and their data: label/description/icon/alias: File — label `File` (`A/dsh-client-ui-conversation/src/client/locales.ts:452`, `apply.ts:307-314`), paperclip icon; Goal/Plan/Feedback/Compact/Permission/Export — label+description+icon (`presentation.ts:41-50`, `locales.ts` en/ru), Model — `Model` / "Select the model for this conversation" + `IconDataOutlineRegular` (`A/dsh-client-ui-model-selection/src/client/index.ts:132-137`, `locales.ts:44-45`); the `name` is a trailing alias when the label differs from the name in case; description right-aligned; icon left; row: icon/title/alias/description (`A/dsh-client-ui-input-trigger/README.md:28`) | none | no rows | **P0.** Rows carry the correct localized title/description/icon (en/ru as in DSH; at least en+ru), section order B-02; aliases for ru titles (`goal`, `plan`, …); the File row has no description (the reference has none) | e2e: verify ru/en texts: `Файл`/`Цель`/`План`/…; `Компактный`/`Разрешение`/`Модель`/`Экспорт`; icons visible |
| B-04 | Filter: for a non-empty query — `TextSearchIndex(visible, row => ({fuzzy:[row.name,row.label]}))`; fuzzy on ordered case-insensitive subsequences of name/label, prefixes first; no section headings; with `position: inline` rows with a `hint` (input commands) are hidden; the query matches name or label | none | no filter | **P0.** Typing after `/` filters rows fuzzily by name/label (prefix first), without sections; description is not matched; inline position hides commands with a hint; empty result — empty list/message | e2e: `/mod` → Model; `/per` → Permission; `/ex` → Export; `/zzz` → empty; `/` in the middle of a line does not show rows with hint; prefix-first order |
| B-05 | Menu keyboard: `controller.arbitrate`: Up/Down move the highlight; Enter picks the highlighted row (only when the group is `ready`, otherwise consumed no-op); Tab picks (drill → drill, else pick); Escape and Shift+Tab close WITHOUT picking; with no highlight Tab goes to the browser; IME composing — pass; the default highlight = the first item in menu order (after all groups settle), moves only by keyboard/pointer (`controller.ts:265-318`, `README.md:32`) | none | no menu | **P0.** Implement ↑/↓/Enter/Tab/Esc/Shift+Tab exactly like the reference; the default highlight is the first; while pending — do not pick; Esc/Shift+Tab do not change the draft; a row click is mousedown (focus stays in the composer), pointer outside menu+composer card dismisses | e2e: keyboard scenario for every item; aria-activedescendant points to the active row; focus stays in the composer; Esc/Shift+Tab do not send or alter the draft; outside click closes |
| B-06 | ARIA/markup: listbox on the scroll container, `aria-activedescendant` = active option id; options `role=option`; section headings — presentation; mousedown pick keeps focus (`MenuView.tsx:37-38,95-170`, `README.md:32`) | none | no a11y | **P0.** listbox/option/aria-activedescendant, aria-label, section headings; focus stays in the contenteditable composer; row click — mousedown | e2e/axe: roles, aria-activedescendant, focus |
| B-07 | Space/Enter adjudication: `matchSpace` over sources (first non-undefined); host descriptor with `input` → `leadingClaim`; without input — `runDetached` (`/name`); decoration `popupSelect`/`action` — invoke; Enter first tries `matchEnter` (async), else submits the prompt; `matchClaim` for a restored draft only claims, never executes (`commands/README.md:12,28-32`, `service.ts:281-366`) | none | no handling | **P0 (partially; t16 deviation: `/goal` is an explicit error, see §4.6).** `/permission ` + space turns the token into a claim (not sent as a prompt); `/compact`/`/export` on Enter run the host command; decorated `/feedback` bare → action; typed `/feedback <text>` → host input; a restored claim does not execute the command; Escape/pick do not create a prompt | e2e: `/compact` + Enter → host execute (not a user message); `/permission` + Enter/pick → popup; `/file` → file picker; `/feedback` → dialog; `/feedback text` → command; no user-message with the command line in history |
| B-08 | `/model` — client contribution `popupSelect` (`A/dsh-client-ui-model-selection/src/client/index.ts:132-172`): label/description, options from modelDirectories, searchLabels, onSelect selects the model; the current value is the active row; `/permission` — `popupSelect` decoration over the host command (`A/dsh-client-ui-permission-presets/src/client/index.ts:186-210`): preset list, current active, onSelect → `submit('/permission <preset>')`; `/file` — `action` `run: inputHub.pickFiles` (`conversation/apply.ts:305-314`); `/feedback` — decoration action → open the feedback dialog (`ui-message-feedback/src/client/index.ts:136-143`) | none | no actions | **P0 (with t16 deviation: `/feedback` uses a JSONL feedback store, see §4.6).** `/model` and `/permission` open popupSelect in the composer overlay; `/file` invokes file selection; `/feedback` bare opens the dialog; a `/model` pick changes the session model; `/permission` applies the preset and leaves no debris in the draft | e2e: open `/model` → pick → model changed; `/permission` → pick a preset → applied; `/file` → file input; `/feedback` → dialog; draft cleared after a pick/not sent |
| B-09 | PopupSelect keyboard: the search input is focused automatically (desktop; mobile — on tap); `ArrowDown/Up` move the highlight, `Enter`/`Tab` accept, `Shift+Tab`/`Escape` close returning focus to the composer; `ArrowLeft/Right` — caret in search; search filters locally; the current value is the initial highlight; groups/headings keep order; empty result/error/loading — statuses; retry when failed (`PopupSelectView.tsx:92-200`, `commands/README.md:28-38`) | none | none | **P0.** Implement popupSelect with these keys/focus/search; selecting submits/confirms; error/loading/empty states; closing returns focus to the composer | e2e: `/model` → search filters → ↑/↓/Enter; Esc returns focus; the current item is active; Shift+Tab in the menu closes without picking |
| B-10 | Popup overlay/draft: the popup sits in `conversation.input.overlay`, width like the slash menu; picking a row consumes the trigger span (no `/model` left in the draft); a handler error keeps the draft/attachments; attachment-submit refusal for commands without `input.attachments` (`commands/README.md:44-60`) | none | no integration | **P0.** After a popup/action pick the draft has no command line; on error the draft/attachments stay; commands that do not support attachments refuse with a toast/message and do not send | e2e: pick /model → draft cleared; model load error → draft kept; attachment + /compact → refusal |
| B-11 | Composer `+` button opens the same menu: `toggleCommandMenu` → `inputTriggers.toggleSource('command', {trigger:'/',query:'',position: 'leading'\|'inline'})` (`A/dsh-client-ui-conversation/src/client/apply.ts:561-575`); command catalog: `remote.commands.list` → `CommandDirectory`; a command = `CommandDescriptor {name, description, input?}` (`A/dsh-commands/src/types.ts:57-75`) | none | no catalog/API | **P0.** `+` opens the same content; the command catalog comes from the real API (or an equivalent) with name/description/input.hint fields; the row list is data-driven | e2e: `+` click → Add+Commands menu; the server catalog contains the necessary commands; catalog changes are reflected |
| B-12 | Dismiss: an outside pointer press on the menu/composer card closes it; a dismissed menu stays closed for the same token/query (restoring the caret/closing a popup does not reopen it); a new query/another token re-arms; `openReference`/chips; a menu pick closes the popup (`README.md:32-34`, `controller.ts:645+`) | none | none | **P1.** Dismiss semantics as in the reference (no automatic reopening), focus in the composer after closing | e2e: Esc → closed, caret stays; retyping the same query after dismiss does not open; changing the query opens; outside click closes |
| B-13 | No RTL. Localization/keys: the `primary` modifier through `shortcuts` (for Find in file), letter keys via `event.key`; same on macOS/Windows/Linux; IME composition pass (`controller.ts:265`); ru/en command spellings (`A/dsh-commands/src/builtin.ts:20-27`) | none | none | **P0.** Keyboard is OS-independent; IME does not break; ru/en labels and `builtinCommandTokens` (goal/plan/… — host) are honoured when typing host commands | unit: en+ru tokens (see `builtin.ts:20-27`); e2e on macOS; the same tests in CI Linux/Windows |
| B-14 | The command/candidate set is data-driven: host catalog + client contributions; a contribution colliding with a host name throws (`service.ts:238-246`); unlisted commands are appended to Commands after the usage list (`presentation.ts:74-86`); rows with a hint are visible only in leading position (`service.ts:250`) | none | none | **P1.** Do not hardcode only 8 rows: support additional host commands/contributions; show them after the usage list; do not crash on an unknown command | unit: add a mock command `foo` → it appears in Commands after Export; inline `/` hides it |

### 4.2. Sections, rows, texts (reference 0.3.0-rc.4)

An empty query (order from `SECTION_ROWS`, `presentation.ts:19-21,74-86`):

1. **Add** (`section.add`; ru `Добавить`): `file` (File/`Файл`), `goal` (Goal/`Цель`),
   `plan` (Plan/`План`), `feedback` (Feedback/`Обратная связь`).
2. **Commands** (`section.commands`; ru `Команды`): `compact` (Compact/`Компактный`),
   `permission` (Permission/`Разрешение`), `model` (Model/`Модель`),
   `export` (Export/`Экспорт`), then unlisted catalog rows.

English texts (`A/dsh-client-ui-commands/src/client/locales.ts:47-60`):
`label.goal` Goal; `label.plan` Plan; `label.feedback` Feedback; `label.compact`
Compact; `label.permission` Permission; `label.export` Export; descriptions:
goal "Set or view the goal for a long-running task"; plan "Enter or leave plan
mode"; feedback "Record feedback about this session"; compact "Compact older
conversation history"; permission "Switch the permission preset (sandbox mode +
approval policy)"; export "Download this Session log as a ZIP archive".
`model`: "Model" / "Select the model for this conversation"
(`ui-model-selection/src/client/locales.ts:44-45`); `file`: "File" / `Файл`
(`ui-conversation/src/client/locales.ts:452,2570`), no description.
Russian descriptions — `commands/locales.ts:206-220`; ru model —
`model-selection/locales.ts:179-180`.

Icons (`presentation.ts:41-47` and `ui-conversation/src/client/apply.ts:310`):
File — `IconPaperclipOutlineRegular`; Goal — `IconGoalOutlineRegular`; Plan —
`IconPlanOutlineRegular`; Feedback — `IconPaperPlaneOutlineRegular`; Compact —
`IconCompactOutlineRegular`; Permission — `PermissionIconFullAccessRegular`;
Model — `IconDataOutlineRegular`; Export — `IconDownloadOutlineRegular`.

Alias: `name` is shown to the right of the label if the label differs from the name
case-insensitively (`input-trigger/README.md:28`) → in ru Goal/Plan/… show the alias
`goal`, `plan`, …; in en — none.

### 4.3. Pick action (dispatch)

`CommandUiRuntime.dispatch` (`service.ts:254-278`): priority — contribution →
decorated host → host `input` → host bare execute:

| Row | Kind in 0.3.0-rc.4 | What a pick does |
|---|---|---|
| File (`file`) | client `action` (`ui-conversation/src/client/apply.ts:305-314`) | `inputHub.pickFiles(sessionId)` — opens file/attachment selection; the line is not sent to chat |
| Goal (`goal`) | host command with `input.hint='[<objective>\|clear\|edit <objective>\|pause\|resume]'`, `attachments:true` (`dsh-command-goal/src/index.ts:193-198`) | bare pick → `leadingClaim` (the token becomes a claim; the user appends the argument); Enter without an argument — the host handler shows the goal/usage; the command is not sent as a prompt |
| Plan (`plan`) | host command `input.hint='[off\|message]'`, `attachments:true` (`dsh-plan-mode/src/index.ts:265-270`) | bare pick → leadingClaim; `/plan off`/`/plan <message>` executes the host command; `attachments` allowed |
| Feedback (`feedback`) | decoration `action` (`ui-message-feedback/src/client/index.ts:136-143`) over host `/feedback <text>` | bare pick → `feedbackUi.openSession(sessionId)` — feedback dialog; typed `/feedback <text>` goes to the host (`input {hint:'<text>'}`) |
| Compact (`compact`) | host command without `input` (`dsh-command-compact/src/index.ts:102-108`) | pick → `runDetached('/compact')` — the host compacts, the result is a notice; not a prompt |
| Permission (`permission`) | decoration `popupSelect` (`ui-permission-presets/src/client/index.ts:186-210`) | opens a popup with presets; selection → submit `/permission <preset>` to the host command |
| Model (`model`) | client contribution `popupSelect` (`ui-model-selection/src/client/index.ts:132-172`) | opens the model/effort popup; selection → changes the session model; the current model is the initial highlight |
| Export (`export`) | host command without `input` (`A/dsh-session-log-export/src/index.ts:81-86`) | pick → host execute → download the session log ZIP archive |

- For every row, a pick **never sends** the line as a user message; the command line
  must not appear in history as `user/message` (commands README:28, 44-46;
  `service.ts:254-278`).
- If a host command fails, the draft/attachments are kept (commands README:46).
- The popup/menu closes on a pick; focus returns to the composer
  (`PopupSelectView.tsx:121-125`; `commands/README.md:28`).

### 4.4. Keyboard and focus — checklist (P0)

| Situation | Key | Expectation |
|---|---|---|
| Menu open | ↑ / ↓ | highlight moves through menu rows (in order as in the reducer) |
| | Enter | pick the highlighted row if the group is ready; otherwise no-op (do not submit the prompt) |
| | Tab | pick the highlighted row (drill → drill); without a highlight — browser Tab |
| | Escape / Shift+Tab | close the menu, do not change the draft, do not pick; remember the dismiss for the same token |
| | IME composition | do not intercept |
| | mouse | mousedown on a row picks and keeps focus in the composer; hover moves the highlight |
| | click outside menu+composer card | close the menu |
| PopupSelect open | ↓/↑, Enter/Tab, Esc/Shift+Tab | as in B-09; search filters locally; Left/Right — caret in search |
| Focus after | — | stays in/returns to the composer (Lexical stored selection) — D0-R1-8: `draftEditor.focus()` (`A/dsh-client-ui-conversation/src/client/input/facade.ts:691-692`, `runtime.ts:172+`) |
| `+` button | click | opens the same menu (`apply.ts:561-575`) |

### 4.5. Data/API (what B needs)

- `remote.commands.list` (catalog `CommandDescriptor[]`) — `ui-commands` calls
  `commands.list`; Dark Harness has neither `remote.commands` nor an endpoint (grep
  over `H`, `crates/server/src` is empty). **P0:** give the client a command catalog
  (name, description, input.hint) and host command execution (command.execute) —
  enough for the 8 rows: `/compact`, `/export`, `/goal`, `/plan`, `/permission`,
  `/feedback` + `/model` (client popupSelect) + `/file` (client action).
- `remote.models`, `remote.session` for `/model` partly exist as empty stubs
  (`H:4550-4556`); the model popup needs a real model catalog (existing
  `/v1/config/model` and the Dark Harness model UI can be reused).
- `dsh-file-reference` (`@` trigger) is outside the "/" menu scope, but
  `ui-input-trigger` serves both; do not break it.
- `commands/README.md:58-60`: fetching the catalog needs a retained Client Session
  and a successful initial history open; Dark Harness may adapt this but must keep
  the semantics: stale responses are invalidated, a catalog error does not reopen
  the menu indefinitely.

### 4.6. D0 delta for I2 (take into scope from D0 §7)

- **D0-I2-1:** `ui-input-trigger` and `ui-commands` did not change (0.2.3-alpha.4 →
  0.3.0-rc.4) — no new design; cite the installed README/src (91/105 README lines),
  and enumerate commands/rows from the installed 0.3.0-rc.4 (R1).
- **D0-I2-2:** focus/caret — after selecting/cancelling a menu item focus is in the
  composer and the stored Lexical selection is restored (D0-R1-8; `facade.ts:691-692`,
  `runtime.ts:172+`); Esc returns focus; the caret does not jump to the start.
- **D0-I2-3:** no new/renamed slots for input-trigger/commands; do not invent slots
  from D0 §3.3 (session-panel activity, devtools, plugins.item.control,
  tool.view.cordis are not the "/" menu).
- **D0-I2-4:** `ui-conversation` changed in point edits (focus/QueueDock) — verify
  the composer contract against 0.3.0-rc.4 (do not touch `QueueDock.appendToDraft`).
- **D0-I2-5:** after I1 make sure the right sidebar/layout do not intercept Mod+F/
  composer focus; Find in file is the fixed shortcut `documentPreview.source.find`
  only with `newFilePreview`.

**I2 deviation (t16 / RV2 F1, 2026-12-21, agreed with the captain):**
- `/goal` is unavailable in Dark Harness: the host command returns an explicit
  `Goals are not supported in this build…` error (there is no durable goal loop
  or session-header field); the false `Goal set: …` success was removed.
  Therefore **B-07 is P0 partial**.
- `/plan` really enables `TurnPreset::Plan` (`runtime.preset` + durable
  `store.set_permission(id, Some("plan"), current_access)`); `/plan off`
  restores the previous preset (process-local memory; after a restart the
  fallback is `Coding`); `/plan <message>` starts the normal next turn through
  `turn_api::start_turn` under the Plan preset. `/plan` with attachments
  returns an explicit error instead of swallowing them (the reference steers
  attachments).
- `/feedback <text>` appends the remark to `<home>/feedback.jsonl` (`sync_data`
  before success; a write failure returns `Feedback was not recorded: …`).
  This is a separate durable feedback store, not the official `feedback/record`
  RPC; **B-08 is done with this deviation**.
- `/commands/execute` refuses non-empty `attachments` for `compact`, `feedback`,
  `permission`, `export` (and `plan`); a client menu pick with attachments shows
  the localized `attachmentsUnsupported`, keeps the draft and attachments and
  never calls the host.

## 5. Full access policy for unknown/MCP tools

### 5.1. Baseline (2026-12-20)

- `crates/kernels/src/lib.rs:56-73` — `ToolClass::from_name` knows only 14 names
  (`read,glob,grep,todo,present,ask_user,apply_patch,write,edit,bash,subagent,
  workflow,team,schedule`), everything else — `ToolClass::Unknown` (`:71`).
  `mcp__atlassian-internal__jira_search_jql` → `Unknown`.
- `crates/kernels/src/lib.rs:221-285` — `decide_code`: after
  `read_only_access && !read_only_allowed_code(tool)` → `OUTCOME_DENY_READ_ONLY`,
  `preset_denies` → `OUTCOME_DENY_PRESET`, path rules and `TOOL_BASH`, for
  `TOOL_SUBAGENT..TOOL_SCHEDULE` with `preset_orchestration` → `OUTCOME_ALLOW`, else
  `OUTCOME_ASK_UNKNOWN` (`:274-283`); the final `else` → `OUTCOME_ASK_UNKNOWN`
  (`:283`). The `MODE_DANGER_FULL` branch exists only for `TOOL_BASH` (`:266-270`).
- `crates/agent/src/approval.rs:189-266` — `ApprovalPolicy::decide`: `full_access =
  access == Some(PermissionMode::DangerFull)` (`:198`), `mode` → `KernelMode::DangerFull`
  (`:199-214`), `preset_denies`/`preset_orchestration` are zeroed under full_access
  (`:236-239`), the `decide` result maps `Reason::UnknownTool => Decision::Ask("unknown tool")`
  (`:266`).
- `crates/agent/src/tests.rs:801-811` — `unknown_tool_escalates`: `DangerFull` +
  `DenyApprover` + `"unknown"` → `Err(Denied)` (fixes the current behaviour).
- `crates/agent/src/tests.rs:184-265` — `reference_decide` (oracle for
  `kernel_matches_the_original_policy_matrix`, `:300-395`) contains
  `_ => Decision::Ask("unknown tool")`; the test compares policy and kernels over the
  whole matrix of modes/accesses/presets/tools.
- `docs/formal/AUDIT.md:41` (and `AUDIT.en.md:41`) — F6: "`DangerFull` in the code
  still asks for unknown tools…" — the line must be updated after the fix.
- `crates/tools/src/registry.rs:317-323` — `ToolRegistry::execute`: unknown name →
  `ToolError::InvalidArgs(format!("unknown tool '{name}'"))`; `crates/agent/src/lib.rs:734-797`
  — `policy.check(...)` runs BEFORE `tools.execute(...)`, so after Allow an
  unregistered name still does not execute.

### 5.2. Options

- **A. `OUTCOME_ASK_UNKNOWN` → `OUTCOME_ALLOW` when `mode == MODE_DANGER_FULL`** in
  `decide_code` (or right after computing it). Full access = "do not ask" for
  everything not blocked by explicit safeguards (read-only access, preset deny, path
  rules). Unknown and `mcp__*` names pass the policy; only the registry accepts or
  rejects them.
- **B. A separate `ToolClass::Mcp` for `mcp__*`**, allow it in `MODE_DANGER_FULL`,
  leave `Unknown` as is. Covers only MCP names with the `mcp__` prefix; other
  unknown/plugin tools in Full access still show the approval card.

### 5.3. Decision: option A (justified)

1. **Matches the Full access promise.** The UI already says: "Full access is active
   for this session: commands run without the sandbox and approvals are skipped"
   (`H:1616`) and "approvals are skipped" — option A removes the last false ask for
   unknown/MCP; option B leaves a hole for other unknown names.
2. **A single source of truth.** The decision stays in the pure kernel `decide_code`
   (the Anneal/TLA model is not affected, only the matrix and AUDIT F6); `agent`
   changes only the test oracle. Option B requires extending `ToolClass` (new code
   15), a new `from_name` pattern, updating `ALL_TOOLS`, all code tables and mappings —
   a larger change surface and risk for `read_only_allowed_code` (the Anneal unit).
3. **The registry is a separate layer.** Policy Allow does not mean execution: an
   unknown name fails in `ToolRegistry::execute` (`crates/tools/src/registry.rs:317-323`);
   registered plugin/MCP tools (the reason Full access exists) get a normal Allow.
   "Unknown name" in Full access is a permission to try, not a privilege.
4. **MCP is not a special case for policy.** MCP names are dynamic
   (`mcp__<server>__<tool>`), their classification is impossible without a runtime
   catalog; binding to a prefix is fragile. Option A does not depend on a naming
   convention.
5. **Strictly bounded scope.** All safeguards that run BEFORE/with this outcome are
   retained: `read_only_access && !allow` → DENY (`kernels:229-231`), `preset_denies`
   → DENY (`:232-233`), path rules (read/glob/grep/write/edit, `:234-265`),
   `TOOL_BASH` (DangerFull allow / otherwise ask), and any other branch returning
   something other than `ASK_UNKNOWN`. Mode impact — §5.5.

### 5.4. Exact change scope (for I3 / t5)

**`crates/kernels/src/lib.rs`:**

- In `decide_code` (signature `:221-229`), make the two returns of
  `OUTCOME_ASK_UNKNOWN` (`:274-283`) yield `OUTCOME_ALLOW` when
  `mode == MODE_DANGER_FULL`:
  - in the `TOOL_SUBAGENT..=TOOL_SCHEDULE` branch (`:274-281`):
    `if preset_orchestration || mode == MODE_DANGER_FULL { OUTCOME_ALLOW } else { OUTCOME_ASK_UNKNOWN }`;
  - the final `else` (`:282-283`):
    `if mode == MODE_DANGER_FULL { OUTCOME_ALLOW } else { OUTCOME_ASK_UNKNOWN }`.
  - An equivalent alternative: compute `let outcome = ...; if outcome == OUTCOME_ASK_UNKNOWN && mode == MODE_DANGER_FULL { OUTCOME_ALLOW } else { outcome }`
    in one expression (must stay `const fn`, no allocations/`unsafe`; do not touch
    `read_only_allowed_code` — the Anneal unit).
- No changes to `OUTCOME_*`, `TOOL_*`, `Mode`, `ToolClass` (option B not chosen),
  `read_only_allowed_code`, or the `decide` mapping (the `OUTCOME_ASK_UNKNOWN`
  mapping stays for other modes).
- Add unit tests in `crates/kernels/src/lib.rs` (`mod tests`, after `:345`):
  * `decide_code(MODE_DANGER_FULL, false, false, false, 14 /*Unknown*/, true, true) == OUTCOME_ALLOW`;
  * for other modes pass their numeric codes `1` (WorkspaceWrite) and `3` (AutoReview):
    `decide_code(1, false, false, false, 14, true,true) == OUTCOME_ASK_UNKNOWN`,
    `decide_code(3, ...) == OUTCOME_ASK_UNKNOWN`;
  * Unknown with `mode=DANGER_FULL` + `read_only_access=true` → `OUTCOME_DENY_READ_ONLY`
    (the safeguard wins), with `preset_denies=true` → `OUTCOME_DENY_PRESET`;
  * `MODE_DANGER_FULL` + `TOOL_SUBAGENT`/`TOOL_WORKFLOW`/`TOOL_TEAM`/`TOOL_SCHEDULE`
    without `preset_orchestration` → `OUTCOME_ALLOW` (was ASK_UNKNOWN).

**`crates/agent/src/approval.rs`:** no logic change needed — under option A
`ApprovalPolicy::decide` with `mode=DangerFull` gets `Reason::None` and returns
`Decision::Allow` (the `:240-267` mapping is already correct). Verify that
`full_access` still zeroes `preset_denies`/`preset_orchestration` (`:236-239`).

**`crates/agent/src/tests.rs`:**

- `reference_decide` (`:184-265`): before `_ => Decision::Ask("unknown tool")` add a
  branch equivalent to option A:
  `_ if mode == PermissionMode::DangerFull => Decision::Allow` (after the
  `subagent..` orchestration special case). Otherwise
  `kernel_matches_the_original_policy_matrix` (`:300-395`) fails on DangerFull×unknown
  and falsely fixes the old behaviour.
- `unknown_tool_escalates` (`:801-811`): either rename to
  `unknown_tool_escalates_outside_full_access` with `PermissionMode::WorkspaceWrite`
  (expects `Err(Denied)`), or keep DangerFull and expect `Ok(())`. Both cases are
  mandatory:
  * DangerFull + `"unknown"` + `DenyApprover` → `.expect(...)` (approval not invoked);
  * WorkspaceWrite (and ReadOnly/AutoReview where possible) + `"unknown"` →
    `Err(Denied(_))`;
  * DangerFull + `"mcp__atlassian-internal__jira_search_jql"` → `Ok(())`;
  * WorkspaceWrite + the same MCP tool → `Err(Denied)` (non-full policy unchanged).
- Verify that an unknown name is *not executed*: a separate integration test on
  `ToolRegistry::execute("nonexistent", …)` → `ToolError::InvalidArgs` with the text
  `unknown tool 'nonexistent'` (`crates/tools/src/registry.rs:317-323`) — or an
  equivalent assertion in existing `crates/tools` tests; the policy in `crates/agent`
  does not need to know the registry.
- If signatures/constants change — update
  `kernel_matches_the_original_policy_matrix` (it runs all combinations itself).

**`docs/formal/AUDIT.md`, `AUDIT.en.md`:** update the F6 line (`AUDIT.md:41` and the
EN mirror): after option A `DangerFull` no longer asks for unknown; the remaining
difference is only write outside the workspace (and, if needed, state that
read-only/preset safeguards are retained). Check `formal/ApprovalGate.tla:1-55` — the
`Policy="never"` model allows everything; after A it matches DangerFull for unknown
more closely; the safety property is still checked for `Policy="ask"`. If the
model/doc mention the old behaviour — fix the comments, do not invent formal claims.

**Out of scope:** UI approval cards (`crates/server`, `crates/web`) — unchanged;
unknown/MCP simply never reach them in Full access.

### 5.5. Effect on modes (matrix)

| Mode/input | `decide`/`decide_code` for `unknown`/`mcp__*` | Change |
|---|---|---|
| `ReadOnly` (mode=0, access=ReadOnly) | `OUTCOME_DENY_READ_ONLY` (for non-allowlist tools) before the unknown branch | unchanged |
| `WorkspaceWrite` (mode=1) | `OUTCOME_ASK_UNKNOWN` → `Decision::Ask("unknown tool")` | unchanged |
| `AutoReview` (mode=3) | `OUTCOME_ASK_UNKNOWN` → Ask (reviewer) | unchanged |
| `DangerFull` (mode=2, access=DangerFull) | **`OUTCOME_ALLOW`** for unknown/mcp; `decide → Decision::Allow` | **new**: no approval card |
| DangerFull + preset Plan/Question (read-only role) | `full_access` zeroes preset_denies; mode=DangerFull → Allow | new, consistent with the comment `approval.rs:193-197` |
| DangerFull + `read_only_access=true` (direct `decide_code`) | `OUTCOME_DENY_READ_ONLY` (checked first) | unchanged |
| `preset_denies=true` | `OUTCOME_DENY_PRESET` (checked first) | unchanged |
| `TOOL_BASH` in DangerFull | `OUTCOME_ALLOW` (as before) | unchanged |
| `TOOL_BASH` outside DangerFull | `OUTCOME_ASK_SHELL` | unchanged |
| `TOOL_SUBAGENT..SCHEDULE` in DangerFull | was `OUTCOME_ASK_UNKNOWN` → Ask unknown; now `OUTCOME_ALLOW` | **changes** (consequence of A: Full access does not ask for unknown) — cover with a test |
| `TOOL_SUBAGENT..SCHEDULE` in Orchestration preset (not full) | `OUTCOME_ALLOW` | unchanged |
| Unknown name in any mode | policy Allow (DangerFull only) → `ToolRegistry::execute` → `ToolError::InvalidArgs("unknown tool '<name>'")` | no execution |

### 5.6. Acceptance criteria for I3 (t5)

1. With `access = danger_full` (PermissionMode::DangerFull), calls to
   `mcp__atlassian-internal__jira_search_jql` and `unknown` pass
   `ApprovalPolicy::check` without `Decision::Ask`/approval card (test with
   `DenyApprover`/an approver call counter → `Ok(())`).
2. In WorkspaceWrite/ReadOnly/AutoReview the unknown/MCP behaviour is unchanged
   (`Decision::Ask("unknown tool")` where it used to be; read-only deny as before).
3. An unregistered name is not executed: `ToolRegistry::execute` → error
   `unknown tool '<name>'` (`crates/tools/src/registry.rs:317-323`), the tool body
   does not run.
4. `cargo test -p dshr-kernels -p dshr-agent` is green; tests from §5.4 are added
   (including the fixed `reference_decide` and both directions for unknown/MCP).
5. `docs/formal/AUDIT*.md` (F6) and, if needed, TLA comments are updated without
   false claims; no other behaviour changes.
6. No platform-specific code.

## 6. D0 delta requirements (mandatory in the scope of R1/I1/I2)

Full text — `docs/plans/2026-12-20-donor-refresh.md` §5–§7; below are the same
D0-R1-1…10 that R1 must include (and that I1/I2 will receive):

| ID | Requirement (included in scope) |
|---|---|
| **D0-R1-1** | Provenance: reference is installed DSH 0.3.0-rc.4, tag `dsh-v0.3.0-rc.4`, commit `22a53e1…` (`app.asar/dsh/package.json:4`); references to `da0d984`/0.2.3-alpha.4 as the UX reference are not allowed |
| **D0-R1-2** | `ui-sidebar-files`, `ui-input-trigger`, `ui-commands` are byte-identical to 0.2.3-alpha.4 (only dependency versions changed); requirements for them are 0.3.0-rc.4 requirements without a "new design"; the right sidebar and "/" menu are a missing implementation of existing donor surfaces, not something new in 0.3.0 |
| **D0-R1-3** | `ui-sidebar-right`: `isFullscreen()`, `enterFullscreen()`, `exitFullscreen()`; `toggleFullscreen` delegates to them; auto-fullscreen on a narrow viewport; fullscreen hides the width handle (`README.md:105`, `service.ts:294-298,654-669,804-809`) → I1 criterion: fullscreen toggles both ways |
| **D0-R1-4** | `ui-sidebar-documentpreview`: `newFilePreview` — `z.boolean().default(false).volatile()`; "Enable new file preview" in General settings (`settings.general.group.display.item`, id `new-file-preview`, order 35); on = read-only CodeMirror 6 over Code + Find in file (primary+F; Enter/Shift+Enter, Esc, case/word/regex, ≤100000) + chunk `client.source-preview.js`; **P2 optional, default off**; record limitations (reload resets search, regex may stall, ~433 KiB gzip) |
| **D0-R1-5** | `DocumentPreviewProps.scrollportRef` accepts a second optional argument `DocumentScrollNavigation` (`revealLine(line)`, `restoreScroll(top)`) for virtualized/editor renderers; DOM renderers — as before (`A/dsh-client-ui-sidebar-documentpreview/src/client/document/contract.ts:43-58`) |
| **D0-R1-6** | `ui-layout`: sidebar/rightbar widths persist in `localStorage['dsh.layout.widths']`, clamp (sidebar 264–420 default 280; rightbar ≥300 and ≤70%; the first default 45% is not saved); drag without movement does not change the width (`README.md:65`, `stores.ts:14,91-100,191-207`) |
| **D0-R1-7** | New icons/components: `IconTerminalOutline*`, `IconAgentsOutline*`, `IconQuoteOutline*` (6 exports), `DropZone`, `HoverCard.side/gap/surface` — account for in the design matrix; P3/optional if not part of the chosen surfaces |
| **D0-R1-8** | Composer focus/caret: after picking/closing the "/" menu focus and the stored Lexical selection return to the composer; `draftEditor.focus()` restores the selection (`ui-conversation/src/client/input/facade.ts:691-692`, `input/editor/runtime.ts:172+`); the caret does not jump to the start |
| **D0-R1-9** | New slots from D0 §3.3 are out of R1/I1/I2 scope: `conversation.session.panel.activity.item.{status,details,content,actions}`, `devtools.bottom.tab`, `plugins.item.control`, `tool.view.cordis`, `connectors.actions`, `connectors.custom`; new packages also plug into existing slots (`plugins.tab`, `conversation.hero.options`, `conversation.input.overlay`, `conversation.chat.assistant-actions`, `sidebar.footer.action`, `shell.overlay`, `tool.call.toolview`, `plugins.bundle.config`, `sidebar.right.tab.document.office.native*`) — not new names |
| **D0-R1-10** | No stale evidence: do not cite `decisions.json` (`:272,321,441,449,457` — false `equivalent-in-shell`), `reference-ui-packages.txt` (67 packages of 0.2.3-alpha.4), `docs/PARITY.md:12` as proof of equivalence; update them — INT (t10) / I1 in scope |

D0-I1-1…8 and D0-I2-1…5 also apply to I1/I2 (they are listed in §3.19 and §4.6 above;
full text — D0 §6–§7).

## 7. Cross-platform and verifiable commands

### 7.1. Requirements (P0)

- **Addresses/paths:** use the equivalent of `parseFileAddress`/`fileAddressFor` from
  `A/dsh-util-workspace-path`: `\` → `/`, `encodeURIComponent` per segment, drive `:`
  kept, per-segment decoding; Windows drive (`C:/x`) and UNC (`//server/share/x`)
  supported; `documentFileName`/suffix matching is case-insensitive
  (`A/dsh-client-ui-sidebar-documentpreview/src/client/document/suffix.ts:9-35`).
- **Containment:** for Windows drive/UNC roots — case-insensitive and
  separator-agnostic; POSIX — case-sensitive (`A/dsh-client-ui-sidebar-files/README.md:54`);
  canonicalize/resolve symlinks as in `fs_api.rs`/`dsh-api-workspace-files` (refuse a
  final symlink on read, `list` follows a directory symlink).
- **Server:** `PathBuf::join`/`std::path`, no string concatenation; `sessionId` →
  `session.header.cwd` per session; do not rely on `state.config.workspace` for all
  sessions; `maxFileBytes`/`maxLines` behave identically across platforms; paths with
  spaces/Unicode/`#`/`?`/`%`; no shell for listing; search (P2) — a cross-platform
  process/ripgrep.
- **Keyboard:** logical `event.key` (`ArrowUp`, `ArrowDown`, `Enter`, `Tab`,
  `Escape`), the `primary` modifier through the shared shortcuts service (`Cmd` on
  macOS, `Ctrl` on Windows/Linux — `A/dsh-client-ui-sidebar-documentpreview/README.md:74`);
  do not hardcode `metaKey`; IME composition — pass.
- **Localization:** en/ru (at least) strings for the menu, renderers, errors; do not
  put Russian strings into English dictionaries and vice versa.
- **Build:** no `#[cfg(unix)]`-only solutions breaking Windows; platform branches —
  `#[cfg]` and tests.

### 7.2. Verification commands

Locally (macOS, from the repo root):

```sh
cargo test -p dshr-server
cargo test -p dshr-kernels -p dshr-agent
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
python3 scripts/check-doc-pairs.py
```

Cross-platform matrix: `.github/workflows/ci.yml:18-24` — `ubuntu-latest`,
`macos-15-intel`, `windows-2025` (same commands for changed tests;
`cargo test --workspace --doc` — `ci.yml:277`). Windows GUI smoke — job
`windows-gui` (`.github/workflows/ci.yml:294+`); Linux/Windows e2e — via the existing
VM/CI (`.vm/`, `scripts/web-e2e.py`) with the app/server from `target/debug/dshr`.
For manual desktop acceptance — see R2
(`docs/plans/2026-12-20-desktop-tool-clickthrough.md`, after t1).

New automated checks to be added by I1/I2/I3 (proposals):

- `crates/server` unit/integration: `fileAddressFor/parseFileAddress`-compatible
  parsing; session-scope addresses with Unicode/`#`/`?`/space; `stat/read/readBytes/
  list` (limits, errors, paging, session cwd); no read for unviewable;
- web-e2e: scenarios A-01…A-18 (open from link/tree, all fixture formats, viewer
  menu, wrap, reload, unsupported, errors), B-01…B-11 (`/` menu, sections, filter,
  keyboard, pick, popup /model /permission, /file, /feedback);
- agent/kernels: §5.4.

### 7.3. Definition of done

- All P0 items of matrices A (A-01…A-18 as applicable) and B (B-01…B-11) are done
  with e2e/unit evidence; P1/P2 are explicitly marked in the implementation report.
- `cargo test -p dshr-server`, `cargo test -p dshr-kernels -p dshr-agent`,
  `cargo check --manifest-path crates/desktop/Cargo.toml --locked`,
  `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`,
  `python3 scripts/check-doc-pairs.py` — green.
- No false `equivalent-in-shell` for the five R1 packages in the final
  `decisions.json`; `reference-ui-packages.txt` matches 0.3.0-rc.4 (74 packages) —
  INT/I1.
- All source references in this document point to existing files/lines (verifiable:
  `A/...` paths are read from app.asar; `H`, `W`, `D`, `crates/...` are in the repo).

## 8. Out of scope / open decisions

- **Out of R1 scope:** full floating/split dockkit, guide "More tools", plugin
  document renderers, `sidebar.right.tab.document.office.native` (native Office),
  `office-frame-forwarding`, workspace search (P2), all new 0.3.0-rc.4 packages
  except those affecting the five surfaces; legacy `/legacy` changes (other than not
  regressing); UI approval cards (only the I3 policy).
- **Decisions made by R1:** option A for Full access/unknown (§5); `newFilePreview`
  — P2 optional default off; HTML scripted — P2; workspace search — P2; native
  Office — P2; Office Word/PowerPoint — **RV1 F1 (2026-12-21):** P1 best-effort
  structured view (`.docx` paragraphs/headings, `.pptx` text, `.xlsx/.xls` sheets),
  `.doc/.ppt` — guidance; PDF conversion via LibreOffice (`office-kit`) — **P2
  deferred** (dshr has no office-kit/LibreOffice provider).
- **Open (to clarify during implementation):** the exact server endpoint shape for
  `workspaceFiles` in Dark Harness (REST `/v1/workspace-files/*` + an adapter in
  `next.js` is fine); the choice of PDF/Office/Excel libraries (official vendored
  packages or equivalents — behaviour matters, not the library); P1 deadlines.
