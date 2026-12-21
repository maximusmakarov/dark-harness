[Русский](2026-12-21-filelink-repro.md) | English

# R0. filelink repro — single click on a file link in the React shell on main 514b7eb

- **Date:** 2026-12-21 (Europe/Moscow); runs 12:09–12:20 MSK.
- **Task:** t1 (R0), role `repro-analyst` (`link-analyst`), attempt 1
  `bfc06d14-51db-4ca6-95b4-e6fc16b6a5db`.
- **Input:** user complaint at 10:10 MSK: `при клике ссылок файлов — файлы не открываются, сделай правки чтобы по одиночному клику открывались файлы в правой панели`.
- **Result:** on current `main` = `514b7eb` a single click on a file link **works**:
  9/9 scenarios on `target/debug/dshr` and the same on `dist/dshr`. The complaint
  **reproduces 1:1** only on the installed
  `/Applications/Dark Harness.app/Contents/MacOS/dshr` — that is the old binary
  **before** 514b7eb. Root cause of the complaint: the old `openFileResource` puts
  the FileViewer into a zero-width `rightbar` column and never calls
  `layout.openRightbar`. Current main already fixes this; what is needed is a
  rebuild/install of dist/desktop and a regression e2e that clicks a link in the
  chat.

## 1. Summary

| Binary | mtime (MSK) | sha256 | 9 click scenarios |
|---|---|---|---:|
| `target/debug/dshr` (main) | 2026-12-21 09:59:05 | `df8e722f6c15215c5b862ec1c194adcf426c8cb762e2430037275f81cd24ed35` | **9/9 PASS** |
| `dist/dshr` (rebuilt dist) | 2026-12-21 01:30:45 | `3fa26733feeb61beca0b518908f54db512e55bf87107d06c85d6f5c8205ef8db` | **9/9 PASS** |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` (installed) | 2026-12-20 21:07:09 | `e2256f533fb9bc855520f267540da69e64eb58bbcc77de88b1a0682fea328e9f` | **0/8 PASS** — the right panel does not appear |

"9/9" are the scenarios `relative`, `absolute`, `space-encoded`, `hash-question`,
`cyrillic`, `line-colon`, `line-hash`, `after-collapse-relative`,
`after-hard-reload-relative`. The old binary has no `after-collapse-*` (it has
neither `[data-sidebar-right]` nor `[data-collapse-sidebar]`), so it has 8
scenarios and all are FAIL.

On main, additionally verified: a repeated click on the same link (no new tab,
`openResource` returns the existing tab id), closing the panel with
`[data-collapse-sidebar]` and clicking again (the panel reopens, 6 tabs are kept,
`notes.md` is active), and `Page.reload` with `ignoreCache` (tabs restored from
`localStorage`, the click opens `notes.md`). In all 9 main scenarios
`errors = []`, `consoleErrors = []`.

Evidence: [filelink-probe.json](../reports/2026-12-21-filelink-repro/filelink-probe.json)
(main), [filelink-probe-dist.json](../reports/2026-12-21-filelink-repro/filelink-probe-dist.json),
[filelink-probe-installed-old.json](../reports/2026-12-21-filelink-repro/filelink-probe-installed-old.json),
screenshots are in `screens/` (for example
[click-relative.png](../reports/2026-12-21-filelink-repro/screens/click-relative.png):
after one click on `notes` the right panel is open, the `notes.md` tab is active,
renderer `Markdown`, the "Notes" heading is visible).

## 2. What the user ran

`~/.dshr/desktop.log` (read-only diagnostics), start at 10:07:31 MSK:

```text
1797836851 start profile=default port=58048 bin=/Applications/Dark Harness.app/Contents/MacOS/dshr folder=-
```

`1797836851` = 2026-12-21T07:07:31Z; the complaint in the session journal is at
10:10:23 MSK. So the user ran the **installed** `/Applications/Dark Harness.app`
(mtime 2026-12-20 21:07), not the fresh `dist/`. The installed binary lacks the
current `file-sidebar.js` marker (`grep -c -F "Dark Harness right-side file sidebar
(parity with DSH 0.3.0-rc.4)"` → 0), while `target/debug/dshr`, `dist/dshr` and
`dist/dshr.app/Contents/MacOS/dshr` → 1. `dist/dshr` was rebuilt at 01:30, but it
was never installed into `/Applications`.

## 3. Reproducible run

Commands (from the repo root, exit code 0 for all three):

```bash
export DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1
python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
  --binary target/debug/dshr --out docs/reports/2026-12-21-filelink-repro/filelink-probe.json
python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
  --binary dist/dshr --out docs/reports/2026-12-21-filelink-repro/filelink-probe-dist.json
python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
  --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" \
  --out docs/reports/2026-12-21-filelink-repro/filelink-probe-installed-old.json
```

The script [filelink_probe.py](../reports/2026-12-21-filelink-repro/filelink_probe.py)
(evidence only, no product code) does:

1. Creates fresh `home` and `workspace` with fixtures: `notes.md`, `sub/deep.md`,
   `sub/dir with space.md`, `sub/hash#q?.md`, `sub/файл.md`, `sub/lines.txt`
   (40 lines). The cassette has 8 deterministic assistant replies with markdown
   links (`MARKER-REL`, `MARKER-ABS`, `MARKER-SPACE`, `MARKER-HASH`, `MARKER-CYR`,
   `MARKER-LINE`, `MARKER-CLOSE`, `MARKER-REL2`).
2. Starts the real `dshr serve --home … --port … --token web-e2e-token
   --cassette … --profile default --model deepseek-flash` through the helper in
   `scripts/web-e2e.py`.
3. Headless Chrome 1440×900: `Page.navigate` to `/?token=…`, waits for
   `#next-official-shell[data-next-shell=ready]`, dismisses onboarding
   (`#dshr-onboarding-later`), calls `uiWorkspace.openSession(sid)`.
4. Installs instrumentation (page-only): a wrapper around
   `window.__nextShellContext.get('sidebarRight').openResource` (records address,
   options, result/exception), capture listeners for `click`, `error`,
   `unhandledrejection`, `console.error`, plus a `fetch` recorder for
   `/v1/workspace/file` and `/v1/fs/`.
5. Types into `[data-composer-input]` (focus + `Input.insertText` + `Enter`) and
   waits for the `MARKER-…` text.
6. Finds the **last** `button` whose class contains `fileLink` and whose
   `innerText` equals the link label; `scrollIntoView({block:'center'})`; takes the
   `getBoundingClientRect()` centre and sends a **single** CDP mouse click
   (`Input.dispatchMouseEvent` `mousePressed` + `mouseReleased`, `button:"left"`,
   `clickCount:1`). Snaps the DOM 0.9 s later.
7. For a repeated click it sends the same single click at the same point again;
   for collapse it clicks `[data-collapse-sidebar]`; for reload it does
   `Page.reload({"ignoreCache":true})`, waits for `ready` and re-instruments.

## 4. Link type matrix

Markdown in an assistant reply (`MARKER-… [label](target)`), workspace = the
session cwd.

| id | link | what it checks | main (`target/debug`, `dist`) | installed old |
|---|---|---|---|---|
| relative | `[notes](notes.md)` | relative path | PASS: tab `notes.md`, `renderer=markdown` | FAIL: no panel |
| absolute | `[absdeep](/var/…/workspace/sub/deep.md)` | absolute path | PASS: `deep.md`, `markdown` | FAIL |
| space-encoded | `[spenc](sub/dir%20with%20space.md)` | space (`%20`) | PASS: `dir with space.md` | FAIL |
| hash-question | `[hq](sub/hash%23q%3F.md)` | `#` and `?` via `%23`/`%3F` | PASS: `hash#q?.md` | FAIL |
| cyrillic | `[файл](sub/файл.md)` | Cyrillic | PASS: `файл.md` | FAIL |
| line-colon | `[colon3](sub/lines.txt:3)` | `:line` | PASS: `renderer=text`, `params.line=3`, `[data-line="3"]` animating | FAIL |
| line-hash | `[hash5](sub/lines.txt#L5)` | `#Lline` | PASS: same tab `file-6`, `params.line=5`, `[data-line="5"]` | FAIL |
| repeat | a second single click on the same link | no duplicate tab | PASS: `openResource` returned the same `file-N` (e.g. `file-2`), tab count unchanged | FAIL |
| after-collapse-relative | close the panel, then click `[closenotes](notes.md)` | closed panel | PASS: `[data-sidebar-right]` is back, 6 tabs kept, `notes.md` active | n/a (no new UI) |
| after-hard-reload-relative | `Page.reload`, then `[notes2](notes.md)` | hard reload | PASS: 6 tabs restored, the click activated `notes.md`, `expanded=true` | FAIL |

Notes on the matrix:

- Raw (not percent-encoded) `#` and `?` are not file links for the upstream
  `parseFileLink` either: `destination.includes('?')` → `undefined`, and `#L5` is
  a line fragment (`#` without `L` is just an anchor). That is why the
  percent-encoded forms that `parseFileLink` decodes into a file name were
  tested; the behaviour matches installed DSH 0.3.0-rc.4 (its `ui-primitives`
  `parseFileLink` is byte-identical).
- In the very first scenario (`relative`) the repeated click at the old
  coordinates was not counted: after the first click the panel opened, the chat
  column got narrower and the link moved. The repeat is verified in scenarios
  where the layout is already stable (`absolute`, `space-encoded`, …):
  `openResource` is called again and returns the existing tab id.
- Address for the relative link:
  `dsh-resource://file/session/<sid>//private/var/…/workspace/notes.md`
  (the session cwd is canonicalised to `/private/var/…`; an absolute path gives a
  double `/` after `<sid>`); `openResource` → returns `file-1`.
- For the line links: `openResource(address, {params:{line:3}})` → the same tab
  (`file-6`), then `#L5` → `openResource(address, {params:{line:5}})` → `file-6`;
  DOM rows with the inline animation: after `:3` — `animatedLines:["3"]`, after
  `#L5` — `["5"]`.

## 5. DOM selectors and console

- The link in the assistant reply is a `<button type="button">` with classes
  `G5Nw3G_fileMention G5Nw3G_fileLink` (current build; CSS-module hashes change
  between builds, so the test selector is `button[class*="fileLink"]`),
  `title` = path (for non-images), `innerText` = link label.
- Right panel: `[data-sidebar-right]`; tabs
  `[data-tab-id][data-tab-kind="file"]` with `aria-selected="true"` on the active
  one; tab text = basename; controls: `[data-collapse-sidebar]` (close),
  `[data-rightbar-expand]` (expand, appears when the panel is closed),
  `[data-document-preview-root]` with
  `data-document-renderer="markdown" | "text"`, error —
  `[data-document-error]` (`data-error-code` absent, `errorCode=null`).
- Line-band row: `[data-line="3"]` / `[data-line="5"]` with the inline
  `animationName: dshr-line-band`.
- Debug state: `window.__dshrSidebarDebug.expanded === true` after the click
  (`fullscreen:false`, `viewportWidth:1440`).
- Console: on main all 9 scenarios have `errors=[]`, `consoleErrors=[]`
  (listeners for `error`, `unhandledrejection`, a `console.error` wrapper). The
  old binary also has `errors=[]` — it is a silent bug.
- Example `runtime.calls` entry (main, relative):

```json
{"address":"dsh-resource://file/session/<sid>//private/var/.../workspace/notes.md","options":null,"result":"file-1"}
```

- Example `after` (main, relative; see the screenshot):

```json
{"sidebarPresent":true,"activeText":"notes.md","renderer":"markdown","animatedLines":[]}
```

## 6. Call chain and comparison

The chain on current main:

1. `ui-chat` 0.3.0-rc.4, `MarkdownFileLink` from `ui-primitives`:
   `onClick: () => openFile(file.path, file.line === undefined ? undefined : {line: file.line})`
   (a click on the `<button>`; `parseFileLink` parses `:line` and `#Lline`).
2. `ui-chat` `ChatView.requestOpenFile` → the `openFile` injected into the
   `conversation.view` slot (installed DSH: `src/client/apply.ts:293-299`):
   `url = fileAddressFor(sessionId, sessionDirectory(ctx.sessions, sessionId), path)`;
   `options?.line === undefined ? ctx.sidebarRight.openResource(url) :
   ctx.sidebarRight.openResource(url, {params:{line: options.line}})`; `await Promise.resolve()`.
3. `sessionDirectory` (`ui-chat` 0.3.0-rc.4): the live value
   `sessions.binding(sessionId)?.session.projections.faceOf('workingDirectory').getSnapshot()`,
   otherwise `selectSessionDirectory(sessions.list.getSnapshot(), sessionId)`
   (`projectionsBySession[sid].values.workingDirectory ?? byId[sid].projectionValues…
   ?? byId[sid].cwd`). In the React shell `createSessionEnvironment` provides
   `projections.faceOf` (next.js 6978–6980) and `binding.session = controllerFor(id)`
   (7105–7117) — either path returns the cwd.
4. `fileAddressFor` (`ui-chat` and `file-sidebar.js:123-128`): the same
   `sessionFileAddress` from `@deepseek-ai/dsh-util-workspace-path`:
   `dsh-resource://file/session/<encodeSegment(sid)>/<encodePath(absolute path)>`.
5. `ctx.sidebarRight` is the real `fileSidebar.service`: `next.js:4673-4683`
   creates `fileSidebar`, `next.js:4950-4951` does
   `ctx.provide("sidebarRight", fileSidebar.service)` and
   `ctx.provide("sidebarRightTabs", fileSidebar.tabs)`; `file-sidebar.js` is loaded
   before `next.js`; `ui-chat` is plugged later (`next.js:6529`) and its `inject`
   includes `sidebarRight` (installed `apply.ts:84`). The early
   `ctx.provide("sidebarRight", {openResource(){}})` at `next.js:260` belongs to a
   separate probe context (`window.__nextConversationContext`), not to the real
   `window.__nextShellContext`: instrumentation on
   `__nextShellContext.get('sidebarRight')` records the call and returns `file-1`.
6. `file-sidebar.js` `openResource` (519–587): `parseFileAddress` (132–151)
   requires `type === "file"` and `scope === "session"`, takes `parsed.sessionId`
   (not `currentSessionId`); `loadSurface(sessionId)` (403–447) reads
   `dsh.sidebar-right.v1.<sessionId>` from `localStorage`; an existing tab updates
   `params`/`revision` and is activated; a new one is
   `{kind:"file", address, path, params}`; in both branches
   `surface.expanded = true`, `persist(surface)`, `notify()` and return the id.
7. `RightSidebar` (2323–2520) subscribes to the store via
   `useReactStoreSnapshot`; its effect (2371–2386) calls
   `layout.openRightbar(track, fullscreen)` when `expanded` (via
   `attachedLayout`/`ctx.get('layout')`), otherwise `layout.closeRightbar()`.
   Then `[data-sidebar-right]` renders, `DocumentPreview` fetches the file via
   `/v1/workspace/file?path=…` and applies the line band from `tab.params.line`.

Comparison with installed DSH 0.3.0-rc.4 (`Info.plist` =
`CFBundleShortVersionString 0.3.0-rc.4`, app.asar from 2026-12-17): extracted from
app.asar are `@deepseek-ai/dsh-client-ui-chat/src/client/apply.ts` (285–300 —
`openFile` matches our vendored code line for line), `file-path.ts`,
`@deepseek-ai/dsh-client-ui-sidebar-right/src/client/service.ts:402` ("Open a
resource: claim it, place it, reveal the column" — the reference `openResource`
also reveals the column), and
`@deepseek-ai/dsh-util-workspace-path/src/file-address.ts`
(`sessionFileAddress`/`parseFileAddress` — the same grammar).
`ui-chat/lib/client.js` (sha256 `7051910a…`) differs from the vendored `client.js`
(sha256 `b7b0e0…`) only in build-specific CSS-module hashes; after normalising
them the code is identical. `parseFileLink` and `MarkdownFileLink` in
`ui-primitives` are byte-identical to installed DSH. Reference `service.ts` says
"reveal the column", and the current file-sidebar does that via
`expanded=true` + `layout.openRightbar`; the behaviour matches in all tested
scenarios.

## 7. Root cause

In the state **before 514b7eb** (d5a4813; which is also the installed
`/Applications/Dark Harness.app`):

- the old `openFileResource` (`next.js:4571-4605` in d5a4813) only did
  `fileViewer.set({loading:true,path,…})` and `fetch('/v1/workspace/file?path=…')`;
- `ctx.provide("sidebarRight", { openResource: openFileResource, … })`
  (`next.js:4927`) and the `rightbar` slot with `FileViewer` (`next.js:6026`) are
  present, but there is **no `layout.openRightbar` call anywhere in the old
  `next.js`** (grep = 0);
- so the click works: `openResource` is called once with the correct address,
  `/v1/workspace/file` answers, `#next-file-viewer` is even rendered with the file
  text, but its column `.pI_x6G_rightbarCol` has `width: 0` (the handle is the same
  one as the closed right panel by default), and the viewer itself sits at `x=1440`
  with a 1440 viewport — beyond the right edge. The user sees "nothing opened";
  there are no console errors.

That is exactly what the old-binary run reproduces: all 8 scenarios have
`after.sidebarPresent = false`, `runtime.calls.length = 1`, `fetches` contains
`/v1/workspace/file?path=…notes.md`, `after.legacyFileViewerInfo.rect = {w:281,
h:900, x:1440, y:0}`, ancestor `rightbarCol.w = 0`.

On current main the same click sets `surface.expanded=true` and calls
`layout.openRightbar` → `[data-sidebar-right]` with non-zero width, the tab and
preview are visible (screenshot above). So there is **no source regression on
main**: when the complaint was filed the user was running the old installed
binary; the fresh `dist/` (01:30) had not been installed into `/Applications`.

Why the previous e2e/verification did not catch this: `scripts/web-e2e.py` in I1
never clicks a chat file link — it calls
`window.__nextShellContext.get('sidebarRight').openResource(...)` directly
(30 occurrences of `openResource`, 0 occurrences of `fileLink`/`openFile(`). The
earlier manual CUA A-03 verification ([the parity verification report](2026-12-20-parity-verification.en.md)
§1/§8) used the same installed
`/Applications/Dark Harness.app` bundle (its `dshr-desktop` is only a WebView),
but with `DSHR_BIN=target/debug/dshr` — the server had been rebuilt at 23:53 with
the new `file-sidebar.js`, i.e. HTML/JS came from the fresh binary. The user's
10:07 launch had no `DSHR_BIN` override → the bundle's `dshr` from 21:07 (the old
shim) was used.

## 8. Proposed fix

1. **Do not change main product code for this complaint** — 514b7eb already gives
   the single click (9/9 on `target/debug/dshr` and `dist/dshr`).
2. **Integration:** rebuild `dist/desktop` from 514b7eb and replace the installed
   `/Applications/Dark Harness.app` (currently the 2026-12-20 21:07 binary,
   sha256 `e2256f…`, without `file-sidebar.js`). After installing, rerun
   `filelink_probe.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr"`
   — expected 9/9 PASS instead of 0/8. That is the "fix" for the user symptom.
3. **Regression test (I1 in `scripts/web-e2e.py`, official React shell):** send
   a prompt into `[data-composer-input]`, get an assistant reply with markdown
   links (e.g. `[notes](preview/notes.md)` and
   `[lines](preview/…/lines.txt:3)`), find `button[class*="fileLink"]` by
   `innerText`, click with a **single CDP click** at its centre and assert:
   `[data-sidebar-right]` appeared; the active tab
   `[data-tab-id][data-tab-kind="file"][aria-selected="true"]` = basename; the
   `[data-document-preview-root]` has the right `data-document-renderer`; a
   repeated click does not add a tab and returns the same id; `:3` yields
   `params.line` and the row with `dshr-line-band`; after
   `[data-collapse-sidebar]` + click the panel is expanded again; after
   `Page.reload` the click opens the file again. The key guard against the old
   bug is an assertion about **presence/visibility of `[data-sidebar-right]`**
   after the click, not just tab state.
4. **Small test-stability detail:** select the link by `class*="fileLink"` (the
   CSS-module hash in `G5Nw3G_fileLink` changes between builds); wait for the
   answer marker (markdown links exist only in a settled answer — during streaming
   `MarkdownFileLink` is not rendered).

## 9. Surfaces absent on main (not a regression)

Separate [surface_probe.py](../reports/2026-12-21-filelink-repro/surface_probe.py)
([surface-probe.json](../reports/2026-12-21-filelink-repro/surface-probe.json)) on
main:

- **`@` file mentions:** typing `@` into the composer gave `listboxes:0`,
  `options:[]`, `[data-composer-overlay]` is empty; `ui-reference` is not in
  `modulesToLoad` (`next.js:4134-4149`; in DSH it registers the `@` source). The
  composer hint says "@ files or sessions", but there is no UI surface.
- **Links in tool results:** a cassette with a `tool-call` (`bash`, stdout contains
  `[tool-link](tool-target.md)`) and a `tool-result`; the DOM has
  `[data-chat-flow-kind="tool-call"]`, but it renders a fallback button
  "Unknown surface event: tool-call" inside a hidden zero-height node; there is no
  `tool-link` text in `document.body.innerText`, `fileLinkButtons=[]`; the
  `ui-tool` package is not loaded nor vendored. So "file links in tool results"
  are not displayed on main at all — a parity gap unrelated to 514b7eb (and not a
  "single click" subject: there is nothing to click). At the same time, an
  ordinary markdown link in the assistant text that follows the tool-call in the
  same turn clicks normally: `post_tool_link.found=true`, after the click
  `sidebarPresent=true`, `activeText="notes.md"`, `renderer="markdown"`.

Both surfaces were absent before 514b7eb as well (the loaded-module list has the
same 14 packages without `ui-reference`/`ui-tool`), so they are out of scope of
the R0 fix.

## 10. Evidence and limitations

- [filelink-probe.json](../reports/2026-12-21-filelink-repro/filelink-probe.json) — main `target/debug/dshr`, full snapshot of 9 scenarios;
- [filelink-probe-dist.json](../reports/2026-12-21-filelink-repro/filelink-probe-dist.json) — `dist/dshr`;
- [filelink-probe-installed-old.json](../reports/2026-12-21-filelink-repro/filelink-probe-installed-old.json) — the installed old binary (including `legacyFileViewerInfo` with `rect.x=1440`, `rightbarCol.w=0`);
- [filelink_probe.py](../reports/2026-12-21-filelink-repro/filelink_probe.py), [surface_probe.py](../reports/2026-12-21-filelink-repro/surface_probe.py);
- `screens/click-*.png` — 9 screenshots of main after a single click (1440×900).

Limitations: Chrome (CDP), not WKWebView; headless 1440×900; one fresh session
per run; scenarios cover only assistant markdown links (other surfaces — see §9).
The DSH comparison used sources extracted from `app.asar` and the built
`lib/client.js`; the installed DSH itself was not launched.
