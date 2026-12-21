Русский | [English](C-FULL-ACCEPTANCE.en.md)

> **Актуализация 21.12.2026 (t10 INT):** вендор-инвентарь обновлён до 0.3.0-rc.4
> (74 reference-пакета; 38 вендоренных `ui-*` 0.3.0-rc.4; cordis 4.2.1; решения:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). Числовые сведения о 67 пакетах / 0.2.3-alpha.4 ниже
> относятся к состоянию до t10; актуальное — `crates/server/assets/vendor/decisions.json`
> и [отчёт t10](plans/2026-12-20-parity-integration.md).

# Приёмка C-full

Статус: **C-full принят владельцем 13.12.2026 в объёме local owner-scope
parity; полный паритет закрыт t15 (18.12.2026).** Официальный chat view
ui-chat/ui-conversation рендерится в official shell с реальными сессиями,
транскриптом и live-стримингом; `request/context` и `system/message`
проецируются; все четыре поля SessionStatus живые. Официальный React-shell —
штатный на `/` и в desktop, plugin-кадры/слоты и полная SlotCore-семантика
(chain/anchor/builtin-capture) работают в нём (t4/t16/t18); все 24 feature
`ui-*` пакета вендорены (t2). Актуальные границы: нативный OS-диалог выбора
папки (AB-2, вместо него серверный directory browser) и пиксельный паритет
(non-blank gate есть, ручное ревью остаётся); config/thread parity закрыта
t5/t6, свободная матрица — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md).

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

## Compat-hardening t8 (16.12.2026): закрытие разрывов C-full

Реестр — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md) (CF-1…CF-6, AB-3), сводка
изменений — [ADR-042](adr/042-c-full-phase.md) и
[ADR-040](adr/040-react-client-half.md).

- **Границы владельца.** Приёмка 13.12.2026 зафиксировала local owner-scope
  parity и границы C-full. Явно подтверждено, что в принятый объём входят:
  builtin-capture был зафиксирован как граница 13.12.2026 (встроенный рендер —
  не запись SlotMap, `slots.entries()` его не отдаёт; shadowing — только
  `priority < 0`); трек t3 (17.12.2026) снял эту границу — built-in записи
  SlotMap и захват реализованы (см. раздел «C-full t3» ниже),
  пиксельный паритет — non-blocking с ручным чек-листом
  ([UI-PARITY-MATRIX](UI-PARITY-MATRIX.md) §3) и non-blank gate 1280/mobile в
  smoke; официальный React-shell был на `/next` и `/conversation-probe?demo=shell`
  по карте маршрутов ADR-040, а трек t4 (17.12.2026, FP-2) сделал его штатным
  на `/` и в desktop (Leptos остался fallback на `/legacy`).
- **CF-1.** Список reference `packages/client/ui-*` (67 пакетов на `da0d984`),
  решения по 53 отсутствующим пакетам
  (`crates/server/assets/vendor/decisions.json`: 28 equivalent-in-shell,
  24 accepted-gap, 1 external boundary AB-2) и гейт
  `scripts/check-vendor-inventory.py` (LICENSE/checksums/notices/решения)
  добавлены; `plugin-smoke` проверяет живую поверхность каждого из 14
  вендоренных ui-пакетов.
- **CF-2.** Единый shell-контекст (`shell-context`, read-only
  `ctx.get('shellContext')`, `useShellContext`) — один источник состояния в
  шелле; `plugin-smoke` подтверждает, что два плагина видят одно обновление.
  Межреалмовая изоляция iframe остаётся границей (React Context object
  identity не разделяется), композиция — слоты/chain/ownerProps.
- **CF-3.** Probe-тесты: shadowing core-узла, builtin-capture (реализован t3),
  событийное обновление mounted-model; live-сессия приходит в сайдбар через
  `/v1/sessions/events` без reload.
- **CF-4.** Контракт `dsh.client.runtime`/`host_modules` версии `1.2`
  опубликован в `/v1/health.client_contract`; артефакт хоста и
  plugin-runtime имеют checksum, runtime ограничен 8 МиБ уже на discovery;
  `dsh.client.external` отвергается явной ошибкой (AB-3).
- **Проверки (t8).** `cargo test -p dshr-cordis --lib` (53 passed),
  `cargo test -p dshr-cordis --test bridge` (1 passed, harness), web-крейт
  (66 passed), `scripts/check-vendor-inventory.py` (clean),
  `cargo test -p dshr-server --test http` (52 passed),
  `cargo test -p dshr-server --test plugins_live` (27 passed), `plugin-smoke` —
  **155/155**, `web-e2e` — **107/107**, `cargo clippy -p dshr-cordis -p
  dshr-server --all-targets -- -D warnings` — чисто, `check-runtime-assets.sh`
  (включая inventory-гейт) — OK.


## C-full t2 (17.12.2026): 24 feature ui-пакета вендорены

Закрыт FP-1 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md): design-system доведён до
полного pinned-reference списка `@deepseek-ai/dsh-client-ui-*`.

- **Вендорены все 24 feature-пакета** версии `0.2.3-alpha.4` из npm-тарболлов
  reference-пина (`reference-ui-packages.txt`, `da0d984`); provenance (tarball
  sha256 + npm integrity) — в `crates/server/assets/vendor/decisions.json`
  (`schema: 2`, раздел `vendored`). Каждый пакет: `client.js` (source-map
  comment убран), `LICENSE` (MIT), `checksums.txt`, `README.dshr.md` с
  версией и источником; у `ui-brand-official` — ассет `breach-atlas-*.webp`.
  Список: `ui-account-notifications`, `ui-action-cards`, `ui-agent-preset`,
  `ui-agent-team`, `ui-brand-official`, `ui-connector-account`,
  `ui-creation-recommendations`, `ui-deliverables`,
  `ui-entry-customization`, `ui-goal`, `ui-jobs`, `ui-message-feedback`,
  `ui-model-selection`, `ui-open-in-app`, `ui-permission-presets`, `ui-plan`,
  `ui-reference`, `ui-schedule`, `ui-secret-mask`, `ui-session-panel`,
  `ui-skill`, `ui-subagent`, `ui-trajectory`, `ui-workflow-run`.
- **Инвентарь.** Вендорено 38 из 67 reference-пакетов (14 ядра + 24 feature);
  оставшиеся 29 — записанные решения владельца: 28 `equivalent-in-shell`,
  1 external boundary AB-2. `decisions.json` хранит provenance всех 40
  вендоренных пакетов (38 ui + `cordis`/`zod`).
- **Рантайм.** Все 24 feature-пакета добавлены в shell/probe runtime
  (`runtime_body` в `crates/server/src/plugin_web.rs`); они регистрируются
  лениво в vendor registry, entry материализуется при монтировании плагина.
- **Гейты.** `scripts/check-vendor-inventory.py` проверяет LICENSE, checksums,
  `README.dshr.md`/версию, записи в обоих `THIRD_PARTY_NOTICES`, reference
  membership и provenance; `scripts/check-runtime-assets.sh` проверяет
  checksums каждого каталога `crates/server/assets/vendor/*/`;
  `scripts/vendor-ui-smoke.mjs` загружает runtime (bootstrap + cordis + zod +
  loader + все 38 ui-пакетов + activate), материализует entry каждого пакета,
  для 24 feature-пакетов проверяет `apply`/`inject` и генерацию stylesheets
  через `meta()`; `plugin-smoke` в браузере проверяет наличие и
  материализацию всех 24 feature-пакетов в официальном shell.
- **Границы.** Вендоринг закрыт t2; монтирование feature-пакетов в официальном
  React shell по умолчанию закрыто t4/t16/t18 (FP-2). 29 решений владельца остаются
  (эквиваленты в шелле и AB-2).

Проверки (17.12.2026): `python3 scripts/check-vendor-inventory.py` — clean
(40 vendored, 38 of 67 reference ui packages, 29 decisions, 40 provenance);
`bash scripts/check-runtime-assets.sh` — OK; `node scripts/vendor-ui-smoke.mjs`
— 38 packages materialized (24 feature), 33 stylesheets, 48 module
registrations; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` —
155/155; `cargo test --manifest-path crates/web/Cargo.toml` — 74 passed.

## C-full t3 (17.12.2026): SlotCore-семантика и builtin-capture

Закрыт FP-3 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md): остаток SlotMap
(CF-3) закрыт, включая захват builtin-рендерера.

- **Built-in записи SlotMap в кадре.** `crates/cordis/src/client/bridge.js`
  публикует встроенные виды как записи реестра: 16 видов
  `conversation.chat.node` на `priority: 0` и
  `conversation.chat.reasoning.body` на `priority: 100`. Они не публикуются
  шеллу как плагинные слоты (шелл рендерит собственный Leptos-builtin, пока
  ячейка не затенена), но видны в `slots.entries()` и `entriesOfSlot()`.
- **`slots.entries()` — reference-форма и live-объекты.** Возвращаются
  `component`, `options` (`key`/`priority`/`id`/...), `inject`, `children`,
  `select`, `store`; мутация `entry.children` сохраняется в реестре (так
  `dsh-genui` borrow-ит `conversation.chat.reasoning.body` на свой shadow-entry).
  `entriesOfSlot()` возвращает shadowing-heads по ячейкам (`keyed` — по key,
  `list` — по id, `hoc` — по key+id, `single` — одна), `chain` — все кандидаты.
- **Shadowing и конфликты.** Регистрация в занятую builtin-ячейку на том же
  приоритете (`0`) — ошибка SlotCore, как в reference; плагин затеняет
  core-узел только `priority < 0`. Затенённый builtin остаётся доступен через
  `entries()`; `entriesOfSlot()` отдаёт победителя.
- **Захват и рендер.** Захваченный builtin-компонент — React-компонент кадра;
  он рендерит node-данные (`text`, `reasoning`, `tool-call`) из owner props
  (шелловый builtin остаётся Leptos-видом). `dsh-genui` захватывает
  built-in `assistant-step`, borrow-ит reasoning-body и рендерит захваченный
  компонент; `plugin-smoke` проверяет захват и рендер reasoning в браузере.

Проверки (17.12.2026): `cargo test -p dshr-cordis --test bridge` — 1 passed
(bridge harness: builtin entries/entriesOfSlot/live children/shadowing);
`python3 scripts/plugin-smoke.py --binary target/debug/dshr` — 158/158 (genui
builtin capture + render, core-node shadowing, mounted-model);
`cargo test --manifest-path crates/web/Cargo.toml` — 74 passed (renderer_tests
shadowing/fallback + probe mounted-model); `python3 scripts/conformance.py --dshr
./target/debug/dshr --node-pack ~/.dshr/runtimes` — 11/11: install=0,
mount=0, наборы инструментов/команд совпадают с базовой матрицей (dsh-remote
29/3, session-superagent 16, mnemon 3/1, notify 2/1, debugging 8) — регрессий нет.

## C-full t4 (17.12.2026): официальный React-shell по умолчанию

Закрыт FP-2 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md): `/` и desktop
отдают официальный React-shell, Leptos остаётся fallback/совместимым.

- **Маршруты.** `/` — официальный React-shell (`next_shell::page`,
  `/next-runtime.js` + `/next.js`): официальные `ui-layout`, `ui-sidebar`,
  `ui-workspace`, `ui-conversation`, `ui-chat` на реальных сессиях, sidebar,
  composer, approval/question, file viewer. `/legacy` — Leptos-шелл
  (`web_assets::index`) со всеми прежними потоками и plugin-мостом
  (`owner-renderer`, `ownerProps`, store-seats, hoc); `/next` — alias
  официального shell и probe-режимы; `/conversation-probe` — приёмочный probe.
  Desktop открывает `/` (тот же URL с токеном), `#settings` открывает панель
  Settings.
- **Потоки на официальном shell.** Chat/сессии/sidebar/workspace — официальные
  пакеты с реальными `/v1/sessions` и live-лентой; Settings (General/Models/
  Quality/Search, запись `ui.language` и модели через API), Plugins (installed
  + status + client halves, toggle через `/v1/plugins/toggle`), Market
  (индексы, поиск, preview/confirm install через `/v1/plugins/market/*`) —
  панели dshr поверх официального shell (`#dshr-official-toolbar`,
  `#dshr-official-panel`). `#settings` из desktop-окна открывает Settings.
- **Fallback.** Leptos-маршрут `/legacy` сохраняет plugin-кадры, слот-мост,
  owner-renderer/chain, ownerProps callbacks, store-seats, hardening-потоки и
  все прежние e2e/plugin-smoke проверки; регрессии в нём не допускаются.
- **Проверки.** `plugin-smoke`: официальный shell-раздел перенесён с
  `/conversation-probe?demo=shell` на default `/`, добавлены проверки панелей
  Settings/Plugins на `/`; legacy-потоки идут через `/legacy`. `web-e2e`:
  legacy-потоки идут через `/legacy`, добавлен раздел default `/` (официальный
  shell, сессии/sidebar/composer, Settings, Plugins, Market с локальным
  индексом и preview, `/#settings`); `cargo test -p dshr-server --test http`
  проверяет, что `/` отдаёт официальный shell, а `/legacy` — Leptos.

Результаты прогонов: `python3 scripts/plugin-smoke.py --binary
target/debug/dshr` — 163/163; `python3 scripts/web-e2e.py` — 138/138;
`cargo test --manifest-path crates/desktop/Cargo.toml` — 58 passed (55 unit + 3 integration);
`cargo test -p dshr-server --test http` — 53 passed.

## t12 (17.12.2026): локаль plugin-фреймов и язык нативных окон

Закрыты FP-8 и FP-13 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md).

- **Plugin-фреймы.** Leptos-шелл добавляет активный `ui.language` в
  `host-state`/`shell-context` (`language`, ru/en) и перерассылает его при смене
  языка в Settings (`Effect` на `lang`). `crates/cordis/src/client/bridge.js`
  строит `ctx.locale`/`ctx.get('locale')` из `host-state.language`:
  `getSnapshot()` → `{active, locale}`, реальный `subscribe()` с уведомлением
  при смене, `register`/`bind`/`t()` переключаются без перезагрузки; ключи,
  отсутствующие в активном языке, падают в английский, до первого
  `shell-context` — fallback `en`.
- **Нативные поверхности desktop.** `crates/desktop/src/i18n.rs`:
  `ui_lang()` = `DSHR_DESKTOP_LANG` (явный override) → `ui.language` из
  `<home>/config.yaml` → системная локаль. Трей пересобирается watcher-ом в
  течение ~1 с после смены `ui.language`; новые окна Settings/recovery
  открываются на новом языке (уже открытое Settings — после повторного
  открытия/перезапуска).
- **Проверки.** bridge harness — locale snapshot/subscribe/register/bind,
  переключение ru↔en, fallback en; plugin-smoke — в legacy Settings смена
  `ui.language` en→ru→en меняет `ctx.locale` в живом plugin-фрейме `regions`;
  desktop — юнит-тесты приоритета языков и чтения `config.yaml`; web-e2e —
  существующее live-переключение оболочки en→ru→en (и `ui.language=ru` дом).

Результаты: `cargo test -p dshr-cordis --test bridge` — 1 passed;
`python3 scripts/plugin-smoke.py --binary target/debug/dshr` — 166/166;
`python3 scripts/web-e2e.py --binary target/debug/dshr` — 138/138;
`cargo test --manifest-path crates/desktop/Cargo.toml` — 60 passed (57 unit + 3 integration);
`cargo test --manifest-path crates/web/Cargo.toml` — 74 passed.

## t16 (17.12.2026): plugin-кадры и слоты в официальном React shell

Остаток t4 закрыт: внешние Cordis client halves, plugin-слоты, ownerProps,
store-seats и callback-мост работают в официальном shell на `/` и в desktop;
Leptos `/legacy` остаётся fallback.

- **Plugin host.** `crates/server/assets/next/next.js` после загрузки
  официальных пакетов поднимает registry-кадры для всех
  `/v1/plugins/clients` (URL с `shell=official`) и обрабатывает bridge-сообщения
  `ready`/`slots`/`resize`/`error`/`action`/`store`/`config-form-*`; каждая
  регистрация входит в официальный SlotCore через
  `scope.slots.inject`/`register` React-обёрткой с iframe
  (`iframe.dshr-plugin-slot-frame`, sandbox `allow-scripts`). `shell-context`
  несёт сессии/тему/`language`, `theme` — тему; смена языка в Settings
  рассылается кадрам.
- **ownerProps/store/callbacks.** Нестандартные props render-сайта
  сериализуются (функции → `$callback`): малые доли идут в URL `ownerProps`,
  большие — сообщением после `ready`. Store читает/пишет/удаляет
  `dshr.store.<plugin>.<key>`, owner-callback исполняется shell-ом и возвращает
  результат, config-forms проксируются в `/v1/config-forms/{entry}`.
- **Мост.** `crates/cordis/src/client/bridge.js` перемонтирует boundary при
  приходе `owner-props` — поздний owner-share не оставляет слот в ошибке.
- **Маршруты/политика.** Добавлен `GET /slot-catalog.json`
  (`next_shell::slot_catalog`, каталог слотов); `/legacy`, `/next`,
  `/conversation-probe`, CSP/cookie и панели Settings/Plugins/Market не
  менялись.
- **Проверки.** `plugin-smoke` — 172/172: внешний `@smoke/official-probe` в
  `shell.overlay` (тема, store-seat с записью в localStorage), ownerProps в
  `sidebar.session.action`, owner-callback (`openFile`) в
  `conversation.chat.turnTail`; реальные плагины (`dsh-genui`,
  `dsh-remote`, `deepseek-balance`, `dsh-session-superagent`, `regions`)
  монтируются в official-слотах. `web-e2e` — 139/139: внешний
  `@web-e2e/official-probe` в `shell.overlay` на default `/`. `cargo test -p
  dshr-cordis --test bridge` — 1 passed.
- **Сужается/остаётся.** Остаток t16 закрыт t18 (17.12.2026): chain-элекция,
  вложенные `children`/anchor-слоты и builtin-capture работают в официальном
  plugin host (см. раздел «t18»); `panel` и dshr-слоты без официального region
  там по-прежнему не рендерятся.

## t18 (17.12.2026): полная SlotCore-семантика plugin-хоста в official shell

Остаток t16 закрыт: chain-элекция, вложенные child/anchor-слоты и
builtin-capture работают в plugin-хосте default `/` и desktop; `/legacy`
остаётся fallback.

- Chain: один owner-renderer на chain-слот с plugin-кандидатами (порядок
  `priority` → `order` → `plugin` → `id`), один candidate-кадр за раз;
  селектор исполняется в bridge кадра, `chain-unselected`/ошибка/смена
  ownerProps продвигают или перезапускают выбор; при двух `select === true`
  рендерится только первый.
- Anchors: `anchor`/`anchor-clear` от кадра, дочерние кадры в
  `.dshr-plugin-nested-slot` по rect, ownerProps (с `$callback`-маркерами),
  `resize` ребёнка → `anchor-size` родителю; вложенный chain через тот же
  owner-renderer; hoc сохраняет `props.children`.
- Builtin-capture: кадр захватывает built-in запись своей SlotMap и рендерит
  её компонент; `dsh-genui` shadow `assistant-step` и synthetic capture
  `official-probe` проверены в official shell; незатенённые ячейки рендерит
  официальный builtin.
- Проверки: plugin-smoke — 177/177; web-e2e — 142/142; conformance — 11/11, install=0/mount=0;
  `cargo test -p dshr-cordis --test bridge` — 1 passed; `cargo test -p dshr-server --test http` — 53 passed;
  `/legacy` и панели Settings/Plugins/Market без регрессий.
- Остаток: chain-слот с plugin-кандидатами при отказе всех кандидатов не
  подставляет stock fallback; `panel`/dshr-слоты без official region не
  рендерятся.

## Финальная актуализация t15 (18.12.2026)

Полный паритет подтверждён: все строки [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md)
закрыты либо зафиксированы как решения владельца/навсегда границы; итоговый
отчёт — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md),
машиночитаемый отчёт t14 — [reports/full-parity-2026-12-18.json](reports/full-parity-2026-12-18.json)
(36 гейтов, 35 зелёных, 1 внешний блокер стенда B8). Актуальные проверки:
`plugin-smoke` 177/177, `web-e2e` 142/142, conformance 11/11 (install=0/mount=0),
`cargo test --workspace` 841 passed, `web` 74, `desktop` 63+3, `dshr-cli` 96,
`dshr-sandbox` 20, Seatbelt live 19/19, Windows GUI smoke 7/7, Linux/Windows
live-проверки. Остаточные границы (не открытый код): AB-2 (нативный OS-пикер),
пиксельный паритет (ручной golden-diff), 29 официальных bundles с `owner`,
остаточные границы plugin-хоста t18 и внешний стенд B8; полный список —
[COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md) и [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) §8.
