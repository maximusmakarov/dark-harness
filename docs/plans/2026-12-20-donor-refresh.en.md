English | [Русский](2026-12-20-donor-refresh.md)

# D0. DeepSeek Harness donor refresh and design delta 0.2.3-alpha.4 → 0.3.0-rc.4

- **Date:** 2026-12-20 (Europe/Moscow).
- **Task:** t11 (D0), role `parity-analyst`, attempt 1.
- **Changed paths:** `reference/deepseek-harness.pin.json`,
  `reference/REFERENCE.md`, clone `reference/dsh-desktop/deepseek-harness` (git-ignored),
  this document. Product code (`crates/`, `scripts/`, `dist/`) was not changed.
- **Status:** done.

## 1. Conclusion

**We are behind — in the reference data about the donor.** Before D0 the repository was
pinned to `deepseek-harness` `0.2.3-alpha.4` /
`da0d9842537f4ce472691d53ad9467eaa5a0b0a8` (former
`reference/deepseek-harness.pin.json:4-6`, `reference/REFERENCE.md:13-14`,
`crates/server/assets/vendor/decisions.json:3-8`,
`crates/server/assets/vendor/reference-ui-packages.txt:2-3`). The installed Desktop
reference is **0.3.0-rc.4**, which is also the latest published donor release.

| Parameter | Target value |
|---|---|
| Version | **0.3.0-rc.4** (`@deepseek-ai/dsh` dist-tags `latest` = `next` = `0.3.0-rc.4`) |
| Tag | `dsh-v0.3.0-rc.4` |
| Commit | `22a53e17f6b4c38096bfa655da76c46f2f9887b3` (merge PR #10727, 2026-12-17 18:45:39 +0800) |
| Release date | 2026-12-17T11:51:53Z (GitHub release), npm publish 2026-12-17T12:17:16Z |
| Installed DSH | 0.3.0-rc.4 (`Info.plist`, `app.asar/dsh/package.json:4`) — **matches the target** |
| `dsh-client-ui-*` packages | **74** (67 in 0.2.3-alpha.4; +7 new, −0) |

**Nothing is newer than the installed 0.3.0-rc.4** (checked 2026-12-20 21:40–21:45 MSK):
GitHub releases/tags — latest is `dsh-v0.3.0-rc.4`; npm dist-tags — `latest`/`next`
`0.3.0-rc.4`; `alpha` = `0.3.0-alpha.1`. `master` HEAD
`9e7a0955611d0ce6ad198b8b750cbb90ee1d120b` (2026-12-17T11:31:37Z) is 258 commits ahead
of the tag, but its root `package.json` is still `0.3.0-rc.4` and it is not a published
release — the target remains the `dsh-v0.3.0-rc.4` tag.

**Important for the scope of R1/I1–I2.** There is no "new design" of the right file
sidebar or the "/" menu relative to 0.2.3-alpha.4: `ui-sidebar-files`,
`ui-input-trigger`, `ui-commands` **did not change** by sources or README (only dependency
versions did). `ui-sidebar-right` received additive fullscreen methods, and the most
noticeable design delta is `newFilePreview` in `ui-sidebar-documentpreview` (default
`false`, read-only CodeMirror 6 + Mod+F search) plus column-width persistence in
`ui-layout` (`localStorage['dsh.layout.widths']`). Tokens/themes/typography (`ui-theme`)
did not change. The real Dark Harness gap is not this delta: `decisions.json` marks
`ui-sidebar-right/-files/-documentpreview`, `ui-input-trigger`, `ui-commands` as
`equivalent-in-shell` and they are not vendored (lines 272, 321, 441, 449, 457); that is
the scope of R1/I1–I2.

## 2. Source verification (2026-12-20)

| # | Checked | Fact | Source |
|---|---|---|---|
| 1 | npm `@deepseek-ai/dsh` dist-tags | `latest=0.3.0-rc.4`, `next=0.3.0-rc.4`, `alpha=0.3.0-alpha.1`; 55 versions; `0.3.0-rc.4` published 2026-12-17T12:17:16Z, `modified` 2026-12-18T08:51:46Z | `https://registry.npmjs.org/@deepseek-ai/dsh` |
| 2 | npm dist-tags of UI packages | `next=0.3.0-rc.4` for every checked package; **`latest` is stale** for a number of them (`ui-sidebar-right` 0.1.5-alpha.1, `ui-sidebar-documentpreview` 0.1.5-alpha.2, `ui-input-trigger`/`ui-commands` 0.0.1-rc.3, `ui-theme`/`ui-primitives`/`ui-slots`/`ui-layout`/`ui-sidebar` 0.0.1-rc.1) → use `next` or the exact runtime pin | `https://registry.npmjs.org/-/package/@deepseek-ai%2Fdsh-client-ui-<name>/dist-tags` |
| 3 | GitHub releases | latest is `dsh-v0.3.0-rc.4` (prerelease, published 2026-12-17T11:51:53Z); body: the Bash tool accepts a call without `description` | `https://api.github.com/repos/deepseek-ai/deepseek-harness/releases?per_page=10` |
| 4 | GitHub tags (top 5) | `dsh-v0.3.0-rc.4` 22a53e17…, `rc.3` 181d6850…, `rc.2` 3c8592f5…, `rc.1` bb6cdc38…, `alpha.1` 741a7ae1… | `https://api.github.com/repos/deepseek-ai/deepseek-harness/tags?per_page=12` |
| 5 | Tag `dsh-v0.3.0-rc.4` | `object.sha = 22a53e17f6b4c38096bfa655da76c46f2f9887b3`; `git log -1` = 2026-12-17 18:45:39 +0800 | `git/ref/tags/dsh-v0.3.0-rc.4`; local clone |
| 6 | master HEAD | `9e7a0955611d0ce6ad198b8b750cbb90ee1d120b`, 2026-12-17T11:31:37Z; ahead 258 / behind 0 relative to the tag; root `package.json` = `0.3.0-rc.4` | `commits?sha=master`; `compare/22a53e1...9e7a095`; `raw.githubusercontent.com/.../master/package.json` |
| 7 | Installed bundle | `CFBundleShortVersionString` = `0.3.0-rc.4`, `CFBundleVersion` = `0.3.0-rc.4` | `/Applications/DeepSeek Harness.app/Contents/Info.plist` |
| 8 | Runtime in app.asar | `@deepseek-ai/dsh-desktop-runtime` `version: "0.3.0-rc.4"`, dependency `@deepseek-ai/dsh`: `0.3.0-rc.4` | `app.asar/dsh/package.json:4,13` |
| 9 | Installed UI packages | 74 `dsh-client-ui-*` directories; every `package.json` is version `0.3.0-rc.4`; 392 `@deepseek-ai/*` packages in `node_modules` in total | `app.asar/dsh/node_modules/@deepseek-ai/` |
| 10 | Installed == npm | `src/` and `README.md` of the 4 key packages (`ui-sidebar-right`, `ui-commands`, `ui-input-trigger`, `ui-sidebar-documentpreview`) matched npm `0.3.0-rc.4` tarballs byte for byte (except generated `*.d.ts`) | comparison of tar extracts `/tmp/newtgz/*` |
| 11 | Previous pin | `tag: dsh-v0.2.3-alpha.4`, `version: 0.2.3-alpha.4`, `commit: da0d984…`, `date: 2026-12-05T20:54:56+08:00` | former content of `reference/deepseek-harness.pin.json:4-7` |
| 12 | Vendor registry | 40 `vendored` (38 `ui-*` + `cordis` + `zod`), 29 `missing` (28 `equivalent-in-shell`, 1 `external-boundary`); the reference block is still `dsh-v0.2.3-alpha.4` | `crates/server/assets/vendor/decisions.json:3-8` |
| 13 | Vendor UI package list | 67 required packages from `da0d984` (`git ls-tree HEAD:packages/client`) | `crates/server/assets/vendor/reference-ui-packages.txt:1-3` |

`app.asar` here and below means `/Applications/DeepSeek Harness.app/Contents/Resources/app.asar`;
the absolute package path is `app.asar/dsh/node_modules/@deepseek-ai/<pkg>/…`.

### What changed in `reference/`

| Artifact | Before | After |
|---|---|---|
| `reference/deepseek-harness.pin.json` | `0.2.3-alpha.4` / `da0d984` / `2026-12-05…` | `tag=dsh-v0.3.0-rc.4`, `version=0.3.0-rc.4`, `commit=22a53e1…`, `date=2026-12-17T18:45:39+08:00`, `released_at=2026-12-17T11:51:53Z`; added `npm_dist_tags`, `master_head(_date)`, `installed`, current `sparse` (30 paths) |
| `reference/REFERENCE.md` | pin/installed DSH — 0.2.3-alpha.4 / 0.2.2-rc.2; the "what's new" section only covered 0.2.3-alpha.4 | table, upstream clone section, "What's new in 0.3.0-rc.4 for UX parity", update commands by tag |
| `reference/dsh-desktop/deepseek-harness` | detached HEAD `da0d984` (0.2.3-alpha.4) | detached HEAD `22a53e1` (`dsh-v0.3.0-rc.4`); sparse-checkout gained `packages/client/ui-{sidebar-right,sidebar-files,sidebar-documentpreview,input-trigger,commands}`; directory ~225 MB, `git status` clean |
| `crates/server/assets/vendor/decisions.json`, `reference-ui-packages.txt` | 0.2.3-alpha.4, 67 packages, 29 `missing` | **not changed** — `crates/` is outside D0 scope; this is for integration (INT/t10) and/or I1 (t3) |

Note: `reference/dsh-desktop/upstream.json` is the channel list of the community
`dsh-plugin-desktop`; it is unrelated to the official upstream pin and was not touched.

## 3. Difference matrix 0.2.3-alpha.4 → 0.3.0-rc.4

### 3.1. Package inventory

- `dsh-client-ui-*`: **67 → 74**, nothing removed, **7 new**:

| New package | Description (`package.json:3`) | Relation to R1/I1–I2 |
|---|---|---|
| `dsh-client-ui-connectors` | Plugins page tab: official connectors + custom MCP servers | out of scope; MCP management, not approval |
| `dsh-client-ui-cordis` | Cordis dynamic-plugin definition card (`cordis_define` tool row, run/stop) | out of scope; provides slot `tool.view.cordis` |
| `dsh-client-ui-device-info` | On-demand browser device information from User-Agent/browser APIs | out of scope (tool context) |
| `dsh-client-ui-exec-host` | New Session option: execution host and directory for tool calls | out of scope; affects session creation |
| `dsh-client-ui-office-frame-forwarding` | Experimental Desktop Office native read-only preview | optional for I1 (native Office preview), **not required** for baseline parity |
| `dsh-client-ui-read-aloud` | Read assistant replies aloud from the message action row | out of scope |
| `dsh-client-ui-slot-inspector` | Experimental Slot/Factory tree inspector tab in Developer tools | out of scope; provides slot `devtools.bottom.tab` |

- Common metadata changes across all 67 old packages: internal dependency versions
  raised to `0.3.0-rc.4`; `cordis` `~4.2.0-alpha.3` → `~4.2.1`; `schemastery`
  `~3.20.0-alpha.3` → `~3.20.1`; the `scripts` block (`bundle`/`watch`, `tsdown`) was
  removed from published `package.json` files — no design effect.
- **Sources changed in 24 of 67** packages: `agent-preset`, `agent-team`, `approval`,
  `attachment`, `chat`, `conversation`, `deliverables`, `jobs`, `layout`,
  `plugin-manager`, `primitives`, `reference`, `session-panel`, `session-status`,
  `settings`, `settings-general`, `settings-models`, `sidebar-documentpreview`,
  `sidebar-right`, `sidebar-terminal`, `subagent`, `tool`, `trajectory`,
  `user-questions`. Of those, 12 are currently vendored (`agent-preset`, `agent-team`,
  `chat`, `conversation`, `deliverables`, `jobs`, `layout`, `primitives`, `reference`,
  `session-panel`, `subagent`, `trajectory`) and 12 are in `missing` (`approval`,
  `attachment`, `plugin-manager`, `session-status`, `settings`, `settings-general`,
  `settings-models`, `sidebar-documentpreview`, `sidebar-right`, `sidebar-terminal`,
  `tool`, `user-questions`).
- **No `src/` changes** (some updated README and/or `package.json` only; 43 packages):
  including all three "/" menu surfaces — `ui-sidebar-files`, `ui-input-trigger`,
  `ui-commands` — plus `ui-theme`, `ui-slots`, `ui-brand-official`, `ui-workspace`,
  `ui-session`, `ui-sidebar`, `ui-dockkit`, `ui-shortcuts`, `ui-renderer`, `ui-react`
  and others. Control hashes (`src/` without `*.d.ts`, sha256, first 16 hex):
  `ui-sidebar-files` `3c39fe3824eb3014` (old=new), `ui-input-trigger`
  `979a4161d01cd0a7` (old=new, and `lib/client.js` matched: `afb3114bd869aaae`),
  `ui-commands` `4d5ede28c441c52d` (old=new, `lib/client.js` `9ec3e252edff9dd2`).
  READMEs of these three packages also matched byte for byte.

### 3.2. Key surfaces (what R1/I1–I2 need)

| Package | Delta 0.2.3-alpha.4 → 0.3.0-rc.4 | Evidence |
|---|---|---|
| `ui-sidebar-files` | **No changes** to sources/README | package.json:4 `0.3.0-rc.4`; `src` hash matched |
| `ui-input-trigger` | **No changes** to sources/README | same |
| `ui-commands` | **No changes** to sources/README | same |
| `ui-sidebar-right` | Additive: `isFullscreen()`, `enterFullscreen()`, `exitFullscreen()` in `ctx.sidebarRight`; `toggleFullscreen(target)` now delegates to `exitFullscreen()`/`enterFullscreen()`; new store action `setFullscreen(sessionId, fullscreen, autoFullscreen)` — one history step (narrow auto-fullscreen handled) | README.md:105; `src/client/service.ts:294-298,654-669,804-809`; `src/client/stores.ts:284,346-358` |
| `ui-sidebar-documentpreview` | 1) New config **`newFilePreview`** (`boolean`, default **`false`**, volatile) and the "Enable new file preview" switch in General settings (id `new-file-preview`, order 35). When enabled, the Code renderer gets a read-only **CodeMirror 6** body (shadow priority −1, same key `@deepseek-ai/dsh-client-ui-sidebar-documentpreview/code`), **Find in file** search (primary+F, i.e. Cmd+F/Ctrl+F) through fixed shortcut `documentPreview.source.find`, a search panel (case/word/regex, up to 100,000 matches), a new chunk **`lib/client.source-preview.js`** (~433 KiB gzip), new deps `@codemirror/*` and peer `dsh-client-ui-shortcuts`. 2) `DocumentPreviewProps.scrollportRef` is now `(scrollport, navigation?: DocumentScrollNavigation)`; new export `DocumentScrollNavigation` (`revealLine`, `restoreScroll`) for virtualized renderers. 3) `TextPreview` moved from ref to state + owned navigation | README.md:72,74,133,159; `src/index.ts:11,23`; `src/client/index.ts:42,58,147`; `src/client/document/contract.ts:43-58`; `src/client/source/index.ts:17,29,33-40,71-98`; `src/client/source/SettingsRow.tsx`; `lib/client.source-preview.js` |
| `ui-layout` | Sidebar/rightbar widths are now **persisted** across reloads: `createSnapshotStore(..., {persist:{name:'dsh.layout.widths'}})`, `saveLayoutWidths()`; on restore values are validated/clamped (sidebar 264–420 → default 280; rightbar min 300, 70% ceiling at render time; first-time default 45% is not saved); a drag-handle press without movement no longer overwrites the width. Sidebar/rightbar sizes and fullscreen mechanics are as before | README.md:65; `src/client/stores.ts:14,91-100,106-140,191-207`; `src/client/index.ts:184-188`; `src/client/AppFrame.tsx` (drag: moved-origin) |
| `ui-primitives` | New component **`DropZone`** (+ `DropZoneProps`, `DropZoneRect`) for drop zones during internal drag; **3 new outline icons** (regular/medium): `IconTerminalOutline*`, `IconAgentsOutline*`, `IconQuoteOutline*`; `HoverCard` gained `side?: 'end'\|'start'`, `gap?`, `surface?: 'dark'\|'theme'`; CSS edits to `Menu` (`--dsh-menu-above-inset`) and markdown tables (`md-table-wide` hook, `:where`) | `src/client/index.ts:85-86`; `src/client/icons/index.tsx:696-710`; `src/client/icons/artwork.ts:146-148`; `src/client/HoverCard.tsx:70-90`; `src/client/HoverCard.module.css`; `DropZone.tsx` |
| `ui-conversation` | `draftEditor.focus()` restores the stored Lexical selection (otherwise the caret jumped to the start); `QueueDock.appendToDraft` (an edited queue row returns to the draft when the composer refuses — busy/released); `submission-analytics` `chat` case; `QueueDock` edit-in-flight fixes | `src/client/input/facade.ts:691-692`; `src/client/input/editor/runtime.ts:172+`; `src/client/queue/QueueDock.tsx:40,112,149` |
| `ui-chat` | 10 files: `AssistantMarkdown`, `ChatView`, `MessageItem`, `TurnNavigator`, `TurnTriggerNodeView`, `text-interaction`, `tool` node | `src/client/chat/*` (file hashes changed) |
| `ui-approval` | `ApprovalCard.tsx`, `ApprovalPanel.module.css`, `contract/slots.ts`, locales | 4 files |
| `ui-session-panel` | New "activity" feed: `ActivitySection`, `ActivityStatusIcon`, `island.ts`; 4 new slots (see 3.3); the `section-head-cursor` CSS hook was removed | `src/client/slots.ts:30,41,50,64`; `ActivitySection.tsx` |
| `ui-settings-general` / `ui-settings-models` | 1 file `SettingsRoot.tsx` (host for rows such as new-file-preview); `ModelsGuideLink` | — |
| `ui-theme` | **`src/` did not change** → tokens, themes (light/dark), fonts (Montserrat), sizes/typography are the same; the README only lost a link to an `.agents` note | `src/` identical; README diff — 1 removed link line |
| `ui-workspace`, `ui-session`, `ui-slots` | Sources did not change | hashes matched |
| other `ui-*` | Small edits, see §3.4 | — |

Details useful for R1/I1 (text of the installed package README):

- `ui-sidebar-right`: `isFullscreen()` returns `true` only for expanded+fullscreen
  (including auto-fullscreen on a narrow viewport); `enterFullscreen()` expands the
  column (if collapsed) and enables fullscreen; `exitFullscreen()` leaves fullscreen
  without touching collapsed/docked. `toggleFullscreen(target)` checks
  `isTargetCurrent`/`host!=='float'`/`isExpanded()` and then calls `exitFullscreen()`
  or `enterFullscreen()` (README.md:105; service.ts:804-809).
- `ui-sidebar-documentpreview`: `newFilePreview` **does not change** the Code renderer's
  name, file types or place in the viewer menu; switching it off returns the default
  body. It is **opt-in**; baseline parity (Markdown/code/text/images/PDF/HTML/Office/
  tables) does not depend on it. Find in file works only with the option on; reload
  resets the search; regex can stall the page; if the chunk/editor fails, the Code body
  falls back to the default one until the page reloads.

### 3.3. Slots: delta

Comparing all string literal slot/key names in `src/` of the old 67 and new 74 packages:
**9 new slots, 0 removed/renamed.**

| New slot | Registrant | Declaration |
|---|---|---|
| `conversation.session.panel.activity.item.status` | `ui-session-panel` | `src/client/slots.ts:30` |
| `conversation.session.panel.activity.item.details` | `ui-session-panel` | `src/client/slots.ts:41` |
| `conversation.session.panel.activity.item.content` | `ui-session-panel` | `src/client/slots.ts:50` |
| `conversation.session.panel.activity.item.actions` | `ui-session-panel` | `src/client/slots.ts:64` |
| `devtools.bottom.tab` | `ui-slot-inspector` | `src/client/index.ts:24-25` |
| `plugins.item.control` | `ui-plugin-manager` | `src/client/slot-contract.ts:168` |
| `tool.view.cordis` | `ui-cordis` | `src/client/slots.ts:31` |
| `connectors.actions` | `ui-connectors` | `src/client/mount.ts:53,64-65` |
| `connectors.custom` | `ui-connectors` | `src/client/mount.ts:53,61-62` |

The slots R1/I1/I2 rely on **did not change**: `sidebar.right.*`, `sidebar.files.*`,
`sidebar.right.tab.document*`, `sidebar.files.navigator*`, `conversation.*`
(input-trigger/conversation plug in through existing slots); `input-trigger`/`commands`
added no slots of their own. The slot set of the five R1 packages in 0.3.0-rc.4 ==
0.2.3-alpha.4.

### 3.4. Tokens / themes / icons / typography / markup

- **Tokens and themes:** `dsh-client-ui-theme` did not change (neither `src/` nor styles);
  the `--dsw-*` semantic aliases and `@property` hooks are the same. No design-system
  token changes.
- **Typography/fonts:** unchanged (`ui-theme`, `ui-brand-official` src did not change).
  `--dsw-font-*`/Montserrat are the same.
- **CSS custom properties:** 15 added, 3 removed — all component-local:
  + `--dsh-font-mono` (`ui-cordis`), `--dsh-hover-card-gap`,
  `--dsh-hover-card-low-start`, `--dsh-menu-above-inset` (`ui-primitives`),
  `--dsh-composer-notice-edge` (`ui-agent-preset`), `--office-content-scale`
  (`ui-office-frame-forwarding`), `--section-fold-opacity`,
  `--section-grip-cursor`, `--section-grip-pointer-events` (`ui-session-panel`),
  `--slot-inspector-*`, `--tree-depth` (`ui-slot-inspector`);
  − `--dsh-table-spare`, `--dsl-virtual-list-width` (`ui-chat`),
  `--section-head-cursor` (`ui-session-panel`). `crates/server/assets/next/next.js`
  does not use the removed variables; they only exist in the old vendored
  `ui-chat/client.js` and `ui-session-panel/client.js`. Re-check custom CSS when those
  vendored packages are upgraded to 0.3.0-rc.4.
- **Icons:** +6 exports (`IconTerminalOutlineRegular/Medium`,
  `IconAgentsOutlineRegular/Medium`, `IconQuoteOutlineRegular/Medium`) from three
  artwork keys `terminal-outline`, `agents-outline`, `quote-outline`.
- **Markup/structure:** `DropZone` (portal, `data-drop-zone`), `HoverCard` and `Menu`
  edits, markdown tables: wide tables (≥4 columns) keep natural width via
  `.md-table-wide`, but width policy is delegated to the host; `CodeMirror` preview
  (`SourceBody`) + `SettingsRow`; right sidebar — no markup changes except the
  fullscreen API; layout — width persistence.
- **Other changed packages (summary):**
  `agent-preset` — new composer seat/preset picker and notice (7 new files);
  `agent-team`/`subagent`/`jobs` — activity views (`SubagentRowActions`,
  `JobActivityViews`, built-in sections removed in favour of activity slots);
  `plugin-manager` — `plugins.item.control` (`PluginsSettingsLink` removed);
  `reference` — `SessionDrop`/`session-drop` (session drag);
  `sidebar-terminal` — `TerminalHandBack.tsx`;
  `user-questions` — `QuestionComposer`/`question-reply`;
  `tool`, `trajectory`, `approval`, `attachment`, `chat`, `deliverables`,
  `session-status`, `settings`, `settings-models` — point edits without new contracts
  for R1/I1–I2.

## 4. Incompatible contracts and risks

| # | Contract/risk | Type | What to do |
|---|---|---|---|
| C1 | `@deepseek-ai/cordis` `~4.2.1` (`decisions.json:15` vendors `4.2.0-alpha.3`) | environment incompatibility when mixing versions | Do not mix 0.2.3-alpha.4 and 0.3.0-rc.4 packages: all `dsh-client-ui-*` strictly `0.3.0-rc.4`, cordis `4.2.1` (as in the installed runtime) |
| C2 | `ui-sidebar-documentpreview`: `scrollportRef: (el, navigation?) => void` instead of `RefCallback<HTMLElement>` | additive extension (old 1-argument handlers remain compatible) | Update the type when copying the 0.3.0-rc.4 contract; plain DOM renderers do not pass the second argument |
| C3 | `ui-sidebar-documentpreview`: `newFilePreview` default `false`; new deps `@codemirror/{commands,language,language-data,search,state,view}`; peer `dsh-client-ui-shortcuts`; chunk `client.source-preview.js` | additive/optional | Baseline parity without the feature; if enabling it, pull the whole set or do not enable it at all |
| C4 | `ui-layout`: new persist key `dsh.layout.widths` and drag behaviour | behaviour change (not API) | Account for it in I1 tests/acceptance: widths survive reload; click without movement is a no-op |
| C5 | `ui-primitives`: CSS hooks `--dsh-table-spare`, `--dsl-virtual-list-width`, `--section-head-cursor` removed; new exports added | additive for imports, potentially breaking CSS overrides | Check Dark Harness custom CSS; there are no new references in `next.js` |
| C6 | `ui-sidebar-right`: new service methods | additive | I1: implement/expose the fullscreen API without breaking `toggleFullscreen` |
| C7 | `master` is 258 commits ahead of the tag but has the same version | process risk | The reference is the `dsh-v0.3.0-rc.4`/`22a53e1` tag and installed 0.3.0-rc.4, not `master` |
| C8 | `decisions.json:3-8` and `reference-ui-packages.txt:1-3` are stale (0.2.3-alpha.4, 67 packages; 29 `missing`); `docs/PARITY.md:12` mentions `da0d984` | documentation debt | D0 did not change them (crates/, docs/ outside the allowed paths except docs/plans): update in INT (t10) and/or I1 within its in-scope files |

## 5. Delta requirements for R1 (t2) — what to add to the scope

The source of truth is the installed DSH 0.3.0-rc.4; `reference/dsh-desktop/deepseek-harness`
is now also at `22a53e1` (0.3.0-rc.4), with only the 5 R1 UI packages in its sparse set.
Add to `docs/plans/2026-12-20-dsh-parity-requirements.md`:

- **D0-R1-1 (provenance).** In the header and in every requirements table name the
  reference: installed DSH **0.3.0-rc.4**, tag `dsh-v0.3.0-rc.4`, commit `22a53e1…`
  (`app.asar/dsh/package.json:4`). References to `da0d984`/0.2.3-alpha.4 as the UX
  reference are not allowed (only as "before").
- **D0-R1-2 (unchanged surfaces).** Record that `ui-sidebar-files`,
  `ui-input-trigger`, `ui-commands` in 0.3.0-rc.4 are byte-identical to 0.2.3-alpha.4,
  so their requirements/lines are 0.3.0-rc.4 requirements without a "new design"; the
  right file sidebar and the "/" menu must be described as a **missing implementation
  in Dark Harness of existing donor surfaces**, not as something new in 0.3.0.
- **D0-R1-3 (sidebar-right fullscreen).** Add to the right sidebar section:
  `isFullscreen()`, `enterFullscreen()`, `exitFullscreen()` and `toggleFullscreen`
  behaviour (README.md:105; service.ts:294-298,654-669,804-809), fullscreen state on a
  narrow viewport (auto), and that fullscreen hides the width handle. I1 acceptance
  criterion: the fullscreen button/shortcut toggles the right panel's fullscreen mode
  both ways.
- **D0-R1-4 (documentpreview `newFilePreview`).** List explicitly: baseline renderers
  and their priorities did not change; "Enable new file preview" in General settings
  (`settings.general.group.display.item`, id `new-file-preview`, order 35),
  `newFilePreview: z.boolean().default(false).volatile()`; the enabled mode = read-only
  CodeMirror 6 over the default Code renderer + Find in file (primary+F;
  Enter/Shift+Enter, Esc, case/word/regex, up to 100,000 matches) + chunk
  `client.source-preview.js`. Recommendation: include in R1 as a **P2 optional** item
  with the criterion "off by default, the baseline Code renderer does not degrade";
  record limitations (search resets on reload, regex may stall, ~433 KiB gzip).
- **D0-R1-5 (documentpreview scrollport contract).** State that
  `DocumentPreviewProps.scrollportRef` accepts a second optional argument
  `DocumentScrollNavigation` (`revealLine(line)`, `restoreScroll(top)`), needed by
  virtualized/editor renderers; DOM renderers work as before
  (`src/client/document/contract.ts:43-58`).
- **D0-R1-6 (ui-layout widths).** Requirement: sidebar/rightbar widths persist in
  `localStorage['dsh.layout.widths']`, ranges 264–420 (default 280) and ≥300 / ≤70%
  (first default 45% is not saved), drag without movement does not change the width
  (README.md:65; stores.ts:14,91-100,191-207).
- **D0-R1-7 (design-system icons/components).** Account in the design matrix for the
  new `IconTerminalOutline*`, `IconAgentsOutline*`, `IconQuoteOutline*`, `DropZone`,
  `HoverCard.side/gap/surface` — mark as P3/optional if they are not part of the R1
  surfaces.
- **D0-R1-8 (composer focus/caret).** In the "/" menu and keyboard requirements state
  that after selecting a row/closing the menu, focus and the stored caret return to
  the composer (in 0.3.0-rc.4 `draftEditor.focus()` restores the Lexical selection —
  `ui-conversation/src/client/input/facade.ts:691-692`,
  `input/editor/runtime.ts:172+`). Criterion: the caret does not jump to the start.
- **D0-R1-9 (out-of-scope slots).** List the new slots of §3.3 as "outside R1/I1/I2"
  (session-panel activity, devtools.bottom.tab, plugins.item.control, tool.view.cordis,
  connectors.actions, connectors.custom) so they are not taken for missed
  requirements. New packages also plug into existing slots
  (`plugins.tab`, `conversation.hero.options`, `conversation.input.overlay`,
  `conversation.chat.assistant-actions`, `sidebar.footer.action`, `shell.overlay`,
  `tool.call.toolview`, `plugins.bundle.config`, `sidebar.right.tab.document.office.native*`)
  — these are not new slot names but new registrants.
- **D0-R1-10 (no stale evidence).** Do not cite `decisions.json` /
  `reference-ui-packages.txt` / `docs/PARITY.md:12` as proof of equivalence: they
  describe 0.2.3-alpha.4 and mark the five R1 packages `equivalent-in-shell` (lines
  272, 321, 441, 449, 457) — that is exactly the unresolved gap.

## 6. Delta requirements for I1 (t3) — what to add to the scope

- **D0-I1-1 (vendoring provenance).** Take sources/tarballs of
  `@deepseek-ai/dsh-client-ui-*@0.3.0-rc.4` (npm `next`), not 0.2.3-alpha.4 from
  `decisions.json`/`reference-ui-packages.txt`; record exact tarball URLs/hashes in
  `docs/plans/2026-12-20-ui-implementation.md`. Do not use `latest` for UI packages
  (it is stale).
- **D0-I1-2 (ui-sidebar-right 0.3.0-rc.4).** If vendoring/copying the package, only
  the version with `isFullscreen/enterFullscreen/exitFullscreen` and the new
  `setFullscreen` (`service.ts:294-298,654-669`; `stores.ts:346-358`). Test: fullscreen
  toggle (on/off, narrow auto-fullscreen) does not break tabs/closing.
- **D0-I1-3 (ui-sidebar-documentpreview 0.3.0-rc.4).** Baseline renderers
  (Markdown/code/text/PNG-JPEG-GIF-WebP-BMP-ICO-SVG/PDF/HTML/Office/xlsx-xls-csv-tsv)
  as in R1; new files `src/client/source/*`, the `newFilePreview` setting (default
  false) and chunk `client.source-preview.js`, deps `@codemirror/*` and peer
  `dsh-client-ui-shortcuts`, updated `scrollportRef` type. If R1 makes `newFilePreview`
  mandatory, implement it fully (with Mod+F, overlay panel, states); otherwise keep it
  off by default and record the deferral. Criterion: with the option off, the Code
  renderer works as before.
- **D0-I1-4 (ui-layout widths).** Implement/verify width persistence in
  `localStorage['dsh.layout.widths']`, ranges/defaults and no-op drag
  (README.md:65; stores.ts:14,191-207). Add a unit/e2e check: "reload keeps the right
  panel width", "clicking the handle without movement does not change the width".
- **D0-I1-5 (ui-primitives).** If upgrading vendored `ui-primitives` to 0.3.0-rc.4,
  sync the exports (`DropZone`, 6 icon exports, `HoverCard` props) and verify custom CSS
  does not depend on the removed `--dsh-table-spare`/`--dsl-virtual-list-width`/
  `--section-head-cursor`. Otherwise keep the old package versions (they are internally
  consistent) and do not mix.
- **D0-I1-6 (versions/dependencies).** All `dsh-client-ui-*` are one version
  `0.3.0-rc.4`; if vendoring cordis — `4.2.1` (`decisions.json:15` currently has
  `4.2.0-alpha.3`). Check: `scripts/check-vendor-inventory.py` passes after updating
  `reference-ui-packages.txt` (inside I1's `crates/server/` scope).
- **D0-I1-7 (vendor registry).** Within `crates/server/assets/vendor`, update
  `reference-ui-packages.txt` to the 74 packages of `0.3.0-rc.4` and
  `decisions.json.reference` (tag/version/commit `22a53e1`) + statuses of the five R1
  packages (remove `equivalent-in-shell`, note the implemented path) — or hand this
  explicitly to INT (t10); do not leave a false `equivalent-in-shell`.
- **D0-I1-8 (out of scope).** `ui-office-frame-forwarding` (experimental native Desktop
  Office preview) and the other 6 new packages are not part of I1; record them as
  deferred/optional.

## 7. Delta requirements for I2 (t4) — what to add to the scope

- **D0-I2-1 (source).** `ui-input-trigger` and `ui-commands` in 0.3.0-rc.4 are identical
  to 0.2.3-alpha.4 by sources/README → there is no new UX design of the "/" menu; cite
  the installed 0.3.0-rc.4 `README.md`/`src/` (READMEs of 91 and 105 lines
  respectively), not a retelling. Note in the report that the candidate set is
  data-driven, so commands/rows must be enumerated from the installed 0.3.0-rc.4 app
  (R1), not from the old pin.
- **D0-I2-2 (focus and caret).** After selecting/cancelling a menu item, focus stays in
  the composer and the caret/selection are restored (see D0-R1-8; `facade.ts:691-692`,
  `runtime.ts:172+`). Add a check: selecting a row via Enter/Tab/click keeps focus and
  does not move the caret to the start; Esc returns focus to the composer.
- **D0-I2-3 (slots/contracts).** There are no new/renamed slots for
  input-trigger/commands in 0.3.0-rc.4; do not invent slots from §3.3 (session-panel
  activity, devtools, plugins.item.control, tool.view.cordis are unrelated to the "/"
  menu).
- **D0-I2-4 (conversation compatibility).** `ui-conversation` changed in point edits
  (focus/QueueDock) — if I2 relies on its composer contract, verify against 0.3.0-rc.4
  (`QueueDock.appendToDraft` is unrelated to the menu; no need to touch it).
- **D0-I2-5 (check after I1).** Since I2 runs after I1, make sure I1's right
  sidebar/layout changes do not intercept Mod+F/composer focus: the "/" menu and
  find-in-file do not conflict on keys (Find in file is a fixed shortcut
  `documentPreview.source.find` only while `newFilePreview` is on).

## 8. Checks and evidence (reproducible)

External:
```sh
curl -sS https://registry.npmjs.org/@deepseek-ai/dsh            # dist-tags: latest/next/alpha
curl -sS 'https://registry.npmjs.org/-/package/@deepseek-ai%2Fdsh-client-ui-sidebar-right/dist-tags'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/releases?per_page=10'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/tags?per_page=12'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/git/ref/tags/dsh-v0.3.0-rc.4'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/commits?sha=master&per_page=3'
```
Locally:
```sh
git -C reference/dsh-desktop/deepseek-harness log -1 --format='%H %ci %s'   # 22a53e17… 2026-12-17 18:45:39 +0800
git -C reference/dsh-desktop/deepseek-harness sparse-checkout list
/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' '/Applications/DeepSeek Harness.app/Contents/Info.plist'
# app.asar: read the pickle header + files; 392 @deepseek-ai packages, 74 dsh-client-ui-*, all 0.3.0-rc.4
# compare the old 67-package set (npm 0.2.3-alpha.4) with the installed one: 24 packages with changed src, 7 new
# byte comparison of src/README of 4 key packages with npm 0.3.0-rc.4 tarballs — match
```
Key curl results on 2026-12-20: `@deepseek-ai/dsh` dist-tags =
`{"alpha":"0.3.0-alpha.1","latest":"0.3.0-rc.4","next":"0.3.0-rc.4"}`;
GitHub release `dsh-v0.3.0-rc.4` published `2026-12-17T11:51:53Z`, `target_commitish=master`;
tag ref sha = `22a53e17f6b4c38096bfa655da76c46f2f9887b3`.

## 9. Left for other tasks

- **INT (t10):** update `crates/server/assets/vendor/decisions.json`
  (`reference.tag/version/commit` → 0.3.0-rc.4/22a53e1; remove the false
  `equivalent-in-shell` for sidebar-right/files/documentpreview, input-trigger,
  commands after I1–I2 are implemented), `reference-ui-packages.txt` (67 → 74),
  `docs/PARITY.md:12` and related mentions of the old pin; when vendoring new
  packages — cordis `4.2.1`.
- **R1 (t2):** apply §5 when writing `2026-12-20-dsh-parity-requirements.md`.
- **I1 (t3):** apply §6; **I2 (t4):** apply §7.
- **QA (t6) / reviews (t7–t9):** verify against the 0.3.0-rc.4 reference and the new
  criteria (Fullscreen API, layout width persistence, newFilePreview default off,
  focus/caret).

## 10. INT execution (t10, 2026-12-21)

The handed-over D0-I1-6/D0-I1-7 debt was completed in t10:
`reference-ui-packages.txt` — 74 packages of 0.3.0-rc.4, `decisions.json.reference`
— 0.3.0-rc.4 / 22a53e1, 38 vendored `ui-*` refreshed to 0.3.0-rc.4, cordis —
4.2.1 (cosmokit 1.10.1), five R1 packages — `implemented-in-shell` with
implementation paths, 7 new — `accepted-gap`; `check-vendor-inventory.py` clean.
Details and final checks —
[2026-12-20-parity-integration.en.md](2026-12-20-parity-integration.en.md).
