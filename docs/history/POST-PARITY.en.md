[Русский](POST-PARITY.md) | English

# Post-parity plan: P0/P1 after option A

**Status:** opened 08.12.2026 after visual parity was closed
([UI-PARITY-PLAN](UI-PARITY-PLAN.en.md), rounds 172–191). Option A is closed as
visual/behavioral parity of the Leptos shell; this plan closes the functional
gaps that were deliberately not included in it.

The rule is unchanged: every slice is code + tests + an entry in
[ROUNDS](ROUNDS.en.md) + a rebuilt `dist`, with green `fmt`/`clippy`/web/server/
e2e. Apple Developer ID/notarization are not planned (owner decision 2026-12-17, personal use); B2 is removed and is not a blocker. Remaining
recorded as a blocker.

## P1 — next functional layer

| No. | Task | Status | DoD |
|---|---|---|---|
| P1.1 | **Settings: Account** | ✅ round 193 | Local identity: home, workspace, profile, version, license, permission, desktop marker; the empty state/text explains why DSH has no account model. The CLI launcher stays in desktop settings. |
| P1.2 | **Settings: General** | ✅ rounds 193, 198 | Theme, `ui.language` (live), credential onboarding and `ui.enter_to_send` (Enter = newline when off, Ctrl/Cmd+Enter always sends). The desktop channel naturally falls under P0.1 (updater), because without it there is nothing to show. |
| P1.3 | **Settings: Agent presets** | ✅ round 194 | Four roles with a description/access mode and a server default (`ui.default_preset`) for new sessions; `/v1/config/ui` validates `plan`/`coding`/`question`/`orchestration`, and an open session keeps its mode. Prompt editing stays out of scope. |
| P1.4 | **Plugins: versions and updates** | ✅ round 195 | Installed shows the package + version from the manifest; "Check for updates" compares against npm latest and shows Update/Up to date/failed; Update goes through `POST /v1/plugins/update` (`plugin npm update`, the alias is preserved). A network error is a note on the card; the list is not blocked. |
| P1.5 | **Queue / plan docks** | ✅ rounds 192, 204 | A follow-up queue (Send ↔ Queue, remove, Clear) and a `Plan` panel. Since round 204 the queue is persisted in `<session>/queue.json`; since round 208 it is executed by the **server** (a self-POST with `x-dshr-queued` after each completed turn and on `/queue/drain` when opening), so the queue runs even without an open shell. The shell only displays/edits the list (`queue`/`turn_started` SSE). Since round 214 the order is changed with ↑/↓ buttons (and saved to the file); since round 215 an item can be returned to the composer with a pencil button (in-place editing is not supported); after `kill -9` the middle of the current turn is not recovered, but the queue is. |
| P1.6 | **Auto review (EXP)** | ✅ round 196 | `auto_review` is accepted on the workspace server: `LlmReviewer` decides would-be approvals (strict JSON, fail-closed), each decision is a line in `<home>/review-audit.jsonl` + an SSE `review`; a read-only server responds 403. Boundary: the reviewer is the same provider, with no separate model/policy. |
| P1.7 | **Attachments: PDF and arbitrary files** | ✅ round 197 | Images as before; PDF is extracted to text (a scan without a text layer → 422), text files are inlined with a header (cap 128 KiB), everything else → 415. Composer: chips for non-images and drag&drop. Boundaries: PDF text layer only; since round 247, a vendored `pdf-extract` with `lopdf 0.48` (`skrifa` instead of `ttf-parser`). |
| P1.8 | **Session search** | ✅ round 203 | A client-side sidebar filter by title/id/model, clearing and an empty state; the server API is unchanged. Post-plan UX, chosen after review because host services are not yet needed by the n=11 plugins. |
| P1.9 | **Session rename** | ✅ round 207 | PATCH `/v1/sessions/{id}` + a button in the sidebar (prompt), the title in the journal header and the SSE feed; the `For` key includes title, so the row re-renders. Post-plan UX. |
| P1.10 | **Session deletion** | ✅ round 209 | `DELETE /v1/sessions/{id}` (409 for a busy session), a trash button with confirmation, removal of the row from the local list/cache/SSE feed; an open chat closes. Post-plan UX. |
| P1.11 | **Transcript export** | ✅ round 210 | `GET /v1/sessions/{id}/export` (Markdown, `Content-Disposition`), an Export link in the sidebar; tool results are truncated to 4000 characters, images are a type marker (base64 is not embedded). Post-plan UX. |
| P1.12 | **Message copy** | ✅ round 211 | A button on the chat row (hover/focus) copies the node text via the Clipboard API; success/error in the status. Post-plan UX. |
| P1.13 | **Command palette** | ✅ round 212 | `Cmd/Ctrl+K`: new session, settings, plugins, theme, sidebar, export, jump to any session; filter, ↑/↓, Enter, Escape, click. Post-plan UX. |
| P1.14 | **Composer draft** | ✅ round 213 | Draft text per session in localStorage, survives switch/reload, cleared on send/delete; attachments are not persisted (bytes). Post-plan UX. |

## P0 — desktop

| No. | Task | Status | DoD |
|---|---|---|---|
| P0.1 | **Updater** | ✅ round 199; t11 (2026-12-17) | Stable/Beta channel, Check/Download/Install in Settings → Updates (desktop) and in the tray; shared `SHA256SUMS` and built-in SHA-256, optional signature/`DSHR_UPDATE_PUBLIC_KEY`; macOS replaces the `.app`, Windows runs `setup.exe /S`, Linux opens the `.deb` via `xdg-open` or replaces the portable tar; status in `<home>/desktop-update-state.json`, a read-only mirror in web General (`/v1/desktop/update`); errors are typed (`network`/`disk`/`checksum`/`signature`/`asset`/`install`/`other`), and disk is checked before download; the background check only notifies. Boundaries — [LIMITATIONS.md](../LIMITATIONS.en.md) §2.9. |
| P0.2 | **Notarization** | ❌ not required | Owner decision: the product is for personal use and ships with an ad-hoc signature. The tooling (`scripts/notarize-app.sh`) remains in case the decision changes. |

## Order

1. All P1 items are closed by rounds 192–198, P0.1 by round 199.
2. P0.2 (notarization) was dropped by the owner's decision: personal use, an
   ad-hoc signature is sufficient. There are no open items in the plan.
