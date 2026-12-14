[Русский](C-FULL-ACCEPTANCE.md) | English

# C-full acceptance

Status: **C-full accepted by the owner on 13.12.2026 within the scope of local owner-scope
parity.** The official chat view
ui-chat/ui-conversation renders in the official shell with real sessions,
transcript and live streaming; `request/context` and `system/message`
are projected; all four SessionStatus fields are live. Boundaries: the native
OS folder picker (replaced by a server-side directory browser),
config/thread parity (ADR-042 removes it from the phase) and pixel parity
(the non-blank gate exists, manual review remains).

## Confirmed evidence

- `vendor-ui-smoke.mjs`: 349 exports of official primitives under React 19.
- `plugin-smoke`: **148/148** (conformance n=11, chain owner-renderer,
  official ui-chat **renders the chat view** in the shell, real session list and
  **transcript**, host facts, `inputActions.setDraft`/`submit`, Shiki/KaTeX,
  security checks).
- `approval-e2e.py`: a real `write` outside the workspace → approval → tool →
  final answer; then `ask_user` → question event →
  `POST /questions/{id}` → answer in the transcript.
- `shell-approval-e2e.py`: the same tool turn through the official composer in
  `/conversation-probe?demo=shell`, Allow clicked in the browser, final answer
  in the chat snapshot.
- `audit-unwraps.py`: production=0; `repo-hygiene.py`: clean;
  `check-runtime-assets.sh`: OK.
- Loader: DSH-compatible `__ModuleLoader__`, `require.async`, `deps`,
  lazy Shiki grammars; there is no manual primitive shim in the runtime.
- Runtime: official `@deepseek-ai/dsh-client-ui-react` (React 19),
  `ui-primitives`, `ui-theme` (CSS + runtime), `ui-slots`, `ui-renderer`,
  `ui-session`, `ui-layout`, `ui-sidebar`, `ui-context-menu`, `ui-shortcuts`,
  `ui-responsive`, `ui-workspace` (probe), `ui-conversation` (probe) — all
  vendored with LICENSE/checksums and `THIRD_PARTY_NOTICES.md`.
- Runtime separation: plugin frames get the base tier; `/next` — the shell tier;
  the conversation probe has its own `/probe-runtime.js`.
- The official shell (`/conversation-probe?demo=shell`) mounts
  `ui-layout` + `ui-context-menu` + `ui-workspace` + `ui-sidebar` +
  `ui-conversation` + `ui-chat`: `main`/`main.conversation`/
  `conversation.session`/`conversation.view` are registered, the official
  composer and header render, the sidebar takes real sessions from
  `/v1/sessions`, `remote.$host` from `/v1/health`, `plugin-smoke` verifies
  this without slot crashes. Screenshot — `docs/screenshots/ui/official-shell-1280-dark.png`.
- Security: Host `X-Frame-Options: DENY`, plugin `frame-ancestors 'self'`,
  `'unsafe-eval'` only behind the `--allow-unsafe-eval` flag, same-origin assets,
  official MarkdownText sanitization.

## Owner answer status (Q1–Q14)

| Q | Answer | Status |
|---|---|---|
| Q1 | all `ui-*` | **partially**: design-system/ui packages vendored and applied; `ui-conversation`+`ui-chat` active, the official chat view (`main` → `conversation.view` → `chat.flow` → composer) **renders**; `ui-session-status` updates `running` from `/v1/sessions` by polling (all four SessionStatus fields: `running`/`pendingInteraction`/`completionUnread`/`completionFailed`), `remote.$host` is taken from `/v1/health`, `sidebarRight` opens a workspace file in the rightbar-viewer, `fileDrag` — prepare/start with File for drag-out, `connection.state` live, `ui-sidebar`/`ui-workspace` mounted, the sidebar shows real sessions, the official chat view renders the real transcript, live text/tool deltas and the approval/question card from SSE with resolution via the API, switches between sessions, sends/cancels turns and attachments through the composer (`POST /v1/sessions/{id}/turns`) (text/reasoning/tool-call/tool-result + user images; `request/context` and `system/message` are projected), `workspaces.list` contains the real workspace (session cwd), grouping works |
| Q2 | visual parity | **partially**: official layout/sidebar/theme/conversation/composer at `/conversation-probe?demo=shell`, screenshot in `docs/screenshots/ui/`; sidebar/header — real sessions, chat view — real transcript, live streaming (text + tools) and approval/question card with Allow/Deny/option resolution, switching, sending turns and attachments, no screenshot regression gate |
| Q5 | React 19 | **done** (official `ui-react`) |
| Q6 | host services as in DSH | **partially**: sessions/theme/locale/shortcuts/contextMenus/responsive/workspace/conversation/sessionStatus (`running` from `/v1/sessions`, polling 5 s; `completionUnread` from turns; `pendingInteraction` from `pending`), `remote.$host` — home/workspace from `/v1/health`; `connection.state` (`connected`/`disconnected`), `sidebarRight` and `fileDrag` live |
| Q7 | config/thread parity | not planned until ADR-042 is revisited |
| Q8 | Tauri 2 platforms | fixed; the loader does not use Chromium-only APIs |
| Q9 | security | done: XFO/frame-ancestors, opt-in unsafe-eval, same-origin, sanitization |
| Q10 | budgets | guardrail fixed; runtime separation implemented |
| Q11 | acceptance | plugin-smoke 148/148 + conformance; visual smoke: non-blank 1280px + mobile frames |
| Q12 | licenses | `THIRD_PARTY_NOTICES.md`; MIT licenses vendored |
| Q13 | i18n/themes | light/dark tokens ready; English locale |
| Q14 | order | A/B done; C local owner-scope implemented (chat view, sessions, transcript, live, approval/question, workspace, system/request); E outside the phase (ADR-042) |

## Remaining items and boundaries

1. **Transcript edge cases — closed.** The durable transcript is projected
   (`turn/start`/`step/start`/`user/message`/`assistant/message`/`tool/call`/
   `tool/result`/`turn/end`; text/reasoning/tool cards), live deltas come
   from SSE `/v1/sessions/{id}/events` as `assistant/live-chunk`.
   `request/context` and `system/message` are projected; pagination is not needed
   because history is loaded in full. Switching, sending turns,
   attachments and streaming work (rounds 424/426/427/429/448).
2. **`ui-session-status` and host services.** closed: all SessionStatus fields,
   `connection`, `pendingInteraction`, `fileDrag`; host reading records
   (`read`) are a property of the shared Host and do not apply to a standalone CLI.
3. **Workspace operations.** Sessions are grouped by the real workspace;
   add/create/rename/pin/archive work, persist on the server and survive reload; the session cwd is canonicalized.
4. **Config engine / thread model parity (E).** Not planned until
   ADR-042 is revisited; no separate debt in TECH-DEBT.
5. **Pixel parity.** A non-blank 1280/mobile gate exists in smoke;
   comparison with the reference remains manual review.

## Fixed C-full boundaries

C-full is **closed**; no separate track is opened. Owner's decision
13.12.2026:

- **Native OS folder picker** — P3/optional backlog. Open
  only on a product requirement; criteria: Tauri 2, macOS/Windows/Linux matrix,
  fallback to the server-side directory browser,
  security review. If the requirement appears, it is a separate UX task,
  not a return to C-full.
- **Config/thread parity** — do not plan until ADR-042 is revisited.
- **Pixel parity** — non-blocking; the non-blank gate is already in smoke,
  the rest is manual review.
- **History pagination** — not needed: history is loaded in full.

### Final run (round 451)

- `plugin-smoke` — **148/148** (desktop/mobile frames, chat/transcript/live,
  approval/question, workspace + reload, directory browser, drag-out).
- `web-e2e` — **107/107**; `approval-e2e` and `shell-approval-e2e` — OK.
- `cargo test -p dshr-server --test http` — 52 passed;
  `dshr-cordis --test bridge` — 1 passed; session packages — ok.
- `fmt`/`clippy -D warnings`, `check-runtime-assets`, `audit-unwraps`,
  `repo-hygiene` — clean.

Closed in round 421: `ui-chat` apply and chat view registration (item 1
of the previous list). The cause of past failures was not `SlotMap`: the `main` spec
existed (`s.spec('main')` = `keyed/root`), but `conversation.apply`
failed before `slots.inject('main')` on the synthetic session shape
(`uiSession.provide` synchronously resolves the current binding → `InputHub.shellFor`
→ `session.projections.faceOf`). A DSH-shaped session (snapshot, projections,
eventSource-window, binding, retainInfo-facets, `sessions.scope`) +
`uiSession.sessionStatus` + the real `uiWorkspace` from `ui-workspace` +
`useContextMenu` + locale/tokens carried apply to completion; sidebar/workspace
are mounted in the same shell.

## How to check

```bash
cargo test -p dshr-cordis --test bridge
python3 scripts/plugin-smoke.py --binary target/debug/dshr
bash scripts/check-runtime-assets.sh
python3 scripts/audit-unwraps.py --check
python3 scripts/repo-hygiene.py --check
python3 scripts/approval-e2e.py
python3 scripts/shell-approval-e2e.py
```

## Final verification (round 58)

```
plugin-smoke                    114/114
cargo test -p dshr-cordis --test bridge   ok
vendor-ui-smoke.mjs             349 exports, exit 0
test-web-fetch-distill-gate.py  OK
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

The original C-full core is verified. Local owner-scope parity is implemented:
the official chat view renders, the session list, host facts,
durable transcript, live streaming, approval/question, workspace operations and
system/request events are real; `ui-session-status` provides all four fields.
Config/thread parity (Q7) — outside the phase per ADR-042.

On the Q14 reviewer's point: parity must not be cut at the expense of the loader or SlotMap —
they remain the verified foundation above.


## Session outcome (final round 64)

Verified: **148/148** (at round 64 it was 116/116), bridge test,
vendor-ui-smoke 349, web-fetch gate, assets,
audit production=0, hygiene clean.

Official chat: **active and rendering** — the diagnosis of round 64 ("the engine
`slots.inject('main')` does not materialize main") turned out to be a consequence of
`conversation.apply` failing on the synthetic session shape; after a DSH-shaped session
`main`/view are registered and composer/header render (round 421).

Remaining boundaries: native OS folder picker (a server-side
directory browser exists), config/thread parity (Q7, ADR-042) and pixel
parity (non-blank gate exists). Loader and SlotMap have not degraded.

## Round 421 — official chat view

```
official shell (probe runtime):
  main=1, main.conversation=1, conversation.session=1,
  conversation.view=1, conversation.chat.flow=1,
  composer.bar nodes=33, root=1
  slots crashes: none; chat fiber state=2
  real sessions in sidebar: 2; header title from session displayTitle
  transcript: user/assistant/tool events projected; no live streaming
plugin-smoke                    148/148
cargo test -p dshr-cordis --test bridge   ok
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

Closed in round 423: the durable transcript `/v1/sessions/{id}` is projected into
the DSH-shaped event log, the official chat view shows real
user/assistant/tool nodes.

Screenshot: [official-shell-1280-dark.png](screenshots/ui/official-shell-1280-dark.png).
The shell still uses the probe runtime (the shell tier does not carry
conversation/chat bundles); this is a deliberate boundary, not a regression.
