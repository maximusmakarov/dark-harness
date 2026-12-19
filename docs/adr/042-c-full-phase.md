Русский | [English](042-c-full-phase.en.md)

# 042. C-full отдельной фазой: renderer-семантика ядра, mounted-model сессий, host-сервисы

- **Статус:** Accepted; **фаза C5 закрыта 16.11.2026** (раунды 106–114) с записанными границами
- **Дата:** 2026-11-16
- **Уточняет:** [041](041-c-full-decision.md) (там C-full был отложен), [040](040-react-client-half.md), [013](013-cordis-compat.md) §5
- **Влияет на:** PLUGINS.md, PARITY.md, TECH-DEBT.md, ROADMAP.md, ROUNDS.md

## Контекст

[ADR-041](041-c-full-decision.md) закрыл C-lite/C1/C2 и отложил C-full как
отдельную фазу: оставались renderer-семантика ядра (плагин не может заменить
встроенный рендер core-узлов), mounted-model сессий (мост отдаёт снимок с
задержкой ≤ 5 с и упрощёнными проекциями) и host-сервисы
`pluginManager`/`settings` (их нет, поэтому часть settings-UI плагинов живёт на
`configForms`-заглушке).

Владелец выбрал **отдельную фазу** (16.11.2026): три названных направления
делаются как C5.1–C5.7, а не точечными инкрементами.

Референс — `deepseek-harness@39163dd` (0.2.2-rc.3): `packages/client/ui-*`,
`packages/client/store`, `packages/client/modules`, `packages/host/webserver`,
`packages/boot/plugin-manager`, `apps/desktop`. Реальный плагин
`dsh-genui@0.3.3` подтверждает контракт: встроенный рендер — это **запись в
SlotMap**, плагин регистрирует ту же ячейку с меньшим `priority` (`-1`),
затеняет её и может «захватить» встроенный компонент через
`slots.entries("conversation.chat.node")`.

## Решение

### Границы, принятые для dshr

1. **Встроенный рендер — запись реестра с приоритетом `CORE_RENDERER_PRIORITY =
   0`.** Плагин затеняет встроенный рендер только явным `priority < 0`; при
   `priority >= 0` встроенный рендер выигрывает. Это faithful shadowing из
   reference и одновременно предохранитель: плагин, который просто
   зарегистрировал ячейку, не отнимает у пользователя встроенный вид.
2. **Builtin-capture (граница C5 снята треком t3, 17.12.2026).** В C5
   встроенный рендер был Leptos-компонентом и `slots.entries()` не содержал
   встроенных записей. Теперь кадр публикует built-in записи SlotMap
   (`conversation.chat.node` — 16 видов на priority 0,
   `conversation.chat.reasoning.body` — priority 100) с React-представлением
   builtin-вида поверх owner props; плагин может затенять ячейку (negative
   priority) и захватывать builtin через `entries()` (`component`, `inject`,
   `children`), как `dsh-genui` для reasoning. Подробности — раздел «t3» ниже.
3. **Замена возможна только для `keyed`-ячеек** (`conversation.chat.node` по
   ключу узла). `single`-ячейки шелла (composer, sidebar) остаются
   shell-owned: их нельзя заменить, можно только дополнить через
   `list`/`chain`/`hoc`.
4. **Отказ рендерера возвращает встроенный вид.** Если кадр-победитель упал
   (`__DSHR_LAST_ERROR__`/`error`-репорт) или пуст, шелл показывает builtin;
   это делает затенение безопасным.
5. **Mounted-model — событийная, без polling.** Сессии обновляются потоком
   событий сервера; снимок остаётся только как начальная гидратация.

### Срезы фазы

| Срез | Что | DoD |
|---|---|---|
| **C5.1** | Renderer registry: builtin как запись с приоритетом 0, затенение core-узлов негативным priority, отказ от hard-coded `user`/`assistant-step` | shell строит вид через `renderer_winner()`; bridge harness проверяет порядок; e2e-probe: плагин с `priority:-1` заменяет `assistant-step`, с `priority:0` — нет |
| **C5.2** | Fallback на ошибку кадра-победителя: шелл помнит `error` по токену кадра, возвращает builtin и помечает строку `data-renderer-state`; пустой рендер уважается как решение плагина (reference не подменяет null-рендер) | ✅ раунд 107: 8 unit-тестов (включая «упавший победитель → builtin» и «чужая ошибка не снимает победителя»), smoke 88/88; browser-probe с падающим chat-node рендерером — вместе с C5.3 (нужен chat+плагин в одном сценарии) |
| **C5.3** | Живой поток сессий: `GET /v1/internal/session-events` (SSE, тот же токен), событие `session` = та же запись, что в снимке; `resync` при отставании; sidecar гидрируется снимком и применяет дельты | ✅ раунд 108: 3 server-теста (401/404/200, создание сессии, usage после turn), sidecar без 5-с опроса (reconnect с backoff + снимок), smoke 88/88 |
| **C5.4a** | Mounted-model в шелле: публичный `GET /v1/sessions/events` (bearer), сайдбар живёт на `session`-событиях без перезагрузки | ✅ раунд 109: серверный фид + `connect_session_feed` (merge/replace, newest-first), `resync` → снимок; web 11 unit, server 20, smoke 88/88 |
| **C5.4b** | Проекции: реальный `sessionStats.llmMs` (латентность шага в журнале) и история turn'ов вместо `llmMs=0`; thread-модели в dshr нет — фиксируем как отсутствие | ✅ раунд 110: `latency_ms` в `AssistantMessage` (optional, backward-compatible), `llm_ms`/`turns_detail` в записи сессии, sidecar `llmMs`; session-тест backward-compat, server-тест полей, smoke 88/88 |
| **C5.5** | Host-сервис `pluginManager`: фасад над серверными plugin-эндпоинтами (`list`/`status`/`setPluginEnabled`/`installBundle`/`removeBundle`), внутренний токен как альтернатива bearer | ✅ раунд 111: сервис в sidecar + conformance-фикстура `plugin-manager-probe` (list/toggle через stub-сервер), server-тест internal-token, smoke 88/88. Upstream pnpm-менеджер (bundle-патчи, registry-планы, build-approvals) не портирован — это CLI-операции dshr |
| **C5.6a** | Settings store: серверный `/v1/config-forms/{entry}` (GET/POST, `ops` set/unset, numeric revision-fence, атомарная запись, internal-token) поверх `<home>/cordis/config-forms/*.json` | ✅ раунд 112: 2 server-теста (round-trip с 409 на stale revision, unset, bad entry, internal-token), smoke 88/88 |
| **C5.6b** | Browser-`configForms` через host-relay на этот store: frame → shell → `/v1/config-forms`, синхронный snapshot для `useSyncExternalStore` | ✅ раунд 113: bridge relay (`config-form-read/mutate` → `config-form-snapshot`), shell-обработчики, harness 121 (+2: relay + stale revision), smoke **89/89** (+1: правка реально в `<home>/cordis/config-forms/*.json`) |
| **C5.7** | Закрытие: сверка трёх направлений, матрица PARITY/TECH-DEBT, отчёт | ✅ раунд 114: направление закрыто с границами ниже; workspace 376+3 ignored, desktop 38, web 11, harness 121, smoke 89; документы обновлены |

### Инварианты

- **I1.** Встроенный рендер нельзя *удалить*: при отсутствии/отказе плагина
  ячейка всегда рендерится шеллом.
- **I2.** Приоритеты детерминированы: `(priority, order, plugin, id)`;
  дубликат `(name, key, priority)` в бридже бросает (как в SlotCore).
- **I3.** Кадр-победитель монтируется один: `SlotRegion` для keyed-ячейки
  фильтрует по winner, а не по всем записям.
- **I4.** Событийная модель не теряет события: реконнект SSE с `Last-Event-ID`,
  пропуск → полная перегидратация снимком.
- **I5.** `pluginManager`/`settings` не дают ambient authority: только
  операции, которые уже разрешены CLI/HTTP, с теми же проверками.

### Метрики фазы

- Задержка обновления сессии в UI: было ≤ 5 с, цель ≤ 1 с (p95).
- Плагины, у которых settings-UI работает без error-состояний: ≥ 2
  (`dsh-plugin-studio`, `dsh-plugin-debugging`).
- Регрессии conformance: 0 (n=11 удерживается на каждом срезе).
- Покрытие: новые серверные пути — integration-тесты; мост — harness; шелл —
  e2e-probe на каждый срез.

## Итоги фазы (16.11.2026)

| Направление | Срез | Коммит | Чем доказано |
|---|---|---|---|
| Renderer-семантика ядра | C5.1 shadowing по `priority` | `3e563b1` | 6 unit-тестов web-крейта; встроенный вид — запись ячейки с `CORE_RENDERER_PRIORITY`, плагин затеняет только `priority < 0` |
| | C5.2 fallback упавшего кадра | `c3e24f6` | web 8 unit (упавший победитель → builtin), `data-renderer-state/token`, smoke |
| Mounted-model сессий | C5.3 живой поток | `7408db2` | server +3 (SSE, создание, usage после turn'а), sidecar без 5-с опроса, smoke |
| | C5.4a живой сайдбар | `2d0bf02` | web 11 unit (+3), server +1, smoke |
| | C5.4b `llmMs` и история turn'ов | `ab79227` | session +1 (backward-compat), server-поля, smoke |
| Host-сервисы | C5.5 `pluginManager` | `8c8b276` | cordis +1 (фикстура probe через stub-сервер), server +1 |
| | C5.6a settings store | `338df29` | server +2 (revision-fence, unset, bad entry, internal-token) |
| | C5.6b relay и персистентность | `ee78493` | harness 121, smoke 89 (файл настроек создаётся после Save) |

**Итоговые гейты (чистое окружение, 16.11.2026):** root **376 passed +
3 ignored, 0 failed**, desktop **38** (35 unit + 3 integration), web **11**,
bridge harness **121**, client-half smoke **89/89**, browser e2e **18/18**;
fmt/clippy/deny чисто. Ранее в песочнице агента прогон давал 373 passed и
17/18 e2e — это ограничение вложенного `sandbox-exec`/PTY, а не кода: чистый
прогон подтвердил.

**Что закрыто как «в объёме»:** плагин может заменить встроенный рендер
core-узла и безопасно откатиться; сессии живут на событийной модели с реальным
`llmMs` и per-turn историей; `pluginManager` и settings store доступны
host-половинам, browser-формы персистентны.

**Что сознательно вне объёма C5 (записано в LIMITATIONS/TECH-DEBT, не долг):**
порт pnpm-движка upstream `PluginManager` (bundle-патчи, registry-планы,
`allowBuilds`, version-exemptions) — у dshr CLI-операции; семантика
конфигурационного движка DSH (схемы, слои, миграции) — dshr хранит документ с
ревизией; thread-модель DSH — субагентские сессии самостоятельны.
Builtin-capture снят треком t3 (17.12.2026, см. раздел «t3»).

## Альтернативы

- **Точечные инкременты (ADR-041 вариант 3)** — дешевле, но не закрывает
  renderer-семантику и mounted-model как контракт; отклонено владельцем.
- **Закрыть как «не планируем»** — отклонено.
- **Полный React-шелл (вариант D ADR-040)** — против ADR-003 и не требуется
  для трёх названных направлений.

## Последствия

- PLUGINS.md получает контракт затенения (negative priority) и запись про
  builtin-capture (реализован t3, см. ниже).
- TECH-DEBT: строки «renderer-семантика», «мост sessions — снимок», «host
  services pluginManager/settings» переезжают в фазу с явными срезами.
- PARITY: полная React-совместимость перестаёт быть «отложенной» и становится
  фазой с планом; C-full больше не держит решение владельца.

## Compat-hardening t8: закрытие разрывов C-full (16.12.2026)

Реестр разрывов — [COMPATIBILITY-GAPS](../COMPATIBILITY-GAPS.md), строки
CF-1…CF-6 и AB-3. Статус ниже — по проверяемому критерию каждой строки.

| ID | Что сделано | Чем доказано | Остаток |
|---|---|---|---|
| CF-1 | Зафиксирован пинованный список reference `packages/client/ui-*` (67 пакетов, `da0d984`, 0.2.3-alpha.4) и решения по каждому отсутствующему пакету; обновлены `THIRD_PARTY_NOTICES` для всех 16 вендоренных пакетов; добавлен гейт инвентаря | `crates/server/assets/vendor/reference-ui-packages.txt`, `crates/server/assets/vendor/decisions.json` (53 записи: 28 equivalent-in-shell, 24 accepted-gap, 1 external boundary AB-2; owner/date 13.12.2026), `scripts/check-vendor-inventory.py` (вызывается `scripts/check-runtime-assets.sh`), `plugin-smoke` проверяет живую поверхность каждого из 14 вендоренных ui-пакетов | 24 upstream-only feature-пакета не вендорятся — это решение владельца (local owner-scope parity), а не обещание UI |
| CF-2 | Единый shell-контекст: шелл — единственный владелец состояния, кадры получают `shell-context` (`version: 1`, `source: "shell"`), мост даёт read-only `ctx.get('shellContext')` и `useShellContext`; `host-state` остаётся алиасом; карта маршрутов и дедлайн — ADR-040 | bridge harness (одно обновление — один вызов подписчика, версия/источник/контракт), `plugin-smoke` (два плагина — `hooks` и `regions` — видят одно обновление из одного источника); conformance n=11 без изменений | Реалмы iframe не разделяют React Context object identity; общий контекст — shell-owned observable. Перевод `/` на официальный React-shell — по карте маршрутов ADR-040 (Q1 2027) |
| CF-3 | Probe-тесты на остатки: shadowing core-узла (`priority < 0` заменяет `assistant-step`, `priority: 0` — нет), builtin-capture (t3: builtin-записи SlotMap, захват через `entries()`; см. раздел «t3»), событийное обновление mounted-model (`session`-событие → сайдбар без reload) | `crates/web/src/ui/chat_node.rs` (`renderer_tests`), `crates/cordis/tests/bridge_harness.mjs` (builtin-capture probe), `crates/web/src/main_tests.rs` (`probe_mounted_model_updates_from_session_events`), `plugin-smoke` (live-event-session + live-обновление официального shell), server SSE-тесты | t3 (17.12.2026) снял границу builtin-capture; список остатков в этом ADR пуст, кроме принятых границ |
| CF-4 | Контракт `dsh.client.runtime`/`host_modules` версионирован (`CLIENT_CONTRACT_VERSION = "1.2"`), публикуется в `/v1/health.client_contract` (`branches`, `host_runtime_version`, `host_modules`, `runtime_max_bytes`, `signature`), артефакт хоста отдаёт `x-dshr-runtime-sha256`, discovery считает `runtime_bytes`/`runtime_sha256` и раньше отклоняет runtime > 8 МиБ; `dsh.client.external` отвергается явно | `crates/cordis/src/client/mod.rs` (unit-тесты контракта, размера, `external`), `crates/server/src/plugin_web.rs`/`lib.rs`, `plugin-smoke` (обе ветки, checksum health/header/body, discovery размер+checksum); bridge публикует `__DSHR_CLIENT_CONTRACT__` | Отдельной подписи JS-runtime нет: целостность — npm/пакет и checksum; граница записана в PLUGINS. Обе ветки активны; план устаревания — только при смене major контракта |
| CF-5 | Решение владельца 13.12.2026 и карта маршрутов; трек t4 (17.12.2026) перевёл `/` и desktop на официальный React-shell, Leptos остался fallback на `/legacy` | ADR-040 раздел «Карта маршрутов и решение владельца»; `plugin-smoke`/`web-e2e` проверяют официальный shell на `/` (default), legacy-потоки — на `/legacy`; dshr Settings/Plugins/Market — панели официального shell | Feature-пакеты вендорены t2, SlotMap/builtin-capture закрыт t3; plugin-мост/owner-renderer сохранены на fallback `/legacy` |
| CF-6 | Решение владельца 13.12.2026: пиксельный паритет non-blocking; ручной чек-лист в `docs/UI-PARITY-MATRIX.md` §3; автоматический non-blank gate 1280/mobile в smoke сохранён | `plugin-smoke` (non-blank desktop/mobile), `docs/UI-PARITY-MATRIX.md` §3, `docs/C-FULL-ACCEPTANCE.md` | Автоматического golden-diff нет — по решению владельца; сравнение с эталоном остаётся ручным |
| AB-3 | `dsh.client.external` больше не игнорируется: discovery возвращает явную ошибку «not supported … self-contained» | unit-тест `rejects_the_unsupported_external_modules_contract`; запись в PLUGINS/TECH-DEBT | — |

## t3: SlotCore-семантика и builtin-capture (17.12.2026)

Граница C5 №2 снята. `crates/cordis/src/client/bridge.js`:

- **Built-in записи SlotMap.** Кадр публикует 16 видов `conversation.chat.node`
  (`priority: 0`) и `conversation.chat.reasoning.body` (`priority: 100`) как
  записи реестра. Они не публикуются шеллу как плагинные слоты; шелл рендерит
  собственный Leptos-builtin, пока ячейка не затенена.
- **`slots.entries()`** отдаёт reference-форму (`component`, `options`,
  `inject`, `children`, `select`, `store`) и live-объекты: мутация
  `entry.children` сохраняется (dsh-genui borrow-ит reasoning body на свой
  shadow-entry). `entriesOfSlot()` возвращает shadowing-heads по ячейкам,
  `chain` — всех кандидатов.
- **Shadowing.** Плагин затеняет core-узел только `priority < 0`; регистрация
  на priority 0 в занятую builtin-ячейку — ошибка SlotCore. Затенённый builtin
  остаётся в `entries()`, `entriesOfSlot()` отдаёт победителя.
- **Захват.** Захваченный builtin-компонент рендерит node-данные из owner props
  (React 19 host runtime); шелл по-прежнему рендерит собственный Leptos-builtin
  для незатенённых ячеек. `dsh-genui` захватывает built-in `assistant-step` и
  рендерит его для reasoning.

Проверки: bridge harness (builtin entries/entriesOfSlot/live children/shadowing);
`plugin-smoke` (genui capture, рендер захваченного builtin, shadow core-узла,
mounted-model); web `renderer_tests` (shadowing/fallback) и
`probe_mounted_model_updates_from_session_events`; conformance n=11 без
регрессий. Остаток CF-3/FP-3 закрыт.

## t4: официальный React-shell по умолчанию (17.12.2026)

FP-2/CF-5 закрыты: `/` и desktop отдают официальный React-shell (штатный
маршрут), Leptos остаётся fallback/совместимым на `/legacy`.

- `crates/server/src/lib.rs`: `/` -> `next_shell::page` (официальный shell,
  CSP + loopback session cookie), `/legacy` -> `web_assets::index` (Leptos),
  `/next` остаётся alias/probe, `/conversation-probe` — probe.
- `crates/server/assets/next/next.js`: default `/` запускает официальный
  shell (`ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat` на
  реальных сессиях), плюс панели dshr Settings/Plugins/Market поверх него
  (`#dshr-official-toolbar`/`#dshr-official-panel`; `#settings` открывает
  Settings, включая desktop-окно настроек). Settings читает/пишет
  `/v1/config/ui` и `/v1/config/model`; Plugins — `/v1/plugins/{installed,
  status,clients,toggle}`; Market — `/v1/plugins/market/{indexes,index,preview,
  install}`.
- `crates/server/src/plugin_web.rs`: официальный conversation/chat stack
  входит в shell tier (нужен default-маршруту); plugin frames сохраняют
  base tier.
- Fallback `/legacy` сохраняет Leptos-шелл, plugin-кады, owner-renderer/chain,
  ownerProps callbacks, store-seats и hoc; регрессии не допускаются.
- Проверки: `plugin-smoke` (163/163) перенёс official-shell проверки на `/` и
  добавил панели Settings/Plugins; legacy-потоки — на `/legacy`. `web-e2e`
  проверяет legacy на `/legacy`, default `/` — официальный shell, сессии/
  sidebar/composer, Settings, Plugins, Market (локальный индекс + preview) и
  `/#settings`. `cargo test -p dshr-server --test http` проверяет оба маршрута.

## t16: plugin-кадры и слоты в официальном React-shell (17.12.2026)

Остаток t4 закрыт: `/` и desktop (официальный React shell) монтируют внешние
Cordis client halves и их слоты, а Leptos `/legacy` остаётся fallback.

- `crates/server/assets/next/next.js`: registry-кадры всех `/v1/plugins/clients`
  (`shell=official`) и слот-кадры в официальном SlotCore; bridge-хост
  обрабатывает `ready`/`slots`/`resize`/`error`/`action`/`store`/config-forms,
  рассылает `shell-context` (сессии, тема, `language`), `theme` и ownerProps;
  owner-callback и store-seats работают через shell.
- `crates/server/src/next_shell.rs` + `lib.rs`: `GET /slot-catalog.json`
  (каталог слотов для разделения standard/owner props); CSP, cookie и
  остальные маршруты без изменений.
- `crates/cordis/src/client/bridge.js`: boundary перемонтируется при приходе
  `owner-props`, поэтому поздний owner-share не оставляет слот в ошибке.
- Проверки: `plugin-smoke` — 172/172 (внешний `@smoke/official-probe`:
  shell.overlay, ownerProps в sidebar.session.action, store-seat, owner-callback
  в conversation.chat.turnTail; реальные плагины в official-слотах);
  `web-e2e` — 139/139 (внешний `@web-e2e/official-probe` в shell.overlay на
  default `/`); `/legacy`, `/next`, `/conversation-probe` и панели
  Settings/Plugins/Market сохранены.
- Остаток t16 закрыт t18 (17.12.2026): chain-элекция, вложенные
  children/anchor-слоты и builtin-capture работают в official plugin host;
  см. раздел «t18».

## t18: полная SlotCore-семантика plugin-хоста (17.12.2026)

Остаток t16 закрыт: chain-элекция, вложенные child/anchor-слоты и
builtin-capture работают в официальном React shell; `/legacy` — fallback.

- `crates/server/assets/next/next.js`: chain-слот получает один
  owner-renderer (`select: () => ({})`) с упорядоченными plugin-кандидатами;
  кадр-кандидат исполняет `select` в bridge и при отказе/ошибке шлёт
  `chain-unselected`; обёртка монтирует дочерние anchor-кадры по rect,
  передаёт ownerProps и `anchor-size`; builtin-capture использует built-in
  записи SlotMap кадра (`dsh-genui`, `official-probe`).
- `crates/cordis/src/client/bridge.js`: без изменений (chain/anchor/capture
  уже поддержаны bridge с t3/t8; t18 использует их из official shell).
- Проверки: `plugin-smoke` — 177/177 (chain decline→winner, anchor-кадры
  `x-official.child`/`x-regions.child` с ownerProps, builtin-capture,
  `dsh-genui`); `web-e2e` — 142/142 (chain, anchor child, capture на default
  `/`); `conformance` — 11/11, install=0/mount=0; `/legacy` без регрессий.
- Остаток: chain-слот с plugin-кандидатами при отказе всех кандидатов не
  подставляет stock fallback; `panel`/dshr-слоты без official region не
  рендерятся.

## t15 (18.12.2026): финальная актуализация

Полный паритет закрыт t15: все строки [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.md)
закрыты или зафиксированы как решения владельца/навсегда границы; итоговый
отчёт — [reports/full-parity-final-2026-12-18.md](../reports/full-parity-final-2026-12-18.md).
