Русский | [English](C-FULL-ACCEPTANCE.en.md)

# Приёмка C-full

Статус: **C-full принят владельцем 13.12.2026 в объёме local owner-scope
parity.** Официальный chat view
ui-chat/ui-conversation рендерится в official shell с реальными сессиями,
транскриптом и live-стримингом; `request/context` и `system/message`
проецируются; все четыре поля SessionStatus живые. Границы: нативный
OS-диалог выбора папки (вместо него серверный directory browser),
config/thread parity (ADR-042 выводит её из фазы) и пиксельный паритет
(non-blank gate есть, ручное ревью остаётся).

## Подтверждённые доказательства

- `vendor-ui-smoke.mjs`: 349 экспортов официальных примитивов под React 19.
- `plugin-smoke`: **148/148** (conformance n=11, chain owner-renderer,
  official ui-chat **рендерит chat view** в shell, реальный список сессий и
  **транскрипт**, host-факты, `inputActions.setDraft`/`submit`, Shiki/KaTeX,
  проверки безопасности).
- `approval-e2e.py`: реальный `write` вне workspace → approval → tool →
  финальный ответ; затем `ask_user` → question event →
  `POST /questions/{id}` → ответ в транскрипте.
- `shell-approval-e2e.py`: тот же tool-turn через официальный composer в
  `/conversation-probe?demo=shell`, Allow нажат в браузере, финальный ответ
  в chat snapshot.
- `audit-unwraps.py`: production=0; `repo-hygiene.py`: clean;
  `check-runtime-assets.sh`: OK.
- Загрузчик: DSH-совместимый `__ModuleLoader__`, `require.async`, `deps`,
  ленивые Shiki-грамматики; ручного шима примитивов в runtime нет.
- Runtime: официальные `@deepseek-ai/dsh-client-ui-react` (React 19),
  `ui-primitives`, `ui-theme` (CSS + runtime), `ui-slots`, `ui-renderer`,
  `ui-session`, `ui-layout`, `ui-sidebar`, `ui-context-menu`, `ui-shortcuts`,
  `ui-responsive`, `ui-workspace` (probe), `ui-conversation` (probe) — все
  вендорены с LICENSE/checksums и `THIRD_PARTY_NOTICES.md`.
- Разделение runtime: plugin-кадры получают base tier; `/next` — shell tier;
  conversation probe имеет собственный `/probe-runtime.js`.
- Официальный shell (`/conversation-probe?demo=shell`) монтирует
  `ui-layout` + `ui-context-menu` + `ui-workspace` + `ui-sidebar` +
  `ui-conversation` + `ui-chat`: `main`/`main.conversation`/
  `conversation.session`/`conversation.view` регистрируются, официальный
  composer и header рендерятся, sidebar берёт реальные сессии из
  `/v1/sessions`, `remote.$host` — из `/v1/health`, `plugin-smoke` проверяет
  это без slot-крашей. Скриншот — `docs/screenshots/ui/official-shell-1280-dark.png`.
- Безопасность: Host `X-Frame-Options: DENY`, plugin `frame-ancestors 'self'`,
  `'unsafe-eval'` только за флагом `--allow-unsafe-eval`, same-origin ассеты,
  официальная санитизация MarkdownText.

## Статус ответов владельца (Q1–Q14)

| Q | Ответ | Статус |
|---|---|---|
| Q1 | все `ui-*` | **частично**: design-system/ui-пакеты вендорены и применены; `ui-conversation`+`ui-chat` активны, официальный chat view (`main` → `conversation.view` → `chat.flow` → composer) **рендерится**; `ui-session-status` обновляет `running` из `/v1/sessions` polling'ом (все четыре поля SessionStatus: `running`/`pendingInteraction`/`completionUnread`/`completionFailed`), `remote.$host` берётся из `/v1/health`, `sidebarRight` открывает файл workspace в rightbar-viewer'е, `fileDrag` — prepare/start с File для drag-out, `connection.state` живой, `ui-sidebar`/`ui-workspace` смонтированы, sidebar показывает реальные сессии, официальный chat view рендерит реальный транскрипт, live text/tool-дельты и approval/question-карточку из SSE с резолюцией через API, переключается между сессиями, отправляет/отменяет turn'ы и вложения через composer (`POST /v1/sessions/{id}/turns`) (text/reasoning/tool-call/tool-result + user images; `request/context` и `system/message` проецируются), `workspaces.list` содержит реальный workspace (cwd сессий), группировка работает |
| Q2 | визуальный паритет | **частично**: официальные layout/sidebar/theme/conversation/composer на `/conversation-probe?demo=shell`, скриншот в `docs/screenshots/ui/`; sidebar/header — реальные сессии, chat view — реальный транскрипт, live-стриминг (text + tools) и approval/question-карточка с Allow/Deny/option-резолюцией, переключение, отправка turn'ов и вложений, скриншотного regression-gate нет |
| Q5 | React 19 | **готово** (официальный `ui-react`) |
| Q6 | host-сервисы как в DSH | **частично**: sessions/theme/locale/shortcuts/contextMenus/responsive/workspace/conversation/sessionStatus (`running` из `/v1/sessions`, polling 5 с; `completionUnread` из turns; `pendingInteraction` из `pending`), `remote.$host` — home/workspace из `/v1/health`; `connection.state` (`connected`/`disconnected`), `sidebarRight` и `fileDrag` живые |
| Q7 | config/thread parity | не планируется до пересмотра ADR-042 |
| Q8 | платформы Tauri 2 | зафиксировано; загрузчик не использует Chromium-only API |
| Q9 | безопасность | готово: XFO/frame-ancestors, opt-in unsafe-eval, same-origin, санитизация |
| Q10 | бюджеты | guardrail зафиксирован; разделение runtime реализовано |
| Q11 | приёмка | plugin-smoke 148/148 + conformance; визуальный smoke: non-blank 1280px + mobile кадры |
| Q12 | лицензии | `THIRD_PARTY_NOTICES.md`; MIT-лицензии вендорены |
| Q13 | i18n/темы | light/dark токены готовы; английская локаль |
| Q14 | порядок | A/B готовы; C local owner-scope реализован (chat view, сессии, транскрипт, live, approval/question, workspace, system/request); E вне фазы (ADR-042) |

## Оставшиеся пункты и границы

1. **Transcript edge cases — закрыто.** Durable-транскрипт проецируется
   (`turn/start`/`step/start`/`user/message`/`assistant/message`/`tool/call`/
   `tool/result`/`turn/end`; text/reasoning/tool-карточки), live-дельты идут
   из SSE `/v1/sessions/{id}/events` как `assistant/live-chunk`.
   `request/context` и `system/message` проецируются; пагинация не нужна,
   потому что история грузится целиком. Переключение, отправка turn'ов,
   вложения и стриминг работают (раунды 424/426/427/429/448).
2. **`ui-session-status` и host-сервисы.** закрыто: все поля SessionStatus,
   `connection`, `pendingInteraction`, `fileDrag`; host reading records
   (`read`) — свойство общего Host'а и к одиночному CLI неприменимо.
3. **Workspace-операции.** сессии группируются по реальному workspace;
   add/create/rename/pin/archive работают, персистятся на сервере и переживают reload; cwd сессии канонизируется.
4. **Config engine / thread model parity (E).** Не планируется, пока
   ADR-042 не пересмотрен; отдельного долга в TECH-DEBT нет.
5. **Пиксельный паритет.** Non-blank 1280/mobile gate в smoke есть;
   сравнение с эталоном остаётся ручным ревью.

## Зафиксированные границы C-full

C-full **закрыт**; отдельный трек не открывается. Решение владельца
13.12.2026:

- **Нативный OS-диалог выбора папки** — P3/optional backlog. Открывать
  только при продуктовом требовании; критерии: Tauri 2, матрица
  macOS/Windows/Linux, fallback на серверный directory browser,
  security-ревью. Если требование появится — это отдельная UX-задача,
  а не возврат C-full.
- **Config/thread parity** — не планировать, пока ADR-042 не пересмотрен.
- **Пиксельный паритет** — non-blocking; non-blank gate уже в smoke,
  остальное — ручное ревью.
- **Пагинация истории** — не нужна: история грузится целиком.

### Итоговый прогон (раунд 451)

- `plugin-smoke` — **148/148** (desktop/mobile кадры, chat/transcript/live,
  approval/question, workspace + reload, directory browser, drag-out).
- `web-e2e` — **107/107**; `approval-e2e` и `shell-approval-e2e` — OK.
- `cargo test -p dshr-server --test http` — 52 passed;
  `dshr-cordis --test bridge` — 1 passed; session packages — ok.
- `fmt`/`clippy -D warnings`, `check-runtime-assets`, `audit-unwraps`,
  `repo-hygiene` — чисто.

Закрыто в раунде 421: `ui-chat` apply и регистрация chat view (пункт 1
прежнего списка). Причина прошлых неудач — не `SlotMap`: `main`-спека
существовала (`s.spec('main')` = `keyed/root`), а `conversation.apply`
падал раньше `slots.inject('main')` на форме синтетической сессии
(`uiSession.provide` синхронно резолвит текущий binding → `InputHub.shellFor`
→ `session.projections.faceOf`). DSH-shaped сессия (snapshot, projections,
eventSource-window, binding, retainInfo-facets, `sessions.scope`) +
`uiSession.sessionStatus` + реальный `uiWorkspace` из `ui-workspace` +
`useContextMenu` + locale/tokens довели apply до конца; sidebar/workspace
смонтированы в том же shell.

## Как проверять

```bash
cargo test -p dshr-cordis --test bridge
python3 scripts/plugin-smoke.py --binary target/debug/dshr
bash scripts/check-runtime-assets.sh
python3 scripts/audit-unwraps.py --check
python3 scripts/repo-hygiene.py --check
python3 scripts/approval-e2e.py
python3 scripts/shell-approval-e2e.py
```

## Финальная верификация (раунд 58)

```
plugin-smoke                    114/114
cargo test -p dshr-cordis --test bridge   ok
vendor-ui-smoke.mjs             349 exports, exit 0
test-web-fetch-distill-gate.py  OK
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

Исходное ядро C-full проверено. Локальный owner-scope parity реализован:
официальный chat view рендерится, список сессий, host-факты,
durable-транскрипт, live-стриминг, approval/question, workspace-операции и
system/request-события реальные; `ui-session-status` даёт все четыре поля.
Config/thread parity (Q7) — вне фазы по ADR-042.

По Q14 ревьювера: резать parity нельзя за счёт загрузчика или SlotMap —
они остаются проверенным фундаментом выше.


## Итог сессии (финальный раунд 64)

Проверено: **148/148** (на момент раунда 64 было 116/116), bridge test,
vendor-ui-smoke 349, web-fetch gate, assets,
audit production=0, hygiene clean.

Официальный chat: **активен и рендерится** — диагноз раунда 64 («движок
`slots.inject('main')` не материализует main») оказался следствием падения
`conversation.apply` на форме синтетической сессии; после DSH-shaped сессии
`main`/view регистрируются и composer/header рендерятся (раунд 421).

Оставшиеся границы: нативный OS-диалог выбора папки (есть серверный
directory browser), config/thread parity (Q7, ADR-042) и пиксельный
паритет (non-blank gate есть). Loader и SlotMap не деградировали.

## Раунд 421 — официальный chat view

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

Закрыто в раунде 423: durable-транскрипт `/v1/sessions/{id}` проецируется в
DSH-shaped event log, официальный chat view показывает реальные
user/assistant/tool-узлы.

Скриншот: [official-shell-1280-dark.png](screenshots/ui/official-shell-1280-dark.png).
Shell по-прежнему использует probe-runtime (shell tier не несёт
conversation/chat-бандлы); это осознанная граница, а не регрессия.
