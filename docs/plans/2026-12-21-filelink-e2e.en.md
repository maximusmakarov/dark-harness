[Русский](2026-12-21-filelink-e2e.md) | English

# I1. filelink e2e — one click on a chat markdown file link reveals the visible right sidebar

- **Date:** 2026-12-21 (Europe/Moscow).
- **Task:** t2 (I1), role `ui-engineer` (`link-engineer`), attempt 1
  `19a3426b-d795-422f-bcbb-d63cadfca09f`.
- **Input:** R0 ([2026-12-21-filelink-repro.en.md](2026-12-21-filelink-repro.en.md)):
  on `main` 514b7eb a single click already works; the complaint reproduces only
  on the old installed `/Applications/Dark Harness.app` (a binary before 514b7eb:
  `openFileResource` puts the viewer into a zero-width column and never calls
  `layout.openRightbar`). The amended t2 contract: do not hunt for a nonexistent
  regression; add an e2e that **in the real DOM** clicks a chat markdown file
  link and checks the **visible** `[data-sidebar-right]` plus the 9/9 R0
  scenarios; change product code only if the test exposes a defect.
- **Result:** product code was **not changed** — the new regression e2e found no
  defect (**37/37** on `target/debug/dshr`, exit 0). Only the test in
  `scripts/web-e2e.py` was added (+ the `--only-filelink` flag for an isolated
  red/green run). On the old installed binary the same test fails: **10/37**, and
  all 10 PASS are address checks for the `openResource` call; not a single
  visible-panel/line/repeat check passes. The R0 root cause is unchanged: the
  stale installed build; rebuilding/installing it is INT's job (t5).
- **Update (t6, repair r2):** V1 found F1 (the toolbar covered the
  close/fullscreen controls) and F2 (the collapse step closed the panel with a
  JS `.click()`). The step now asserts `elementFromPoint(centre)` and clicks
  with a real CDP click; the I1 block has **40** checks, the full web-e2e —
  **392/392**. See [2026-12-21-filelink-r2.en.md](2026-12-21-filelink-r2.en.md).

## 1. What was added to `scripts/web-e2e.py`

The "chat file links" module-level block (`run_filelink_click_e2e`) starts its
own throwaway `dshr serve` (own `home`, `workspace`, `config.yaml`, cassette and
port) in the official React shell `/` and drives a real headless Chrome over CDP:

1. Fixtures in `workspace/filelink/`: `notes.md`, `sub/deep.md`,
   `sub/dir with space.md`, `sub/hash#q?.md`, `sub/файл.md`, `sub/lines.txt`
   (40 lines), `sub/code.rs` (40 lines). The cassette holds 8 deterministic
   assistant replies with markdown links (`MARKER-REL`, `ABS`, `SPACE`, `HASH`,
   `CYR`, `LINE`, `CODE`, `CLOSE`, `REL2`).
2. `window.__nextShellContext.get('sidebarRight').openResource` is wrapped for
   observation only (address, options, result), plus
   `error`/`unhandledrejection`/`console.error` listeners.
3. The prompt goes into `[data-composer-input]` (focus + `Input.insertText` +
   Enter); the test waits for the reply marker and a
   `button[class*="fileLink"]` with the expected `innerText`.
4. The click is a **single** CDP mouse click at the button centre after
   `scrollIntoView({block:'center'})`: `Input.dispatchMouseEvent` `mousePressed`
   + `mouseReleased`, `button:"left"`, `clickCount:1`. No JS `.click()`.
5. The DOM snapshot after the click checks **visibility**:
   `[data-sidebar-right]` exists, its `getBoundingClientRect()` has `width>0`
   and `height>0`, computed `display/visibility` do not hide it;
   `[data-document-preview-root]` has a non-zero box **inside the viewport**
   (left < innerWidth, right > 0); the active tab
   `[data-tab-id][aria-selected="true"]` is `data-tab-kind="file"` with the
   basename text; `data-document-renderer` is the expected one; there is no
   `[data-document-error]`.
6. `openResource` is called exactly once with the address
   `dsh-resource://file/session/<sid>/<encoded absolute path>`; the expected
   address is computed in Python (`_filelink_address`, an independent copy of the
   `encodeURIComponent` grammar, not the shell debug API). The call result equals
   the active tab id.
7. A second single click on the link (after a fresh `scrollIntoView` and a fresh
   rectangle) must return the same `data-tab-id`, leave the tab count unchanged
   and call `openResource` again with the same address.
8. Collapsing uses the real `[data-collapse-sidebar]` button; then a click on
   `[closenotes](filelink/notes.md)` must reveal the panel again and keep the
   number of file tabs. `Page.reload({"ignoreCache": true})` — tabs are restored
   from `localStorage` before the click, then `[notes2]` opens `notes.md` in one
   click.
9. In every scenario `errors=[]`, `consoleErrors=[]`.

## 2. Scenario matrix (37 checks)

Markdown links in an assistant reply, workspace = session cwd.

| id | link | what it checks | fresh `target/debug` | old installed |
|---|---|---|---|---|
| relative | `[notes](filelink/notes.md)` | relative path | PASS | FAIL (no panel) |
| absolute | `[absdeep](/…/filelink/sub/deep.md)` | absolute path | PASS | FAIL |
| space-encoded | `[spenc](filelink/sub/dir%20with%20space.md)` | `%20` | PASS | FAIL |
| hash-question | `[hq](filelink/sub/hash%23q%3F.md)` | `%23`/`%3F` | PASS | FAIL |
| cyrillic | `[файл](filelink/sub/файл.md)` | Cyrillic | PASS | FAIL |
| line-colon | `[colon3](filelink/sub/lines.txt:3)` | `:line` → Plain text, line 3 | PASS | FAIL |
| line-hash | `[hash5](filelink/sub/lines.txt#L5)` | `#Lline` → Plain text, line 5 | PASS | FAIL |
| line-code | `[code7](filelink/sub/code.rs:7)` | `:line` → Code, line 7 | PASS | FAIL |
| repeat | second single click in every scenario | same tab id, no duplicate | PASS | FAIL |
| after-collapse-relative | `[data-collapse-sidebar]` → `[closenotes](…)` | panel visible again, tabs kept | PASS | FAIL |
| after-hard-reload-relative | `Page.reload` → `[notes2](filelink/notes.md)` | tabs restored, click opens | PASS | FAIL |

For line scenarios additionally: `openResource(address, {params:{line:N}})`, a
`[data-line="N"]` with the inline `dshr-line-band` animation and non-empty line
text (`[data-code-text]`).

## 3. Red/green

```bash
# green: fresh main binary
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary target/debug/dshr --only-filelink
# → filelink-e2e: 37/37 checks passed (exit 0)

# red: old installed binary (e2256f…, before 514b7eb)
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink
# → filelink-e2e: 10/37 checks passed (exit 1)
```

In the red run only the 10 address checks PASS (`openResource` is called with the
right address even in the old binary); every `sidebarPresent/sidebarVisible` is
`false`, `activeText/renderer` are `null`, so all visible-panel, line and repeat
checks are FAIL. That is exactly the R0 symptom: the click fires, but the user
does not see the file.

Logs: [filelink-only-debug.log](../reports/2026-12-21-filelink-e2e/filelink-only-debug.log),
[filelink-only-old.log](../reports/2026-12-21-filelink-e2e/filelink-only-old.log).

## 4. Verify runs

| Command | Result |
|---|---|
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server` | exit 0; **213 passed, 0 failed** (server 213) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | exit 0; `Finished dev profile` |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | exit 0; **389/389 checks passed** (352 existing + 37 new) |
| `python3 scripts/web-e2e.py --binary target/debug/dshr --only-filelink` | exit 0; **37/37** |
| `python3 scripts/web-e2e.py --binary <old installed> --only-filelink` | exit 1; **10/37** (red) |

`DSHR_NODE=$(command -v node)` for `cargo test` is needed only because
`nodejs.org` is unreachable in this environment: without it `plugins_live` waits
for a 600-second `curl` for the pinned Node pack (not a code defect; earlier
verifications did the same). `DSHR_RUNTIME_AUTO=0` in web-e2e keeps the system
`node`.

Full log: [web-e2e.log](../reports/2026-12-21-filelink-e2e/web-e2e.log).

## 5. What was not changed and why

- Product code (`crates/server/`, `crates/web/`, `next.js`/`file-sidebar.js`,
  `parseFileAddress`/`fileAddressFor`, `ui-chat.openFile`) was **not changed**:
  the new e2e found no defect on main 514b7eb — the behaviour matches installed
  DSH 0.3.0-rc.4 (comparison in R0 §6).
- The root cause of the user complaint is the old installed binary; replacing it
  (rebuilding `dist/desktop` from 514b7eb and installing into `/Applications`) is
  t5 (INT).
- The `@` file mentions and tool-result link surfaces are absent on main (R0 §9)
  and are not part of this test: there is nothing to click; the test covers chat
  markdown links, including a link in the turn after a tool call (R0
  `post_tool_link`).
- The test is cross-platform: Python/CDP, no OS-specific branches; the address is
  normalized by `_filelink_address` with POSIX/Windows grammar support.
- The `--only-filelink` flag runs only this block (fast red/green); the full
  `web-e2e.py` always includes it after I2 before closing the page.
