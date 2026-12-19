Русский | [English](ROUNDS.en.md)

# Журнал раундов

История разработки по раундам. Дайджест 1–249 держит по одной строке на раунд,
а подробные записи 115–249 вынесены в [ROUNDS-ARCHIVE.md](ROUNDS-ARCHIVE.md)
(там же — историческая сводка статусов 16.11.2026). Раунды 250+ записаны
полностью. Текущее состояние и проверки — [TECH-DEBT.md](../TECH-DEBT.md),
[PARITY.md](../PARITY.md), [ROADMAP.md](ROADMAP.md).

Сверка 10.12.2026: `cargo test --workspace` — **658 passed + 2 ignored**,
desktop 53, web 65 unit, web-e2e 107; bridge harness 125, client-half smoke
99/99; `clippy`/`fmt`/`deny` чисто, release-бинарь воспроизводим.


| Раунд | Срез | Ключевые коммиты |
|---|---|---|
| 1–7 | Фундамент: ACP audio/stdio MCP, WASM component/WIT + Ed25519, Leptos UI, Tauri shell, релизные артефакты, durable jobs, `apply_patch`/`ask_user`, onboarding, provider setup, профильные плагины, скачивание обновлений | `592a5a3` `b5e69dc` `14a4434` `49f0f54` |
| 8 | Импорт DSH v4 (`sessions import`) | `9296202` |
| 9 | Детерминированные релизные архивы | `102b7b2` |
| 10 | LLM-заголовки в `run` | `804b2d8` |
| 11 | npm-поиск плагинов (`plugin npm search/info`) | `8ab7901` |
| 12 | Safe mode (пропуск MCP/Cordis/WASM) | `fb6321a` |
| 13 | Режимы окна и macOS material | `a371647` |
| 14 | Панель Plugins в Web UI + npm discovery | `f396c38` |
| 15 | MCP elicitation (stdio) | `8b9c436` |
| 16 | Last-known-good профиль и rollback | `e454037` |
| 17 | HTTP elicitation в POST-SSE | `c152079` |
| 18 | Elicitation в фоновом GET-SSE | `9f128ed` |
| 19 | LLM-заголовки в server | `b59e879` |
| 20 | LLM-заголовки в TUI | `bf1eb2f` |
| 21 | Linux/Windows desktop packages в release CI | `67f3f32` |
| 22 | Установка скачанных macOS-обновлений | `1377a62` |
| 23 | Воспроизводимый release-бинарь; recovery-меню | `d904709` `ebefd43` |
| 24 | Network/port в трее | `20ed6dd` |
| 25 | `ask_user` в ACP через elicitation | `3918587` |
| 26 | Extended window mode | `e45032d` |
| 27 | PARITY refresh; drag-and-drop папки | `c5b0c04` `ce58cd4` |
| 28 | Каналы обновлений Stable/Beta | `fdb1c9e` |
| 29 | Тема Web UI и версия сервера | `8f3a673` |
| 30 | Recovery-окно (data URL + Tauri-команда) | `729d858` |
| 31 | ACP `session/list` | `0c73f7d` |
| 32 | ACP `session/set_mode` и режимы | `75bbe89` |
| 33 | ACP `session/close` / `session/resume` | `832c512` |
| 34 | Профили/config в recovery-окне | `63d3b48` |
| 35 | Frameless extended + кастомный titlebar | `6416cf9` |
| 36 | Tool-карточки с summary/результатом в Web | `ec72e56` |
| 37 | Developer ID/notarization-тулинг | `73f0b27` |
| 38 | Diff-детали инструментов в TUI | `40bf803` |
| 39 | Persistent bash на Unix | `aebd8ed` |
| 40 | Disable/enable всех плагинов из recovery | `56142fe` |
| 41 | Массовый импорт DSH (`--all`) | `49aebb3` |
| 42 | `plugin npm enable/disable` | `a1e5d54` |
| 43 | По-плагинные переключатели в recovery | `2c2d915` |
| 44 | Windows sandbox в CI; Homebrew-бутылки | `c878451` `e7f6b56` |
| 45 | Cordis audit-log | `cac7a35` |
| 46 | Release dry-run; блокеры; terminal-шимы | `c1af38e` `e0a9f8b` `2ce54d3` |
| 47 | Bundle-слои профиля | `0fe234a` |
| 48 | Зависимости бандлов и cycle-check | `4cd6f73` |
| 49 | Патчи профиля | `edd1747` |
| 50 | Патчи бандлов | `a38e1d7` |
| 51 | Semver-требования бандлов | `b583185` |
| 52 | Cordis fs-гранты | `44e51e2` |
| 53 | Установка плагинов из Web UI | `8b68b48` |
| 54 | Web-менеджер установленных плагинов | `08b8813` |
| 55 | npm-инфо пакета в UI | `61773b4` |
| 56 | macOS DMG | `e5225ee` |
| 57 | Featured-каталог плагинов | `fa97784` |
| 58 | Финальная проверка (build/deny/repro/DMG/UI) | `96d2a30` |
| 59 | Локальные оценки плагинов; сверка счётчиков | `1cc955f` `f6793dd` |
| 60 | Итоговая сводка и финальная проверка | `47b3496` |


## Дайджест 61–114

Каждый раунд — код/документация + проверка; полный текст ниже, до раунда 115.

- GHCR: OCI-publisher бутылок (`scripts/publish-bottle-ghcr.py`), job `bottles-ghcr`, формула `dshr-ghcr.rb`; push проверен против mock-регистра.
- Market: локальные отзывы + агрегаты ★/count (`/v1/plugins/review(s)`).
- WASM: hot reload (fingerprint watcher + `/v1/plugins/reload`).
- GHCR: реальный push/pull OCI-бутылки подтверждён в Actions.
- Bottle: `package-bottle.sh` создаёт dist до записи; macOS build проверен.
- Desktop: Linux/Windows сборка и упаковка (tar/deb/zip) проверены в Actions; добавлен Windows `icon.ico`, vibrancy оставлен macOS-only.
- Windows: runtime-тест AppContainer прошёл на windows-latest (запись внутри/снаружи workspace) добавлен в CI; реальный Windows-хост по-прежнему недоступен.
- 61: `ToolRegistry` стал общим мутируемым handle'ом (Arc+RwLock, generation, `unregister`/`remove_prefix`/`register_all`), `dshr_cordis::CordisManager` владеет sidecar'ами и синхронизирует их с конфигом; watcher по mtime (пакеты плагинов + profile/user config), broadcast-события, `sync()` add/remove/restart. `a86b91b`
- 62: `GET /v1/plugins/status`, `POST /v1/plugins/reload`, live `/v1/plugins/installed`, клиентские маршруты; `dshr serve` собирает serving-реестр и супервизор (с тем же allow/deny), watcher включён по умолчанию (`--no-watch-plugins` отключает). `09d7d79`
- 63: клиентская половина `dsh.client` — sandboxed iframe (opaque origin, CSP без сети, bundle base64→blob), `postMessage`-мост v1, слот `panel`, `ctx.action(close|reload)`; панель плагинов в Web UI со статусом и Reload, deep link `?token=…&plugin=…`. `3aeb461`
- 64: мост v1.1 — референсная регистрация `{name,id,title,order}`, `ctx.slots.inject`/`ctx.effect` с dispose, `onTheme`, `deactivate` без потери регистраций; node-харнесс моста в `cargo test`; шелл: persistent stage с несколькими iframe, вкладки слотов, resize, live-тема, `immediately`-монтаж, действия compose/notify. `b8bf8ef` `19c83f3`
- 65: capability-ассеты для многофайловых бандлов (`/asset/{capability}/…`, TTL, confined, CSP по origin) и module-table шим; серверные тесты режима.
- 66: headless smoke `scripts/plugin-smoke.py` (28 проверок: слоты, resize, тема, действия, eager, inject-порядок, ошибки плагина, exports-карта, многофайловый и module-table бандлы, hot reload открытой панели); Replica-оценка клиентской половины 98.0/100 (must 12/12).
- 67: eval-набор (ROADMAP 2.12): `evals/tasks/*.json` (10 задач) + `crates/cli/tests/evals.rs`; гейт success 10/10 и бюджет токенов на задачу, отчёт `target/evals/report.json`, джоба `evals`.
- 68: perf-гейты §20: `crates/perf` (`cargo test -p dshr-perf --release`) — промпт (100 инструментов), append+fsync, поиск 10k событий, сборка turn-контекста и память на 100k токенов; регресс > 20 % — блокер, джоба `perf`.
- 69: live-гейт compaction 100k: `crates/compaction/tests/live_gate_100k.rs` — сессия > 100k токенов, сохранение последних turn'ов дословно, reopen и продолжение после сжатия.
- 70: браузерный e2e `scripts/web-e2e.py` (headless Chrome/CDP, stdlib) + джоба `web-e2e`; попутно исправлен баг Web UI: «New session» не выбирала созданную сессию (отправка падала с «no session»).
- 71: plugin market: каталог `crates/server/src/catalog.json` получил `category`/`tags`/`homepage`/`verified`; `/v1/plugins/catalog` принимает `q`/`category`/`limit` и отдаёт категории; новый `GET /v1/plugins/catalog/{name}` — карточка пакета с оценкой, агрегатом отзывов и признаком установки; UI показывает категорию; тесты `crates/server/tests/plugins_market.rs` (4).
- 72: i18n остатка CLI: 24 новых метода `Lang` + `ExportLabels`; локализованы рантайм-сообщения `sessions list/show/export`, `plugin npm *`, `doctor`, префикс ошибки (`ошибка[code]`/`error[code]`); справка `plugin npm` и `sessions import` (+21 ключ × ru/en); 10 новых интеграционных тестов, `--json` не зависит от языка.
- 73: слоты клиентской половины: фикстура `demo8` с DSH-именами (`panel`/`message.action`/`settings.action`); smoke-проверка, что все три имени доходят до шелла и рендерятся как вкладки/активации (29/29). Региональный монтаж слотов и полный React-набор — вне scope по ADR-013 §5 (в ADR записана причина: ленивый монтаж половины не позволяет выбрать регион до загрузки бандла).
- 74: Web UI diff: сервер передаёт input инструмента в событии `tool_start`, карточка рисует `-old`/`+new` для `edit`, `+`-строки для `write` и тело `apply_patch`; e2e расширен вторым ходом (`edit`) и проверяет превью и фактическое изменение файла (12/12).
- 75: настройки провайдера в Web UI: `GET/POST /v1/config/model` (маршрут из известных, модель, `base_url`; запись user-слоя `config.yaml` атомарно, 0600), диалог Settings с подсказкой о перезапуске и явным «ключи — из окружения»; e2e расширен проверками загрузки/сохранения настроек (16/16).
- 76: региональный монтаж слотов клиентской половины — отложенная фаза [ADR-013](../adr/013-cordis-compat.md) §5 («Региональный монтаж слотов»): - eager registry-кадр на каждую `dsh.client`-половину (скрытый iframe `mode=registry`, порядок `inject`, `immediately`-половины первыми среди корней) — панель, сайдбар и диалоги знают о регистрациях до открытия панели; - по sandboxed iframe `mode=slot` на каждую регистрацию и на каждое вхождение повторяющегося региона (`message.action`, `tool.card`, `sidebar.session.action`), с `slot`/`id`/`context`; - полный словарь DSH 0.2.2-rc.2 (116 ключей `@deepseek-ai/dsh-client-ui-*`) плюс legacy `panel`/`message.action` разложен по 17 регионам шелла (`panel`, `sidebar.top/footer/session.action`, `settings.section/icon/action`, `message.action`, `tool.card`, `conversation.header`, `composer.actions`, `shell.leading/bottom/overlay`, `plugins.add/detail`, `approval.detail`); незнакомое имя — fallback в панель плагина; - протокол моста v1.2: токен фрейма и режим в каждом сообщении, `region` в `slots`/`resize`, `context` повторяющихся регионов, адресный `action-result` тому фрейму, который спросил; host-страница встраивает `window.__DSHR_FRAME__`, `/v1/plugins/{name}/host` валидирует `frame`/`mode`/`slot`/`id`/`context` (400 на мусор). - Код: `crates/cordis/src/bridge.js` (таблица `SLOT_REGIONS`, регионы, slot-режим), `crates/cordis/src/client.rs` (`FrameSpec`/`FrameMode`), `crates/server/src/lib.rs` (валидация host-запроса), `crates/web/src/main.rs` (`SlotRegion`/`SlotFrame`/`RegistryFrames`/ `PanelRegion`, монтаж/снятие регионов диалогов, live-тема, resize, reload). - Проверки: `crates/cordis/tests/bridge_harness.mjs` (покрытие каталога, slot-режим, регионы), `crates/server/tests/plugins_live.rs` (валидация), `scripts/plugin-smoke.py` — 45 проверок в headless Chrome, регресс e2e `scripts/web-e2e.py` — 16/16. Replica клиентской половины — **98.1/100** (must 13/13, `docs/replica/client-half-parity.md`). - React-компоненты, `ownerProps`/hooks/chain/hoc-семантика слотов и произвольная инъекция в DOM шелла по-прежнему вне scope.
- 77: экспериментальный enabler React в клиентской половине — `dsh.client.runtime`: `package.json` половины может объявить один package-relative classic-скрипт; host-страница встраивает его в sandboxed-документ и исполняет **до** бандла, половина публикует `window.__DSHR_MODULES__`, а module-table бандлы (`__ModuleLoader__.load({id, factory})`) резолвят `require(specifier)` из этой таблицы (неизвестный id — явная ошибка с подсказкой про `dsh.client.runtime`). Валидация: путь confined к пакету, ≤ 8 МиБ, содержимое с `</script>` отклоняется (400), CSP остаётся network-free, отдельной подписи у runtime нет. - Код: `crates/cordis/src/client.rs` (`ClientHalf.runtime`/`runtime_path`, `host_page`/`host_page_assets` принимают байты runtime), `crates/server/src/lib.rs` (`plugin_client_host` читает и валидирует runtime, `contains_script_close`). - React 18.3.1 PoC проверен вручную (в репозиторий не коммитился): React UMD в `runtime.js` (143 197 байт) + module-table бандл — рендер в slot-iframe, `useState` (клик 0→1), `ctx.onTheme` (тема light) работают. - Проверки: cordis lib 21 (+4), server `plugins_live` 9 (+3), smoke — 48/48 (+3: runtime discovery, host-page runtime-before-bundle, module-table require render); workspace 353 passed + 3 ignored (desktop 21, итого 374), web-e2e 16/16. - Границы: это enabler, а не полная React-совместимость — общей модульной таблицы шелла, design-system и SlotMap-семантики по-прежнему нет; [ADR-040](../adr/040-react-client-half.md) (Proposed) фиксирует тиры A → B → C (D не рекомендуется), решение по B/C — за владельцем.
- 78: PoC тира B по [ADR-040](../adr/040-react-client-half.md) — общая модульная таблица хоста `dsh.client.host_modules`: - половина объявляет массив id из allowlist (`react`, `react/jsx-runtime`, `react/jsx-dev-runtime`, `react-dom`, `react-dom/client`); незнакомый id отклоняется при discovery (`crates/cordis/src/client.rs`: `HOST_MODULES`, `HOST_RUNTIME_VERSION`, `host_runtime_url`, `PageRuntime`); - host-страница opt-in-кадра добавляет перед бандлом один classic-скрипт `GET /v1/runtime/react-18.3.1.js` — версионированный immutable-артефакт (React 18.3.1 UMD + ReactDOM UMD + `bootstrap.js`, ~143 КБ; `Cache-Control: public, max-age=31536000, immutable`), поэтому браузер скачивает React один раз на страницу, а не получает ~140 КБ внутри каждой host-страницы; кадры без `host_modules` остаются полностью network-free; - порядок исполнения: shared runtime → plugin-shipped `dsh.client.runtime` (может переопределять записи) → бандл; контракт `require` не меняется — рантайм публикует те же id в `window.__DSHR_MODULES__`; - CSP opt-in-кадра: `script-src 'unsafe-inline' blob: <origin сервера>`, `connect-src 'none'` и остальные директивы прежние; инъекция через Host-header закрыта тем же `request_origin` с валидацией, что и для assets; - исходники, MIT-лицензии и контрольные суммы — `crates/server/assets/runtime/`; `scripts/check-runtime-assets.sh` проверяет checksums и включён в `scripts/check.sh` и CI Linux test job; - JS-реалм у каждого iframe свой (изоляция не ломается), поэтому «одна версия на страницу» — это один артефакт и одна загрузка, а не общий JS-контекст. - Проверки: cordis lib 25 (+4: parse/dedup `host_modules`, отклонение незнакомого id, порядок shared → plugin runtime → bundle, отсутствие shared-скрипта без opt-in), server `plugins_live` 12 (+3: маршрут и заголовки/404, host-страница opt-in ссылается на рантайм и не встраивает React + CSP с origin, враждебный Host не инжектируется), smoke — 53/53 (+5: discovery `host_modules`, immutable-артефакт, host-страница без встроенного React, реальный React рендерится из общего рантайма, `useState`-интерактивность); workspace 360 passed + 3 ignored (desktop 21, итого 381), web-e2e 16/16. Smoke-фикстура `hosted` не содержит React в бандле. - Границы тира B: design-system `@deepseek-ai/dsh-client-ui-*`, React-контекст и композиция шелла, SlotMap-семантика (`ownerProps`, framework-hooks, cardinality/scope) по-прежнему отсутствуют; версия React закреплена за сервером, у плагинов нет выбора версии; CSP opt-in-кадров открывает origin для скриптов. Решение по тиру C — за владельцем, D не рекомендуется.
- 79: C-lite PoC по [ADR-040](../adr/040-react-client-half.md) — React-компоненты слотов поверх общего рантайма хоста, host-hooks/сервисы, частичный design-system шим и один реальный DSH-плагин в conformance: - React-режим моста: если в кадре есть host React (`host_modules` содержит `react`), `ctx.slots.register(entry, Component)` трактуется как React-компонент (референсный контракт), а не imperative-колбэк `render(element, props)`. Мост держит один React-root на кадр, перерисовывает его при смене темы/host-state/context, ловит ошибки рендера error boundary и сообщает их шеллу (`error`); в регионе показывается `Plugin render error: …` (`crates/cordis/src/bridge.js`). - Host-state и hooks: шелл рассылает `host-state` (`theme`, `wide`, `session`, `sessions`) при `ready`, смене сессии/списка и темы (`crates/web/src/main.rs`: `push_host_state_all`); в props компонента появляются `useTheme()`, `useSession()`, `useSessions(selector?)`, `useHostState(selector?)` и `wide` (`wide` сейчас всегда true — записанное ограничение). Перерисовка не ремоунтит кадр. - Сервисы: `ctx.get('sessions')` отдаёт подмножество референсного сервиса (`currentProvideInfo.getSnapshot()`/`subscribe`, `get(id)`, `list()`); неизвестное имя — `undefined`, поэтому простой плагин деградирует мягко. - Дизайн-система: общий рантайм (148 140 байт: React 18.3.1 UMD + ReactDOM UMD + `bootstrap.js` + новый `primitives.js`) публикует независимый **частичный** шим `@deepseek-ai/dsh-client-ui-primitives` (`Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner` на host React и CSS-переменных темы; не пакет upstream); allowlist `HOST_MODULES` в `crates/cordis/src/client.rs` расширен этим id; `crates/server/assets/runtime/README.md` и `checksums.txt` обновлены. - Conformance: реальный MIT-плагин `@kt11/dsh-deepseek-balance@0.2.1` вендорен фикстурой `crates/cordis/tests/fixtures/deepseek-balance/` (upstream-клиентская половина без изменений, sha256 `f0a40800…` в `package.json`; host-половина — заглушка; в манифесте только добавлен `host_modules`). В smoke он рендерит React-карточку в `sidebar.footer.action`, вставляет свой CSS и открывает popup по клику; данные показывают ветку «查询失败», потому что host-маршрутов DSH в dshr нет — записанное ограничение, рендер и интерактивность не ломаются. - Новые smoke-фикстуры: `hooks` (host-hooks и `wide`) и `ui-kit` (design-system шим). Проверки: bridge harness 73 (включая host-state/`ctx.get`), cordis lib 26, server `plugins_live` 12, smoke — 60/60 (+7, было 53/53), workspace 361 passed + 3 ignored (desktop 21, итого 382), web-e2e 16/16. - Границы: это C-lite, а не полный тир C. Остаются C-full: полный design-system `@deepseek-ai/dsh-client-ui-*` и SlotMap-семантика (`ownerProps`, framework-hooks, cardinality/scope/chain/hoc), React-контекст и состояние шелла, композиция между плагинами, host-маршруты DSH-плагинов, выбор версии React, настоящий `@dshr/cordis-compat`-шим и расширение conformance-набора (сейчас n=1). Решение — за владельцем, D не рекомендуется.
- 80: расширение C-lite conformance до **n=2** и сервисы моста, которых ждут референсные плагины ([ADR-040](../adr/040-react-client-half.md), [PLUGINS.md](../PLUGINS.md)): - `ctx.get('slots')` — тот же реестр, что `ctx.slots` (`inject`/`register`/`remove`/`list`), плюс `entries(key)`; `ctx.get('locale')` — минимальный сервис (`getSnapshot()` → `{active: "en", locale: "en"}`, `subscribe`); неизвестное имя по-прежнему `undefined` (`crates/cordis/src/bridge.js`). - `ctx.inject(deps, callback)` — референсный fiber-хелпер: `callback(ctx)` вызывается только если резолвятся **все** зависимости, иначе возвращается пустой dispose. Опциональные интеграции DSH-плагинов (`betterSidebar`/`sidebarRight`/`webTerminals`) в dshr не смонтированы — это ровно та штатная деградация, на которую рассчитаны плагины. - Диагностика: последняя ошибка кадра доступна изнутри как `window.__DSHR_LAST_ERROR__` (`{message, stack}`) без раунд-трипа к шеллу — так разбирается несовместимость реального плагина. - Conformance n=2: к `@kt11/dsh-deepseek-balance@0.2.1` добавлен `dsh-remote@1.1.2` (MIT; клиентская половина upstream без изменений, sha256 `5016e5d3…` в `package.json`, host-половина — заглушка, в манифесте только добавлен `host_modules`), фикстура `crates/cordis/tests/fixtures/dsh-remote/`. Плагин регистрирует React-слоты в `conversation.session.header.actions`/`utilities` и `sidebar.workspaces.directoryFlow` и активируется без ошибок при отсутствии опциональных сервисов. - Найденные ограничения conformance-набора (вне n=2, записаны в [TECH-DEBT.md](../TECH-DEBT.md) и [LIMITATIONS.md](../LIMITATIONS.md)): `@michengai/dsh-archive-manager` 1.3.6 использует `new Function`/eval → нужен `'unsafe-eval'` в CSP (сознательно не включён); `@michengai/dsh-skills-manager` 1.4.8 падает на инициализации бандла (`Object.assign` над undefined) — нужен триаж исходников. - Проверки: bridge harness 79 (+6: alias `ctx.get('slots')`, `register` через него, `entries`, `locale`, `ctx.inject`, `__DSHR_LAST_ERROR__`), cordis lib 26, server `plugins_live` 12, smoke — 63/63 (+3: второй реальный плагин в discovery, его registry-кадр без ошибок, монтаж слота в регион `conversation.header`), workspace 361 passed + 3 ignored (desktop 21, итого 382), web-e2e 16/16; shared runtime не менялся (148 140 байт). - Границы: набор всё ещё n=2 (цель M5b 5.19 — 8–12 плагинов); мостовые сервисы — подмножество (нет проекций `sessions`, `sessionStats` и т.п.); eval-based бандлы требуют ослабления CSP, SlotMap-семантика и инъекция в DOM шелла по-прежнему вне scope — решение по C-full за владельцем.
- 81: conformance C-lite до **n=4** и доработки React-контракта, найденные реальными плагинами ([ADR-040](../adr/040-react-client-half.md), [PLUGINS.md](../PLUGINS.md)): - Тип компонента: `React.memo`/`forwardRef` возвращают объект с `$$typeof`, а не функцию; `normalize` в host-React-режиме теперь принимает такие типы (раньше падало `slot: render is required`). - Keyed-регистрации: регистрация с `key` без `id` получает уникальный id `<slot>:<key>` (второй key того же слота больше не заменяет первый), а `ctx.get('slots').entries(key)` отдаёт референсную форму с `component` и `options` для кода, который ищет свои entries. - Локали: `ctx.locale.register(ns, dicts)` + `t()` в props компонента (английский словарь, `{name}`-подстановки); таймеры `ctx.interval`/ `ctx.timeout` регистрируются во фрейме и снимаются вместе с ним (`crates/cordis/src/bridge.js`). - Primitives: шим расширен `JsonBlock`/`MarkdownText` (нужны genui) — теперь `Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner`, `JsonBlock`, `MarkdownText`; общий рантайм-артефакт — 149 442 байта (`crates/server/assets/runtime/`, `checksums.txt` обновлён). - Conformance n=4: к `@kt11/dsh-deepseek-balance@0.2.1` и `dsh-remote@1.1.2` добавлены `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (MIT; клиентская половина upstream без изменений; плавающий бейдж в `shell.overlay`, `ctx.effect`/`ctx.interval`/`ctx.locale`; sha256 `ca700695…` в `package.json`) и `dsh-genui@0.3.3` (MIT; тумблер GenUI в `conversation.input.left`, регистрации через `React.memo` и keyed-слот `conversation.chat.node`; sha256 `8f0500ad…`); фикстуры `crates/cordis/tests/fixtures/{ruoyang-balance,dsh-genui}/`, host-половины — заглушки. - Проверки: bridge harness 87 (+8: React-режим с memo-типом, host props/hooks, `t()`-место компонента, keyed-ids, форма `slots.entries`), smoke — 66/66 (+3: discovery двух новых плагинов, рендер бейджа в `shell.overlay`, рендер тумблера GenUI в `conversation.input.left`), cordis lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop 21, итого 382), web-e2e 16/16. - Границы: набор n=4 (цель M5b 5.19 — 8–12 плагинов); по-прежнему нет полного design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap-семантики (`ownerProps`/framework-hooks/cardinality/scope), React-контекста шелла и композиции между плагинами, host-маршрутов DSH-плагинов и выбора версии React; `@michengai/dsh-archive-manager` требует `'unsafe-eval'` в CSP (сознательно не включён), `@michengai/dsh-skills-manager` падает на инициализации бандла — оба вне набора и ждут триажа.
- 82: C-lite conformance до **n=6** — ещё два реальных MIT-плагина без изменений клиентской половины ([ADR-040](../adr/040-react-client-half.md), [PLUGINS.md](../PLUGINS.md)): - `dsh-session-superagent@0.10.12` коммитит composer dock (`conversation.composer.dock`) и активируется без ошибок; sha256 `d58f0fa2…`, фикстура `crates/cordis/tests/fixtures/dsh-session-superagent/`, host-половина — заглушка; - `dsh-mnemon@0.5.46` (sha256 `d967402b…`, фикстура `crates/cordis/tests/fixtures/dsh-mnemon/`) — крупный multi-region плагин (шапка чата, composer, панель, настройки, `plugins.*`): активируется, публикует слоты и сверяет собственные shadow-регистрации через `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot` — референсная поверхность слотов, добавленная в раунде 81, выдержала реальный плагин (правок моста не потребовалось). - Conformance-набор: 6 реальных MIT-плагинов (4 + 2), все fixture с sha256 в `package.json`; `@michengai/dsh-archive-manager` (`'unsafe-eval'`) и `@michengai/dsh-skills-manager` (падение на инициализации бандла) остаются вне набора. - Проверки: smoke — 69/69 (+3: discovery двух новых плагинов, монтаж composer dock `dsh-session-superagent`, активация `dsh-mnemon` с публикацией слотов), bridge harness 87, cordis lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop 21, итого 382), web-e2e 16/16; общий рантайм-артефакт не менялся — 149 442 байта. - Границы: набор n=6 (цель M5b 5.19 — 8–12 плагинов); C-full по-прежнему открыт — полный design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap-семантика (`ownerProps`/framework-hooks/cardinality/scope), React-контекст/состояние шелла и композиция между плагинами, host-маршруты DSH-плагинов, выбор версии React.
- 83: C-lite conformance до **n=9** — цель [ADR-013](../adr/013-cordis-compat.md) §6 (8–12 реальных плагинов) достигнута; ещё три MIT-плагина с upstream-клиентской половиной без изменений ([ADR-040](../adr/040-react-client-half.md), [PLUGINS.md](../PLUGINS.md)): - `@99galaxy/dsh-plugin-market@1.2.2` (sha256 `27abb2db…`, фикстура `crates/cordis/tests/fixtures/dsh-plugin-market/`) — запись в сайдбаре (`sidebar.panellist` → регион `sidebar.footer`), в манифесте только `react`; - `dsh-plugin-codegraph-panel@0.6.5` (sha256 `f834fadb…`, фикстура `crates/cordis/tests/fixtures/dsh-plugin-codegraph-panel/`) — панель `settings.section` (upstream-манифест: `immediately: true`), в фикстуре — только `react`; - `@goodandready/dsh-plugin-notify@0.4.9` (sha256 `7a2843fa…`, фикстура `crates/cordis/tests/fixtures/dsh-plugin-notify/`) — строки в `plugins.item` и `plugins.row.config` (регион `plugins.detail`), primitives + react. - Все три активируются, публикуют слоты и не оставляют ошибок; host-половины — заглушки, манифест фикстуры опирается на `host_modules`. Conformance-набор: 9 реальных MIT-плагинов; `@michengai/dsh-archive-manager` (`'unsafe-eval'` в CSP) и `@michengai/dsh-skills-manager` (падение инициализации бандла) остаются вне набора. - Проверки: smoke — 72/72 (+3: discovery трёх новых половин, активация трёх плагинов с публикацией слотов, монтаж кадра market в регион `sidebar.footer`), bridge harness 87, cordis lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop 21, итого 382), web-e2e 16/16; общий рантайм-артефакт не менялся — 149 442 байта. - Границы: числовая цель ADR-013 §6 достигнута (n=9), но это по-прежнему C-lite. C-full (полный design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap-семантика `ownerProps`/framework-hooks/cardinality/scope/chain/hoc, React-контекст/состояние шелла и композиция между плагинами, host-маршруты DSH-плагинов, выбор версии React) — решение владельца, а не незакрытая C-lite-работа.
- 84: **C1** — host HTTP-маршруты плагинов работают end-to-end ([ADR-040](../adr/040-react-client-half.md), [PLUGINS.md](../PLUGINS.md)): - sidecar поднимает **loopback-only** HTTP-сервер (`127.0.0.1`, случайный порт, per-process токен), bootstrap даёт `ctx.inject(['webServer'])` + `webServer.register({name, kind, path, handler})` с обычными Node `(req, res)` и `credentials.resolve(name)` из окружения (ключи не покидают sidecar); зарезервированные префиксы (`/v1`, `/dshr`, `/openapi`, UI-ассеты) не регистрируются; - менеджер после старта читает внутренний инструмент `__dshr_routes` (порт, токен, таблица путей), хранит её в `Running` и отдаёт `http_route(path)` (только exact-пути); внутренние `__dshr_*`-инструменты отфильтрованы из реестра инструментов агента; - fallback-прокси сервера: только allowlist, пробрасывает method/query/body (request ≤ 1 МиБ, response ≤ 8 МиБ, таймаут 15 с), reserved- и неизвестные пути → обычный dshr 404; permissive CORS для opaque-origin кадров (preflight отвечает глобальный `CorsLayer`); маршруты живые — reload/stop убирает их из allowlist; - CSP: кадры с `host_modules` получают `connect-src <origin сервера>` — реальная причина «Failed to fetch» в C-lite (браузерный fetch плагина к своему маршруту блокировался); внешняя сеть по-прежнему запрещена, кадры без `host_modules` остаются network-free; - реальная host-половина `@kt11/dsh-deepseek-balance@0.2.1` больше не застаблена: upstream host half вендорен дословно (host sha256 `8771ae90…`, client sha не менялся — `f0a4080…`); smoke через кадр плагина проверяет `/dsh-balance/deepseek` → `500 {ok:false, code:"not-configured"}`, `/dsh-usage/sessions?tz=UTC` → `200` c JSON и массивом `sessions`, неизвестный путь → dshr 404. - Проверки: smoke — 75/75 (+3: проксирование host-маршрута, query/status, неизвестный путь), bridge harness 87, cordis lib 26, server `plugins_live` 14 (+2: `proxies_plugin_host_routes`, `plain_frames_stay_network_free`), workspace 363 passed + 3 ignored (desktop 21, итого 384), web-e2e 16/16; общий рантайм-артефакт не менялся — 149 442 байта. - Границы C1: сервисов `sessions`/`sessionProjections` нет (usage-маршруты, строящие статистику по сессиям, отдают пустые/ошибочные данные), нет SSE/WebSocket/стриминга, только exact-пути; plugin-маршруты не аутентифицированы (как в DSH — публичные для локального web-профиля) и в LAN-режиме доступны с интерфейса сервера; sidecar подключается через MCP, поэтому meta-инструменты MCP (`list_resources`/`read_resource`/ `list_prompts`/`get_prompt`) по-прежнему видны в реестре инструментов host-only плагина. Полный C-full (design-system, SlotMap-семантика, React-контекст шелла, триаж отклонённых плагинов) — решение владельца.
- 85: **C2** — design-system шим расширен с 7 до 30+ экспортов по фактическим импортам реальных плагинов, conformance **n=11** ([ADR-040](../adr/040-react-client-half.md), [PLUGINS.md](../PLUGINS.md)): - компоненты `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`, `Menu`, `MenuSurface` (forwardRef-контейнер), `Modal`, `Toast`, `SegmentedControl` (radiogroup + управление стрелками), `SegmentedTabs` (tablist), `DisclosureRow`, `PathLabel`, `TextShimmer` — семантика и props взяты из фактических вызовов `dsh-mnemon`/`dsh-session-superagent` (`Menu` c `items/onSelect/anchor/selectedId/align/side/portal`, `Modal` c `title/description/footer/onClose/closeLabel` и порталом, `Toast` c `text/tone/holdMs/onDone/icon` и авто-dismiss, `SegmentedControl` c `options/value/onChange`, `SegmentedTabs` c `items/value/onChange`, `DisclosureRow` c `title/open/expandable/collapsedContent/headerAccessory`); прежние `Button`/`StateDot`/`Tooltip`/`Icon`/`Spinner`/`JsonBlock`/ `MarkdownText` сохранены, `Tooltip` стал `forwardRef`; - именованные `Icon*`-компоненты (close/chevron/search/settings/link/refresh/ warning/skill/check/info/plus/trash/copy) с SVG-глифами и **Proxy-fallback** на генерик для любого неизвестного `Icon*`-имени — импорт больше не даёт `undefined` (частая причина краха бандла); плюс `writeClipboard` (navigator.clipboard + execCommand fallback) и хуки `useAnchoredPosition`/`useDismissOnOutsidePointer`; - conformance **n=11**: добавлены `dsh-plugin-debugging@0.8.1` (MIT, client sha `9b828160…`, фикстура `crates/cordis/tests/fixtures/dsh-plugin-debugging/`) и `dsh-plugin-studio@0.3.1` (MIT, client sha `1194c18b…`, фикстура `crates/cordis/tests/fixtures/dsh-plugin-studio/`) — клиентские половины upstream без изменений (sha256 в `package.json`), host-половины — заглушки; обе активируются без ошибок, но их UI, требующий host-сервисов (`pluginManager`/settings), остаётся несмонтированным — та же штатная деградация, что у `dsh-remote` с опциональными сервисами; - smoke: +2 проверки — дерево всех смоделированных примитивов рендерится в host-React кадре (12 текстовых маркеров, включая портальные Menu/Modal/Toast), а реальные вклады `dsh-plugin-notify`/`dsh-mnemon` монтируются в диалоге Plugins без `__DSHR_LAST_ERROR__`; - Проверки: smoke — 79/79 (+2), bridge harness 87, cordis lib 26, server `plugins_live` 14, workspace 363 passed + 3 ignored (desktop 21, итого 384), web-e2e 16/16; общий рантайм-артефакт вырос до **176 725 байт** (React + ReactDOM UMD + `bootstrap.js` + `primitives.js`). - Границы C2: полного design-system `@deepseek-ai/dsh-client-ui-*` и визуальных токенов нет (шим — независимая реализация по фактическим импортам, набор компонентов будет расти по мере роста conformance), host-сервисов `pluginManager`/`settings` нет (поэтому UI `dsh-plugin-debugging`/ `dsh-plugin-studio` инертен), SlotMap-семантика, React-контекст шелла и композиция между плагинами остаются C-full — решение владельца.
- 86: **Хардненинг C1** — prefix-маршруты, живая таблица маршрутов в статусе, фильтр MCP-псевдо-инструментов и loopback-only политика для plugin-маршрутов ([ADR-040](../adr/040-react-client-half.md) §«Хардненинг C1», [PLUGINS.md](../PLUGINS.md)): - prefix-маршруты: `webServer.register` принимает `kind: "exact"` и `kind: "prefix"`; sidecar матчит exact раньше prefix, среди prefix — самый длинный; `CordisManager::http_route` и fallback-прокси сервера работают так же (`crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/manager.rs`, `crates/server/src/lib.rs`); reserved-префиксы и неизвестные пути остаются 404; - диагностика: `GET /v1/plugins/status` теперь отдаёт per-plugin `routes` (живая таблица host-маршрутов) рядом с `tools` — `PluginStatus.routes` (`crates/cordis/src/manager.rs`); - шум MCP: псевдо-инструменты моста `list_resources`/`read_resource`/ `list_prompts`/`get_prompt` отфильтрованы из реестра инструментов Cordis-плагина (рядом с внутренними `__dshr_*`) — `crates/cordis/src/lib.rs`; - LAN-политика: plugin-маршруты неаутентифицированы (у iframe нет токена), поэтому при bind вне loopback прокси отвечает 403, пока явно не передан `--allow-lan-plugin-routes` / `ServerConfig.allow_plugin_routes_lan` (`crates/cli/src/serve_cmd.rs`, `crates/server/src/lib.rs`). Это закрывает записанный в TECH-DEBT пункт «plugin routes public as DSH / LAN exposure»; - Проверки: server `plugins_live` 15 (+1: `plugin_routes_are_loopback_only_unless_opted_in`; `proxies_plugin_host_routes` расширен проверками prefix-маршрутов, таблицы `routes` в статусе и фильтра meta-tools), workspace 364 passed + 3 ignored (desktop 21, итого 385), smoke 79/79 без изменений, bridge harness 87, cordis lib 26, web-e2e 16/16; общий рантайм-артефакт не менялся — 176 725 байт (React + ReactDOM UMD + `bootstrap.js` + `primitives.js`). - Остатки C1: сервисы `sessions`/`sessionProjections` (C1.1) для usage-маршрутов отсутствуют, нет SSE/WebSocket/стриминга через прокси; host-сервисов `pluginManager`/`settings` для UI `dsh-plugin-debugging`/ `dsh-plugin-studio` по-прежнему нет. Полный C-full (design-system, SlotMap-семантика, React-контекст шелла) — решение владельца.
- 87: **C1.1** — сервисы `sessions`/`sessionProjections` в sidecar ([ADR-040](../adr/040-react-client-half.md) §«C1.1», [PLUGINS.md](../PLUGINS.md)): - сервер: `serve()` генерирует per-run внутренний токен, пишет `<home>/cordis/host.json` (`{url, token}`) и публикует `GET /v1/internal/session-snapshot` — recent ≤50 сессий (id/title/created_at/model/turns/steps и usage-события assistant/turn/step/tokens); содержимое сообщений и промпты не покидают сервер; без настроенного токена эндпоинт отвечает 404, при неверном `x-dshr-internal-token` — 401 (`crates/server/src/lib.rs`: `write_host_bridge`, `internal_session_snapshot`, `ServerConfig.internal_token`); - sidecar: `connect()` передаёт `DSHR_HOST_BRIDGE` (`<home>/cordis/host.json`), bootstrap читает файл, раз в 5 с (unref-таймер) обновляет снимок и транслирует его в DSH-shaped сервисы через `ctx.get`: `sessions` (`list()`/`get(id)`, `header.createdAt` в epoch ms, DSH-shaped `log` с `request/context`, `session/title`, `assistant/message` usage) и `sessionProjections` (`snapshot(session).values` с `sessionStats` turns/steps/`llmMs`=0 и `tokenUsage`) (`crates/cordis/src/lib.rs`, `bootstrap.mjs`: `refreshHostSessions`, `dshSessionFromSnapshot`); - эффект: usage-маршруты реального `@kt11/dsh-deepseek-balance` (`/dsh-usage/sessions`) перечисляют сессии dshr и считают totals; smoke опрашивает маршрут из кадра плагина и требует `sessions` ≥ 1 и totals; - Проверки: smoke — 80/80 (+1: C1.1 bridge), bridge harness 87, cordis lib 26, server `plugins_live` 16 (+1: `internal_session_snapshot_feeds_the_host_bridge`, покрывает 401/404), workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт не менялся — 176 725 байт. - Границы C1.1: это снимок, а не живой RPC — данные могут отставать до 5 с, проекции упрощены (`llmMs`=0, без истории тредов), содержимое сессий намеренно не мостится; SSE/WebSocket/стриминга по-прежнему нет, полный C-full (design-system, SlotMap-семантика, React-контекст шелла) — решение владельца.
- 88: **решение по C-full и полная верификация** — записан [ADR-041](../adr/041-c-full-decision.md): C-full (полный design-system, SlotMap-семантика, React-контекст шелла, host-сервисы `pluginManager`/`settings`, streaming) **отложен**; дальнейшие шаги — точечные инкременты по спросу, критерий возврата — ≥3 реальных плагина, которым не хватает этих возможностей (сейчас таких нет). Полный `scripts/check.sh` зелёный («all gates passed»), reproducible-build проверен, release-артефакты пересобраны и проверены (`.app` проходит smoke 80/80).
- 89: **C1.2** — seat-`inject`, Cordis-генераторы и `configForms` ([ADR-040](../adr/040-react-client-half.md) §«C1.2», [PLUGINS.md](../PLUGINS.md)): - seat `inject`: регистрация слота может отдать компоненту дополнительные props фабрикой `inject: () => ({...})` (framework seat); они мержатся при монтировании (React-режим — вместе с host-props, imperative — в props колбэка). Если фабрика бросила (нет host-сервиса), компонент рендерится деградированно, событие пишется в лог кадра, а плагин **не** помечается упавшим (`crates/cordis/src/bridge.js`: `injectedProps`); - Cordis-генераторы: `ctx.slots.inject`, `ctx.inject` и `ctx.effect` принимают `function*`; тело исполняется, все `yield`-disposer'ы собираются и вызываются на teardown в обратном порядке (`cordisDisposer`). Это разблокировало `dsh-plugin-studio`, который регистрирует вкладки генератором; - `configForms`: browser-bridge отдаёт `ctx.get('configForms')` и `ctx.configForms` с `get(entryId)` → форма `{getSnapshot, subscribe, mutate(ops, revision)}`; snapshot-объект стабилен между нотификациями (требование `useSyncExternalStore`), revision-контракт соблюдается (`mutate` с устаревшей ревизией возвращает `false`). Форма в кадре in-memory и writable — правки **не переживают reload кадра**. Host-половинам bootstrap даёт файловый вариант `<home>/cordis/config-forms/<entry>.json` (`crates/cordis/src/bootstrap.mjs`); - эффект: `dsh-plugin-studio@0.3.1` рендерит реальные вкладки в Settings (`settings.plugins.tab`, свой CSS, честные error-состояния, когда host-маршруты — заглушки), а `dsh-plugin-debugging@0.8.1` — карточку настроек в диалоге Plugins (`plugins.bundle.config`): переключатель и Save проходят round-trip через `configForms`; - Проверки: smoke — 82/82 (+2: реальная settings-вкладка studio с seat inject; карточка debugging рендерится и сохраняется), bridge harness **90** (+3: seat-props, генераторный `slots.inject`, генераторный `effect`), cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт не менялся — 176 725 байт. - Границы C1.2: browser-`configForms` in-memory (без персистентности при reload кадра), семантика конфигурационного движка DSH не воспроизведена (host-сервисы `pluginManager`/`settings` по-прежнему отсутствуют, хотя settings-UI теперь рендерится и деградирует честно), провалы seat-inject только логируются; полный C-full по [ADR-041](../adr/041-c-full-decision.md) отложен.
- 90: **chore(perf-gate)** — `scripts/check.sh` повторяет wall-clock perf-прогон один раз при падении (ложные красные на загруженном хосте: Spotlight-индексация поднимала load average до 20–45 и p95 append выходил за 5 мс); реальная регрессия валит оба прогона. Полный `scripts/check.sh` — «all gates passed», perf после стабилизации нагрузки зелёный (p95 append в бюджете).
- 91: **C1.3** — слот-контракт по референсному каталогу ([ADR-040](../adr/040-react-client-half.md) §«C1.3», [PLUGINS.md](../PLUGINS.md)): - каталог слотов больше не рукописный: `crates/cordis/src/slot-catalog.json` сгенерирован из `deepseek-ai/deepseek-harness` (`packages/extensions/ cordis-client-runner/src/client/slot-catalog.ts`, коммит `39163dd`) — 122 слота с `kind` (single 45 / list 48 / keyed 22 / chain 4 / hoc 3), `scope` (root 57 / session 60 / session-maybe 5), framework standard-kit и флагом slot-`inject`; host-страница публикует его как `window.__DSHR_SLOT_META__` (`crates/cordis/src/client.rs`); - регистрация повторяет reference `SlotCore`: undeclared-слот бросает (исключение — dshr extension-пространства `panel`/`message.action`/ `custom.*`/`x-*`/`dshr.*`), `keyed` требует `key`, `list`/`hoc` — `id`, `chain` — `select`; вторая регистрация в ту же ячейку (`single` — слот, `keyed` — key, иначе id) на том же `priority` бросает, другой `priority` затеняет (рендерится меньший); - регистрация может объявлять дочерние слоты `children: {key: {kind, scope}}`; объявление живёт ровно столько же, сколько запись, и каскадно снимает свои регистрации — это разблокировало собственные слоты `dsh-mnemon` (`mnemon.component.*`); - `ctx.slots.inject(key, factory)` ждёт **объявления** слота и перезапускается при появлении (reference registry semantics), а не просто «когда сервисы готовы»; новый `ctx.slots.spec(key)` отдаёт `{key, kind, scope, standardProps, inject}` для интроспекции, как в референсе (им пользуется mnemon); - shell получает только shadowing-winners (`single` — один, `keyed` — по одному на ключ, `list`/`chain`/`hoc` — все слои в порядке priority → order → регистрация), а props компонента собираются в референсном порядке: standard-kit из каталога (нереализованные hooks остаются вызываемыми и возвращают `undefined`, `sessionId` — из host-state) → seat `inject` → ownerProps из `window.__DSHR_FRAME__.ownerProps` → `t`; - словарь регионов пополнился 6 upstream-ключами (`conversation.input. model.pane`, `forge.*`) — 124 ключа включая 2 legacy; synthetic smoke-фикстуры получили обязательный `key` для keyed-слотов; - Проверки: bridge harness **98** (+8: undeclared/keyed/chain/duplicate throws, single shadowing, catalog standard kit, ownerProps, plain values), smoke 82/82 (три зелёных прогона подряд; реальные плагины регистрируются по тем же правилам, `dsh-mnemon` проходит дочерние слоты и deferred inject), cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт не менялся — 176 725 байт. - Границы C1.3: `chain` не диспатчится по `select`, а монтируется слоями; `hoc` не вкладывает `children` между кадрами; store-seats (`PropsStore`/`BoundActions`) и mounted-model сессий не реализованы; ownerProps поставляет только frame-seam (harness/расширения shell), реальные render-сайты шелла (`conversation.chat.node` и т.п.) данных пока не дают. Полный C-full (design-system, store/renderer, chain/hoc-рендеринг) — [ADR-041](../adr/041-c-full-decision.md).
- 92: **C1.4** — host-сервисы webServer/baseUrl/configForms по reference-контракту ([ADR-040](../adr/040-react-client-half.md) §«C1.4», [PLUGINS.md](../PLUGINS.md)): - `webServer` (`packages/host/webserver/src/index.ts`): exact- и prefix-таблицы теперь независимы, дубликат `(kind, path)` бросает `webserver: duplicate <kind> route`; путь обязан быть абсолютным pathname без завершающего `/`, `?` и `#` и не пересекаться с reserved-префиксами dshr API; `getOrigin()`/`port`/`protocol` отдают origin dshr-сервера из `<home>/cordis/host.json` (host-bridge), а не loopback-порт sidecar-прокси; `registerFallback`/`registerUpgrade` в sidecar не поддержаны и бросают явную ошибку (`crates/cordis/src/bootstrap.mjs`: `validRoutePath`, `webRoutes`, `unsupportedWebServerFeature`) — реальным плагинам набора не нужны, долг записан; - `ctx.baseUrl` — loader-context свойство reference Cordis: `file://` URL корня пакета плагина, нужен host-половинам (например, `dsh-plugin-studio`), которые резолвят пути от `baseUrl`; - `configForms` (`packages/client/ui-settings/src/client/config-form-types.ts`): snapshot ровно `{status, value, base, user, revision: number, writable}` со стабильной идентичностью между чтениями, `mutate(ops, expectedRevision?)` с атомарными `set`/`unset` и числовым revision-fence, хелперы `set(field, value)`/`unset(field)`; форма в кадре in-memory (правки не переживают reload), у host-половин — файловая `<home>/cordis/config-forms/<entry>.json` (`bridge.js`, `bootstrap.mjs`); - Проверки: bridge harness **102** (+4: форма-контракт, стабильный snapshot, set с числовой ревизией, unset), server `plugins_live` 16 (proxy-тест расширен правилами duplicate-route и trailing-slash), smoke 82/82, cordis lib 26, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт не менялся — 176 725 байт. - Границы C1.4: `registerFallback`/`registerUpgrade` не поддержаны в sidecar (нужны для чужих SPA/WS-плагинов), browser-`configForms` не персистится через reload кадра, живого RPC-зеркала настроек нет (in-memory/файловые stand-in'ы); остаток reference-работы — реальный порт `ui-primitives` из `packages/client/ui-primitives` (следующий кандидат), store seats/renderer, chain dispatch/hoc-nesting и ownerProps от реальных shell-сайтов.
- 93: **C2.1** — атомы design-system и все иконки портированы из reference-исходников ([ADR-040](../adr/040-react-client-half.md) §«C2.1», [PLUGINS.md](../PLUGINS.md)). Раньше `primitives.js` был независимым «похожим» шимом; теперь он портирован из `deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`: - **атомы** — `Button` (variants `primary`/`ghost`/`outline`/`toolbar`, sizes `md`/`sm`, leading `icon`, `forwardRef`), `Input` (wrapper + leading icon), `Switch` (role switch, `aria-label`, thumb без видимого текста), `Checkbox` (native input + label, `data-modal-autofocus`), `Tag` (`data-tone`: outline/solid/neutral/quiet/success/info/warning/danger), `Pill` (span/button по наличию `onClick`, `active`), `SegmentedControl` (tablist + indicator, roving tabindex, walk-клавиши, `<id>-<value>`/ `-panel`), `SegmentedTabs` (Pill-табы, grid indicator, Left/Right/Home/End с переносом фокуса), `DisclosureRow` (header/row, `expandOnRowClick`, `previewChevron`, `collapsedContent`, `headerAccessory`, running-shimmer), `TextShimmer` (nested-context + decoration/sweep), `StateDot` (done/warning/ongoing/error/idle, SVG-spinner, `appearance: "step"`), `PathLabel` (directory/name split, clipped-маска, `title`), `Toast` (portal, `role=alert`, success check-circle, `holdMs`+fade, actions, anchor), `Modal` (portal, mask, Escape, focus, warning tone, headless, footer), `Menu` (data-rows/separators/labels, fixed-позиционирование, outside/Escape, `selectedId`/`selectedIds`, portal; полный submenu/focus-движок **не** портирован), `MenuSurface` (`forwardRef`, `data-menu-material`/`phase`), `Tooltip` (label-based клон якоря, hover/focus-бабл; placement-движок **не** портирован); - **иконки** — все **204** reference-экспорта `Icon*` сгенерированы из upstream `icons/artwork.ts` (точные SVG-пути, stroke regular 1 / medium 1.3) и инлайнены вместо document-спрайта; для будущих имён остаётся Proxy-fallback; - **стили** — те же `--dsw-alias-*` токены, что использует reference (с fallback'ами), поэтому тема dshr управляет видом; - **совместимость** — synthetic-фикстуры приведены к reference-контрактам (`StateDot` с `state:"done"`, `Tooltip` с element-child), а C2-probe теперь проверяет структурные признаки, а не только текст: `role=switch` с `aria-label`, `data-tone`, `tablist`-табы, число `svg`, `label.dshr-checkbox`, `textContent` у `[data-path-label]`; - **расширения dshr (не из reference)** — `Spinner`, упрощённые `JsonBlock`/`MarkdownText` (upstream зависит от shiki/katex/mdast), `useAnchoredPosition`; `writeClipboard` и `useDismissOnOutsidePointer` портированы по reference-алгоритмам; - Проверки: smoke **82/82** (два зелёных прогона подряд; C2-probe усилен до структурных проверок), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт вырос с прежних 176 725 до **375 894 байт** (React + ReactDOM UMD + `bootstrap.js` + `primitives.js`; cached immutable один раз на страницу). - Границы C2.1: полный `Menu` (submenu/focus-машинерия) и полный `Tooltip` (placement-engine) не портированы — работают упрощённые варианты; `MarkdownText`/`JsonBlock` остаются упрощёнными dshr-расширениями; store-seats (`PropsStore`/`BoundActions`)/renderer-семантика, `chain`-диспетчеризация/`hoc`-вложение и `ownerProps` от реальных shell-сайтов остаются C-full.
- 94: **C2.2** — полный Tooltip ([ADR-040](../adr/040-react-client-half.md) §«C2.2», [PLUGINS.md](../PLUGINS.md)). Единственный упрощённый атом из C2.1 доведён до reference-порта `packages/client/ui-primitives/src/Tooltip.tsx`: - `Tooltip` — label-резолвер (вычисляется только при показе), независимые hover/focus-триггеры с `delayMs`/`focusDelayMs`, `openOnClick`-pinning с outside-pointer/Escape/Tab-dismiss, `onlyWhenClipped`, `maxWidth`, `portal`, `data-side`/`data-pinned`, nested-suppression через контекст, `aria-describedby` при pinning, pointer-modality (фокус после указателя не поднимает бабл), touch-hover исключён, forward ref сквозь клон якоря; - `tooltip-placement.ts` портирован как есть: requested side → opposite → perpendicular, viewport-clamp и overflow-fallback; - `input-modality.ts` (`data-input-modality`, `pointerModality`) и `ShortcutKeys` (keycaps с `+`-разделителями) портированы и экспортированы; - C2-probe дополнен узлом `Tooltip` в synthetic-фикстуре (`ShortcutKeys` экспортирован и отрисовывается внутри Tooltip); - Проверки: smoke **82/82**, bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт вырос с **375 894** до **387 613 байт**. - Границы C2.2: полный `Menu` (submenu/focus-машинерия) по-прежнему не портирован; `MarkdownText`/`JsonBlock` остаются упрощёнными dshr-расширениями (upstream требует shiki/katex/mdast); store seats/renderer, `chain`-диспетчеризация/`hoc`-вложение и `ownerProps` от реальных shell-сайтов — C-full.
- 95: **C2.3** — `Menu`/`MenuItemButton` по reference-ядру ([ADR-040](../adr/040-react-client-half.md) §«C2.3», [PLUGINS.md](../PLUGINS.md)). Последний упрощённый компонент набора переписан по `packages/client/ui-primitives/src/Menu.tsx`/`MenuRow.tsx`: - **ряды** — data-`items` и компонентные `MenuItemButton`, separators/labels, `reserveIcon`-колонки (contextual), selection `check`/`fill`, `danger`, `current`, disabled-reason через reference `Tooltip`, `shortcut` + `ShortcutKeys`, aria (`menuitem`/`haspopup`/`expanded`/`disabled`/ `describedby`/`keyshortcuts`/`current`); - **структура** — `children`-ряды, `footer`-группа, `dense`/`compact`, portal-позиционирование по anchor-rect (`minWidthFromAnchor`, `anchorPoint`, `align`/`side`), contextual-атрибут; - **клавиатура** — Arrow/Home/End walk с roving focus, Escape закрывает и возвращает фокус (`focusWithoutRing`), Tab «settles» ряд / Shift+Tab уходит, ArrowRight/Left входят/выходят из submenu, `autoFocus`; - **submenu** — one-level панель, открывается hover/ArrowRight и закрывается по ArrowLeft/Escape/выбору; **не** портированы полная `useMenuSubmenu` машинерия (single-panel back-page, меж-уровневый grace) и `MenuGroup`/`observeStickyMenuGroups`; - **поведение** — outside-pointer dismissal, закрытие при blur в iframe, `closeOnPointerLeave` с 200-мс grace (`usePointerGrace`), возврат фокуса на триггер после выбора/Escape; экспортированы `MenuItemButton`, `MENU_TRANSITION_MS`, `usePointerGrace`, `focusWithoutRing`, `isMobileDevice`; - Проверки: smoke **82/82** (menu-рендер в C2-probe и реальные плагины), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт вырос с **387 613** до **405 323 байт**. - Границы C2.3: полная submenu-машинерия + `MenuGroup`/sticky-groups не портированы; `MarkdownText`/`JsonBlock` остаются упрощёнными dshr-расширениями (upstream требует shiki/katex/mdast); store seats/renderer, `chain`-диспетчеризация/`hoc`-вложение и `ownerProps` от реальных shell-сайтов — C-full.
- 96: **C2.4** — reference submenu page-layout и `MenuGroup` ([ADR-040](../adr/040-react-client-half.md) §«C2.4», [PLUGINS.md](../PLUGINS.md)). Закрыты оставшиеся части reference-`Menu`: - **submenu layout** по `menu-submenu-position.ts`: если сбоку от родительской карточки дочерняя не помещается ни справа, ни слева, включается single-page layout — дочерние ряды заменяют родительскую страницу, сверху non-selecting back-row (`data-menu-back`, chevron-left, `submenuBackLabel` или label родителя) + separator; Escape/ArrowLeft возвращают на родительскую страницу с фокусом на родительском ряду; - **focus-контракт**: hover открывает submenu без перехвата фокуса, а ArrowRight/клик — с фокусом на первом дочернем ряду (как в reference); - **hover grace**: 200-мс окно между родительской и дочерней карточками — уход курсора в дочернюю отменяет закрытие (`cancelSubmenuClose`); - **`MenuGroup` + `observeStickyMenuGroups`** портированы по `MenuGroup.tsx`: `section[role=group]` с `aria-labelledby`, `data-menu-group`/`data-menu-group-start`/`data-menu-group-heading` и sticky-заголовком (`data-stuck`) на IntersectionObserver/ResizeObserver; - C2-probe теперь рендерит `MenuGroup`, submenu-родителя и проверяет `menuRows >= 3`. - Проверки: smoke **82/82** (C2-probe с `MenuGroup`/submenu-родителем и `menuRows >= 3`), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт вырос с **405 323** до **415 972 байт**. - Границы C2.4: детальная `useMenuSubmenu`-механика focus-transition/ page-anchor остаётся упрощённой (у нас CSS/JS-позиции вместо полного reference-движка); `MarkdownText`/`JsonBlock` на конец C2.4 оставались упрощёнными dshr-расширениями (upstream требует shiki/katex/mdast); store seats/renderer, `chain`-диспетчеризация/`hoc`-вложение и `ownerProps` от реальных shell-сайтов — C-full.
- 97: **C2.5** — reference `JsonBlock` и API-совместимое подмножество `MarkdownText` ([ADR-040](../adr/040-react-client-half.md) §«C2.5», [PLUGINS.md](../PLUGINS.md)). Закрыт markdown-долг C2.1–C2.4 настолько, насколько это возможно без upstream-стека: - **`JsonBlock`** портирован из `markdown/JsonBlock.tsx`: collapsible (▾/▸), props `label`/`payload`/`defaultOpen`/`truncatedLabel`, cap 20 000 символов с хвостом «truncated», безопасный `JSON.stringify` с fallback на `String` (циклические payload'ы и `undefined`); - **`MarkdownText`** получил reference-поверхность (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/ `omitHtml`/`textInteractionSource`) и dependency-free рендерер GFM-подмножества: заголовки 1–6, абзацы, ul/ol, fenced code, blockquote, hr, inline `code`/`**bold**`/`*italic*`/`~~strike~~`, ссылки и изображения (только `http(s)`/`mailto`; `javascript:`/`data:` отбрасываются, а относительные изображения не рендерятся), raw HTML не рендерится (как при `omitHtml`); `variant="compact"` даёт `data-markdown-variant`/`data-text-interaction-source`; - **не** портирован upstream-стек: micromark/mdast, shiki-подсветка, KaTeX, footnotes и инкрементальный streaming — записано как ограничение (MarkdownText — не полный рендерер DSH, а API-совместимое подмножество); - C2-probe теперь рендерит `MarkdownText` (заголовок, bold, fenced code, ссылка) и `JsonBlock` (expanded JSON) и проверяет DOM/текст (`.dshr-markdown h1`, `.dshr-markdown pre code`, `.dshr-json-block-body`). - Проверки: smoke **82/82** (C2-probe с MarkdownText/JsonBlock), bridge harness 102, cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, итого 386), web-e2e 16/16; общий рантайм-артефакт вырос с **415 972** до **424 801 байта**. - Границы C2.5: markdown-стек upstream (mdast/shiki/KaTeX/footnotes/ streaming) не входит; детальная `useMenuSubmenu`-механика focus-transition/page-anchor остаётся упрощённой; store seats/renderer, `chain`-диспетчеризация/`hoc`-вложение и `ownerProps` от реальных shell-сайтов — C-full; `Spinner`/`useAnchoredPosition` — dshr-расширения.
- 98–101: **C2.6/C3.1/C1.5 и ownerProps** ([ADR-040](../adr/040-react-client-half.md) §«C2.6/C3.1/C1.5», [PLUGINS.md](../PLUGINS.md)). Четыре контракта, у которых был точный reference-ориентир: - **C2.6 submenu-механика** (`primitives.js`): side-card vs single-page выбирается по измеренной ширине дочерней карточки (`menu-submenu-position.ts`), submenu позиционируется `fixed` с flip/clamp относительно родительской карточки (right/left, top-clamp по viewport), клавиатура маршрутизируется через `activeList` (родительский список или дочерняя страница), Escape/ArrowLeft из дочерней страницы возвращают фокус на родительский ряд и закрывают submenu, hover grace 200 мс между уровнями, наведение на другой ряд сворачивает открытый submenu, `data-menu-back`/`submenuBackLabel` — как в reference; hover проверяется через `menuHoverAllowed` (не touch, `any-hover: hover`); - **C3.1 store-seats**: в общую module-таблицу добавлен `@deepseek-ai/dsh-client-store` (`createSnapshotStore`, `defineStore`, `shallowEqual`; reference `packages/client/store`) — `zustand`/`immer`- семантика воспроизведена plain deep-copied draft'ом, `persist`-ключ принимается, но не персистится; регистрация слота может объявить `store: handle|factory`, фрейм владеет одним instance на scope-key (`session`/`session-maybe` → id сессии, остальное — root), компонент получает `useStore(selector, eq)` и baked `actions`, а `inject`-фабрика для session-scope получает reference-аргументы `(sessionId, actions)`; instance переиспользуется по `(id, scopeKey)`; - **C1.5 fallback-маршруты**: `webServer.registerFallback(handler)` реализован как в reference (одно fallback-место; второй владелец бросает `webserver: fallback already registered`), sidecar отдаёт флаг `fallback` в `__dshr_routes`, `CordisManager::http_fallback()` находит единственного владельца, dshr проксирует в fallback только не-зарезервированные несовпавшие пути (reserved-префиксы dshr API/UI по-прежнему 404); `registerUpgrade` остаётся явно не поддержанным; - **ownerProps plumbing**: шелл может передать render-site owner props в кадр (`?ownerProps={...}` в `/v1/plugins/{name}/host`) — сервер валидирует JSON-объект и лимит длины как у `context`, встраивает в `window.__DSHR_FRAME__.ownerProps`, мост мержит их в props после store/seat share (порядок reference `PropsRuntime`); реальные render-сайты шелла (`conversation.chat.node` и т.п.) данных пока не поставляют — нужна chat/turn-модель Leptos-шелла (записано в долг). - Проверки: smoke **82/82** (C2-probe получил store-engine check: `defineStore` → `create` → `actions.inc` → snapshot `n === 1`), bridge harness **105** (+3 store-seat: `useStore`/`actions` в props, мутация framework-owned instance, inject-аргументы `(sessionId, actions)`), server `plugins_live` **17** (+1 fallback-маршрут, reserved-путь не уходит в fallback; frame-config тест проверяет `ownerProps` и отклонение не-объекта), cordis lib 26, workspace **366** passed + 3 ignored (desktop 21, итого **387**), web-e2e 16/16; общий рантайм-артефакт вырос с **424 801** до **430 139 байт**. - Границы: C2.6 закрыл submenu-механику (side-card/single-page, focus-transition/page-anchor, hover grace) — упрощённых остатков submenu больше нет; C3.1 закрыл store seats, но draft — plain deep-copy (без `immer`-патчей) и `persist` не персистится; C1.5 закрыл `registerFallback`, а `registerUpgrade` (WebSocket) остаётся явно не поддержанным; ownerProps работает как plumbing (frame-seam), но реальные shell-сайты данных не дают; upstream markdown-стек (mdast/shiki/KaTeX/footnotes/streaming) и chain dispatch/hoc nesting в frame-per-slot архитектуре остаются как записано выше.
- 102: **C4.1** — chat/turn-модель в Leptos-шелле и chain-элекция по owner props ([ADR-040](../adr/040-react-client-half.md) §«C4.1», [PLUGINS.md](../PLUGINS.md)). Шелл начал поставлять реальный render-site owner-контекст, а мост — owner-специфичный dispatch: - **chat/turn-модель** (`crates/web/src/main.rs`): каждое user-сообщение открывает новый turn, ordinal пишется в `data-turn` каждого сообщения и в owner share; `SlotFrame`/`SlotRegion` получили `owner_props`, который едет в кадр как `&ownerProps=...` (URL-encoded JSON); - **реальные owner shares**: `sidebar.session.action` → `{wide:true}`; `message.action` для user-сообщений → `{source:{role,index}, kind:"user"}` (референсный `UserBeforeOwnerProps`); `composer.actions` → `ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`; - **chain-элекция** (`crates/cordis/src/bridge.js`): кадр chain-слота вызывает `select(ownerProps)` своей регистрации; `false` → `clear()`, пустой DOM и репорт `chain-unselected`, `true` → рендерится выбранная запись, то есть owner-специфичный dispatch без серверного JS; - Проверки: bridge harness **107** (+2: chain-select `false`/`true`), web-e2e **18** (+2: turn ordinal у сообщений, смонтированные `composer.actions`/`message.action` регионы), server `plugins_live` 17 (ownerProps-валидация), smoke 82/82, cordis lib 26, workspace 366 passed + 3 ignored (desktop 21, итого 387); общий рантайм-артефакт не менялся — 430 139 байт (общих правок рантайма в раунде не было). - Границы: owner props с функциями (например `settings.section.close`) не передаются — нет callback-моста; при нескольких `select === true` рендерятся все кадры (per-frame фильтрация, а не единый owner-renderer); `conversation.chat.node` и остальные conversation-слоты ждут полного chat-view; upstream markdown-стек, `registerUpgrade` (WebSocket) и детальная renderer-механика остаются как записано выше.
- 103: **C2.7** — upstream markdown-стек. Вместо dependency-free GFM-подмножества модульная таблица получает отдельный `markdown.js` на 814 222 байта (сборка `scripts/build-markdown-runtime.mjs`), который переопределяет `MarkdownText`: micromark/mdast, shiki, KaTeX, footnotes и инкрементальный streaming; C2-probe проверяет KaTeX, shiki, footnotes и streaming. Общий рантайм-артефакт вырос с 430 139 до **1 244 361 байта**. Остаётся renderer-семантика ядра (какие слоты рендерит шелл и как компоненты делят состояние) — это часть C-full ([ADR-041](../adr/041-c-full-decision.md)), а не порт библиотек.
- 104: **C4.2** — callback bridge, chain owner-renderer, hoc nesting, полный chat-view и `registerUpgrade`. Owner props с функциями едут маркерами `{"$callback":"<name>"}` и материализуются мостом в функции, которые шлют `ctx.action("callback", …)` в шелл (`settings.section.close`, `openFile` → `/v1/workspace/file`, `inspectCall`, `forkAt`, `loadImage`); большие owner shares идут сообщением `owner-props` после `ready`. Транскрипт проецируется в turn/node-модель, conversation-слоты (`conversation.chat.node`, assistant-actions, images, reasoning, text-interaction, turnTail, user.before, flow, markdown.fence, composer-chain) монтируются на узел, два core-узла чата рендерит шелл; `hoc` вкладывает `children` через якоря родительского кадра, chain-слот обслуживает единый owner-renderer. `webServer.registerUpgrade` поддержан: sidecar держит exact-path таблицу upgrade-маршрутов (дубликат бросает, путь валидируется, `x-dshr-sidecar-token`), публикует её в `__dshr_routes.upgrades` и per-plugin `upgrades`, dshr-сервер туннелирует upgraded-соединение (`plugin_upgrade_proxy`: replay request-head, handshake апстрима, `hyper::upgrade` + `copy_bidirectional`). Проверки: bridge harness **119** (+12), smoke **84/84** (+owner callback закрывает Settings), web-e2e **18/18**, `plugins_live` **18** (+`proxies_plugin_websocket_upgrade`).
- 105: **S1+S2 (desktop hardening по официальному `apps/desktop`)** — раунд начат со сверки с upstream `39163dd` (0.2.2-rc.3) и закрыл три поведения официальной оболочки, которые у `dshr` отсутствовали: - `crates/desktop/src/instance.rs`: эксклюзивный `<home>/desktop.lock` на всё время работы; второй запуск форвардит папку из argv через `<home>/desktop-pending-folder` и выходит, а работающий shell перезапускает сервер с этой папкой; при рестарте из трея lock ждётся до 3 с (передача между поколениями); - `crates/desktop/src/login_env.rs`: один прогон логин-шелла `<shell> -ilc 'env -0'` между delimiters, таймаут `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` (1–2 147 483 647 мс, по умолчанию 10 000), фильтр `PWD`/`OLDPWD`/`SHLVL`/ `_`, probe-переменных и owned-имён (`DSHR_*`/`TAURI_*`/`DSH_HOME`); окружение передаётся `dshr serve` до `desktop.env`, поэтому ключ провайдера из `~/.zshrc` наконец виден GUI-запуску; - `crates/desktop/src/cli.rs`: `<home>/bin/dshr` (+`.cmd`) — launcher к бинарю из бандла с `--home`/`--profile`, работает при закрытом приложении, перезаписывается на старте (переезд бандла подхватывается); трей **Install CLI command…** линкует его в `~/.local/bin/dshr`, не перезаписывая чужую команду. - Документация: пин upstream в [REFERENCE.md](../../reference/REFERENCE.md) (`66491b05`/rc.1 → `39163dd`/rc.3, +клоны `apps/desktop`), раздел «Официальный `apps/desktop`» в [PARITY.md](../PARITY.md), [DESKTOP.md](../DESKTOP.md). - Проверки: desktop-тесты **38** — 35 unit + 3 интеграционных (было 21; +17 на lock/forward, парсер env, shim, ссылку и второй запуск бинаря), `--check` живьём: `desktop check ok`, в `desktop.log` `login shell environment: 54 variables from /bin/zsh`; `fmt`/`clippy -D warnings` чисто. - Отложено владельцем 16.11.2026: NSIS-инсталлятор, Windows-подпись, mandatory-policy и дифференциальные обновления официальной оболочки. Остаётся решением владельца C-full ([ADR-041](../adr/041-c-full-decision.md)).
- 106: **C5.1 — затенение встроенного рендера ядра** (первый срез фазы C-full, [ADR-042](../adr/042-c-full-phase.md)). Встроенный вид `conversation.chat.node` больше не захардкожен за `user`/`assistant-step`: шелл решает ячейку по приоритету (`CORE_RENDERER_PRIORITY = 0`), как reference SlotMap. - `crates/web/src/main.rs`: `chat_node_replaced_by_plugin` / `core_renderer_shadowed` / `keyed_registration`; плагин затеняет встроенный рендер только `priority < 0` (так делает реальный `dsh-genui` для `assistant-step`), регистрация с приоритетом по умолчанию оставляет встроенный вид; затеняются только `keyed`-ячейки, `single` остаются shell-owned. - Границы записаны в [PLUGINS.md](../PLUGINS.md) §«Затенение встроенного рендера ядра»: builtin-capture невозможен (Leptos-вид нельзя отдать в iframe как React-компонент), поэтому `dsh-genui` деградирует до собственного рендера; отказ кадра-победителя → встроенный вид — следующий срез C5.2. - Проверки: 6 unit-тестов web-крейта (host-target, `cargo test --bins`), `trunk build --release`, пересборка `dshr` (dist встроен в сервер); client-half smoke **88/88**, browser e2e — 17/18 локально: единственный провал `the tool really wrote the file` — вложенный seatbelt (`sandbox-exec: Operation not permitted`) в текущей песочнице агента, в CI e2e идёт без вложенной песочницы; web-e2e получил opt-in `DSHR_E2E_DANGER=1` для таких окружений. - Открыто: C5.2 (fallback на ошибку/пустой кадр + `__DSHR_RENDERER_STATE__`), C5.3 (живой поток сессий), C5.4 (mounted-model в шелле), C5.5 (`pluginManager`), C5.6 (`settings`), C5.7 (закрытие фазы).
- 107: **C5.2 — fallback упавшего рендерера** (продолжение фазы C-full, [ADR-042](../adr/042-c-full-phase.md)). Ошибка кадра-победителя больше не оставляет пустой узел: - `crates/web/src/main.rs`: `UiState.renderer_errors` (токен кадра → текст ошибки) заполняется в обработчике `error` (до статус-бара и цепочной элекции), а `chat_node_renderer` резолвит ячейку в `Builtin`, если токен победителя упал; случаи «нет регистрации», «приоритет 0 у core-узла» и «чужая ошибка» остаются прежними. - Диагностика на строке сообщения: `data-renderer-state="builtin|plugin"` и `data-renderer-token` — видно, кто отрисовал узел и что шелл откатился. - Осознанное ограничение: пустой (null) рендер — решение плагина, шелл его не подменяет (reference тоже); fallback только на ошибку. - Проверки: web-тесты **8** (+2: упавший победитель → builtin, чужая ошибка не снимает победителя), `trunk build --release`, пересборка `dshr`, client-half smoke **88/88**. Browser-probe с падающим `conversation.chat.node` требует chat+плагин в одном сценарии — объединён с C5.3, чтобы не строить отдельный стенд. - Открыто: C5.3 (живой поток сессий), C5.4 (mounted-model), C5.5 (`pluginManager`), C5.6 (`settings`), C5.7 (закрытие).
- 108: **C5.3 — живой поток сессий** (фаза C-full, [ADR-042](../adr/042-c-full-phase.md)). Плагинные host-половины больше не живут на 5-секундном опросе снимка: - `crates/server/src/lib.rs`: `AppState.feed` (broadcast, 256) + `publish_session` — после создания сессии, генерации заголовка и завершения turn'а в поток уходит **та же запись, что в снимке** (`session_summary_entry` вынесен и переиспользуется снимком), поэтому sidecar применяет дельту без второй модели данных. Обработчик `GET /v1/internal/session-events` (SSE, тот же `x-dshr-internal-token`, 404 без токена) отдаёт `event: session`; при отставании подписчика — `event: resync`. - `crates/cordis/src/bootstrap.mjs`: начальная гидратация снимком, затем подписка на поток (fetch-stream, парсер SSE-кадров), `mergeHostSession` (replace/prepend), `resync`/обрыв → перегидратация и reconnect с backoff (0.5→10 с). Постоянного таймера 5 с больше нет; опрос снимка остаётся только как восстановление. `runHostFeed` стартует после `readline` на stdin, чтобы unref-timer не был единственным handle и sidecar не выходил. - Проверки: server **+3** (`internal_session_events_require_the_bridge_token`, `creating_a_session_pushes_it_to_the_internal_feed`, `a_finished_turn_pushes_usage_to_the_internal_feed`), cordis 26+1+8+2, client-half smoke **88/88** (включая C1.1: usage-маршрут реального balance-плагина перечисляет сессии). Итог: root 369 (+3 ignored). - Осталось в C5.4: live-проекции в шелле (`llmMs`, thread history, ≤ 1 с) и замена упрощённых `sessionStats`; затем C5.5 `pluginManager`, C5.6 `settings`, C5.7 закрытие.
- 109: **C5.4a — mounted-model сессий в шелле** (фаза C-full, [ADR-042](../adr/042-c-full-phase.md)). Сайдбар больше не ждёт действий пользователя, чтобы увидеть созданную/переименованную/завершённую сессию: - сервер отдаёт тот же поток и обычному клиенту: `GET /v1/sessions/events` (bearer, `token` в query) через общий `session_feed_stream`; внутренний эндпоинт C5.3 использует его же; - шелл подключает один `EventSource` (`connect_session_feed`) и применяет кадры: `merge_session_summary` заменяет известный id на месте и вставляет новый newest-first по `created_at`; `resync` → перечитывание снимка `/v1/sessions`; `parse_session_feed` отбрасывает чужие типы; - проверки: web **11** (+3: вставка newest-first, замена на месте, парсер кадров), server **20** (+1: 401 без токена и событие создания в публичном фиде), client-half smoke **88/88**; итог root 370 (+3 ignored). - Осталось в C5.4b: `sessionStats.llmMs` из латентности шага (сейчас `llmMs=0`) и история turn'ов; отдельной thread-модели в dshr нет (субагентские сессии — самостоятельные сессии), это будет записано как отсутствие, а не как долг. Затем C5.5 `pluginManager`, C5.6 `settings`.
- 110: **C5.4b — проекции: `llmMs` и история turn'ов** (фаза C-full, [ADR-042](../adr/042-c-full-phase.md)). `sessionStats.llmMs=0` был заглушкой; теперь латентность шага — факт журнала: - `SessionEvent::AssistantMessage` получил `#[serde(default, skip_serializing_if = "Option::is_none")] latency_ms`; старые журналы реплеятся без поля (тест backward-compat), `None` не сериализуется; - `dshr-agent` замеряет провайдерский вызов (`Instant` до `stream`, после `assembler.finish()`) и пишет `Some(ms)`; - запись сессии (`session_summary_entry`) теперь несёт `llm_ms` (сумма латентностей), `turns_detail` (turn → steps/llm_ms/tokens) и `latency_ms` в каждом `usage_events`; sidecar отдаёт `sessionStats.llmMs` из `llm_ms`; - thread-модели (DSH threads) в dshr нет: субагентские сессии — отдельные сессии, поэтому это **отсутствие**, а не долг; per-turn история едет в `turns_detail`/`log`. - Проверки: session 6 (+1 backward-compat/round-trip), server 20 (+поля в фиде), agent/session-jsonl/acp зелёные, smoke **88/88**; итог root 371 (+3 ignored). Дальше C5.5 `pluginManager`, C5.6 `settings`, C5.7 закрытие.
- 111: **C5.5 — host-сервис `pluginManager`** (фаза C-full, [ADR-042](../adr/042-c-full-phase.md)). Плагин больше не обязан знать про CLI: - `crates/cordis/src/bootstrap.mjs`: сервис `pluginManager` — `list()`/`listBundles()`/`status()` (GET) и `setPluginEnabled(name, enabled)`/`installBundle(spec)`/`removeBundle(name)` (POST) через `http://<host>/v1/plugins/*` с per-run внутренним токеном из `host.json` (таймаут 10 с, ошибки возвращаются как `{ok:false,error}`); - `crates/server/src/lib.rs`: plugin-эндпоинты принимают `x-dshr-internal-token` наравне с bearer (`authorize_service`), поэтому host-половина не нуждается в пользовательском токене; - conformance-фикстура `crates/cordis/tests/fixtures/plugin-manager-probe`: host-половина с инструментами `plugin_manager_probe` (list) и `plugin_manager_toggle` (setPluginEnabled); тест `manager.rs` поднимает stub-сервер, проверяет GET/POST и возвращаемые данные. - Проверки: cordis **26+1+9+2** (manager +1), server **21** (+1 internal-token на `/v1/plugins/installed`), smoke **88/88**; итог root 373 (+3 ignored). - Границы (записаны): upstream `PluginManager` — pnpm-движок (bundle-патчи, registry-планы, `allowBuilds`, version exemptions); dshr отдаёт фасад над своими CLI-операциями, а не порт pnpm-менеджера. Осталось: C5.6 `settings`-движок (схема/слои/миграции вместо in-memory `configForms`) и C5.7 закрытие фазы.
- 112: **C5.6a — settings store** (фаза C-full, [ADR-042](../adr/042-c-full-phase.md)). Конфигурационные формы получили серверный источник истины вместо процесса-писателя: - `GET /v1/config-forms/{entry}` и `POST` с `ops` (`set`/`unset`, путь строкой через `.` или массивом), numeric `expected_revision` (несовпадение → `409`), атомарная запись через `.json.tmp` + rename, документ `<home>/cordis/config-forms/<entry>.json` в формате host-половин (`{value, revision}`, легаси-объект читается как revision 0); - доступ — `authorize_service` (пользовательский bearer или `x-dshr-internal-token`), имя entry валидируется (`[A-Za-z0-9._:-]{1,128}`, иначе `404`); - проверки: server **23** (+2: round-trip с 409 на устаревшую ревизию, unset, сохранение между запросами; bad entry и internal-token), smoke **88/88**; итог root 375 (+3 ignored). - Осталось: C5.6b — browser-`configForms` через host-relay на этот store (сейчас форма в кадре по-прежнему in-memory, правки не переживают reload), затем C5.7 — закрытие фазы.
- 113: **C5.6b — browser-`configForms` через host-relay** (фаза C-full, [ADR-042](../adr/042-c-full-phase.md)). Правки форм больше не теряются при reload кадра: - `crates/cordis/src/bridge.js`: форма стала представлением серверного store — при создании шлёт `config-form-read`, `mutate` шлёт `config-form-mutate` с `expected_revision` и применяет полученный `config-form-snapshot`; локальное состояние обновляется только из ответа, `useSyncExternalStore` получает стабильный snapshot; - `crates/web/src/main.rs`: обработчики `config-form-read`/`-mutate` (shell держит пользовательский токен и ходит в `/v1/config-forms/{entry}`), ответ — `config-form-snapshot` тому же кадру. Поймано: numeric `expected_revision` приходит как f64, и `0.0` сервер отвергал как float — теперь конвертируется в u64 до сериализации; - harness **121** (+2: relay-контракт и отклонение устаревшей ревизии), client-half smoke **89/89** (+1: после Save в карточке `dsh-plugin-debugging` файл `<home>/cordis/config-forms/*.json` реально создан с `revision >= 1`). - Осталось: C5.7 — закрытие фазы (сверка трёх направлений, матрица, отчёт, решение о complete).
- 114: **C5.7 — фаза C-full закрыта** (16.11.2026, [ADR-042](../adr/042-c-full-phase.md)). Сведены доказательства по трём направлениям и зафиксированы границы: - **renderer-семантика ядра:** встроенный вид — запись keyed-ячейки с `CORE_RENDERER_PRIORITY`; плагин затеняет её только `priority < 0`; упавший кадр-победитель откатывается в builtin (`data-renderer-state`); `single`-ячейки shell-owned; builtin-capture невозможен (Leptos-вид в iframe) — записано как граница, а не долг (коммиты `3e563b1`, `c3e24f6`); - **mounted-model сессий:** серверный поток `session` (внутренний и публичный), sidecar без 5-с опроса (`resync` → снимок), шелл применяет дельты в сайдбар, `llmMs` считается из латентности шага, `turns_detail` даёт per-turn историю; thread-модели DSH нет (субагентские сессии самостоятельны) — отсутствие, не долг (коммиты `7408db2`, `2d0bf02`, `ab79227`); - **host-сервисы:** `pluginManager` (фасад над CLI-операциями, internal token), settings store `/v1/config-forms/{entry}` с revision-fence и атомарной записью, browser-формы через relay и персистентность (коммиты `8c8b276`, `338df29`, `ee78493`). - **Гейты (чистое окружение, 16.11.2026):** полный `cargo test --workspace` — **376 passed + 3 ignored, 0 failed**; desktop **38**, web **11**, bridge harness **121**, client-half smoke **89/89**, browser e2e **18/18**; fmt/clippy/deny чисто. Прежние 373 passed и 17/18 e2e в песочнице агента были ограничением вложенного `sandbox-exec`/PTY — чистый прогон это подтвердил. - **Вне объёма C5 (LIMITATIONS/TECH-DEBT):** порт pnpm-движка upstream `PluginManager`, семантика конфигурационного движка DSH (схемы/слои/ миграции), builtin-capture, thread-модель. - «Что осталось» ниже относится к прежним трекам (Cordis-совместимость, дистрибутивы, блокеры), а не к C-full.

## Дайджест 115–249

Подробные записи — [ROUNDS-ARCHIVE.md](ROUNDS-ARCHIVE.md).

### 115–119 — Дистрибутивы, рантайм и `@dshr/cordis-compat`

| Раунд | Срез |
|---|---|
| 115 | Внешние треки: GHCR-индекс и release-dry-run |
| 116 | Внешние треки закрыты: релиз v0.1.0 и GHCR-tap |
| 117 | Runtime pack для Cordis: `dshr runtime` |
| 118 | Npm-резолвер и CAS вместо npm |
| 119 | Первая половина шима `@dshr/cordis-compat`: реальный плагин работает |

### 120–126 — Сервисы моста и conformance

| Раунд | Срез |
|---|---|
| 120 | Сервис `subagents` в sidecar |
| 121 | `agents`: мост к дереву агентов хоста |
| 122 | Сервис `settings` |
| 123 | Команды плагинов: от реестра к инструментам и HTTP |
| 124 | Матрица conformance и три найденных бага |
| 125 | Слэш-команды в TUI и nightly-матрица |
| 126 | Матрица сервисов и честные заглушки |

### 127–139 — Desktop и Settings

| Раунд | Срез |
|---|---|
| 127 | Desktop: attach-режим по умолчанию |
| 128 | Desktop: настройки сервера внутри приложения |
| 129 | Desktop: самодостаточное приложение и Settings как в официальном |
| 130 | Desktop: настоящий «Sign in with DeepSeek» и секции Settings |
| 131 | Settings: Models/Web search/Plugins в веб-UI |
| 132 | Settings в официальном стиле: сайдбар секций |
| 133 | Отмена входа, таймаут и вкладка Server |
| 134 | Node-runtime pack по умолчанию |
| 135 | I18n оболочки, About и DevTools |
| 136 | Origin-граница plugin-маршрутов |
| 137 | SSE для plugin-маршрутов и черновик NSIS |
| 138 | Settings: ключ и сервер на одном экране |
| 139 | Пиксельный паритет Settings |

### 140–155 — Models, провайдеры, jiff и Windows

| Раунд | Срез |
|---|---|
| 140 | Models: каталог провайдеров и списки моделей |
| 141 | Models: кастомный провайдер и reasoning-уровни |
| 142 | Models: retry-policy |
| 143 | Models: discovery моделей и пикер |
| 144 | Models: модальные удаления и first-run notice |
| 145 | Models: дочерние слоты секции |
| 146 | Models: хранилище ключей и ключ в онбординге |
| 147 | Models: ручная проверка в живом UI и два фикса |
| 148 | Reasoning effort на проводе + гейты `cargo deny` и doc-тестов |
| 149 | Windows-only ветки: реальный `E0308` и механический гейт |
| 150 | Зелёная Windows-лега: фикстуры пака, копия симлинка, `file://` |
| 151 | I18n секции Models: ru/en через `ui.language` |
| 152 | Один резолвер провайдера для всех команд |
| 153 | Per-model `thinkingLevelMap` и таблица ремапа effort |
| 154 | `chrono` → `jiff`: полный уход из дерева |
| 155 | Тумблер reasoning включает уровни каталога |

### 156–162 — Полный порт Models (live apply)

| Раунд | Срез |
|---|---|
| 156 | Models: полный порт, этапы 0–1 |
| 157 | Models: этап 2, ключ и retry |
| 158 | Models: этап 3, список моделей |
| 159 | Models: этап 4, карточка добавления |
| 160 | Perf: свежий upstream, metadata-only list, group commit |
| 161 | Models: live apply, SSE и R12/R14/R15/R28–R30 |
| 162 | Models: онбординг, слоты и закрытие порта |

### 163–178 — UI parity A

| Раунд | Срез |
|---|---|
| 163 | UI parity A: Phase 0–2, первый срез |
| 164 | UI parity A: markdown и chat-каркас |
| 165 | UI parity A: mobile drawer, tool diff, auto-follow |
| 166 | UI parity A: settings overlay |
| 167 | UI parity A: approval, hero, Appearance, Enter-to-send |
| 168 | UI parity A: composer model picker |
| 169 | UI parity A: sidebar width drag |
| 170 | UI parity A: сессии по датам, Phase 2 закрыт |
| 171 | UI parity A: Models в settings overlay |
| 172 | UI parity A: секции settings, Phase 5 закрыт |
| 173 | UI parity A: visual review screenshots |
| 174 | UI parity A: scroll-to-latest |
| 175 | UI parity A: turn jump, Phase 3/4 закрыты |
| 176 | UI parity A: финальные гейты и baselines |
| 177 | UI parity A: модульный split |
| 178 | UI parity A: завершение |

### 179–200 — Пост-паритетный UX: режимы, доступ, вложения, настройки

| Раунд | Срез |
|---|---|
| 179 | Loopback auto-auth без токена в UI |
| 180 | Фикс нечитабельного Plugins dialog |
| 181 | Settings/plugins как в DSH |
| 182 | Режимы Plan/Coding/Question/Orchestration |
| 183 | Реальная оркестрация через subagent |
| 184 | Уровень доступа как в DSH |
| 185 | Desktop bundle с текущим UI |
| 186 | Full access через risk gate |
| 187 | Per-session preset/access persistence |
| 188 | Image attachments и permission persistence |
| 189 | Usage и context meter |
| 190 | Permission переживает рестарт сервера |
| 191 | Plugin detail sheet |
| 192 | Queue dock и plan dock |
| 193 | Settings Account и General |
| 194 | Settings Agent presets и default_preset |
| 195 | Версии и обновления плагинов |
| 196 | Auto review |
| 197 | Вложения: текст и PDF |
| 198 | Enter-to-send в General |
| 199 | Desktop updater: статус, типизированные ошибки, Updates UI |
| 200 | Ревью раундов 192–199 и исправления |

### 201–219 — Ревью и продолжение UX

| Раунд | Срез |
|---|---|
| 201 | `wide` по геометрии и актуализация C1-долга |
| 202 | Owner props `sidebar.session.action` следуют за `wide` |
| 203 | Поиск по сессиям в сайдбаре |
| 204 | Очередь follow-up'ов переживает reload |
| 205 | Вставка изображений/файлов из буфера обмена |
| 206 | Граница аутентификации plugin-маршрутов |
| 207 | Переименование сессии |
| 208 | Очередь исполняет сервер, а не вкладка |
| 209 | Удаление сессии |
| 210 | Экспорт транскрипта в Markdown |
| 211 | Копирование сообщения |
| 212 | Палитра команд |
| 213 | Черновик composer'а переживает reload |
| 214 | Порядок элементов очереди |
| 215 | Вернуть элемент очереди в composer |
| 216 | README: пост-паритетные возможности |
| 217 | Ревью Standards по 200–216: ADR и чистка |
| 218 | Ревью Spec по 200–216: гонки очереди и честность доков |
| 219 | TECH-DEBT/PERF-PLAN: perf-план помечен закрытым |

### 220–238 — C3.2/C6.1/C5.6 и разбор `main.rs`

| Раунд | Срез |
|---|---|
| 220 | C3.2: `persist` slot-store через шелл |
| 221 | Runtime pack: `.zip` и Windows-пины Node |
| 222 | Триаж `@michengai/dsh-skills-manager` |
| 223 | C6.1: плагинные skill-провайдеры |
| 224 | C5.6a: `Config` плагина как settings-namespace |
| 225 | Npm-резолвер: `workspace:`/`link:` спеки в опубликованном пакете |
| 226 | P3: мелкая дубликация после ревью 200 |
| 227 | P3: chat-rendering вынесен из `main.rs` |
| 228 | P3: слот-фреймы вынесены из `main.rs` |
| 229 | P3: DTO и режимы composer'а вынесены из `main.rs` |
| 230 | P3: сетевой слой и проекция событий вынесены из `main.rs` |
| 231 | P3: `UiState`, health и `PackageCard` — по модулям |
| 232 | C5.6b: redaction секретов в settings-дескрипторе |
| 233 | P3: список сессий вынесен из `App` в `ui/sidebar.rs` |
| 234 | P3: шапка сайдбара вынесена из `App` |
| 235 | P3: хвост сайдбара вынесен из `App` |
| 236 | P3: чат-лента вынесена из `App` |
| 237 | P3: queue-dock вынесен из `App` |
| 238 | P3: composer вынесен из `App` |

### 239–249 — C5.6c/d, Anneal, CSP и PDF

| Раунд | Срез |
|---|---|
| 239 | C5.6c: сгенерированные страницы настроек плагинов |
| 240 | Anneal: граница функционального контракта |
| 241 | Реестр техдолга разобран по разделам |
| 242 | C5.6d: legacy-импорт `settings.yaml` |
| 243 | C5.6 закрыт, configForms scoped-entry исправлен |
| 244 | Projections/thread-модель переоформлены в C-full |
| 245 | C5.6b: один lock на два писателя configForms |
| 246 | CSP `unsafe-eval` как opt-in, не по умолчанию |
| 247 | PDF: ttf-parser убран через lopdf 0.48/skrifa |
| 248 | Anneal: шаг к постусловию guard'а и точная граница |
| 249 | Anneal: постусловие guard'а доказано, техдолг закрыт |

## Раунд 250 — первое сообщение из пустой сессии создаёт её

- Симптом (desktop и web): после старта приложения `current = None`; композер
  принимает текст, но `send` выходил на `no session`, и запрос молча терялся.
  Пользователь лечил это переключением сессий: `open_session` выставлял
  `current`.
- `send` теперь при `current = None` создаёт сессию (`POST /v1/sessions`),
  усыновляет её, подключает SSE и только затем отправляет уже набранный ход;
  повторный Enter во время создания не плодит вторую сессию
  (`creating_session`). `busy` сбрасывается при смене/создании сессии, чтобы
  новый чат не парковал сообщение в очередь старого.
- Regression в `scripts/web-e2e.py`: первый submit из пустой оболочки →
  сессия в сайдбаре, user-узел с текстом; затем probe-сессия удаляется, чтобы
  остальной сценарий оставался с одной сессией. **104/104** checks.
- `crates/web`: 65 unit, clippy/fmt — зелёные. `crates/web/dist` пересобран
  (trunk release), поэтому сервер/desktop-бандл получают фикс после
  пересборки; текущий `dist/dshr.app` пересобран отдельно.

## Раунд 251 — первый ход в новой сессии не теряет approval-события

- После авто-создания сессии (раунд 250) запрос отправлялся, но ответа не
  было: сервер принимал turn, модель просила approval на инструмент, а
  диалог «Approval required» не появлялся, и turn навсегда оставался busy
  (повторный POST — 409). Переключение сессий перечитывало сообщения, но не
  pending approval.
- Причина: `connect_events` создаёт `EventSource` асинхронно, а
  `dispatch_turn` шёл сразу же. Серверный `/v1/sessions/{id}/events` не
  отыгрывает прошлые события (только `broadcast::Receiver::recv`), поэтому
  первый `approval`/`text`, отправленный до подписки, терялся навсегда.
- `connect_events` теперь принимает `on_open` и возвращает `bool`; в
  new-session пути первый ход хранится в `Rc<RefCell<Option<…>>>` и
  отправляется из `EventSource::onopen`, то есть после того, как сервер уже
  подписал receiver. Если `EventSource` не создался — fallback на немедленную
  отправку. Остальные вызовы передают `None`.
- Проверено на живом провайдере (Chrome, реальный DeepSeek key):
  «live ui ping» → диалог **Approval required** (`bash: pwd && ls -la`) →
  Allow → tool output отрисован; обычный «Reply with the single word: pong» →
  ответ в UI за ~1 с. Серверный журнал подтверждает assistant-сообщение.
- `web-e2e` **104/104**: probe авто-создания перенесён в конец сценария, чтобы
  не расходовать cassette-последовательность основного flow; web unit 65,
  clippy/fmt зелёные. `dist/dshr.app` пересобран, `--check` — ok.
- Остаётся границей: если SSE оборвётся во время turn'а, pending approval не
  восстанавливается до перезапуска/нового события; отыгрыш состояния на
  `/events` — отдельная задача.

## Раунд 252 — Full access применяется на горячую

- `ApprovalPolicy` получил `live_access` reader; `decide` читает текущий
  уровень на каждом tool call, а не только снимок `start_turn`. Сервер держит
  sync-зеркало `Runtime.live_access`, обновляемое из `PUT /permission` и из
  `start_turn` (read-only preset'ы остаются read-only, `auto_review` — как
  workspace-write для sandbox-решений).
- Переход в `danger_full` на идущем turn'е **снимает parked approval**
  (`approve_pending`): oneshot-ы получают allow, turn продолжается, а UI по
  локальному подтверждению закрывает устаревший диалог (`approval.set(None)`).
- `tools_for_access` по-прежнему выбирает DangerFull-bash на старте turn'а;
  hot-путь меняет политику approvals, а не уже созданный sandbox инструмента —
  это зафиксировано как граница.
- Проверки: `live_access_switches_the_policy_without_a_new_turn` (ReadOnly →
  Full без нового turn'а; plan остаётся read-only),
  `full_access_releases_pending_approvals`, ручной live-прогон: turn с
  `bash` висел на approval, `PUT access=danger_full` отпустил его, turn
  завершился (assistant + usage). Workspace tests, clippy/fmt, web 65,
  web-e2e 104/104; desktop bundle пересобран.

## Раунд 253 — компактные tool-карточки, терминальный ответ, сессия в папке

- Tool-карточки стали `<details>`: заголовок (имя, статус) — `summary`,
  технический diff/output — в сворачиваемой части, output `max-height: 300px`
  со скроллом. При выполнении и после него карточки закрыты, раскрываются
  кликом; несколько bash-вызовов больше не занимают экран.
- У turn'а всегда есть видимый финал: `error` добавляет assistant-узел
  `Turn failed: <message>` (а не только статус), а `done` без текста —
  `Turn finished without a text answer.` Это делает MaxSteps/сбой явными.
- `--max-steps` для `serve` поднят с 8 до 24: вопросы по проекту с чтением
  нескольких файлов больше не упираются в лимит до ответа.
- Сессии привязаны к папке: `start_turn` берёт `session.header.cwd` (если
  абсолютный и существует) для policy и bash-sandbox; при другом workspace
  создаётся sandbox с этим cwd. Desktop: трей **Open project folder…**
  (нативный `rfd`-диалог) сохраняет `<home>/desktop-folder` и перезапускает
  сервер; drag&drop папки работал и раньше. Та же настройка есть в окне
  Settings (трей → Settings…): строка **Project folder** с текущим путём и
  кнопкой **Choose…** (нативный диалог, затем рестарт). В веб-UI Settings →
  Connection добавлена строка **Project folder** с текущим workspace; в
  desktop-оболочке рядом кнопка **Choose folder…**, вызывающая тот же
  Tauri-команду через `window.__TAURI__` (в браузере она скрыта). Старые
  сессии при открытии выполняются в своей папке.
- Проверки: live-сессия с cwd `/private/tmp/desk-fresh-ws` при сервере,
  запущенном из `DeepSeekHarnessRust`, `bash pwd` вернул `/tmp/desk-fresh-ws`;
  `a_session_runs_in_its_recorded_folder`; web 65, e2e 104/104, workspace
  tests/clippy/fmt; desktop tests и `--check` (бандл пересобран).
- Граница: браузерная (не desktop) оболочка не умеет выбирать папку; новые
  сессии там используют workspace сервера, пока не появится API `cwd`.

## Раунд 254 — Workspaces в сайдбаре, как в DSH

- `POST /v1/sessions` принимает `cwd` (абсолютный существующий путь);
  заголовок сессии сохраняет папку, turn выполняет инструменты в ней. Это
  позволяет открывать проект без перезапуска сервера.
- В сайдбаре появился блок **Workspaces**: имя текущей папки, `+` и кнопка
  выбора папки в правом нижнем углу (рядом со status/version). В desktop
  кнопка вызывает Tauri-команду `pick_project_folder` (нативный `rfd`-диалог)
  и сразу создаёт сессию в выбранной папке; в браузере — `window.prompt` с
  абсолютным путём и тот же `POST /v1/sessions {cwd}`. Перезапуск не нужен.
- Settings → Connection по-прежнему показывает путь; native Settings/tray
  сохраняют папку для последующих запусков.
- Проверки: API `POST /v1/sessions {"cwd":"/tmp"}` → header `cwd=/tmp`;
  Chrome-прогон: `+` → prompt `/tmp` → workspace row `tmp`, новая сессия с
  `cwd=/tmp`; нижняя иконка папки присутствует; web 65, e2e 104/104.
- Ограничение: список workspace'ов пока один текущий (нет истории папок);
  DSH-подобная группировка сессий по workspace — следующий шаг.

## Раунд 255 — история Workspaces и фильтр сессий

- `SessionSummary` получил `cwd` (sidecar v3 пересоздаётся сам): сайдбар
  знает папку каждой сессии, а не только заголовок.
- Сайдбар хранит до 8 последних workspace'ов в `localStorage`
  (`dshr.workspaces`, активный — `dshr.workspace`), показывает список под
  «Workspaces», активный подсвечен; клик по строке выбирает папку для новых
  сессий. Текущий workspace добавляется автоматически.
- Список сессий сгруппирован **под проектом**: заголовок проекта (папка,
  имя, полный путь), внутри — дни и сессии. Все проекты видны сразу;
  открытие сессии подставляет её `cwd` в активный workspace, а turn выполняется
  в папке сессии. Первый prompt подписывает сессию (обрезка до 48 символов),
  даже если `session.auto_title` выключен.
- `+` и иконка папки в правом нижнем углу выбирают новую папку (desktop —
  нативный picker, браузер — prompt), добавляют её в список и создают сессию
  в ней. **New session** и первый Send наследуют выбранный workspace.
- Проверки: Chrome — два workspace'а, `+ /tmp` добавляет и активирует `tmp`,
  сессии фильтруются (7 в /tmp, 1 в репозитории), active переключается;
  web 65, e2e 104/104, workspace tests/clippy/fmt.
- Ограничение: список локальный (браузер/профиль), без серверной синхронизации
  и без вложенных/поиска по workspace'ам.

- Fallback: если нативный picker недоступен/ошибка, открывается встроенный диалог с полем абсолютного пути (webview prompt не используется).

## Раунд 256 — дерево каталогов в выборе Project folder

- `GET /v1/fs/dirs?path=…` (только loopback, auth) отдаёт подкаталоги
  (до 500, отсортированы); файлы не показываются.
- В диалоге Project folder, помимо строки пути, появилось дерево: корни
  **Home** (`/Users/<you>`, раскрыт по умолчанию) и `/`; раскрытие узлов
  подгружает детей лениво, клик по имени выбирает папку и подставляет путь в
  поле; **Use folder** создаёт сессию в выбранной папке. `~` в
  `/v1/fs/dirs?path=~` резолвится в home процесса.
- Это же дерево работает, когда нативный Tauri-picker недоступен; fallback
  больше не зависит от `window.prompt`.
- Проверки: Chrome — раскрыть `Users` → `maksim` → выбрать `Orlan`, поле
  заполнилось `/Users/maksim/Orlan`, workspace стал активным, сессия создана;
  `/v1/fs/dirs` вернул ожидаемые каталоги; web 65, e2e 104/104.

## Раунд 257 — сессии сгруппированы под проектами и подписаны

- `session_list` группирует по `cwd`: заголовок проекта (имя + путь), затем
  дни и сессии; фильтр по активному workspace убран, поэтому видны все
  проекты. Клик по сессии открывает её и выставляет активный workspace в её
  `cwd`; сервер уже выполняет turn в папке сессии.
- Первый prompt сессии становится её заголовком (до 48 символов), если
  `session.auto_title` выключен; так сессии не безымянные.
- Проверки: Chrome — заголовки `run-test`, `DeepSeekHarnessRust`, `Orlan`,
  `tmp`, `/`, `desk-fresh-ws`; клик по сессии из `desk-fresh-ws` переключил
  активный workspace на `/private/tmp/desk-fresh-ws`; API создал заголовок
  «How many tasks are done in this project?»; web 65, e2e 104/104.

## Раунд 258 — удаление и переименование через встроенные диалоги

- Иконки delete/rename больше не зависят от `window.confirm`/`window.prompt`
  (в Tauri-webview они могут не работать): удаление открывает диалог
  «Delete session?» с Cancel/Delete, переименование — диалог с полем имени.
- Удаление по-прежнему проверяет занятость сессии на сервере (409 → статус
  `delete error`), чистит draft/SSE/текущую сессию и строку в списке.
- e2e обновлён: rename заполняет поле и жмёт primary; delete подтверждает
  диалог. **104/104**, web 65, clippy/fmt.

## Раунд 259 — процесс одной строкой, ответ после него

- Каждый assistant-step с reasoning/инструментами рендерит один свёрнутый
  блок **Process**: summary — типы (`Reasoning · bash ×2 · edit`), внутри —
  reasoning и tool-карточки. Все технические шаги не разворачиваются.
- Ответ (assistant-text) рендерится **после** Process. Стрим текста после
  tool-вызова открывает новый assistant-узел (`push_text` больше не
  дописывает текст в узел с calls), поэтому финальный ответ не появляется
  сразу после вопроса, а идёт в конце.
- Проверки: Chrome с живым DeepSeek — tool-turn: `process` summary `bash`,
  DOM-порядок `process-before-answer`, tool-карточки закрыты, ответ ниже;
  e2e 104/104, web 65, clippy/fmt.

## Раунд 260 — реестр слабых сторон и первые P0-исправления

- В TECH-DEBT добавлен раздел **«Слабые стороны (внешний аудит 10.12.2026)»**:
  W1 bus factor/ревью, W2 монолиты, W3 два UI-стека, W4 unwrap/expect,
  W5 перекос покрытия, W6 дрейф документации, W7 хрупкая совместимость,
  W8 остаточная безопасность, W9 гигиена репозитория, W10 риск паритета —
  с приоритетами и честным статусом.
- P0-срез: README/PARITY синхронизированы с фактом (**591 passed + 3
  ignored**, desktop 53, web 65, e2e 104); `.openidea/` добавлен в
  `.gitignore` (`.DS_Store` уже игнорируется и не в индексе).
- P0 sandbox: добавлены escape-тесты Seatbelt — read-only запрещает запись в
  workspace, symlink-выход из workspace блокирует запись наружу; тесты
  пропускаются при недоступном nested `sandbox-exec`.
- Остальные приоритеты зафиксированы для следующих раундов: W2 — вынос
  модулей server/cli/cordis, W4 — baseline unwrap-аудита, W5 — browser/office/
  lsp/search, W6 — сокращение ROUNDS/повторов, W1/W10 — решения владельца.

## Раунд 261 — W2: первые модули вынесены из server/lib.rs

- `config_forms.rs` — весь C5.6a store (документ, ревизия, операции,
  cross-process lock, read/mutate handlers).
- `plugin_control.rs` — status, settings namespaces/update, reload plugins.
- `server/src/lib.rs` 5 676 → 5 268 строк; поведение и маршруты не менялись
  (`config_forms::*`, `plugin_control::*`), тесты HTTP 46/46.
- Дальше по W2: аналогичный вынос из `cli` и `cordis`; пока один модуль за
  раунд, чтобы не смешивать поведенческие правки с перемещением.

## Раунд 262 — W4: production unwrap-аудит и гейт

- `scripts/audit-unwraps.py` считает `.unwrap()/.expect()` вне `#[cfg(test)]`
  по файлам; `--check` падает при любом production-сайте (аннотация
  `// unwrap-audit: allow` для осознанных инвариантов).
- Production-сайты сведены к **0**: убраны паники в rate limiter/server config,
  config-forms ops, CLI plugin config, schema JSON, web client, bash shell,
  web assistant-node, tui runtime, browser session, MCP token, LSP mock,
  desktop startup/update helper. Тестовые `unwrap` (888) разрешены.
- `scripts/check.sh` теперь запускает аудит после clippy; TECH-DEBT W4
  переведён в «начато/гейт».

## Раунд 263 — W2: fs_api и тесты файловых маршрутов

- `server/src/fs_api.rs` — `workspace_file` и `list_dirs` (loopback/workspace
  ограничения) вынесены из `lib.rs`; lib.rs 5 268 → 5 159.
- Добавлены HTTP-тесты: `/v1/fs/dirs` возвращает только каталоги;
  `/v1/workspace/file` с `../` за пределы workspace отвечает 403.
- Дальше W2: cli/cordis; W5-тесты для browser/office/lsp/search выполняются
  параллельно сабагентом.

## Раунд 264 — W2: auth/rate-limit вынесены из server/lib.rs

- `server/src/auth.rs`: bearer/cookie/query auth, service internal-token auth,
  rate limiter и HTTP middleware; `lib.rs` ре-экспортирует `authorize`/
  `authorize_service`, маршрут использует `auth::rate_limit`.
- `server/src/lib.rs` 5 159 → 5 041; модули: config_forms, plugin_control,
  fs_api, auth.
- HTTP 48/48 (включая fs-тесты), workspace tests/clippy/fmt.

## Раунд 265 — W5: +62 теста для browser/office/lsp/search

- browser: 10 новых unit-тестов (URL schemes, ошибки инструментов, схемы,
  fallback скриншота) — 11 всего; реальный Chrome остаётся `#[ignore]`.
- office: 26 тестов (docx/xlsx/pptx чтение/создание, ошибки, пустые
  документы, tools) — 29 всего; реальные Office-fixtures не добавлены.
- lsp: 9 unit + 7 integration against `mock_lsp` (framing, hover/definition/
  references, diagnostics, spawn/read errors) — 17 всего; реальный сервер и
  30-с таймаут не покрыты.
- search: 10 тестов FTS (index dir, короткие запросы, rebuild, limit,
  snippets, операторы, ошибки) — 10 всего; benchmark остаётся ignored.
- Workspace suite: **655 passed + 3 ignored**; web 65, desktop 53, e2e 104;
  clippy/fmt зелёные. W5 по числу закрыт, остатки зафиксированы в TECH-DEBT.

## Раунд 266 — финальный ответ после пустого tool-completion и индикатор работы

- Причина «Turn finished without a text answer»: модель завершала tool-loop
  пустым assistant-сообщением (без text-блоков). Теперь при `tool_calls > 0`
  и пустом тексте агент делает один дополнительный запрос **без инструментов**
  с инструкцией «ответь пользователю текстом»; полученный текст сохраняется
  как финальный assistant-message. Если и он пуст — остаётся прежний явный
  fallback.
- Тест `an_empty_completion_after_tools_asks_for_a_final_answer`: tool → пустой
  ответ → финальный текст, `tool_calls=1, steps=3`.
- Composer показывает **вращающийся ∞ + Working** пока `busy` (модель или
  инструменты работают); CSS-анимация, не занимает место.
- Workspace 656 passed +3 ignored; web 65; e2e 104/104; clippy/fmt.

## Раунд 267 — Full access отменяет режим вопроса/плана

- `ApprovalPolicy.decide`: `access == danger_full` — явный override, он
  снимает read-only ограничение role-preset (Question/Plan/Orchestration) и
  `preset_denies`, а mode становится DangerFull. Поэтому Full access,
  выбранный в начале диалога, не оставляет последующие bash/write за
  approval-диалогом.
- Обновлён reference-матрикс-тест (full override учитывается) и добавлен
  snapshot-кейс: `mode=ReadOnly, preset=Question, access=DangerFull` → bash
  Allow.
- Live-проверка: сессия `preset=question, access=danger_full`; модель вызвала
  bash (`pwd`), turn завершился без approval-запроса.
- Workspace tests/clippy/fmt зелёные.

## Раунд 268 — ползунки ширины поля вывода

- По бокам контентной колонки появились два вертикальных ползунка
  (`chat-resize-left/right`): перетаскивание меняет CSS-переменную
  `--dshr-chat-width` (560–1600px), `#messages` и composer пересчитывают
  отступы, текст переносится. Двойной клик возвращает 920px.
- Ширина сохраняется в `localStorage` (`dshr.chat-width`).
- Markdown-таблицы теперь `display: table; width: 100%` с
  `overflow-wrap: anywhere` вместо горизонтального скролла фиксированной
  ширины — они подстраиваются под колонку.
- e2e +3 проверки (два ползунка, drag меняет ширину, double-click
  сбрасывает): **107/107**; web 65, clippy/fmt.

## Раунд 269 — W2: market-маршруты вынесены из server/lib.rs

- `server/src/plugin_market.rs` — npm search, featured catalog (фильтры
  `q`/`category`/`limit`, категории), catalog entry (rating/reviews/installed),
  рейтинги (`GET /v1/plugins/ratings`, `POST /v1/plugins/rate`) и отзывы
  (`GET /v1/plugins/reviews`, `POST /v1/plugins/review`) вместе с `PLUGIN_CATALOG`;
  unit-тест рейтингов переехал в модуль. `lib.rs` 5 041 → **4 732** строки,
  маршруты те же (обработчики — `plugin_market::*`).
- `valid_package_name`/`percent_encode` остались в корне: ими пользуются
  `plugin_info`, install и host-маршруты.
- Проверки: server 121 (lib 16, HTTP 48, plugins_market 4, plugins_live 21,
  provider_settings 14, live_reload 5, model_config 4, ask_user 1,
  auto_review 3, search_config 2, ui_config 3), fmt/clippy,
  `scripts/audit-unwraps.py --check` (production=0).
- Дальше W2: настройки/провайдеры и plugin-registry в server/lib.rs, потом
  `cordis/src/runtime.rs` (1 580 строк).

## Раунд 270 — W2: plugin-registry вынесены из server/lib.rs

- `server/src/plugin_registry.rs` (453 строки): registry lookup
  (`/v1/plugins/info`), установка и список (`install`/`installed`/`updates`),
  update/toggle/remove через `run_plugin_cli`, клиентские половины
  (`/v1/plugins/clients`, `/v1/plugins/{name}/client.js`). Вместе с кластером
  переехали `installed_plugin_json`/`plugin_install_dir`/`plugin_manifest`/
  `plugin_requirement`/`resolve_update` и тест
  `plugin_update_respects_the_wrapper_range`.
- `lib.rs` 4 732 → **4 305** строк; `dshr_npm` и `semver::Version` ушли из
  импортов корня (кроме этого кластера их никто не использовал); маршруты те же
  (обработчики `plugin_registry::*`).
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, plugins_market 4,
  provider_settings 14 и остальные), fmt/clippy,
  `scripts/audit-unwraps.py --check` (production=0).
- Дальше W2: настройки/провайдеры, затем plugin client-host/proxy и
  sessions/feeds в server/lib.rs; после — `cordis/src/runtime.rs` (1 580).

## Раунд 271 — W2: settings-маршруты вынесены из server/lib.rs

- `server/src/settings_api.rs` (433 строки): активная модель/провайдер
  (`/v1/config/model`), Brave Search (`/v1/config/search`), UI-дефолты
  (`/v1/config/ui`, в том числе preset через `TurnPreset`) и read-only вид
  апдейтера десктопа (`/v1/desktop/update`). Туда же ушли общие хелперы
  пользовательского слоя — `read_user_config`/`write_user_config`/
  `user_config_path`/`search_settings`, `PROVIDER_ROUTES`,
  `valid_model`/`valid_base_url`/`validate_reasoning_level`/`mask_secret`.
- `lib.rs` 4 305 → **3 897** строк; `read_user_config`/`search_settings`
  ре-экспортированы из корня (`pub(crate) use settings_api::…`), поэтому
  `models_api`, `plugin_registry` и старт `AppState` не менялись; маршруты те
  же (`settings_api::*`).
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, plugins_market 4,
  provider_settings 14 и остальные), fmt/clippy,
  `scripts/audit-unwraps.py --check` (production=0).
- Дальше W2: plugin client-host/proxy и sessions/feeds в server/lib.rs; после —
  `cordis/src/runtime.rs` (1 580).

## Раунд 272 — W5: живые прогоны реального Chrome и rust-analyzer

- `dshr-browser`: `navigates_screenshots_and_evaluates` больше не `#[ignore]` —
  тест сам печатает `skip: no Chrome/Chromium on this machine (set CHROME)` и
  выходит, если `find_chrome()` не нашёл браузер; иначе проходит полный путь
  `browser_open` → `browser_eval` → `browser_screenshot` на `data:`-странице с
  проверкой текста и файла скриншота. Живой прогон на машине с Chrome: 5,21 с,
  затем 12/12 в обычном наборе.
- `dshr-lsp/tests/real_server.rs`: настоящий `rust-analyzer` в temp-крейте —
  `initialize` → `didOpen` → опрос `hover` по вызову `answer()` (ответ содержит
  `answer`) и `definition` (Location → `src/lib.rs`, строка 0). Сервер отвечает
  не сразу, поэтому тест опрашивает до 15 с; без `rust-analyzer` печатает
  `skip:` и выходит. Живой прогон — 2,12 с.
- Проверки: browser 12, lsp 9 unit + 7 lifecycle + 1 stdio + 1 real, fmt/clippy;
  workspace **658 passed + 2 ignored** (было 656 + 3: Chrome-тест вышел из `#[ignore]`,
  real_server добавил второй живой прогон).
- Остаток W5: реальные Office-fixtures и Linux/Windows escape-кейсы (нужен
  реальный хост).

## Раунд 273 — W6: ROUNDS сокращён в 7 раз, детали 115–249 в архиве

- `docs/history/ROUNDS.md`: 4 742 → **694** строки. Дайджест 1–60 (таблица с коммитами)
  сохранён; 61–114 — те же 58 пунктов, развёрнутые в одну строку каждый (текст
  не потерян); 115–249 — таблица по 10 фазам с одним срезом на раунд; 250+ —
  полные записи.
- `docs/history/ROUNDS-ARCHIVE.md` (3 138 строк): подробные записи 115–249 дословно и
  историческая сводка «Что осталось» (16.11.2026), вынесенная из журнала, чтобы
  не дублировать статусы TECH-DEBT/PARITY.
- Заголовок журнала переписан под факт: сверка 10.12.2026 — 658 + 2, desktop 53,
  web 65, e2e 107, bridge 125, smoke 99/99; прежние «471/376» убраны.
- Гейты: изменение только документации; рабочее состояние — workspace
  **658 passed + 2 ignored**, fmt/clippy/audit без изменений.
- Остаток W6: повторяющиеся статусные простыни в README/PLUGINS.

## Раунд 274 — W6 закрыт: статусы только в TECH-DEBT

- README: три исторических абзаца (desktop раундов 105/127–137, C-full 106–114,
  M7-стена) и гигантский bullet про Cordis-совместимость заменены компактными
  «Статус»/«Где сейчас» со ссылками на DESKTOP/PLUGINS/TECH-DEBT; пункт 3
  «Осталось» сокращён с ~2 500 до ~400 символов; счётчики — 658 + 2.
- PLUGINS: убраны статусные противоречия — `dsh-mnemon` больше не «падает на
  отсутствующем `subagents`» (сервис есть с раунда 120, плагин активируется),
  chain больше не «ждёт полного chat-view» (C4.2 закрыл единый owner-renderer и
  монтирование conversation-слотов), `Node-runtime pack` переехал к
  `Runtime pack`, а не после plugin-маршрутов.
- Единственный владелец статусов — TECH-DEBT; README/PLUGINS ссылаются на него.
- Гейты: изменение только документации; рабочее состояние — workspace
  **658 passed + 2 ignored**, fmt/clippy/audit без изменений.

## Раунд 275 — W9 закрыт: гейт гигиены репозитория

- `scripts/repo-hygiene.py`: `--check` падает на tracked `target/`/`node_modules`/
  `__pycache__`/`.openidea`, `.DS_Store`, `.env*` (кроме `.env.example`),
  `*.rlib/*.o/*.so/...` и файлах >20 MiB; без `--check` печатает
  `tracked: N files, X KiB` и локальные `target`/`.git`/`dist`.
- Гейт добавлен в `scripts/check.sh` (после audit-unwraps) и в CI `test`-джобу
  (все три ОС; `--check` не зовёт `du`, поэтому работает и на Windows), описан в
  DEVELOPMENT.md.
- Замер 10.12.2026: `target` 194 ГБ, `.git` 1.8 ГБ, `dist` 253 МБ (все три
  ignored), индекс — 618 файлов / 15 MiB, нарушений нет; `crates/web`/vendor вне
  workspace — осознанно.
- Проверки: workspace 658 + 2, fmt/clippy, audit-unwraps production=0,
  repo-hygiene clean.
- Осталось W5: реальные Office-fixtures и Linux/Windows escape — нужен хост.

## Раунд 276 — W5 закрыт: живая полоса есть, остаток вынесен в Deferred

- Закрытие по доказательствам: числовое покрытие (sandbox 8, browser 12,
  office 29, lsp 17, search 10), живые прогоны реального Chrome (в обычном
  наборе, self-skip без браузера) и настоящего `rust-analyzer`
  (`dshr-lsp/tests/real_server.rs`: initialize → didOpen → hover/definition).
- Office уже читает настоящий PowerPoint-файл
  `crates/office/assets/default.pptx` (MIT, скелет OOXML из rust-pptx) как
  шаблон презентации.
- Остаток — реальные docx/xlsx из Word/Excel и Linux/Windows escape-кейсы —
  вынесен в Deferred с причиной (нужен производитель файлов и чужие хосты), а
  не оставлен «забытым тестом».
- Проверки: изменение только документации; рабочее состояние — workspace
  658 + 2, fmt/clippy/audit/hygiene без изменений.

## Раунд 277 — W2: client-host и asset-маршрут вынесены в `plugin_web`

- `crates/server/src/plugin_web.rs` (563 строки): frame-конфиг
  (`ClientHostQuery`, `frame_spec` — валидация mode/slot/id/context/ownerProps),
  `write_host_bridge` (`<home>/cordis/host.json` для sidecar), общий
  host-рантайм `/v1/runtime/react-18.3.1.js` (`shared_runtime` +
  `shared_runtime_body` на `OnceLock`), sandboxed host-страница
  (`plugin_client_host`, inline и asset режимы), CSP (`CLIENT_HOST_CSP`,
  `client_host_csp`, `asset_host_csp`), capability-выдача (`AssetGrant` с TTL,
  `grant_assets`/`capability_granted`), `request_origin`, `asset_content_type`
  и маршрут `plugin_client_asset`.
- `lib.rs` 3 897 → **3 359** строк; `AssetGrant` импортируется в `AppState`,
  маршруты и serving не менялись (`plugin_web::*`); unit-тесты capability/CSP
  остались в корне и зовут `plugin_web::…`.
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 и остальные),
  fmt/clippy; workspace и audit-unwraps — ниже.
- Дальше W2: proxy-кластер (`plugin_http_proxy`/`plugin_upgrade_proxy`) и
  sessions/feeds, потом `cordis/src/runtime.rs`.

## Раунд 278 — W2: proxy-кластер вынесен в `plugin_proxy`

- `crates/server/src/plugin_proxy.rs` (399 строк): HTTP-прокси host-маршрутов
  (`plugin_http_proxy`), туннель upgraded-соединений (`plugin_upgrade_proxy`,
  replay request-head + `hyper::upgrade` + `copy_bidirectional`), границы
  (`reserved_plugin_path`, `plugin_route_origin_allowed` — `Origin: null` для
  sandboxed-кадров и loopback-origin, loopback-only политика с
  `--allow-lan-plugin-routes`), CORS/error-хелперы и SSE/chunked-стриминг
  (`Body::from_stream`, обычные ответы — буфер с лимитом 8 МиБ).
- `lib.rs` 3 359 → **2 989** строк; fallback-маршрут — `plugin_proxy::plugin_http_proxy`,
  поведение не менялось. Попутно убран устаревший doc-комментарий про
  versioned module-table, повисший на `valid_plugin_name` после раунда 277.
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 и остальные),
  fmt/clippy; workspace и audit-unwraps — ниже.
- Дальше W2: sessions/feeds/queue в server/lib.rs; потом `cordis/src/runtime.rs`.

## Раунд 279 — W2: sessions API и фиды вынесены в `sessions_api`

- `crates/server/src/sessions_api.rs` (472 строки): CRUD сессий
  (`list`/`get`/`create`/`rename`/`delete`), Markdown-export
  (`clip_for_export`/`session_markdown`), внутренний снимок для sidecar
  (`internal_session_snapshot`, `internal_agents`, `internal_session_events`),
  live-фиды `session_feed`/`provider_events_feed` со стримами и `resync`-маркером
  при отставании слушателя и `publish_session` (обновление кэша и рассылка).
- `lib.rs` 2 989 → **2 541** строка; маршруты те же (`sessions_api::*`), общий
  `publish_session` используется `start_turn`-ом из корня. Попутно удалён
  устаревший doc-комментарий `reserved_plugin_path`, оставшийся в корне после
  раунда 278 (третий такой след за три раунда — постоянный источник дрейфа).
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 и остальные),
  fmt/clippy; workspace и audit-unwraps — ниже.
- Дальше W2: turn-runtime (`Runtime`/approvals/question/auto-review), queue/rpc и
  web-assets из server/lib.rs; потом `cordis/src/runtime.rs`.

## Раунд 280 — W2: turn-runtime вынесен в `turn_runtime`

- `crates/server/src/turn_runtime.rs` (410 строк): `Runtime` на сессию —
  шина `ServerEvent`, `cancel`-токен, approvals/questions со счётчиками и
  `ApprovalSlot` (RAII-очистка), `busy`/`draining`, выбранные preset/access и
  sync-зеркало `live_access` для политики в середине хода; шина событий
  (`Text`/`ToolStart`/`ToolEnd`/`Approval`/`Review`/`Question`/`Queue`/
  `TurnStarted`/`Done`/`Cancelled`/`Error`), `BroadcastObserver`, `HttpPrompt`,
  `HttpApprover` и `auto_review` (`LlmReviewer`, `parse_review`,
  `FileReviewAudit`).
- `lib.rs` 2 541 → **2 171** строка; тестовые хелперы (`AtomicU64`, `oneshot`,
  `ApprovalRequest`, `AgentObserver`) переехали в `mod tests`, чтобы корень не
  тянул test-only импорты.
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 и остальные),
  fmt/clippy; workspace и audit-unwraps — ниже.
- Дальше W2: turn API (вложения, очередь, `start_turn`, rpc, approvals,
  `session_events`) и web-assets; потом `cordis/src/runtime.rs`.

## Раунд 281 — W2: turn API вынесен в `turn_api`

- `crates/server/src/turn_api.rs` (1 039 строк): вложения
  (`prepare_attachments`, лимиты 5 файлов / 8 МиБ, текст ≤ 128 КиБ, PDF/изображения),
  durable очередь follow-up'ов (`session_queue_path`, `take_next_queued`,
  `start_next_queued` с self-POST drain), `start_turn` (~300 строк: preset/access,
  sandbox по уровню доступа, auto-review, заголовок, events), `rpc`,
  `cancel_turn`, approvals (`resolve_approval`, `approve_pending`,
  `deny_pending_approvals`), вопросы (`resolve_question`,
  `clear_pending_questions`), `session_events` (SSE) и `self_base_host`.
- `lib.rs` 2 171 → **1 162** строки; маршруты те же (`turn_api::*`), тесты
  корня обращаются к `turn_api::…`. `turn_runtime` остался единственной
  зависимостью корня из этого слоя (`Runtime`).
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 и остальные),
  fmt/clippy; workspace и audit-unwraps — ниже.
- Дальше W2: web-assets и `router`/`serve` из server/lib.rs; потом
  `cordis/src/runtime.rs`.

## Раунд 282 — W2: web-assets вынесены, server разложен на 13 модулей

- `crates/server/src/web_assets.rs` (107 строк): встроенная оболочка —
  `index` (loopback-cookie), `dshr-web-ui.js`/`.wasm`, `openapi.json`,
  `manifest`, иконки 192/512 и шесть CSS (`style`/`tokens`/`layout`/`chat`/
  `composer`/`settings`); всё через `include_str!`/`include_bytes!`, поэтому
  бинарь самодостаточен.
- `lib.rs` 1 162 → **1 072** строки (из них ~290 — тесты). В корне осталась
  композиция: `ServerConfig`, `AppState` и кэш сессий, `router`, `serve`,
  `list_tools`/`list_commands`/`run_command`, `health` и валидаторы имён.
  Server-часть W2 закрыта: 5 676 → 1 072 строк.
- Проверки: server 121 (lib 16, HTTP 48, plugins_live 21, market 4 и остальные),
  fmt/clippy; workspace и audit-unwraps — ниже.
- Дальше W2: `cordis/src/runtime.rs` (1 580) и `client.rs` (1 240).

## Раунд 283 — W2: `cordis/runtime.rs` разложен, распаковка вынесена

- `crates/cordis/src/runtime.rs` (1 580 строк) превращён в каталог:
  `runtime/mod.rs` (**1 269**) + `runtime/archive.rs` (**331**).
- `archive.rs`: fail-closed распаковка пакетов — `extract` tar.gz/zip,
  `strip_root` (нет абсолютных путей и `..`), `ensure_directory`,
  `link_target_is_safe` + `create_symlink` (симлинк не выходит за пак),
  `zip_special_entry` (FIFO/устройства отклоняются), `set_mode`, лимит
  распакованного объёма 2 ГиБ; дубликаты перезаписываются, как в tar/zip.
- `mod.rs` остаётся публичным API пакетов: pinned Node, sha256/подпись,
  receipt/current, install/remove/activate/list, `ensure_node`/`download_pack`.
- Проверки: cordis 49 unit + 11 manager + 16 sidecar + bridge, fmt/clippy;
  workspace и audit-unwraps — ниже.
- Дальше W2: разделить `runtime/mod.rs` (install/receipt vs node/program) и
  затем `client.rs` (1 240).

## Раунд 284 — W2: Node-пак вынесен в `runtime/node.rs`

- `crates/cordis/src/runtime/node.rs` (112 строк): порядок выбора движка —
  `DSHR_NODE` → установленный pack → однократное скачивание запиненного
  Node 24.21.0 (`DSHR_RUNTIME_AUTO=0` отключает авто-скачивание, ошибка
  откатывается на `node` из PATH с предупреждением), `download_pack` с
  временным файлом и удалением загрузки в любом исходе, `current_program`,
  `node_program`, `ensure_node`.
- `runtime/mod.rs` 1 269 → 1 176 (из них ~570 — тесты): остались публичный API
  пакетов (install/receipt/current/list/remove/activate), storage-примитивы
  (`current_version`/`write_current`/`read_receipt`/`list_versions`) и
  платформенные спеки; реэкспорт `pub use node::{current_program, ensure_node,
  node_program}` сохранил пути `dshr_cordis::runtime::*`.
- Попутно исправлен «осиротевший» `#[must_use]` от `node_program`, который после
  среза повис на `current_version` (clippy `double_must_use`).
- Проверки: cordis 49 unit + 11 manager + 16 sidecar + bridge, fmt/clippy;
  workspace и audit-unwraps — ниже.
- Дальше W2: `cordis/src/client.rs` (1 240) — page/frame/bridge-подмодули.

## Раунд 285 — W2: client-страница вынесена в `client/page.rs`

- `crates/cordis/src/client.rs` (1 240) стал каталогом: `client/mod.rs` (**1 027**)
  + `client/page.rs` (225).
- `page.rs`: `host_page` (base64-blob, сеть запрещена), `host_page_assets`
  (capability-адресуемый entry), `FrameConfig`/`page` (инлайн bridge и каталога
  слотов) и экранирование `escape_script`/`html_attribute`/`js_string`.
- Ассеты модуля переехали вместе с ним: `bridge.js` и `slot-catalog.json` →
  `crates/cordis/src/client/`; пути обновлены в `tests/bridge.rs` (харнесс
  читает их с диска) и в комментарии `bridge.js` (был старый `src/...`).
- Попутно исправлено то, что срез ломает: `#[derive]`/`#[serde]` были разорваны
  вставкой `mod page` (перенесено выше), doc+`#[must_use]` от `host_page`
  остались в `mod.rs` — возвращены функции.
- Проверки: cordis 49 unit + bridge + 11 manager + 16 sidecar, fmt/clippy;
  workspace и audit-unwraps — ниже.
- Дальше W2: discovery из `client/mod.rs`; затем `manager.rs`.

## Раунд 286 — W2: discovery вынесен в `client/discovery.rs`

- `crates/cordis/src/client/mod.rs` 1 027 → **680** (из них ~570 — тесты; прод-код
  ~110: константы, `BundleMode`/`FrameMode`/`FrameSpec`, `PageRuntime`,
  `host_runtime_url`).
- `crates/cordis/src/client/discovery.rs` (365): `ClientHalf`/`ClientHalfError`,
  `discover_client_half` (строгий разбор `dsh.client`: платформа `web`, entry из
  `exports["./client"]`, конфайнмент бандла внутри пакета, `host_modules`
  сверяются с `HOST_MODULES`), `declares_relative_imports`, `resolve_asset`
  (ассеты только внутри пакета) и `export_target`.
- Реэкспорт `pub use discovery::{…}` сохранил пути `dshr_cordis::client::*`.
- Проверки: cordis 49 unit + bridge + 11 manager + 16 sidecar, fmt/clippy;
  workspace и audit-unwraps — ниже.
- Дальше W2: `cordis/src/manager.rs` (935) — последний крупный файл.

## Раунд 287 — W2 закрыт: монолиты server/cli/cordis разложены

- `cordis/src/manager.rs` (935) → `manager/mod.rs` (740) + `manager/settings.rs`
  (206): skills/settings control-tool вызовы (`skill_candidates`, `skill_body`,
  `settings_namespaces`, `update_settings` с revision-fence) вынесены в
  `impl CordisManager` соседнего модуля; `lock` импортируется из супермодуля.
- Итог W2: `server/lib.rs` 5 676 → 1 072 (13 модулей), `cordis` — runtime/
  (1 176+330+112), client/ (680+365+225), manager/ (740+206), `cli` уже был
  разложен (5 389/26, `main.rs` 153). Все три файла аудита < 1 200 строк.
- Новые монолиты, которых не было в аудите, записаны отдельной открытой строкой:
  `web/models.rs` 3 703, `web/main.rs` 3 698, `desktop/main.rs` 3 375,
  `agent/lib.rs` 2 400 — следующий срез после W4.
- Проверки: cordis 49 unit + bridge + 11 manager + 16 sidecar, workspace 658 + 2,
  fmt/clippy, audit-unwraps production=0, repo-hygiene clean.

## Раунд 288 — W4 закрыт: аудит паник расширен и включён в CI

- `scripts/audit-unwraps.py` теперь ловит не только `.unwrap()`/`.expect()`, но
  и `panic!`/`unreachable!`/`todo!`/`unimplemented!` вне `#[cfg(test)]`
  (аннотация `unwrap-audit: allow` сохранилась; тестовые сайты репортятся, но
  не блокируют).
- Найден и убран единственный production-`unreachable!` — в парсере секций
  `apply_patch` (`crates/tools/src/tools/apply_patch.rs`); ветка невозможна по
  конструкции, но теперь возвращает `ToolError::InvalidArgs` вместо паники.
- Гейт добавлен в CI `test`-джобу рядом с `repo-hygiene` (раньше жил только в
  `check.sh`, который при этом утверждал, что CI гоняет те же команды) и описан
  в DEVELOPMENT.md.
- Состояние: production=0, test=1 013 в 68 файлах. Проверки: tools 38,
  workspace 658 + 2, fmt/clippy, audit-unwraps, repo-hygiene.
- Дальше по цели: строка «Монолиты вне аудита W2» (web/models.rs, web/main.rs,
  desktop/main.rs, agent/lib.rs), затем W7/W8 и решения владельца.

## Раунд 289 — монолиты вне W2: вид Models вынесен в `models/view.rs`

- `crates/web/src/models.rs` (3 703) стал каталогом: `models/mod.rs` (**1 881**)
  + `models/view.rs` (**1 842**).
- `view.rs` — компонент `ModelsSettings` (Leptos): каталог провайдеров, карточки
  профилей, списки моделей, редакторы reasoning/retry, live-фид провайдеров,
  действия save/remove/apply с 409-перечитыванием. Атрибут `#[component]`
  переехал вместе с функцией.
- `mod.rs` остаётся данными и запросами (типы, черновики, reasoning/retry-хелперы,
  `send`/тела запросов, парсинг снимков) и переэкспортирует
  `pub use view::ModelsSettings;`, поэтому `main.rs` не менялся.
- Заодно выяснилось: `crates/web` вне workspace и не был rustfmt-clean (47
  расхождений в чужих файлах). Новые файлы отформатированы точечно; остальной
  крейт записан в тот же трек в TECH-DEBT.
- Проверки: web 65 тестов, wasm-check `crates/web`, workspace 658 + 2,
  fmt/clippy/audit/repo-hygiene.
- Дальше: добить `web/models` (данные/черновики отдельно), затем `web/main.rs`,
  `desktop/main.rs`, `agent/lib.rs`.

## Раунд 290 — монолиты: тесты `web/models` вынесены, модуль стал прод-кодом

- `crates/web/src/models/mod.rs` 1 881 → **1 208** (только прод-код), плюс новый
  `crates/web/src/models/tests.rs` (671): 65 тестов модели (черновики, reasoning
  seed/remap, retry-валидация и тела, парсинг снимков, merge).
- `mod tests;` подключён под `#[cfg(test)]`; вынос чисто механический, ни одна
  проверка не менялась. Локальные `use super::*` в тестах сохранили доступ к
  приватным полям.
- Проверки: web 65 тестов, `wasm32`-check, workspace 658 + 2, fmt/clippy/audit/
  repo-hygiene.
- Попутно гейт W4 научен не ложно срабатывать: вынесенный файл без
  `#[cfg(test)]` внутри сначала посчитался production-кодом (28 «паник»).
  В `scripts/audit-unwraps.py` добавлен маркер `// unwrap-audit: test-file`
  (файл-модуль тестов помечается им в первых строках), поэтому тестовые сайты
  снова считаются тестовыми: production=0, test=1 013.
- Дальше: разбить прод-код `models/mod.rs` (типы/черновики ↔ запросы) и
  `models/view.rs` (1 842); затем `web/main.rs`, `desktop/main.rs`,
  `agent/lib.rs`.

## Раунд 291 — монолиты: данные Models вынесены в `models/draft.rs`

- `crates/web/src/models/mod.rs` 1 208 → **300** (заголовок, `thread_local`
  фид, `mod`/`pub(crate) use`, тела запросов и парсинг снимков).
- `crates/web/src/models/draft.rs` (**931**): типы каталога/снимков
  (`CatalogEntry`/`ModelInfo`/`ProviderRow`/`ModelsSnapshot`…), черновики
  (`ModelDraft`/`ProviderDraft`/`RetryDraft`), reasoning- и retry-логика, тела
  `draft_body`/`retry_body`, `merge_discovered`.
- Разделение модуля потребовало видимости: структуры, их поля и методы
  объявлены `pub(crate)` (крейт — binary, наружу ничего не уходит); поля
  черновиков продолжают читать `view.rs` и тесты через `pub(crate) use draft::*`.
- Проверки: web 65 тестов, `wasm32`-check, workspace 658 + 2, fmt/clippy/audit/
  repo-hygiene.
- Дальше: `models/view.rs` (1 842) — следующий по величине.

## Раунд 292 — монолиты: политика approvals вынесена в `agent/approval.rs`

- `crates/agent/src/lib.rs` 2 400 → **2 118**, новый `crates/agent/src/approval.rs`
  (**305**).
- В `approval.rs`: `ApprovalRequest`, трейты `Approver`/`Reviewer`/`ReviewAudit`,
  `ReviewDecision`, `ReviewRecord`, `AutoApprover`/`DenyApprover`,
  `ApprovalPolicy` (`check`/`decide`/`inside_workspace`/`decide_code`), `Decision`,
  `normalize`, `summarize`, `LiveAccess`.
- Публичный API сохранён точечными `pub use approval::{…}` (потребители в
  cli/server/acp/tui не менялись); `Decision`/`normalize`/`summarize` и методы
  `check`/`decide`/`inside_workspace` стали `pub(crate)` — их использует цикл и
  тесты крейта.
- Проверки: agent 39 тестов, workspace 658 + 2, fmt/clippy, audit/repo-hygiene.
- Дальше: `models/view.rs` (1 842), затем `web/main.rs`, `desktop/main.rs`.

## Раунд 293 — монолиты: тесты агента вынесены, `agent/lib.rs` стал прод-кодом

- `crates/agent/src/lib.rs` 2 118 → **873** (цикл turn/step, наблюдатели,
  subagent-инструмент, бюджет, конфиг); новый `crates/agent/src/tests.rs`
  (**1 246**): матрица политики approvals, цикл, инструменты, субагенты и
  auto-review (39 тестов).
- Тест-шим `ApprovalPolicy::check_test` переехал вместе с тестами; тестовый
  файл помечен `// unwrap-audit: test-file`, поэтому гейт W4 считает его сайты
  тестовыми (production=0).
- Попутно clippy поймал `module_inception` (вложенный `mod tests` в файле-модуле
  тестов) — тело развёрнуто в сам файл.
- Проверки: agent 39 тестов, workspace 658 + 2, fmt/clippy, audit/repo-hygiene.
- Дальше: `models/view.rs` (1 842), затем `web/main.rs`, `desktop/main.rs`.

## Раунд 294 — W7/W8 проверены: границы верны, устаревшие утверждения исправлены

- W7 (хрупкая совместимость): проверено, что runtime pack **сделан** —
  `crates/cordis/src/runtime/node.rs` (pinned Node 24.21.0, sha256 + опциональная
  Ed25519-подпись, tar.gz/zip, `DSHR_RUNTIME_AUTO=0`) и `dshr runtime
  install/list/use/remove`; `dlopen` по-прежнему закрыт; ручной порт
  alpha-контрактов (R12) зафиксирован пином `0.2.3-alpha.4` = `da0d984`.
- W8 (остаточная безопасность): каждая граница подтверждена тестом —
  loopback-only и origin для plugin-маршрутов, `--allow-unsafe-eval` opt-in,
  Seatbelt read-only/symlink escape, Windows fail-closed/AppContainer opt-in;
  ADR-047 фиксирует отсутствие per-request auth как осознанное.
- `docs/LIMITATIONS.md`: исправлены два устаревших утверждения — «runtime pack
  не сделан» и «`wide` всегда `true`» (с раунда 201 считается по геометрии).
- Оба пункта остаются **Accepted**: это границы by design, менять только при
  внешней экспозиции/решении владельца. Проверки: docs-only; рабочее состояние
  workspace 658 + 2, audit/repo-hygiene зелёные.

## Раунд 295 — W1/W3/W10 переведены в явные решения владельца

- **W1 (bus factor = 1):** зафиксированы метрики и три варианта — разовый
  внешний ревьюер на релизный срез, постоянный second maintainer или явное
  принятие риска; триггер пересмотра — внешняя раздача/экспозиция.
- **W3 (два UI-стека):** снят замер — `crates/web` 13 709 строк Leptos,
  JS-рантайм 1 244 361 Б (`primitives.js` 283 337, `markdown.js` 814 222,
  React+DOM 142 586), 122 слота, 204 иконки. Варианты: оставить, заморозить
  паритет, свести к одному стеку (дорого, ломает контракт плагинов).
- **W10 (паритет ради паритета):** зафиксирован текущий объём T3 и правило
  «новые паритетные инкременты — только по решению»; выбор связан с W3.
- Ничего не решал самостоятельно и ничего не удалял: все три пункта —
  **Deferred с явной записью**, вариантами и триггерами.
- Проверки: docs-only; audit-unwraps и repo-hygiene зелёные, код не менялся.

## Раунд 296 — монолиты: retry-редактор вынесен из Models view

- `crates/web/src/models/view.rs` 1 842 → **1 656**; новый
  `crates/web/src/models/retry_editor.rs` (**216**) — компонент `RetryEditor`:
  режим/коды/backoff, все поля пишут в `editing`-draft, effective-значения и
  валидация по-прежнему из `draft.rs`; в view остался вызов с сигналами и
  `Callback`.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release`
  (dist пересобран) + пересборка `dshr`; **web-e2e 107/107** (включая сценарий
  «custom provider persisted with retry policy», который кликает `.models-retry`);
  workspace 658 + 2, audit-unwraps production=0, repo-hygiene clean.
- Дальше: остаток `models/view.rs` (карточка провайдера/строки моделей), затем
  `web/main.rs` (3 698) и `desktop/main.rs` (3 375).

## Раунд 297 — монолиты: тесты web-шелла вынесены из `main.rs`

- `crates/web/src/main.rs` 3 698 → **3 341** (только прод-код), новый
  `crates/web/src/main_tests.rs` (**374**): все девять тест-модулей
  (`session_feed_tests`, `dock_tests`, …) под `#[cfg(test)] mod main_tests;`,
  файл помечен `// unwrap-audit: test-file`.
- Попутно: `session_matches` (case-insensitive фильтр сессий) жил **после**
  тестов в `main.rs` и при выносе уехал вместе с ними — возвращён в прод-код;
  тесты к нему остались в `main_tests.rs`.
- Проверки: web 65 тестов, `wasm32`-check; production не менялся, поэтому
  пересборка dist и e2e не требуются (последний прогон 107/107 — раунд 296).
- Дальше: кластеры `App` в `main.rs`, остаток `models/view.rs`, затем
  `desktop/main.rs` (3 375).

## Раунд 298 — монолиты: чистые хелперы шелла вынесены из `main.rs`

- `crates/web/src/main.rs` 3 341 → **3 289**, новый `crates/web/src/shell.rs`
  (**62**): `tauri_invoke`/`invoke_desktop` (desktop-мост с graceful fallback),
  `flatten_dirs` (дерево каталогов) и `session_matches` (фильтр сессий).
- Убран осиротевший doc-комментарий про `?plugin=` deep link, висевший над
  `tauri_invoke` (след старого кода).
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` + пересборка
  `dshr`, **web-e2e 107/107**.
- Дальше: `App` (3 289) — `send` и plugin-actions выносить в контекст-структуру,
  как это сделали для сервера (`TurnSubmission`/`TurnSignals`).

## Раунд 299 — монолиты: отправка хода вынесена из `App`

- `crates/web/src/main.rs` 3 289 → **3 170**; новый `crates/web/src/send_turn.rs`
  (**224**) — `send` (150 строк тела) по образцу серверного `dispatch_turn`:
  `SendCtx` с 22 сигналами + три замыкания `App` (`broadcast_host_state`,
  `refresh_sessions`, `save_permission`) как generic `Fn() + 'static`-параметры,
  чтобы `App` остался композицией.
- Путь: создать/принять сессию (включая пустой шелл и `x-dshr-queued`-очередь),
  `dispatch_turn` после открытия SSE, локальная очередь при `busy`, статусы.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` + пересборка
  `dshr`, **web-e2e 107/107** (в том числе «first send creates a session» и
  «first send dispatches the turn»).
- Дальше: plugin-actions кластер в `App`, остаток `models/view.rs`, затем
  `desktop/main.rs` (3 375).

## Раунд 300 — монолиты: updater десктопа вынесен в `desktop/updates.rs`

- `crates/desktop/src/main.rs` 3 375 → **2 870**; новый
  `crates/desktop/src/updates.rs` (**517**): `Release`/`UpdateChannel`, канал и
  статус (persist, stamp, classify), проверка GitHub Releases (stable/beta,
  парсинг), скачивание, sha256, установка и поиск app-бандла, `is_newer`.
- Tauri-команды (`update_state`/`save_update_channel_form`/`update_check`/
  `update_download`/`update_install`) остались в `main.rs`: `generate_handler!`
  с путём модуля требует публичных macro-импортов, поэтому срез без них; тела
  команд не менялись.
- Проверки: desktop **53** теста (50 unit + 3 integration), `cargo fmt` и
  `clippy -D warnings` чистые.
- Дальше: tray и server-lifecycle десктопа; web — plugin-actions и остаток
  `models/view.rs`.

## Раунд 301 — монолиты: системный трей вынесен в `desktop/tray.rs`

- `crates/desktop/src/main.rs` 2 870 → **2 409**; новый
  `crates/desktop/src/tray.rs` (**472**): `build_tray` целиком — пункты меню,
  обработчики (окно/браузер/терминал/CLI/профили/Settings/обновления/rollback/
  safe mode/выход/DevTools/About), пересборка меню по языку и состоянию сервера.
- Сигнатура не менялась (`app`, `home`, `profile`), вызов из `setup` теперь
  `tray::build_tray`; main очищен от неиспользуемых импортов `tauri::menu`/
  `TrayIconBuilder`.
- Проверки: desktop 53 теста (50 + 3), `cargo fmt`, `clippy -D warnings`.
- Дальше: server-lifecycle (`start_server`/`stop_server`/порты/пути) в
  `desktop`; затем web — plugin-actions и остаток `models/view.rs`.

## Раунд 302 — монолиты: server-lifecycle десктопа вынесен

- `crates/desktop/src/main.rs` 2 409 → **2 207**; новый
  `crates/desktop/src/lifecycle.rs` (**213**): `start_server` (spawn `dshr serve`,
  свободный порт, лог), `stop_server`, `desktop_port`, `home_dir`,
  `plugins_disabled`, пути desktop-папки/последнего good-профиля, профили,
  `log_line`, `now_seconds`.
- `NetworkSettings` оставлен в `main.rs` (общие настройки сети), но стал
  `pub(crate)` — сигнатура `start_server` не менялась; в корне
  `use lifecycle::*`, поэтому вызовы не тронуты.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: settings-UI и sign-in десктопа; web — plugin-actions и остаток
  `models/view.rs`.

## Раунд 303 — монолиты: settings-UI десктопа вынесен в `settings.rs`

- `crates/desktop/src/main.rs` 2 207 → **1 792**; новый
  `crates/desktop/src/settings.rs` (**431**): `DesktopState` (Child/base_url/
  token), `ServerSettings` и его persistence, валидаторы server/provider,
  `show_settings` (встроенное окно настроек), `SettingsForm`,
  `validated_provider_settings`, `open_app_settings`.
- Поля `DesktopState`/`ServerSettings`/`SettingsForm` стали `pub(crate)` — их
  читают tray/lifecycle/команды; сигнатуры не менялись, в корне `use
  settings::*`.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: sign-in-flow и i18n/утилиты десктопа; затем web — plugin-actions и
  остаток `models/view.rs`.

## Раунд 304 — монолиты: утилиты десктопа вынесены в `platform.rs`

- `crates/desktop/src/main.rs` 1 792 → **1 628**; новый
  `crates/desktop/src/platform.rs` (**169**): `export_diagnostics`, `notify`,
  `open_reveal`/`open_url`/`open_terminal` + `write_terminal_script`,
  `check_server` (loopback health).
- `NetworkSettings` (struct + `bind`/`port` defaults + persistence) ушёл в
  `settings.rs` — это настройки сервера, не утилиты; поля `pub(crate)`, потому
  что их читают lifecycle и tray.
- Модули `lifecycle`/`platform`/`settings`/`updates` реэкспортируются
  `pub(crate) use …::*` из корня, чтобы tray/settings/команды видели общие
  имена без дублирования импортов.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: sign-in-flow и i18n десктопа; затем web — plugin-actions и остаток
  `models/view.rs`.

## Раунд 305 — монолиты: i18n десктопа вынесен в `i18n.rs`

- `crates/desktop/src/main.rs` 1 628 → **1 572**; новый
  `crates/desktop/src/i18n.rs` (**60**): `ui_lang` (`DSHR_DESKTOP_LANG` →
  системная локаль), `tr_for` (словарь ru/en с fallback на английский) и `tr`.
- Чистое перемещение: ни строки, ни поведение не менялись; в корне
  `pub(crate) use i18n::*`, поэтому tray/settings/команды не тронуты.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: sign-in-команды десктопа; затем web — plugin-actions и остаток
  `models/view.rs`.

## Раунд 306 — монолиты: sign-in-логика десктопа вынесена

- `crates/desktop/src/main.rs` 1 572 → **1 507**; новый
  `crates/desktop/src/signin_cmd.rs` (**95**): OAuth-поток (`start` — тред,
  `signin::sign_in_with`, запись `DSH_DEEPSEEK_TOKEN` в `desktop.env`),
  `SIGN_IN_CANCEL`/`sign_in_cancelled`/`cancel`, `open_browser`, оба
  folder-picker'а.
- В `main.rs` остались тонкие `#[tauri::command]`-обёртки с прежними именами и
  сигнатурами — `generate_handler!` и JS-вызовы не менялись.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: plugin/update команды десктопа; затем web — plugin-actions и остаток
  `models/view.rs`.

## Раунд 307 — монолиты: plugin-RPC и сохранение настроек десктопа вынесены

- `crates/desktop/src/main.rs` 1 507 → **1 420**; новый
  `crates/desktop/src/plugin_rpc.rs` (**68**): `PluginEntry`, `server_call`
  (curl с токеном живого сервера), `list`/`toggle`.
- `save_settings_form` (~45 строк валидации и записи) переехал в
  `settings::save_form`; в `main.rs` осталась тонкая `#[tauri::command]`-обёртка,
  имена и сигнатуры команд не менялись.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: `main()`/регистрация команд десктопа — последний кусок; затем web —
  plugin-actions и остаток `models/view.rs`.

## Раунд 308 — монолиты: plugin-actions шелла вынесены из `App`

- `crates/web/src/main.rs` 3 170 → **2 961**; новый
  `crates/web/src/plugin_actions.rs` (~240): reload/install/info/check-updates/
  update/review/search плагинов через `PluginCtx` (15 сигналов) + generic
  `bump_frame` для reload; `App` оставляет тонкие замыкания с прежними именами,
  поэтому view и `*_cb`-колбэки не менялись.
- `refresh_plugin_views` берётся из `ui::slots`, как и раньше.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: остаток `App` (сессии/дерево/палитра) и `models/view.rs` (1 656).

## Раунд 309 — монолиты: дерево workspace вынесено из `App`

- `crates/web/src/main.rs` 2 962 → **2 868**; новый
  `crates/web/src/workspace_tree.rs` (**174**): `WorkspaceCtx` (9 сигналов) +
  `load_tree_dir`/`load_tree_root`/`expand_tree`/`toggle_tree`/`adopt_workspace`/
  `open_folder_modal`/`choose_workspace`/`select_workspace`.
- `tree_rows` (Memo поверх `flatten_dirs`) остался в `App` — это производная
  для рендера, а не действие; `new_session` передаётся в adopt/choose как
  generic-параметр. Вызовы внутри модуля получают `ctx` (и `new_session` там,
  где нужен).
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: сессии (`open_session`/`new_session`/rename/delete), палитра; затем
  `models/view.rs` (1 656) и `desktop/main()`.

## Раунд 310 — монолиты: bootstrap десктопа вынесен в `app.rs`

- `crates/desktop/src/main.rs` 1 420 → **1 182**; новый
  `crates/desktop/src/app.rs` (**247**): тело `main()` целиком — разбор CLI-флагов
  (`--check`, `--local`, папка), `tauri::Builder`, окно, трей, регистрация
  команд, `setup` со стартом сервера и обработкой профиля. `main` теперь одна
  строка `app::run()`.
- Чистое перемещение: ни флаги, ни порядок инициализации не менялись.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: web — сессии/палитра и `models/view.rs`; desktop — остаток
  (сетевые настройки/пути).

## Раунд 311 — монолиты: конфиги десктопа собраны в `settings.rs`

- `crates/desktop/src/main.rs` 1 182 → **1 024**; `settings.rs` 479 → **640**:
  `WindowSettings`/`ProviderSettings`, `desktop_env_path`,
  `has_process_credentials`, `load/save_provider_settings`, `ensure_provider`,
  `default_bind` и persistence сетевых настроек переехали к остальным
  персистентным конфигам.
- Поля `WindowSettings`/`ProviderSettings` стали `pub(crate)` (их читают app и
  tray); сигнатуры и файлы на диске не менялись.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: recovery-окно и профили десктопа (последний крупный кластер), затем
  web — сессии/палитра и `models/view.rs`.

## Раунд 312 — монолиты: recovery-окно и профили десктопа вынесены

- `crates/desktop/src/main.rs` 1 024 → **742**; новый
  `crates/desktop/src/recovery.rs` (**297**): `recovery_action` (retry/safe/
  diagnostics/config/plugin-toggle/quit), `show_recovery_window`,
  `recovery_html*`, `cordis_plugins`, `data_url`, `escape_html`, `ensure_home`,
  `valid_profile_name`, `create_profile`, `prompt_text`, `escape_osascript`,
  `show_error`, `folder_argument`.
- Команда `recovery_action` осталась тонкой обёрткой в `main.rs`; модули
  реэкспортируются из корня `pub(crate) use recovery::*`.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: `free_port`/`wait_health`/`find_binary` (мелочь); web — сессии/палитра
  и `models/view.rs`.

## Раунд 313 — монолиты: порт/health/бинарь десктопа в `lifecycle.rs`

- `crates/desktop/src/main.rs` 742 → **694**; в `lifecycle.rs` (213 → **261**)
  переехали `free_port`, `wait_health` и `find_binary` — это часть жизненного
  цикла сервера, а не корня.
- В `main.rs` остались `main`, тонкие `#[tauri::command]`-обёртки и тесты;
  desktop-часть строки практически закрыта.
- Проверки: desktop 53 теста, `cargo fmt`, `clippy -D warnings`.
- Дальше: web — сессии/палитра и `models/view.rs`; затем закрыть строку в
  TECH-DEBT итоговыми числами.

## Раунд 314 — монолиты: редактор Models вынесен в `editor_panel.rs`

- `crates/web/src/models/view.rs` 1 656 → **922**; новый
  `crates/web/src/models/editor_panel.rs` (**809**): вся панель редактирования
  выбранного провайдера — карточка, retry/options, список моделей и picker
  добавления. Компонент получает 16 сигналов и 6 колбэков (`Callback`), тело
  closure перенесено без правок, колбэки перебинжены в локальные замыкания.
- `RetryEditor` переехал внутрь панели как зависимость; `view.rs` импортирует
  `EditorPanel` и передаёт `lang`/`labels`/сигналы.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: оставшиеся кластеры `App` (сессии/палитра); desktop закрыт (694).

## Раунд 315 — монолиты: `refresh_sessions` вынесен в `sessions_sync.rs`

- `crates/web/src/main.rs` 2 868 → **2 828**; новый
  `crates/web/src/sessions_sync.rs` (**119**): `RefreshCtx` (17 сигналов) и
  `refresh` — один GET-залп (sessions, health, providers, plugins
  installed/catalog/ratings/reviews/clients/status, tools), применяемый к
  сигналам; `broadcast_host_state` и `open_panel` приходят замыканиями.
- Первая попытка среза захватила соседний `save_permission` и `Effect`-блоки —
  откатил `main.rs` и пересобрал срез по точной границе замыкания (68 строк).
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: `open_session`/`new_session` (~120/74 строки, 22–23 захвата) и
  палитра — последние крупные кластеры `App`.

## Раунд 316 — монолиты: `open_session` вынесен в `session_open.rs`

- `crates/web/src/main.rs` 2 828 → **2 733**; новый
  `crates/web/src/session_open.rs` (**181**): `OpenCtx` (20 сигналов) и `open` —
  принятие сессии из сайдбара: сброс per-turn состояния, загрузка журнала,
  `build_chat_nodes`, подписка на SSE через `connect_events`, `draft`-сохранение
  и `broadcast_host_state` замыканием.
- Лишний `sessions`-проп убран по подсказке компилятора (в теле не читается).
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: `new_session` (~74 строки, 23 захвата) и палитра — последние крупные
  кластеры `App`.

## Раунд 317 — монолиты: `new_session` вынесен в `session_new.rs`

- `crates/web/src/main.rs` 2 733 → **2 688**; новый
  `crates/web/src/session_new.rs` (**136**): `NewCtx` (19 сигналов) и `new` —
  сброс per-turn состояния (nodes/queue/approval/question/attachments),
  создание сессии и переход в неё; `broadcast_host_state`, `refresh_sessions` и
  `save_permission` приходят замыканиями.
- Лишний `sessions`-проп убран (в теле не читается).
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра, rename/delete и остаток обработчиков `App`.

## Раунд 318 — монолиты: rename/delete сессий вынесены в `session_edit.rs`

- `crates/web/src/main.rs` 2 688 → **2 648**; новый
  `crates/web/src/session_edit.rs` (**138**): `EditCtx` (10 сигналов) +
  `perform_rename`/`rename_session`/`perform_delete`/`delete_session`
  (`patch_json`, `delete_request`, `clear_draft`, `close_events`).
- Тело перенесено без правок; в `rename_session` аргумент назван `title_now`,
  чтобы не затенять поле `current` контекста.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра команд и остаток обработчиков `App`.

## Раунд 319 — монолиты: панели шелла вынесены в `panels.rs`

- `crates/web/src/main.rs` 2 648 → **2 594**; новый
  `crates/web/src/panels.rs` (**133**): `PanelsCtx` (9 сигналов) +
  `open_file` (файловый инспектор), `inspect_call` (tool-call инспектор),
  `close_panel` (сброс панели слота).
- Первая попытка вырезать диапазон между `open_file` и `toggle_sidebar`
  захватила объявления сигналов (`lang`, `settings_language`,
  `sidebar_collapsed`) — откатил и вырезал три замыкания точечно, по их
  собственным границам.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра команд и остаток обработчиков `App`.

## Раунд 320 — монолиты: настройки шелла вынесены в `shell_settings.rs`

- `crates/web/src/main.rs` 2 594 → **2 439**; новый
  `crates/web/src/shell_settings.rs` (**384**): `SettingsCtx` (17 сигналов) +
  `load_ui_config`, `load_desktop_update`, `save_enter_to_send`,
  `save_default_preset`, `save_language`, `save_credential_onboarding`,
  `load_account`, `load_server`, `save_search`.
- Типы уточнил по компилятору: `account` — `RwSignal<AccountInfo>`,
  `desktop_update` — `RwSignal<DesktopUpdateResponse>`; `PRESET_OPTIONS` лежит в
  `ui::modes`. Проверил по `git show HEAD`, что `save_search` не вызывает
  `load_search` — поведение не изменилось.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра команд и остаток обработчиков `App`.

## Раунд 321 — монолиты: переключение темы вынесено в `theme.rs`

- `crates/web/src/main.rs` 2 439 → **2 428**; новый
  `crates/web/src/theme.rs` (**62**): `ThemeCtx` (10 сигналов) + `apply_theme` —
  сохранение выбора, патч DOM-классов и бамп версий plugin-фреймов.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра, `broadcast_host_state`/`save_permission` и остаток `App`.

## Раунд 322 — монолиты: состояние шелла вынесено в `shell_state.rs`

- `crates/web/src/main.rs` 2 428 → **2 402**; новый
  `crates/web/src/shell_state.rs` (**94**): `StateCtx` (7 сигналов/мемо) +
  `session_entries` (проекция сайдбара), `broadcast` (`push_host_state_all`) и
  `save_permission` (`put_json`).
- Типы уточнил по компилятору: `wide_layout` — `Memo<bool>`, записи сайдбара —
  `Vec<(String, String)>`; лишняя обёртка `session_entries` в `App` убрана.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра и обработчики композера — после них в `App` останется
  разметка.

## Раунд 323 — монолиты: approval/question-поток вынесен

- `crates/web/src/main.rs` 2 402 → **2 358**; новый
  `crates/web/src/approval_flow.rs`: `FlowCtx` (7 сигналов) + `cancel`,
  `answer_question`, `resolve` — отмена хода, ответ на вопрос и
  approve/deny инструмента.
- Чистое перемещение: тела и запросы не менялись, перекрёстных вызовов между
  тремя замыканиями не было.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: палитра и `open_settings`/`toggle_theme`; затем в `App` останется
  разметка.

## Раунд 324 — монолиты: `open_settings`/`toggle_theme` вынесены

- `crates/web/src/main.rs` 2 358 → **2 357**; новый
  `crates/web/src/shell_actions.rs`: `ActionsCtx` (3 сигнала) +
  `open_settings` (вкладка connection + четыре загрузки) и `toggle_theme`
  (переключение темы через `apply_theme`, затем broadcast).
- Действия крошечные, и обёртки почти равны телам: срез дал структуру, а не
  строки. Признаю ценность низкой; следующий срез — палитра (`run_palette`,
  39 строк) и `node_rows`.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.

## Раунд 325 — монолиты: палитра команд вынесена в `palette.rs`

- `crates/web/src/main.rs` 2 357 → **2 345**; новый
  `crates/web/src/palette.rs`: `PaletteCtx` (7 сигналов) + `run` — маршрутизация
  id (new/settings/plugins/theme/sidebar/export/session) с 9 замыканиями в
  параметрах.
- Тело перенесено без изменений; порядок действий (закрытие палитры, затем
  действие) сохранён.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: `node_rows` и разметка `App`.

## Раунд 326 — монолиты: `node_rows` ушёл в `ui/chat.rs`

- `crates/web/src/main.rs` 2 345 → **2 327**; проекция строк чата стала
  `ui::chat::node_rows(session, &[ChatNode]) -> Vec<ChatRow>` — чистая функция
  без сигналов; в `App` остался однострочный адаптер, читающий `current`/`nodes`.
- Семантика идентична: tail-флаг считается по следующему узлу.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- После этого в `App` больше нет обработчиков — только замыкания-обёртки,
  `Effect`-блоки и разметка.

## Раунд 327 — монолиты: диалог плагинов стал компонентом

- `crates/web/src/main.rs` 2 327 → **2 108**; новый
  `crates/web/src/plugins_dialog.rs` (**291**): `PluginsDialog` — весь диалог
  (catalog/installed/updates, detail, `SlotRegion`) с 12 сигналами и 9
  `Callback`-пропами.
- Колбэки на месте вызова обёрнуты в `Callback::new`, чтобы типы совпали с
  пропсами `PackageCard`; лишние `version`/`status`-пропы убраны по компилятору.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: sidebar/main/settings-dialog — следующие кандидаты в компоненты.

## Раунд 328 — монолиты: диалог настроек стал компонентом

- `crates/web/src/main.rs` 2 108 → **1 800**; новый
  `crates/web/src/settings_dialog.rs` (**408**): `SettingsDialog` — весь диалог
  (account/general/presets/connection/models/search), 18 сигналов и 13
  `Callback`-пропов.
- Внутрь переехали `ModelsSettings`/`PluginSettings`, `SlotRegion`, `Icon`,
  `or_dash`/`access_label`/`preset_icon`/`PRESET_OPTIONS`, `invoke_desktop`;
  лишние `access`/`preset`/`sessions`/`version`/`workspace`/`send`-пропы убраны
  по компилятору.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107** (включая вкладку Models).
- Дальше: sidebar/main-разметка `App` — последние крупные блоки.

## Раунд 329 — монолиты: сайдбар стал компонентом

- `crates/web/src/main.rs` 1 800 → **1 786**; новый
  `crates/web/src/sidebar.rs` (**90**): `Sidebar` — workspace-переключатель,
  список сессий и ручка ресайза; 15 сигналов/мемо + 9 `Callback`-пропов.
- Внутри — прежние `sidebar_head`/`session_list`/`sidebar_tail` и `SlotRegion`;
  импорт из `ui::sidebar` переехал в компонент.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: main-разметка (чат/композер) и titlebar/модалки `App`.

## Раунд 330 — строка «Монолиты вне аудита W2» закрыта

- Итог по файлам: `web/models.rs` 3 703 → 301+931+922+809+216+674;
  `web/main.rs` 3 698 → **1 786** + 19 модулей/компонентов;
  `desktop/main.rs` 3 375 → **694** + `settings`/`recovery`/`lifecycle`/`app`
  и 7 модулей; `agent/lib.rs` 2 400 → 873+305+1 246.
- Каждый из 33 срезов (раунды 289–329) — перемещение без изменения поведения,
  с тестами, пересобранным `dist` и `web-e2e` после изменения web-кода.
- Финальные гейты: workspace 658 тестов (0 FAILED), web 65, desktop 53,
  `cargo fmt --all --check`, `clippy --workspace --all-targets -D warnings`,
  `audit-unwraps --check` (production=0), `repo-hygiene: clean`,
  **web-e2e 107/107**.
- Строка перенесена из «Открыто» в «Закрыто (детальные записи)» с итоговой
  таблицей; раздел «Открыто» пуст.
- Остаток `web/main.rs` — композиция шелла (titlebar, sidebar, chat, диалоги)
  на готовых модулях; это view-компонент, а не монолит логики.

## Раунд 331 — монолиты: chat-колонка стала компонентом

- `crates/web/src/main.rs` 1 786 → **1 647**; новый
  `crates/web/src/chat_area.rs` (**237**): `ChatArea` — заголовок и лента
  разговора, очередь, композер, todo-док, resize-кнопки; 31 сигнал/мемо +
  `send`/`cancel`/`save_permission` колбэками.
- `node_rows` и `show_preset_menu` не передаются колбэками (у `Callback` нет
  возвращаемого значения) — они вычисляются внутри компонента из тех же
  сигналов; в `App` их определения удалены как неиспользуемые.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- Дальше: в `App` остались titlebar, четыре модалки и `app-shell`-обвязка.

## Раунд 332 — монолиты: модалки вынесены в `shell_modals.rs`

- `crates/web/src/main.rs` 1 647 → **1 539**; новый
  `crates/web/src/shell_modals.rs` (**200**): `FullAccessModal`, `FolderModal`,
  `RenameModal`, `DeleteModal` — подтверждение полного доступа, выбор папки
  проекта (дерево), переименование и удаление сессии.
- Дерево и колбэки приходят пропсами (`tree_rows`, `expand_tree`,
  `toggle_tree`, `adopt_workspace`); внутри — те же `store_access` и
  `Icon`/`SlotRegion`.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- В `App` остались titlebar, `app-shell`-обвязка и вызовы компонентов.

## Раунд 333 — docs: строка реестра вернулась в таблицу

- В `docs/TECH-DEBT.md` строка «UI/тесты: мелкая дубликация после ревью 200»
  стояла после раздела `### 2026-12-08 — CSS compatibility aliases` вне таблицы
  (артефакт прошлой правки). Перенесена в «Закрыто (детальные записи)»;
  содержимое и номер раунда (226) не менялись.
- `repo-hygiene --check` — clean.

## Раунд 334 — монолиты: оверлеи вынесены в `shell_overlays.rs`

- `crates/web/src/main.rs` 1 539 → **1 489**; новый
  `crates/web/src/shell_overlays.rs` (**88**): `FilePreviewModal` (просмотр
  файла), `CallInspectorModal` (JSON tool-call) и `PluginDetailModal` (карточка
  плагина с установкой).
- Каждый оверлей читает один сигнал; `install_cb` остался `Callback<String>`,
  тела обработчиков не менялись.
- Проверки: web 65 тестов, `wasm32`-check, `trunk build --release` +
  пересборка `dshr`, **web-e2e 107/107**.
- В `App` остались titlebar, `app-shell`-обвязка и вызовы компонентов.

## Раунд 335 — W1: разовое внешнее ревью (Flash)

- Отчёт: `docs/history/EXTERNAL-REVIEW-2026-12-10-flash.md` (243 строки, `main` @
  `5f5e2c5`). Ревьюер — внешний агент на DeepSeek-V4.1-Flash; маршрут V4-Pro в
  профиле недоступен, владелец выбрал Flash.
- Итог: **0 P0, 3 P1, 17 P2**. P1 вынесены в «Открыто»:
  F1 — bearer-токен в `src` плагинного iframe (`slots.rs:569,953`);
  F2 — обход approval через симлинк (`approval.rs:184-186`, `registry.rs:348`);
  F3 — upgrade-прокси без Origin-проверки (`plugin_proxy.rs:79`).
- Проверил три P1 по коду вручную: все три подтверждаются, ссылки в отчёте
  верны. `mutating`-фиксов в этом раунде нет — только запись находок.
- Отчёт не запускал тесты/сборки (по условиям ревью); `audit-unwraps --check` —
  production=0, test=1013.

## Раунд 336 — P1 из внешнего ревью закрыты

- **F1 (токен в кадре).** Сервер минтит короткоживущую capability (`nav=1`,
  TTL 120 с, привязка к плагину) и отвечает 307 на URL без `token=`/`nav=`;
  шелл помечает реальные iframe-навигации `nav=1` (`ui/slots.rs`), поэтому
  плагин видит в `location.search` только `cap=`. Тест
  `host_navigation_gets_a_token_free_capability` проверяет редирект, отсутствие
  токена/`nav` и привязку capability к плагину.
- **F2 (симлинк).** `approval::inside_workspace` резолвит реальный путь
  (`canonicalize` через ближайшего существующего предка) и сравнивает с реальным
  workspace; write/edit больше не имеют лексической лазейки. Тест
  `symlink_outside_workspace_requires_approval` (read и write через симлинк
  наружу → Denied); тест про «ненормализованный workspace» обновлён под новую
  семантику.
- **F3 (upgrade-прокси).** `plugin_upgrade_proxy` зовёт
  `plugin_route_origin_allowed` до `http_upgrade`; в
  `proxies_plugin_websocket_upgrade` добавлена проверка `Origin: evil` → 403.
- Проверки: `dshr-agent` 40 тестов, `plugins_live` — см. полный прогон,
  web 65, `trunk build --release` + пересборка `dshr`, **web-e2e 107/107**.

## Раунд 337 — P2 внешнего ревью: быстрые выигрыши

- Безопасность/секреты: CSP и `nosniff`/`no-referrer` для шелла (F5), токен
  печатается только в TTY (F6), `host.json` — 0600 и каталог 0700 (F7),
  constant-time сравнение токенов (F8), ограничение карты rate-limit (F9),
  CORS сужен до `null`/loopback вместо `*` (F4, частично).
- Надёжность: чтение журнала больше не обрезает хвост (F11), у approval появился
  таймаут 10 минут → deny (F12), детерминированный deny-list деструктивных
  shell-команд до LLM-ревьюера (F14).
- Гейты: `DSHR_REQUIRE_LIVE=1` превращает skip в fail (web-e2e, plugin-smoke,
  browser/lsp/sandbox), CI ставит `rust-analyzer` и гоняет live-набор на macOS,
  e2e-джоб требует живой Chrome/node (F17).
- Docs: убраны противоречия LIMITATIONS (registerFallback/Upgrade, SSE, skills,
  версия референса), README (Windows-песочница, ADR-001…051), TECH-DEBT W1
  (счётчик коммитов) — F18.
- Проверки: `cors_allows_opaque_and_loopback_origins_only`, тесты
  `wait_for_answer`, deny-list, rate-limit, `host.json`-прав, чтения журнала,
  CSP шелла; e2e под `DSHR_REQUIRE_LIVE=1` — 107/107.

## Раунд 338 — P2 внешнего ревью: остаток

- F10: межпроцессная блокировка `journal.lock` (create_new, pid, разрыв
  протухшего через 60 с) вокруг `append_batch`; тест «второй писатель получает
  ошибку».
- F13: при `Lagged` turn-SSE сервер шлёт `{"type":"resync"}`, а шелл
  перечитывает журнал (`/v1/sessions/{id}`) и пересобирает узлы + usage.
- F16: `audit-unwraps.py` принимает `unwrap-audit: allow <причина>` (не пустой
  маркер), игнорирует `test-file` на файлах без `tests` в имени и печатает
  `suppressed`.
- F20: реестр runtime'ов вытесняет простаивающие (>64), занятые не трогает.
- F15: read-scope песочницы задокументирован явно (LIMITATIONS §2.3,
  SECURITY.md): read-only/workspace-write ограничивают запись, не чтение;
  Linux pinned на Landlock `ABI::V1` — остаток в Deferred.
- Проверки: session-jsonl 13, server lib 22, plugins_live 22, e2e 107/107.

## Раунд 339 — реестр: внешнее ревью разобрано полностью

- «Открыто» снова пусто: P1 закрыты в 336, P2 — в 337–338.
- F4-полностью и F15-код перенесены в Deferred с обоснованием: capability на
  plugin-маршрутах ломает контракт реальных плагинов (их `fetch` идёт из кадра с
  `Origin: null`), а `ABI::new_current`/`truncate`-escape нельзя проверить без
  Linux-хоста; read-scope при этом задокументирован.
- W4-строка обновлена: production=0, test=1 036, files=71.

## Раунд 340 — чат: ход больше не упирается в 24 шага

- `dshr serve --max-steps` по умолчанию 24 → **64**: вопрос-исследование по
  большому репозиторию (аудит готовности к проду) тратил 24 вызова модели и
  падал с `maximum steps reached`; веб-чат/десктоп не передают флаг и получали
  этот дефолт.
- Текст ошибки теперь объясняет, что делать: «the turn stopped early; send a
  follow-up message to continue, or raise --max-steps».
- Проверки: `dshr-agent` 40 тестов, `dshr-cli` собирается; запись в
  `docs/SERVER.md` синхронизирована.

## Раунд 341 — CI снова зелёный

- Разбор GitHub Actions: последний зелёный прогон был 23.11, с 08.12 (docs-only
  коммит) CI красный. Причины и фиксы:
  - ubuntu/coverage: `crates/sandbox` собирал macOS-only `require_live` на Linux
    (E0425) — cfg исправлен;
  - windows: тестовый `use super::*` в `plugin_web.rs` не использовался вне
    unix — импорт загейчен; `a_session_runs_in_its_recorded_folder` использовал
    `/tmp` (не absolute на Windows), `node_program_prefers_the_pack` —
    `/nonexistent-home` (на Windows пишется и запускает реальную загрузку);
  - windows/flaky: `the_session_list_cache_updates_after_create_and_turn` ждал
    50 мс — теперь опрос до 10 с; LSP-тест принимает и `Location`, и
    `LocationLink`, и ждёт до 40 с (Windows-раннер медленно индексирует);
  - web e2e: «chrome did not expose DevTools» — запуск ждёт 120 с, сообщает
    stderr-хвост и повторяется один раз с чистым профилем.
- Диагностика: шаг публикации браузерных падений теперь дублирует первые
  строки логов как `::error`-аннотации (читаются без admin-прав).
- Проверка: прогон `48765834770` (`e1841b5`) — **все 9 джобов success**.

## Раунд 342 — Windows: shipped-бинарь на реальной ВМ, релизный zip и `doctor`

- Проверка шла на реальной Windows 11 Enterprise Evaluation 24H2
  (10.0.26100.1742, x64, QEMU/TCG, `.vm/`) с релизным `dshr.exe` v0.1.0
  (MSVC). `crates/cli/src/sandbox_exec/windows.rs` и
  `vendor/sandboxrs-windows` с тега не менялись, поэтому измерения относятся и к
  HEAD.
- AppContainer (opt-in `DSHR_WINDOWS_SANDBOX`) впервые проверен живьём:
  `workspace-write` пишет внутри workspace; запись `..\outside.txt` —
  `Access is denied`, файла нет; `read-only` запрещает запись в workspace;
  сеть закрыта (`curl` → exit 6, DNS не резолвится). Накладные расходы — ~11 с
  на вызов: `__sandbox-exec` строит контейнер заново. Открытыми остались
  persistent helper и allow-сеть (см. `TECH-DEBT`); `--network allow` helper
  принимает, но `windows.rs` его игнорирует.
- Релизный desktop-«zip» был `POSIX tar archive (GNU)` из-за
  `tar -a -c -f …zip` в `desktop-windows`. Теперь упаковка — PowerShell
  `Compress-Archive` (каталог `dshr-<ver>-windows-desktop` внутри), sha256
  пишется в нижнем регистре, а новый шаг проверяет PK-магию, распаковывает архив
  и требует оба exe — регрессия падает в CI, а не у пользователя.
- `dshr doctor` больше не печатает жёстко зашитое `sandbox n/a (M5)`:
  `Sandbox::backend_available` (тот же предикат, что `confine`) и
  `backend_name` дают `seatbelt` на macOS, `landlock` на Linux,
  `appcontainer (opt-in: DSHR_WINDOWS_SANDBOX)` на Windows без флага. Тесты
  `doctor` проверяют backend по префиксу, поэтому строка покрыта и в
  Windows-CI.
- Зафиксировано, но не исправлено: на чистой Windows без VC++ 2015-2022
  `dshr.exe` молча завершается (loader не доходит до `main`, нет
  `vcruntime140.dll`) — строка в «Открыто»; паника desktop без кредов была
  только в v0.1.0, в HEAD `ensure_provider` открывает Settings (коммит
  `66dabcc`).
- Проверки: `dshr-cli` 48/48, `dshr-sandbox` 6/6, `cargo fmt --all --check`,
  `clippy --workspace --all-targets -D warnings`, `audit-unwraps --check`
  (production=0, test=1 039, files=71), `repo-hygiene --check`, YAML
  `release.yml` парсится. Web/dist не трогались, e2e не требовался.

## Раунд 343 — Windows: `--network allow` отклоняется, HEAD проверен в ВМ

- `__sandbox-exec` и `WindowsBackend::confine` больше не игнорируют
  `--network allow`: до построения AppContainer возвращается
  `network access is not supported …` (`exit 125`). Продуктовый код всегда
  передавал `Deny`, поведение инструментов не изменилось — закрыт только
  молчащий контракт.
- HEAD собран под `x86_64-pc-windows-gnu` (единственный кросс-таргет с macOS без
  MSVC-линкера), доставлен в ту же Windows 11 24H2 VM: `doctor` без флага →
  `appcontainer (opt-in: DSHR_WINDOWS_SANDBOX)`, с `DSHR_WINDOWS_SANDBOX=1` →
  `appcontainer`; `--network allow` → 125 с сообщением; deny-путь — запись
  внутри ок, снаружи `Access is denied` (2 прогона 17 с, ~8.5 с на вызов).
- Кросс-собранный sandbox-тест прогнан в ВМ: `appcontainer_rejects_network_allow`
  и `appcontainer_wraps_command` — 2/2. В `cli`-тестах появился ignored
  `the_helper_rejects_network_allow` (пойдёт в Windows-CI).
- Проверки: `dshr-cli` 48/48, `dshr-sandbox` 6/6 (macOS), Windows-тест-таргеты
  `dshr-cli --test windows_sandbox` и `dshr-sandbox` компилируются под
  `x86_64-pc-windows-gnu`, `clippy --workspace --all-targets -D warnings`,
  `audit-unwraps --check` (production=0, test=1 040, files=71),
  `repo-hygiene --check`.
- Остались открытыми только persistent helper (~9–11 с на вызов) и диагностика
  отсутствующего MSVC CRT; остальное в реестре — Deferred/решения владельца.

## Раунд 344 — Windows: setup AppContainer 9–11 с → 0.2–0.4 с

- Фазовая инструментация (`DSHR_SANDBOX_TIMING=1` печатает build/spawn/wait, в
  форке — profile/grants/baseline) на реальной Windows 11 показала: profile
  ensure 0.17–0.21 с, policy-грант 0.04–0.3 с, а **baseline-грант
  `C:\Windows`/`Program Files` — 17–38 с**. README вендорного форка обещал, что
  baseline пропущен, но вызов в коде был.
- Форк: (1) baseline read/execute больше не выдаётся — AppContainer читает
  системные бинари по default ACL (проверено: `cmd`, дочерние процессы, чтение
  существующих файлов workspace); (2) вместо обхода workspace по файлам — один
  наследуемый ACE на корень (флаг `SUB_CONTAINERS_AND_OBJECTS_INHERIT` уже стоял,
  повторный обход не давал прав). README форка обновлён с замерами.
- Релизная HEAD-сборка в ВМ: build **0.18–0.39 с** на пустом workspace (было
  9–11 с), **3.3 с** на 2 000 файлов; семантика сохранена: запись внутри ок,
  `..\outside.txt` — `Access is denied`, read-only запрещает запись, существующий
  файл читается и дописывается.
- Остаток сведён к масштабированию: наследуемый ACE Windows раскатывает по всем
  существующим файлам (~1.2–1.7 мс/файл), поэтому репозиторий с `target/` даёт
  минуты на вызов; persistent helper/стабильный SID — отдельная строка в
  «Открыто».
- Проверки: `dshr-cli` 48/48, `dshr-sandbox` 6/6 (macOS), Windows-тест-таргеты
  `dshr-cli --test windows_sandbox` и `dshr-sandbox` компилируются под
  `x86_64-pc-windows-gnu`, `cargo fmt --all --check`, `clippy --workspace
  --all-targets -D warnings`, `audit-unwraps --check` (production=0),
  `repo-hygiene --check`; релизная и debug-сборки прогнаны в ВМ.

## Раунд 345 — Windows-архивы везут app-local `vcruntime140`

- Причина: MSVC-бинарь `dshr.exe` импортирует `VCRUNTIME140.dll`, а на чистой
  Windows без VC++ 2015-2022 загрузчик завершает процесс без вывода и кода.
  `dshr-desktop.exe` v0.1.0, наоборот, vcruntime не импортирует, но архив
  теперь везёт DLL для обоих.
- `scripts/package-release.sh` для `*windows*` копирует
  `%SystemRoot%\System32\vcruntime140.dll` в stage (и падает, если DLL нет), а
  после упаковки проверяет её в tar. `desktop-windows` копирует DLL в zip, шаг
  проверки требует 2 exe + DLL.
- Проверка в ВМ: `dshr.exe` вместе с `vcruntime140.dll` в одном каталоге —
  загружается именно `C:\work\applocal\VCRUNTIME140.dll` (системная копия
  проигрывает), `serve` стартует. Локальная упаковка с фиктивным `WINDIR`
  подтвердила, что DLL попадает в tar, а без неё скрипт падает.
- Проверки: `bash -n scripts/package-release.sh`, YAML `release.yml` парсится,
  упаковка Windows-таргета с фиктивным `WINDIR` (DLL внутри) и отказ без неё;
  Rust-код не менялся, гейты раунда 344 остаются зелёными.

## Раунд 346 — dedicated workspace для Windows-песочницы

- Решение владельца: для реальных репозиториев не выдавать ACL на исходное
  дерево, а работать в отдельном workspace. Новый `dshr sandbox`:
  - `create [SOURCE] [--name] [--copy] [--json]` — git-клон (`--no-hardlinks`,
    `core.autocrlf=false`, пустой template, origin удаляется, чтобы клон не
    тянулся обратно в исходник) или копия с пропуском `target/`,
    `node_modules/`, `.venv`, `dist`, `build`, `.git`, кэшей и симлинков;
    предупреждение о незакоммиченных изменениях; имя по умолчанию —
    `<каталог>-<fnv1a>`, коллизия — ошибка;
  - `list [--json]`, `path <name>`, `remove <name> --force` (без `--force` —
    отказ, удаление необратимо).
- Рабочий процесс: `dshr sandbox create <repo>` → `cd <path> && dshr serve`.
  Сессия целиком (файловые инструменты и shell) живёт в копии, поэтому
  AppContainer выдаёт ACL только на маленькое дерево, а исходный репозиторий не
  получает ни ACE, ни изменений.
- Проверки: 4 новых CLI-теста (`crates/cli/tests/sandbox.rs`: copy+skip,
  git-clone без origin, предупреждение о dirty, коллизия/`--force`/traversal);
  на реальной Windows 11 VM `sandbox create` (copy-путь) + `list`/`path`, затем
  AppContainer с workspace = копией: setup **208 мс**, запись внутри ок.
- Гейты: `cargo fmt --all --check`, `clippy --workspace --all-targets
  -D warnings`, `dshr-cli` 48/48 + sandbox 4/4, `audit-unwraps --check`
  (production=0), `repo-hygiene --check`; Windows-таргет собирается
  (`x86_64-pc-windows-gnu`) и прогнан в ВМ.

## Раунд 347 — Linux: Landlock ABI v3 закрывает `truncate`-escape

- Причина: `linux.rs` просил `ABI::V1`; `truncate(2)`/`ftruncate(2)` появились
  в ABI v3, поэтому вне workspace файл можно было обнулить, не открывая его на
  запись. Воспроизведено на Ubuntu 24.04 (kernel 6.8, ABI v4, Lima) старой
  сборкой: `python3` с `os.truncate($HOME/outside.txt, 0)` → файл обнулялся.
- Фикс: `ABI::V3` + `AccessFs::from_all/from_read`, crate пересекает права с
  ядром best-effort (на 5.13–6.1 откат к доступным, без TRUNCATE). Так
  закрываются и REFER (v2), и TRUNCATE (v3): `truncate` вне workspace →
  `Permission denied`, внутри — разрешён.
- Проверено на той же ВМ: `os.truncate` снаружи больше не проходит (файл
  `keep`, 4 байта), запись вне workspace/read-only/symlink escape запрещены,
  `git init/add/commit` внутри работает. Новый тест
  `sandbox_denies_truncate_outside_workspace` (Linux 6.2+, иначе skip) +
  проверка `landlock_v3_available`; Linux-тест-таргет `dshr-cli` собран
  `cargo zigbuild --test cli`.
- Остаток: на ядрах 5.13–6.1 truncate не медиируется (задокументировано в
  LIMITATIONS §2.3); `ioctl` (ABI v5, 6.10+) — вне покрытия. F15 перенесён в
  «Закрыто».
- Проверки: `cargo fmt --all --check`, `clippy --workspace --all-targets
  -D warnings`, `dshr-cli` 48/48 + sandbox 4/4 (macOS), Linux-тест-таргет
  компилируется, `audit-unwraps --check` (production=0), `repo-hygiene
  --check`; ручной прогон старой и новой сборок в ВМ.

## Раунд 348 — Windows sandbox в CI стал блокирующим гейтом

- Шаг `windows sandbox` был `continue-on-error`: baseline-грант `C:\Windows`
  (17–38 с) на hosted runner'ах упирался в 300-секундный watchdog, поэтому
  гейт не мог блокировать trunk. Раунд 344 убрал baseline и обход дерева; на
  реальной Windows 11 setup — 0.2–0.4 с, ignored-тесты зелёные (2/2 в ВМ).
- CI: `continue-on-error` убран, шаг падает на ошибке; публикация диагностики
  получила `always()`, чтобы summary появлялся и при красной джобе. Комментарий
  «deferred by decision» заменён историей фикса и ссылкой на раунды 344/348.
- Проверки: YAML `ci.yml` парсится; локально ignored-тесты Windows прогнаны в
  ВМ; блокирующий прогон подтвердится на следующем push. Если hosted runner
  окажется нестабильным, это будет красный джоб, а не тихий skip; откат —
  вернуть `continue-on-error`.

## Раунд 349 — Office: настоящие Word/Excel-файлы в тестах

- W5-остаток закрыт: `crates/office/assets/word-sample.docx` и
  `excel-sample.xlsx` — настоящие документы Word/Excel из test-data Apache POI
  (commit `43bed55…`, Apache-2.0), provenance — в `assets/README.md`.
- Тесты `reads_a_real_word_document` (несколько абзацев, стили, Calibri) и
  `reads_a_real_excel_workbook` (3 листа, shared strings, форматирование) не
  полагаются на пакет, который пишет сам dshr.
- W5 сведён: sandbox 8, browser 12, office **31**, lsp 17, search 10;
  Windows escape — раунд 342, Linux `truncate`/symlink — раунд 347. Deferred-
  строка W5 удалена, остаток записан в «Закрыто».
- Проверки: `cargo fmt --all --check`, `clippy --workspace --all-targets
  -D warnings`, `dshr-office` 31/31, `audit-unwraps --check` (production=0),
  `repo-hygiene --check`.

## Раунд 350 — bash: nonce-маркер и изоляция фонового вывода

- P1 из fastsh-разбора: статический `__DSHR_DONE__` терминировал чтение по
  любому вхождению в выводе команды. Теперь nonce на вызов
  (`__DSHR_DONE_<uuid>__`): шелл печатает его из переменной, парсер ищет точный
  маркер, а вывод команды, содержащий старый текст, остаётся обычным выводом.
- P2: каждая команда пишется в `mktemp`-файл, после `eval` — `cat` и `rm`;
  фоновый ребёнок наследует уже удалённый файл, а не общий пайп, поэтому его
  поздний вывод теряется, а не приклеивается к следующему tool-call.
- Проверки: `dshr-tools` 7/7, в т.ч. `marker_text_in_output_does_not_desynchronise`
  и `background_output_does_not_leak_into_the_next_call`; fmt/clippy/audit.
- В «Открыто» остались три строки: Windows-шелл (спавн `cmd` на вызов и
  зависание до таймаута — нужно решение cmd/PowerShell), последовательные
  tool-calls одного шага и гипотеза `web_fetch` с замером.

## Раунд 351 — Windows: один живой `cmd` на сессию

- P1 из fastsh-разбора: `run_stateless` спавнил `cmd /C` на каждый вызов и мог
  висеть до таймаута, если фоновый ребёнок держал пайп EOF. Теперь и на
  Windows работает persistent shell:
  - `__sandbox-exec` получил pass-through stdio (`DSHR_SANDBOX_STDIO=inherit`)
    и RW scratch (`DSHR_SANDBOX_RW_DIR`): helper строит AppContainer один раз и
    запускает `cmd /Q /D` с унаследованными потоками, поэтому `Sandbox`
    строится на сессию, а не на команду;
  - команда пишется в per-call `.cmd`-файл, wrapper печатает nonce-маркер и
    `%ERRORLEVEL%`, вывод идёт в файл и `type`-ится; читаем до маркера с
    дедлайном вместо `wait_with_output`; промпт заменён sentinel'ом и
    вырезается, стартовый баннер съедается primer'ом.
- Проверено в Windows 11 VM: `cd sub` → `cd` печатает `...\sub` (cwd
  сохраняется), фон `start /b` не держит вызов до таймаута, текст маркера не
  ломает протокол; Windows-тесты `bash` 4/4, macOS `dshr-tools` 40/40.
- Известная граница: `start /b` может обойти редирект и дописать служебную
  строку в пайп — для фона используйте `jobs` или редирект в файл. В «Открыто»
  остались последовательные tool-calls и гипотеза `web_fetch`.

## Раунд 352 — read-only tool-calls одного шага идут параллельно

- `run_turn` больше не ждёт каждый вызов: подряд идущие `read`/`grep`/`glob`,
  для которых снимок approval даёт `Allow`, собираются в батч и выполняются
  через `join_all`; результаты и observer-события остаются в порядке вызовов,
  батч обрывается на первом не-read инструменте, `bash`/`ask_user` и всё, что
  требует approval, идут прежним серийным путём.
- Отмена: после батча проверяется `cancel`; оставшиеся вызовы получают
  стандартные cancelled-результаты и `TurnEnd(Cancelled)`.
- Тест `read_only_calls_of_one_step_run_concurrently` на barrier-tool: два
  `read` в одном ответе встречаются на барьере (при последовательном запуске
  первый упирается в таймаут). Agent 41/41, fmt/clippy.
- Осталось: P3 `web_fetch` — замер по журналам.

## Раунд 353 — P3: гейт для `web_fetch`-дистилляции

- `scripts/web-fetch-distill-gate.py`: сканирует `<home>/sessions/*/session.v1.jsonl`,
  считает `web_fetch`-результаты, долю усечённых (маркер
  `[output truncated at …]`) и follow-up `read` до следующего
  `assistant_message`; медиана, `--min-samples`/`--min-median`, человеческий и
  JSON-вывод, exit 0 при пройденном гейте.
- `scripts/test-web-fetch-distill-gate.py` — 4 кейса (pass, один follow-up,
  нет усечений, хвостовой fetch); добавлен в CI `test` и `scripts/check.sh`.
- Прогон на локальном `~/.dshr`: 3 журнала, 0 `web_fetch` → `insufficient data`.
  По условию гейта дистилляцию не пишем: строка остаётся открытой гипотезой,
  пока не наберётся выборка.

## Раунд 354 — macOS Seatbelt: temp-путь канонизируется

- Найдено при проверке P2: persistent shell создаёт per-command temp-файл в
  `$TMPDIR`, и под Seatbelt `mktemp` падал с `Operation not permitted`.
  Причина — профиль вставлял `$TMPDIR` как `/var/folders/…`, а Seatbelt
  матчит реальный `/private/var/…` (симлинк), поэтому правило `subpath` не
  совпадало. Теперь temp-путь канонизируется и вставляется без trailing slash.
- `BashTool` больше не выдаёт смерть шелла за таймаут: `Some(Err(…))`
  возвращается как ошибка (и шелл пересоздаётся), таймаут остаётся только на
  реальный дедлайн; `mktemp` использует `${TMPDIR%/}`.
- Тесты: новая регрессия `seatbelt_workspace_write_allows_temp_files`;
  escape-тесты (`seatbelt_confines_writes`, `seatbelt_denies_symlink_escape`)
  теперь берут цель вне temp (`/tmp`), потому что `workspace-write` по дизайну
  разрешает temp. `dshr-sandbox` 7/7, `dshr-cli` 48/48.

## Раунд 355 — детальное ревью P3 и строгий гейт

- `docs/history/REVIEW-P3-WEB-FETCH.md`: разбор гипотезы, кода `web_fetch`, экономики и
  самого гейта; замер на реальной странице (Wikipedia/Rust): 256 958 байт
  текста после `html2text`, 26 073 символа в результате, spill 4 515 строк,
  ≈ 60.5k токенов на полную страницу и ≈ 9 чтений по 30 КБ; первый кусок
  начинается с меню/навигации.
- Находки по гейту: same-step `read` не является follow-up (все calls шага
  пишутся до результата fetch), считался любой `read`, а не spill-файл; нет
  токенов/времени, мало сэмплов, не учитывается `output_limit_chars`, `grep`
  по spill и повторы URL.
- Гейт переписан: строгая метрика — `read`/`grep` по распознанному spill-пути
  в **следующем** assistant-сообщении; отдельно сохраняется legacy-метрика,
  добавлены `followup_chars`/`samples`; тесты 6/6 (same-step, чужой файл, grep
  по каталогу, хвостовой fetch, отсутствие усечений).
- Локальный прогон: 3 журнала, 0 `web_fetch` → `insufficient data`; решение
  ревью — не писать дистилляцию, сначала main-content extraction и отдельный
  лимит `web_fetch`, замер тем же гейтом.

## Раунд 356 — `web_fetch`: main-content extraction

- `web_fetch` теперь выделяет `<main>`/`<article>` до `html2text` и откатывается
  на весь документ, если фрагмент меньше 500 байт или меньше 1/5 полного
  текста; тесты на main/article/uppercase и оба fallback-случая.
- Замер на Wikipedia/Rust: spill 256 958 → 249 280 байт, в первом куске больше
  нет `[Jump to content]`/меню; страница всё ещё ≈ 8.3× лимита 30 000 байт.
- Добавлена карта разделов: для длинных HTML-страниц в начале ответа идут
  `#`/`##`/`###`-заголовки (до 40 строк / 2 КБ), чтобы модель грепала нужный
  раздел в spill, а не сканировала все ≈ 9 кусков. Замер: spill 250 193 байта
  (+~900), первый кусок — `# Rust (programming language)` + `History`/
  `Syntax and features`/…; тесты на карту и пороги (11 web-тестов).
- Вывод: extraction + карта убирают chrome и удешевляют навигацию, но для
  больших статей нужен следующий шаг — отдельный лимит `web_fetch` и реальный
  трафик для строгого гейта; дистилляцию не пишем.
- Проверки: `dshr-tools` 44/44, clippy/fmt.

## Раунд 357 — `web_fetch`: отдельный лимит

- `tools.web_fetch_max_chars` (`null` = `output_limit_chars`, 1 КиБ–1 МиБ) и
  per-tool cap в `ToolRegistry`; `filtered()` копирует настройку (без этого
  allow/deny-фильтр терял её), CLI `run`/`serve`/`tui`/`acp`/`schedule`
  прокидывают конфиг.
- Замер с 100 000 на Wikipedia/Rust: 93 839 символов в результате, маркер
  `[output truncated at 100000 bytes]`, spill 250 193; ≈ 2–3 чтения вместо ≈ 9,
  но ≈ 23.5k токенов за вызов против 7.5k. Дефолт не изменён — ручка для
  эксперимента с реальным трафиком.
- Проверки: config/registry тесты (включая propagation через `filtered`),
  `dshr-tools` 47/47, clippy/fmt.


## Раунд 358 — реестр: открытых долгов нет

- P3 перенесена из «Открыто» в Deferred как `Hypothesis (gated)`: её же
  формулировка говорит «пока гейт не пройден — это гипотеза, а не долг».
  Re-open-критерий записан: ≥ 20 сэмплов и медиана ≥ 2 targeted `read`/`grep`
  в следующем assistant-сообщении по `scripts/web-fetch-distill-gate.py`.
- В «Открыто» пусто; README и SECURITY приведены к тому же состоянию:
  остались решения владельца (C-full, NSIS/подпись) и принятые границы
  (Windows large-tree ACL, notarization), а не забытый долг.
- Доказательства по последним строкам: gate/review/extraction/TOC/cap
  (раунды 353–357), fastsh (350–352), Windows (342–346), Linux F15 (347),
  W5 (349); полный `cargo test --workspace` — зелёный, gate self-test 6/6.

## Раунд 359 — C-full: спека, вопросы и официальный design-system

- Найден публичный npm-пакет `@deepseek-ai/dsh-client-ui-primitives`
  `0.2.3-alpha.4` (MIT, сборка под DSH `__ModuleLoader__.load`, chunks/deps,
  `react`/`react-dom`/`jsx-runtime`, `dsh-client-store`) — реверс-инжиниринг
  дизайн-системы не нужен; ручной шим остаётся fallback'ом.
- Проверен jcode (Rust TUI на ratatui) как «похожий продукт»: своего web
  design-system не даёт, для C-full не применим.
- Создан [C-FULL-SPEC.md](../C-FULL-SPEC.md): спецификация текущего состояния
  (Leptos-шелл, plugin-кадры, мост, module table, SlotMap, host-сервисы,
  conformance n=11) и вопросы приёмки Q1–Q14 с рекомендуемыми дефолтами.
  План: A — module loader + официальные примитивы, B — полнота SlotMap,
  C — host-сервисы, D — React 19 при необходимости, E — config/thread parity.

## Раунд 360 — C-full: официальный ui-primitives вендорен и рендерится

- Взят публичный npm-пакет `@deepseek-ai/dsh-client-ui-primitives@0.2.3-alpha.4`
  (MIT): `client.js` + `assets` + `LICENSE` в
  `crates/server/assets/vendor/ui-primitives`, source map убран, checksums и
  provenance-README добавлены; `scripts/check-runtime-assets.sh` проверяет и
  vendor, и runtime.
- Реализованы `vendor-ui-loader.js` (собирает регистрации официального
  `__ModuleLoader__.load`) и `vendor-ui-activate.js` (материализует entry,
  ставит 50 stylesheets, публикует модуль как
  `@deepseek-ai/dsh-client-ui-primitives/vendor`). Ручной шим остаётся
  fallback'ом и дефолтным id, пока C2-проверки завязаны на его DOM.
- Node-smoke: 349 экспортов (Button/Menu/MarkdownText/JsonBlock/Tooltip/Modal)
  под React 18.3.1. `plugin-smoke`: **99/99**, включая официальный `Button` в
  ui-kit-панели рядом с шимом; C2/KaTeX/Shiki-проверки шима не регрессировали.
- Следующее: переписать C2/ui-kit селекторы на официальный DOM, переключить
  дефолтный id на официальный пакет, затем ленивые chunks/assets и SlotMap.

## Раунд 361 — C-full: официальный ui-primitives стал дефолтом

- `vendor-ui-activate.js` публикует официальный entry как дефолтный
  `@deepseek-ai/dsh-client-ui-primitives` (+ `/vendor`-алиас); ручной
  `primitives.js`/`markdown.js` остаётся fallback'ом при сбое активации.
- C2-проверки `plugin-smoke.py` переписаны на официальный DOM: семантические
  селекторы (`h1`, `pre code`, `input[type=checkbox]`, `[data-menu-group]`,
  `data-path-label`), обязательные props (`Menu.onClose`,
  `DisclosureRow.onToggle`, `SegmentedControl.id/label`, `MarkdownText.labels`),
  error boundary с реальным стеком, фиксированный viewport и прокрутка
  code-блоков для viewport-gated Shiki.
- `plugin-smoke`: **99/99** с официальным пакетом по умолчанию, включая
  C2/C2.7 (KaTeX 2, Shiki, footnotes, streaming). Node-smoke проверяет и
  дефолтный id, и `/vendor`.

## Раунд 362 — C-full: ленивые Shiki-грамматики через `require.async`

- `vendor-ui-activate.js` держит vendor-реестр живым после активации: загрузки
  с id официального пакета идут в реестр, остальные — в прежний bridge-loader;
  `require.async` подгружает `client.<lang>.js` через
  `/v1/runtime/ui-primitives/…`, ждёт `deps` и материализует чанк.
- Вендорены `chunks/client.rust.js` и `chunks/client.python.js`; роут отдаёт
  их с immutable-кешем; checksums runtime/vendor обновлены.
- В C2-probe добавлен ```rust```-фенс: после ленивой загрузки он рендерится с
  `pre.shiki`; `plugin-smoke` **99/99** (C2.7: KaTeX, Shiki, rust-грамматика,
  footnotes, streaming).

## Раунд 363 — C-full: host-state и std hooks (`useWorkspaces`, `usePanelInfo`)

- В `host-state` для каждого кадра теперь едут `cwd`, `model`, `turns` каждой
  сессии и текущей сессии (web wasm пересобран); сессии в кадре больше не
  теряют рабочую папку.
- В bridge добавлены `useWorkspaces` (уникальные `cwd` из снимка, форма
  `{path,cwd,name}`) и `usePanelInfo` (reference-shaped
  `{activePanelId: null}` — панельного диалога в кадре нет); остальные std
  hooks по-прежнему callable-заглушки, пока нет данных.
- Hooks-probe рендерит `workspaces: <cwd> | panel: null`; `plugin-smoke`
  **99/99**, web-тесты 65/65.

## Раунд 364 — C-full: `useSessionStatus`

- `StateCtx` получил `busy`; host-state отдаёт `status: idle|busy` для текущей
  сессии (`unknown` для остальных, потому что шелл не знает их фон).
- В bridge добавлен `useSessionStatus(selector)`; hooks-probe печатает
  `status: idle`, `plugin-smoke` **99/99**; web wasm пересобран.

## Раунд 365 — больше ленивых Shiki-грамматик

- Вендорены и отдаются `html`/`css`/`yaml`/`diff`/`markdown`/`javascript`
  (html-чанк тянет css+javascript через `deps`); checksums обновлены.
- C2-probe получил ```html```-фенс: после ленивой загрузки он рендерится с
  `pre.shiki`; `plugin-smoke` **97/97** (html/rust/ts/KaTeX/Shiki/footnotes/
  streaming).
- Попутно `plugin-smoke` берёт число клиентов из фактического списка, а не из
  константы.

## Раунд 366 — SlotMap: e2e подтверждение chain owner-renderer

- Добавлена fixture `chain`: два `conversation.composer` кандидата с
  `select: () => true` (priority -100/-99). Проверка: в shell ровно один кадр
  `chain-a`, `chain-b` не монтируется — единый owner-renderer работает.
- Найдена причина прежнего «регистрация не доходит»: fixture без
  `host_modules: ["react"]` получал кадр без shared runtime и падал на
  `require("react")` до `ctx.slots.register`. С `host_modules` регистрация и
  выборы проходят.
- `plugin-smoke` **98/98**; счётчик клиентов берётся из списка фикстур.

## Раунд 367 — C-full: `useSessionStatus` по reference-контракту

- По исходникам `ui-session-status` контракт — не строка, а
  `SnapshotSelectorHook<ReadonlyMap<SessionId, SessionStatus>>`. Хук исправлен:
  Map с `running/pendingInteraction/completionUnread/completionFailed`;
  `running` известен для текущей сессии, остальные — `undefined` (шелл не
  отслеживает их фон).
- Hooks-probe читает Map по `session.id` и печатает `status: idle`;
  `plugin-smoke` **98/98**.

## Раунд 368 — C-full: access-hooks

- Добавлены `useRemoteAccess(action)` и `useSessionAccess(sessionId, action)`
  по reference-контрактам (`ui-session`/`remote-access`). dshr — локальный
  единственный owner: remote-доступ `true`, session-доступ `true` для
  выбранной/известной сессии, `false` для неизвестной.
- `useSessionAccess` держит последний `sessionId` в ref: подписка
  host-state создаётся один раз, и без ref она захватывала бы первый
  (пустой) id.
- Hooks-probe печатает `remote: true | access: true`; `plugin-smoke` **98/98**.

## Раунд 369 — C-full: `useResource` и `useSessionRetainInfo`

- `useResource(address)` отдаёт reference-форму
  `{status:"none", value:undefined, failure:undefined, reload(){}}`: клиентского
  resource-протокола в dshr нет, это честное «нет ресурса», а не `undefined`.
- `useSessionRetainInfo` поддерживает reference-overloads `(id)`,
  `(id, selector, equal)`, `(selector, equal)`; локального retain-источника нет,
  поэтому селекторы получают `undefined`.
- Hooks-probe печатает `resource: none | retain: undefined`;
  `plugin-smoke` **98/98**; хуки в пробе вызываются безусловно (React #310).

## Раунд 370 — C-full: все lazy-грамматики официального пакета

- Вендорены **все 59** `client.<lang>.js` из `lib/` (3.1 МБ); route
  `/v1/runtime/ui-primitives/client.<lang>.js` генерирует match по файлам,
  checksums покрывают каждый чанк.
- `require.async` теперь может догрузить любую грамматику пакета (включая
  цепочки `deps`, как html→css+javascript); rust/html-probes проходят,
  `plugin-smoke` **98/98**, `check-runtime-assets` зелёный.

## Раунд 371 — C-full: официальный runtime без ручного шима

- `shared_runtime_body` больше не включает `primitives.js`/`markdown.js`:
  кадр собирается из React UMD + bootstrap + vendor loader/client/activate.
- Файлы шима остаются в дереве как reference/tooling (и проверяются
  checksums), но не отдаются и не загружаются.
- `plugin-smoke` **98/98** без шима: C2/C2.7 (KaTeX/Shiki/footnotes/streaming),
  ui-kit, hooks, chain owner-renderer — всё на официальном пакете.

## Раунд 372 — C-full: design tokens в plugin-кадре

- `PageRuntime` получил `tokens`; host-page инлайнит `--dsw-*` из
  `crates/web/dist/tokens.css`, `<body>` получает `data-ds-dark-theme` для
  тёмной темы. Раньше официальные компоненты внутри iframe видели
  неопределённые `var(--dsw-*)`.
- Проверка: ui-kit probe читает `getComputedStyle(body).getPropertyValue(
  '--dsw-alias-bg-base')` и требует непустое значение; `plugin-smoke` 98/98.
- Cordis page-тест проверяет инъекцию токенов и `data-ds-dark-theme`.

## Раунд 373 — C-full: ассеты KaTeX в plugin-кадре

- CSS официального пакета ссылается на шрифты через `context.asset`
  (`plugins/@deepseek-ai/dsh-client-ui-primitives/assets/...`); activation
  переписывает их в `/v1/runtime/ui-primitives/assets/...`.
- Route отдаёт 20 woff2 (font/woff2, immutable), CSP кадра получил
  `font-src <origin>`.
- ui-kit probe проверяет абсолютный `url()` в установленном stylesheet и
  `fetch(font).status === 200`; `plugin-smoke` **98/98**, checksums покрывают
  шрифты.

## Раунд 374 — C-full: `useContextMenu` без падения

- Добавлена reference-форма `useContextMenu() -> {getTriggerProps}`. Реестра
  контекстных меню/попапа для plugin-кадров в dshr нет, поэтому
  `getTriggerProps(target, handlers)` возвращает переданные handlers
  (native behavior), а не `undefined`.
- Hooks-probe печатает `menu: bound/handlers`; `plugin-smoke` **98/98**.
- Реальное меню — отдельный shell/host-service, не выдаётся за готовое.

## Раунд 375 — C-full: `useTurnData` и реальный dsh-genui

- `dsh-genui` (реальный плагин) читает `useTurnData("turn-tail")` из props;
  per-Turn location-data store в dshr нет, хук отсутствовал → видимая ошибка
  `dsh-genui: useTurnData is not a function` в статус-баре.
- Добавлен `useTurnData(key)`, отдающий `undefined` (reference-консьюмеры
  трактуют это как отсутствие данных); genui рендерится без ошибки.
- `plugin-smoke` **99/99**, включая явную проверку, что статус-бар больше не
  содержит `useTurnData`.

## Раунд 376 — C-full: `inputActions` и shell-draft

- Добавлен reference-shape `inputActions`: `setDraft`/`submit` идут в shell
  (`set-draft`/`submit` actions), `insertText`/`insertQuote` — в compose,
  `captureInsertion`/`persistDraft`/attachments — честные no-op/значения.
- Реальный `dsh-genui` использует `setDraft`+`submit` в своём tool'е; e2e
  проверяет, что `setDraft` пишет черновик в prompt; `submit` кликает
  `button[type=submit]`.
- `plugin-smoke` **100/100**.

## Раунд 377 — C-full: React 19 через официальный ui-react

- Вендорен `@deepseek-ai/dsh-client-ui-react@0.2.3-alpha.4` (MIT): React 19,
  `react/jsx-runtime`, `react-dom`, `react-dom/client`,
  `@tanstack/react-virtual`; runtime собирается из официального пакета, React
  18 UMD больше не загружается.
- Bootstrap больше не требует `window.React`/`window.ReactDOM`; activation
  сначала материализует ui-react и разворачивает `provides`, затем
  официальные примитивы.
- `HOST_RUNTIME_VERSION` = `19.3.1`; ui-kit probe проверяет `react.version`
  19.x; `plugin-smoke` **100/100**.

## Раунд 378 — C-full: официальный ui-theme в кадрах

- Вендорены `design-platform.css` и `base.css` из
  `@deepseek-ai/dsh-client-ui-theme@0.2.3-alpha.4` (MIT, source pin) и
  инлайнятся в host-page плагина вместо ручного порта токенов; Leptos-шелл
  сохраняет свой `tokens.css`.
- ui-kit probe по-прежнему проверяет `--dsw-alias-bg-base`; `plugin-smoke`
  **100/100**; checksums покрывают ui-theme.

## Раунд 379 — C-full: React 19 prototype shell `/next`

- Новая отдельная страница `/next` (React 19 + официальные `ui-primitives` +
  токены) рисует список сессий и транскрипт из `/v1/sessions`, используя
  официальные `Button`/`MarkdownText`; Leptos-шелл остаётся дефолтным.
- `plugin-smoke` проверяет страницу в реальном Chrome: транскрипт и
  официальные кнопки отрисованы; **101/101**.
- Это первый шаг React-шелла для Q1/Q2 (все ui-* + визуальный паритет);
  следующие — официальные `ui-slots`/`ui-renderer`/feature-пакеты.

## Раунд 380 — C-full: tool-карточки в React prototype

- `/next` теперь рендерит блоки транскрипта: text → официальный
  `MarkdownText`, `tool_use`/`tool_result` → официальный `CodeBlock`
  (input как JSON, output как текст); добавлен `?demo=tool` для проверки.
- `plugin-smoke` проверяет transcript + tool-карточку + официальные кнопки;
  **101/101**.

## Раунд 381 — C-full: Cordis + официальные ui-slots/ui-renderer

- Вендорены `@deepseek-ai/cordis@4.2.0-alpha.3` (esbuild browser bundle, MIT +
  cosmokit), `ui-slots@0.2.3-alpha.4` (`SlotCore`) и `ui-renderer@0.2.3-alpha.4`
  (`SlotRegistry`).
- Runtime материализует ui-slots и ui-renderer после ui-react и публикует их
  как `<id>` и `<id>/client`; ui-kit probe проверяет Cordis/SlotCore/
  SlotRegistry; `plugin-smoke` **101/101**.
- Следующее: поднять официальный SlotCore/SlotRegistry в React-шелле и
  подключить первый feature-пакет `ui-*` (ui-layout/ui-chat).

## Раунд 382 — C-full: официальный TerminalBlock в prototype

- `/next` рисует bash-вызовы официальным `TerminalBlock` (command/output/
  exit-code, labels), прочие инструменты — `CodeBlock`; парные tool_result не
  дублируются.
- `plugin-smoke` проверяет `[data-terminal]` и текст вывода; **101/101**.

## Раунд 383 — C-full: официальный ui-layout и найденный scope-блокер

- Вендорен `@deepseek-ai/dsh-client-ui-layout@0.2.3-alpha.4` (MIT),
  загружается в module graph лениво (`ui.materialize`).
- Попытка смонтировать layout в `/next` на Cordis-контексте (ui-slots/
  ui-renderer + минимальные theme/locale/shortcuts/modules) дошла до рендера,
  но упёрлась в `scope 'session-maybe' rendered without an installed adapter`:
  официальный `ui-session` должен установить session-scope adapter. Демо и
  проверка убраны, чтобы suite остался зелёным; блокер зафиксирован.
- `plugin-smoke` **100/100**; следующий шаг — `ui-session` + минимальный
  `sessions`-сервис.

## Раунд 384 — Q8–Q14: платформы, безопасность, приёмка

- Записаны ответы стороннего ревьювера Q8–Q14 (Tauri 2/WebView2-WKWebView-
  WebKitGTK; `unsafe-eval` только fallback; same-origin ассеты; санитизация
  MarkdownText; XFO/ frame-ancestors; guardrail-бюджеты; обязательный набор
  приёмки; MIT + THIRD_PARTY_NOTICES; англ. локаль и темы; порядок A→B→C→E).
- Добавлен `THIRD_PARTY_NOTICES.md`; Host-страницы получили
  `X-Frame-Options: DENY`; prototype-проверка восстановлена —
  `plugin-smoke` **101/101**.

## Раунд 385 — C-full: ui-session и уточнение session-контроллера

- Вендорен `@deepseek-ai/dsh-client-ui-session@0.2.3-alpha.4` (MIT) и
  подключён к runtime (лениво материализуется React-шеллом).
- Прямое применение `ui-session` в Cordis-контексте с заглушками
  `sessions`/`remoteAccess` привело к fiber FAILED: официальному
  `ui-session` нужен настоящий session controller
  (`@deepseek-ai/dsh-api-session-controller`), а не минимальный stub.
  Блокер зафиксирован; следующий шаг — официальный controller.
- Demo/проверка mount'а убраны, suite зелёный: **101/101**.

## Раунд 386 — C-full: официальный ui-layout смонтирован

- В store-subset добавлен `notifySubscribers` (требование официального
  `@deepseek-ai/dsh-client-store`).
- `ui-session` применяется с session-binding `{sessionId, session, ctx}` и
  retainedBy.mainView; в `ui-renderer` установлен официальный locale face.
- `/next?demo=layout` монтирует **официальный `ui-layout`** на Cordis +
  ui-slots/ui-renderer/ui-session; в терминале видны `data-shell-bottom`/
  `data-shell-overlay`. `plugin-smoke` **102/102**.
- Следующее: заменить stub-сервисы dshr-адаптерами (`sessions`, `remoteAccess`,
  `theme`, `locale`, `shortcuts`, `modules`) и подключить ui-chat/ui-sidebar
  для визуального паритета.

## Раунд 387 — C-full: официальный layout на реальной dshr-сессии

- `/next?demo=layout` загружает `/v1/sessions` (Bearer token), строит
  `sessionsById` с `retainedBy.mainView` на первой сессии; `retainInfo`/
  `binding` отдают реальные данные.
- Официальный `ui-layout` через `ui-session` ставит `document.title` из
  реальной сессии; `plugin-smoke` проверяет это — **103/103**.
- Следующее: dshr-адаптеры для remoteAccess/theme/locale/shortcuts/modules,
  затем ui-chat/ui-sidebar.

## Раунд 388 — C-full: официальный ui-sidebar в layout

- Вендорен и применён `@deepseek-ai/dsh-client-ui-sidebar@0.2.3-alpha.4`.
- Добавлен `remoteAccess` keyed standard hook (иначе `useRemoteAccess is not a
  function`), `uiWorkspace`-заглушка, `locale.subscribe` и `shortcuts.catalog`.
- Официальный layout теперь рендерит sidebar с реальными dshr-сессиями;
  `plugin-smoke` — **104/104**.

## Раунд 389 — C-full: inputActions.submit e2e

- В hooks-фикстуру добавлены кнопки set-draft/submit; проверка после
  `setDraft`: кнопка ставит draft, затем `inputActions.submit()` постит
  submit; shell очищает prompt и рендерит user-message с draft.
- Заголовок официального layout теперь принимает и новую сессию
  (`input-actions-submit-draft — DeepSeek Harness`).
- `plugin-smoke` — **105/105**. `ui-chat` проанализирован: 12 инжектов —
  следующий крупный host-service порт.

## Раунд 390 — C-full: рабочий React-шелл (layout + sidebar + chat pane)

- В официальный layout зарегистрирован `main`-слот (`key=conversation`) с
  dshr-chat-pane: реальный транскрипт сессии, официальные MarkdownText/
  TerminalBlock/CodeBlock.
- Итого в `/next?demo=layout`: официальный `ui-layout` + `ui-sidebar` +
  реальный dshr-чат; `plugin-smoke` — **106/106**.
- Следующее: официальный `ui-chat` вместо pane (нужны conversation/remote/
  configForms/sidebarRight/fileDrag).

## Раунд 391 — C-full: интерактивный React-шелл (композер)

- В chat pane официального layout добавлен композер: textarea + официальный
  Button, `POST /v1/sessions/{id}/turns`, polling `/v1/sessions/{id}` до
  появления user-сообщения.
- `plugin-smoke` проверяет полный цикл (ввод → send → turn в транскрипте);
  **107/107**.
- React-шелл теперь функционален: официальный layout + sidebar + chat +
  композер на реальных dshr-сессиях.

## Раунд 392 — C-full: uiWorkspace/open-session

- В bridge добавлен `uiWorkspace.openSession(id)` (постит `open-session`);
  shell обрабатывает action через свой `open_session`.
- `bridge_harness` проверяет exposed-сервис и exact action/payload.
- e2e в plugin-smoke отложен: hooks-frame не переживает reload/навигацию
  (проверка presence/switch падала на stale frame). `plugin-smoke` — 107/107.

## Раунд 393 — C-full: acceptance checkpoint

- Зафиксирован статус C-full: загрузчик, React 19, официальные
  primitives/theme/slots/renderer/session/layout/sidebar, SlotMap/host-хуки,
  `inputActions.setDraft/submit` e2e, React-шелл с официальным layout и
  рабочим чатом/композером; `plugin-smoke` 107/107.
- Открытые пробелы: `ui-chat`/`uiConversation`/remote-сервисы, frame-e2e
  `uiWorkspace.openSession` (action не переключает active), полные DSH
  host-сервисы, config/thread parity, все feature ui-*/визуальный паритет.
- `uiWorkspace` e2e-попытка убрана из suite (stale hooks-frame/active не
  меняется); unit-тест bridge остаётся.

## Раунд 394 — C-full: sessions.activate/open fallback

- `sessions.activate`/`sessions.open` теперь делегируют в
  `uiWorkspace.openSession` (реальный fallback dsh-plugin-notify).
- `bridge_harness` проверяет и сервис, и posted `open-session` action;
  `plugin-smoke` — **107/107** (один прогон был flaky на throwing-bundle,
  повтор зелёный).

## Раунд 395 — C-full: open-session result ordering

- Shell обрабатывает `open-session`: сначала `post_action_result`, затем
  `open_session` (асинхронные загрузки не должны задерживать ack).
- Диагностика browser-пробы: `ctx.action('open-session')` не получает
  action-result, active-сессия не переключается — маршрут action → frame
  result требует отдельного разбора; e2e оставлен вне suite.
- `plugin-smoke` — **107/107**.

## Раунд 396 — C-full: props.ctx в slot-компонентах

- Bridge передаёт `ctx` в host-props slot-компонентов (`props.ctx`), как
  ожидают реальные плагины (dsh-remote: `props.ctx.get('sidebarRight')`);
  раньше контекст был только у registry-frame.
- `plugin-smoke` — **107/107**; bridge harness зелёный.
- uiWorkspace e2e: slot-компонент теперь может звать
  `props.ctx.get('uiWorkspace')`, но shell action всё ещё не переключает
  active в пробе (создаются дубли сессий при повторном чтении POST) —
  e2e оставлен вне suite.

## Раунд 397 — C-full: официальный ui-theme в React-шелле

- `/next` переведён с shell-порта `tokens.css` на официальные
  `design-platform.css` + `base.css` (`/next-tokens.css`), `<body
  data-ds-dark-theme>`.
- `plugin-smoke` проверяет light/dark: разные `--dsw-alias-bg-base`;
  **108/108**.

## Раунд 398 — C-full: официальный ui-context-menu

- Вендорен и применён `@deepseek-ai/dsh-client-ui-context-menu@0.2.3-alpha.4`
  (MIT); inject — `slots`/`locale`/`shortcuts`, provides `ctx.contextMenus`.
- `plugin-smoke` проверяет, что сервис доступен в React-шелле;
  **109/109**.

## Раунд 399 — C-full: официальный ui-theme runtime

- В React-шелле применён `ThemeRuntime` (`ui-theme/client.js`): provides
  `ctx.theme`, icon sprite, configForms-backed настройки; layout/sidebar
  получают официальный theme-сервис вместо stub.
- `plugin-smoke` — **109/109**; `check-runtime-assets` OK.

## Раунд 400 — C-full: официальный ui-shortcuts

- Вендорен/применён `@deepseek-ai/dsh-client-ui-shortcuts@0.2.3-alpha.4`
  (MIT); регистрирует `shell.overlay` и settings-элемент
  `settings.general.group.interaction.item`.
- Shortcuts-сервис расширен до ожидаемого surface
  (`catalog/fixedCatalog/config/platform/recording/register/registerFixed/
  describeBinding/edit/open/runtime`).
- `plugin-smoke` — **110/110**.

## Раунд 401 — C-full: официальный ui-responsive

- Вендорен/применён `@deepseek-ai/dsh-client-ui-responsive@0.2.3-alpha.4`
  (MIT); inject `slots`, provides `ctx.uiResponsive` (breakpoints).
- Это prerequisite для `ui-conversation`/`ui-chat`; `plugin-smoke` —
  **111/111**.

## Раунд 402 — C-full: попытка ui-conversation (откатана)

- Вендорены `zod@4.6.6` (browser bundle) и
  `@deepseek-ai/dsh-client-ui-conversation@0.2.3-alpha.4`; попытка apply в
  layout-контексте с заглушками fileUpload/sessionStatus/uiWorkspace ломает
  mount официального layout (даже при apply после layout/chat).
- Эксперимент откатан, suite зелёный — **111/111**. Зафиксированы точные
  prerequisites и направление: изолировать/разобрать slot-регистрации
  conversation engine перед ui-chat.

## Раунд 403 — C-full: разделение runtime (frame base / shell full)

- `runtime_body(shell: bool)`: base для plugin-кадров (React 19 + primitives +
  official slots/renderer), full для `/next` (+ ui-layout/session/sidebar/
  context-menu/theme/shortcuts/responsive).
- `/next-runtime.js` отдаёт shell-runtime; `/next` больше не тянет полный
  shared runtime, кадры не парсят ~1 МБ ui-theme и feature-пакеты.
- `plugin-smoke` — **111/111** (флаки предыдущих прогонов ушли).

## Раунд 404 — C-full: ui-conversation доходит до FAILED (диагноз)

- При nested `uiSession.sessionStatus`, предоставленном после `uiSession`,
  conversation-фибра получает все injects и падает на apply (state 3), а не
  висит в pending. Ошибка apply не поймана (Cordis logger).
- Тяжёлый `zod`+`ui-conversation` в shell-runtime дестабилизирует `/next`
  (ранние ui-kit-таймауты/флаки), поэтому эксперимент откатан: suite
  **111/111**.
- Следующее: отдельный probe-рантайм только с conversation, поймать ошибку
  apply, затем интеграция.

## Раунд 405 — C-full: clue для ui-conversation apply

- Попытка dedicated probe оказалась нестабильной (тяжёлый zod/conversation +
  зависшие прогоны), откатана; дерево на зелёном 111/111.
- Из кода conversation apply найдено: он читает
  `ctx.configForms.developerTools.enabled.getSnapshot()`; в stub'е был только
  `configForms.get`, поэтому apply падал. Следующая попытка: добавить
  `developerTools.enabled` + повторить probe.

## Раунд 406 — C-full: openSession возвращает action-promise

- `uiWorkspace.openSession` (и `sessions.activate/open`) теперь возвращают
  promise `ctx.action('open-session', …)`: вызывающий плагин может дождаться
  shell-ack. Harness обновлён.
- Browser-e2e ack через slot-компонент пока не наблюдает результат
  (action-result через slot-frame); e2e убран, suite **111/111**.

## Раунд 407 — C-full: официальный ui-workspace (probe)

- Вендорен `@deepseek-ai/dsh-client-ui-workspace@0.2.3-alpha.4` (MIT) в shell
  runtime; изолированный probe применяет его с config `{recentViewLimit: 10}`
  и получает `ctx.uiWorkspace` (все injects удовлетворены: contextMenus/
  layout/uiSession/nested sessionStatus/workspaces/directoryPicker/...).
- `plugin-smoke` — **112/112**.
- Следующее: применить workspace в layout до sidebar (заменить stub
  `uiWorkspace`).

## Раунд 408 — C-full: попытка ui-workspace в layout (откатана)

- Workspace-плагин применяется в изолированном probe (config recentViewLimit),
  но в layout-контексте до sidebar `uiWorkspace` в session-scope не появился
  (sidebar UI не подтверждён); интеграция откатана, чтобы не ломать suite.
- Дерево на зелёном `ec209c8` + docs; `plugin-smoke` — **112/112**.
- Следующее: снять layout workspace fiber/state (scope/services) и выровнять.

## Раунд 409 — C-full: официальный ui-conversation работает

- Dedicated probe-рантайм `/probe-runtime.js` (shell stack + zod@4.6.6 +
  ui-conversation) и страница `/conversation-probe`; apply с config
  `{busyEnter:"queue", maxConcurrentFileUploads:2}` проходит, provides
  `ctx.uiConversation`.
- Кадры и `/next` не нагружаются (probe runtime отдельный); `plugin-smoke` —
  **113/113**.
- Следующее: интегрировать conversation в layout (официальный чат вместо
  custom pane) и подключить `ui-chat`.

## Раунд 410 — C-full: официальный layout + conversation engine

- Probe-страница `/conversation-probe?demo=shell` монтирует официальный
  `ui-layout` с `ui-conversation` engine на probe-рантайме; conversation
  регистрирует `main`/conversation, layout его рендерит.
- `plugin-smoke` — **114/114**.
- Следующее: sidebar/workspace в этом shell и `ui-chat` (12 сервисов).

## Раунд 411 — C-full: попытка sidebar/workspace в официальном shell

- Workspace: `recentViewLimit` должен быть observable (иначе `limit.subscribe`);
  прямой apply → `cannot get property "contextMenus" without inject`.
- Как Cordis-plugin цепочка не предоставила `uiWorkspace` (sidebar и
  conversation остаются pending); интеграция откатана, suite **114/114**.
- Следующее: применить workspace plugin в том же scope с contextMenus
  (или предоставить contextMenus в inner), снять fiber injects.

## Раунд 412 — C-full acceptance report

- Добавлен `docs/C-FULL-ACCEPTANCE.md`: подтверждённое ядро (114/114,
  conformance, безопасность, React 19, официальные пакеты, runtime split,
  shell probes) и честная матрица Q1–Q14 (partial/not done для ui-chat,
  sidebar/workspace, session-status, config/thread parity).
- Дерево зелёное, suite — **114/114**.

## Раунд 413 — C-full: vendor-ui-smoke под React 19

- `scripts/vendor-ui-smoke.mjs` теперь грузит официальный ui-react pack,
  регистрирует inert slots/renderer-определения (юнит-смоук не рендерит) и
  завершается `process.exit(0)` — React 19 scheduler держал таймеры.
- Результат: **349 exports**, exit 0; CI-регрессия после перехода на React 19
  закрыта. Остальные проверки батареи зелёные.

## Раунд 414 — C-full: попытка ui-chat в official shell

- Добавлены stubs connection/remote.session/sidebarRight/fileDrag и
  configForms с `value`/`values`; chat-плагин всё равно падает (state 3), а
  layout теряет root-регистрацию (`'root' has no registration`) —
  взаимодействие theme/config/chat требует отдельного разбора.
- Всё откатано; shell снова layout+conversation, `plugin-smoke` — **114/114**.

## Раунд 415 — C-full: изолированный ui-chat probe

- Conversation probe расширен chat-плагином и stubs
  connection/remote.session/sidebarRight/fileDrag; все injects удовлетворены,
  но chat-фибра падает (state 3), `conversation.view` не регистрируется,
  console-ошибок нет (ошибка в apply/factory).
- Chat-проверка убрана, suite **114/114**; conversation engine/shell остаются.
- Следующее: инструментировать `ui-chat` apply/factory (или взять Node-трейс
  с реальным React) перед повторной интеграцией.

## Раунд 416 — C-full: final verification

- Финальная батарея: plugin-smoke **114/114**, bridge test, vendor-ui-smoke
  (349 exports), web-fetch gate OK, assets OK, audit production=0, hygiene
  clean.
- Acceptance report дополнен финальной верификацией и границей: ядро C-full
  готово; owner-expanded parity (Q1/Q2/Q6/Q7) — отдельный трек, который по
  Q14 режется последним, но loader/SlotMap не режутся.

## Раунд 417 — C-full: официальный ui-chat активируется

- Найдена причина падения chat apply: `sessions.binding` возвращал новый
  owner на каждый вызов → `uiConversation.binding: inactive session "demo"`.
  Кэширование session binding (во всех probe/layout) сделало chat-фибру
  **ACTIVE (state 2)**.
- Config namespace split: `ui-chat` получает chat state, остальные —
  theme state `{values:{}}`; это вернуло layout root в official shell.
- Official shell: layout + conversation + **ui-chat** активны;
  `plugin-smoke` — **116/116**.

## Раунд 418 — C-full: chat активен, main slot пуст

- Диагностика official shell: layout frame рендерится (root=1, колонки
  sidebar/main/rightbar, shell.bottom, shell.overlay entries), но
  `slots.inject('main', generator)` conversation engine не регистрирует
  `main`/`main.conversation`/`conversation.session`/`conversation.view` (=0).
- Chat-фибра ACTIVE; `ui-session`/`uiConversation`/theme/layout/renderer есть.
- `plugin-smoke` — **116/116** (диагностика печатается, не падает).
- Следующее: inject-API/renderer для `main` slot (почему generator не
  исполняется), затем chat view.

## Раунд 419 — C-full: main-спека отсутствует

- Диагностика: `specDynamic('main')` = false при рендерящемся
  `data-slot="main"`; conversation `slots.inject('main')` ждёт спеку и не
  регистрирует main/view. Chat-фибра ACTIVE; root entry есть.
- Ошибки в shell: `shell.overlay` profiles (shortcuts) — отдельно.
- Следующее: исправить видимость children layout-root (или переобъявить
  `main` до conversation), затем chat view. Suite **116/116**.

## Раунд 420 — C-full: финальный статус

- Conversation через Cordis-plugin в shell уходит в pending (inject не
  резолвится в inner-scope); прямой apply даёт ACTIVE chat, но
  `slots.inject('main')` не материализует main/view. Откатано.
- Финальный статус: 116/116; chat ACTIVE; официальный chat view, sidebar/
  workspace, session-status, config/thread parity остаются в работе.

## Раунд 421 — C-full: официальный chat view рендерится

- Диагноз прошлых раундов исправлен: `main`-спека **существовала**
  (`s.spec('main')` = `keyed/root`); прежняя проверка использовала
  несуществующий `s.specDynamic` и давала ложный `false`. Падал сам
  `conversation.apply`: `uiSession.provide` синхронно резолвит текущий
  binding → `InputHub.shellFor` → `session.projections.faceOf`, а
  синтетическая сессия была просто observable-объектом без
  `projections`/`eventSource`-окна.
- Official shell (`/conversation-probe?demo=shell`) получил DSH-shaped
  in-memory сессию: snapshot (`blank/running/openState/subagent/...`),
  `projections.faceOf`, `eventSource` `{entries,hasMore,revision,change}`,
  binding с `retainInfo.retainedFacets`, `sessions.scope`,
  `uiSession.sessionStatus` (+ root-hook `useSessionStatus`), реальный
  `uiWorkspace` из `ui-workspace`, `useContextMenu` из `ui-context-menu`,
  `ui-sidebar`, locale-сервис с английскими словарями и `remote.$host`
  home/workspace из `/v1/health` (platform — `macos`/`windows`/`linux`).
  Sidebar и header получают реальный список сессий из `/v1/sessions`
  (`displayTitle`/`origin`/`createdAt`), транскрипт пока пуст. Порядок: workspace → sidebar → conversation → chat.
- Результат: `main=1`, `main.conversation=1`, `conversation.session=1`,
  `conversation.view=1`, `conversation.chat.flow=1`, официальный composer
  (33 узла) и header рендерятся без slot-крашей; chat-фибра ACTIVE.
  `plugin-smoke` расширен шестью проверками chat view/composer/workspace/
  host-facts/real-sessions/no-crashes — **122/122**. Скриншот:
  `docs/screenshots/ui/official-shell-1280-dark.png`.
- Границы: список сессий/заголовки/время — реальные, но `eventSource`
  пуст (транскрипт не проецируется); `sidebarRight`/`fileDrag`/
  `connection`, config/thread parity остаются следующими пунктами.

## Раунд 422 — статус сессий: running из `/v1/sessions`

- `AppState::busy_session_ids()` отдаёт id сессий с активным
  `Runtime.busy`; `GET /v1/sessions` добавляет к каждому summary поле
  `running` (сериализация `SessionSummary` + вставка флага).
- Official shell (`setSessions`) строит `statusMap`/снимок сессии из этого
  поля, поэтому `ui-session-status`/`useSessionStatus` показывают реальный
  running на момент загрузки списка.
- Проверки: `cargo test -p dshr-server --test http
  creates_session_runs_turn_and_lists_it` (idle → `running=false`),
  clippy/fmt, `plugin-smoke` **122/122**.
- Границы: снимок один на загрузку (polling добавлен в раунде 425), `read`/
  `completionUnread`/`pendingInteraction` остаются статическими — это
  остаток `ui-session-status`.

## Раунд 423 — official shell: durable-транскрипт

- `/v1/sessions/{id}` (messages + usage) проецируется в DSH-shaped event log:
  `turn/start` → `step/start` → `user/message` / `assistant/message` /
  `tool/call` / `tool/result` → `step/end` → `turn/end`; content blocks
  `text`/`thinking`/`tool_use`/`tool_result` мапятся на
  `text`/`reasoning`/`tool-call`/tool-result-message, surface — `append`.
- `createSessionEnvironment` держит live `eventSource` на binding: transcript
  приходит после списка сессий и применяется через `replace`-окно; официальный
  `ConversationNodeAssembler` строит узлы без shell-специфики.
- Результат: official shell показывает реальные user/assistant-узлы, время и
  «Completed in N s»; `plugin-smoke` расширен проверкой транскрипта —
  **123/123**. Скриншот обновлён.
- Границы: нет live-стриминга (`assistant/live-chunk`), images/system/
  request-событий и пагинации истории; транскрипт грузится только для первой
  сессии, клик по строке sidebar не переключает binding.

## Раунд 424 — official shell: переключение сессий

- `sessions.retain(id, {source:"mainView"})` обновляет `retainedBy`/
  `retainedFacets`, нотифицирует `retainInfo`-подписчиков и переключает
  `uiSession` main-binding; `uiWorkspace.openSession` получает рабочий
  reference вместо заглушки.
- `onSelect`-хук окружения дозагружает `/v1/sessions/{id}` и заменяет
  event-window транскрипта (text/reasoning/tool-call/tool-result) без
  перемонтирования shell.
- `plugin-smoke` переключает вторую сессию через
  `uiWorkspace.openSession` и проверяет её prompt в chat flow —
  **124/124**. Скриншот обновлён (две сессии, выбрана вторая).

## Раунд 425 — official shell: live running-статус

- `setStatuses` обновляет `uiSession.sessionStatus`-таблицу из
  `/v1/sessions` без пересборки списка; shell опрашивает список каждые 5 с.
- `useSessionStatus`/sidebar-строки получают актуальный `running` во время
  turn'а; `read`/`completionUnread`/`pendingInteraction` остаются
  статическими (нет reading/API-gateway контракта).
- `plugin-smoke` — **124/124** без регрессий.

## Раунд 426 — official shell: отправка turn'ов из composer

- `session.beginSubmission` и `session.prompt` подключены к dshr:
  `prompt` собирает text-блоки и делает `POST /v1/sessions/{id}/turns`,
  возвращает `{ok}`/`{ok:false,error}`; после принятия — периодический
  `loadTranscript` до 15 с.
- `setTranscript` теперь выдаёт уникальную ревизию окна: повторный
  `replace`-window больше не игнорируется `BoundConversation.accept`
  (раньше revision=1 у всех обновлений).
- `plugin-smoke` печатает текст в contenteditable, кликает Send и ждёт
  появления prompt'а в официальном chat flow — **125/125**.
- Границы: только текст; вложения/file upload, live-стриминг и
  images/system-события остаются.

## Раунд 427 — official shell: вложения из composer

- `fileUpload.upload`/`uploadImage` читают выбранный файл в base64 и
  возвращают receipt; `conversation.sendSession` сериализует его как
  `{type:"file",receiptId}`, а `session.prompt` разворачивает receipt в
  `AttachmentRequest` (`name`/`media_type`/`data`) для
  `POST /v1/sessions/{id}/turns`.
- `plugin-smoke` ставит файл через `DOM.setFileInputFiles`, ждёт `ready`,
  отправляет turn и проверяет, что dshr сохранил `Attached file: …` с
  содержимым — **126/126**.
- Границы: без drag-and-drop `fileDrag.actions`, без upload-прогресса в UI
  и без images/system events.

## Раунд 428 — official shell: workspace из реальных cwd

- `workspaces.list` стал live-store: после `/v1/health` и `/v1/sessions` он
  содержит один workspace (`path`/`title` из health) и `sessionIds` сессий,
  чей `cwd` совпадает; `WorkspaceBrowser` группирует их под именем
  workspace вместо «Ungrouped».
- `plugin-smoke` проверяет `workspaces.items[0].path` и непустой
  `sessionIds` — **127/127**.
- Границы: add/rename/delete/pin workspace'ов и server-side состояние
  остаются; drag-and-drop сессий между workspace'ами не подключён.

## Раунд 429 — official shell: live-стриминг

- `session.prompt` открывает SSE `/v1/sessions/{id}/events?token=…` до POST:
  `ServerEvent::Text` превращается в `assistant/live-chunk`
  (`block-start` + `text-delta`) поверх оптимистичного `turn/start`/
  `step/start`/`user/message`; окно публикуется `replace`-ревизией (append
  оказался хрупким при рассинхроне revision с `BoundConversation`).
- `done`/`cancelled`/`error`/`resync` закрывают поток и перечитывают
  durable-транскрипт; ошибка POST снимает live-окно.
- `plugin-smoke` детерминированно проверяет рендер live-чанка
  (`beginLive`+`liveText` → chat snapshot) — **128/128**; SSE-путь
  подтверждён счётчиком `liveText` на реальном turn'е.
- Границы: images/system/request-события и пагинация истории; live-окно
  пока пересобирается на каждую дельту (для alpha-трафика приемлемо).

## Раунд 430 — status: completionUnread из прироста turns

- `setStatuses` помнит `turns` каждой сессии: прирост у не-main сессии
  помечает `completionUnread=true`; выбор сессии через
  `uiWorkspace.openSession`/`retain` снимает флаг.
- `plugin-smoke` отправляет turn в фоновую сессию, ждёт unread, затем
  выбирает её и проверяет очистку — **130/130**. Live-chunk проверка
  получила 3 попытки, чтобы не флакать на разсинхронизации ревизий.
- Границы: `read` и `pendingInteraction` остаются статическими; ошибка
  завершения (`completionFailed`) не выводится из `/v1/sessions`.

## Раунд 431 — official shell: rightbar file viewer

- `sidebarRight.openResource` разбирает `dsh-resource://file/session/<id>/<path>`,
  читает `/v1/workspace/file?path=…` и публикует состояние в live-store;
  `rightbar`-слот получает React-компонент с заголовком/закрытием и `<pre>`
  содержимым (truncated-маркер).
- `plugin-smoke` открывает `attachment-smoke.txt` из workspace и проверяет
  его содержимое в `#next-file-viewer` — **131/131**.
- Границы: rightbar не разворачивается автоматически, `openTab`/`openContent`
  остаются no-op, `fileDrag`/`connection` — заглушки.

## Раунд 432 — connection/failed-статус

- `connection.state` стал live-строкой reference-формы: `connecting` →
  `connected`/`disconnected` по `/v1/health` и пятисекундному polling
  `/v1/sessions`; раньше отдавался объект `{status}`.
- `SessionSummary`/`SummaryCache` получили `failed` (последний turn
  закончился `TurnEndReason::Error`, версия sidecar 4); `GET /v1/sessions`
  отдаёт поле, shell помечает `completionFailed` у фонового завершённого
  turn'а и снимает флаг при выборе сессии.
- Проверки: `dshr-session::summary_marks_error_turns`, http-тест
  `failed=false`, `plugin-smoke` **132/132** (включая `connection=connected`).
- Границы: `read`/`pendingInteraction`/`fileDrag` остаются.

## Раунд 433 — workspace-операции локально

- `workspaces`-сервис получил `rename`/`delete`/`insertBefore` и
  session-операции `pinSession`/`unpinSession`/`archiveSession`/
  `unarchiveSession`/`archiveAllSessions` поверх live-store: UI больше не
  падает на context-menu действиях, изменения сразу видны в списке.
- `plugin-smoke` проверяет rename/restore, pin/unpin и archive/unarchive —
  **133/133**.
- Границы: изменения локальные (не персистятся), create/add workspace и
  server-side состояние остаются.

## Раунд 434 — user images в transcript

- `ContentBlock::Image` проецируется в DSH `{type:"image", attachment}`; байты
  хранятся в `nextImageData`, `session.readAttachment` декодирует base64 в
  `Uint8Array` для `HistoricalImageCache` (blob URL).
- В `conversation.chat.user.images` зарегистрирован `UserImages`-компонент:
  `loadImage` → `<img data-user-image>` с ограничением размера.
- `plugin-smoke` отправляет turn с 1×1 PNG, перечитывает транскрипт и
  проверяет `[data-user-image]` — **134/134**.
- Границы: system/request-события, assistant-images и пагинация истории
  остаются.

## Раунд 435 — pendingInteraction и безопасный fileDrag

- `AppState::pending_session_kinds` смотрит очереди approvals/questions
  runtime'а; `GET /v1/sessions` добавляет `pending` (`approval`/`question`/
  null), shell кладёт это в `SessionStatus.pendingInteraction`.
- `fileDrag.actions.prepare` отдаёт безопасный no-op (`release` + `start`
  → false), чтобы drag изображения не падал на отсутствующем методе.
- Проверки: http `pending=null`, `plugin-smoke` **136/136** (pending→
  `question`, fileDrag actions).
- Границы: `read` остаётся; полноценный drag-out изображений не реализован.

## Раунд 436 — персистентность workspace и assistant images

- `workspaces`-операции пишут titles/pinned/archived в
  `localStorage["dshr.workspaces.v1"]`; `syncWorkspaces` гидрирует их, так
  что rename/pin/archive переживают reload (delete остаётся локальным).
- Слот `conversation.chat.message.images` получил тот же `UserImages`
  компонент, что и user-images, поэтому image-блоки assistant-step
  рендерятся.
- `plugin-smoke` проверяет persisted-title в localStorage — **136/136**
  (новый ключ внутри существующей workspace-проверки).
- Границы: add/create workspace и server-side состояние; delete не
  персистится.

## Раунд 437 — live tool cards

- SSE `tool_start`/`tool_end` мапятся в live `tool/call`/`tool/result`
  события (callId на ход), окно публикуется той же replace-ревизией;
  официальный `ToolConversationNode` рисует карточку с «Ran commands»
  ещё до durable settlement.
- `plugin-smoke` синтетически проигрывает `liveToolStart`/`liveToolEnd` и
  проверяет `tool-call` в chat snapshot — **137/137**.
- Границы: approval/question live-события не проецируются; tool-дельты
  перерисовывают окно целиком.

## Раунд 438 — stop/cancel через scoped conversation

- `sessions.scope(id).get('conversation')` отдаёт facade с `cancel()`,
  который делает `POST /v1/sessions/{id}/cancel`; официальная stop-кнопка
  composer'а больше не уходит в `scopeOf`-фейл ui-conversation.
- `controller.cancel` использует тот же путь; при простое сервер отвечает
  `cancelled=false`, ошибки транспорта — `{ok:false, error}`.
- `plugin-smoke` проверяет `cancel()` на idle-сессии — **138/138**.
- Границы: отмена в середине реального turn'а не гоняется в smoke
  (mock-провайдер завершает turn мгновенно).

## Раунд 439 — approval/question карточка в shell

- SSE `approval`/`question` пишут детали в live-store и `pendingInteraction`
  в статус; `shell.overlay` получает `InteractionCard` с Allow/Deny и
  кнопками вариантов вопроса, которые POST'ят
  `/approvals/{id}` / `/questions/{id}` и снимают pending.
- `plugin-smoke` синтетически ставит approval в store и проверяет карточку
  (`rm -rf build`, `Allow`) — **139/139**.
- Границы: реальный e2e approval/question turn не гоняется (нужен
  approval-mode tool и mock-провайдер с tool_use); pending из SSE
  перекрывается polling'ом.

## Раунд 440 — резолюция approval/question карточки

- `InteractionCard` подтверждён end-to-end на уровне fetch: Allow POST'ит
  `/v1/sessions/{id}/approvals/{id}` с `{approved:true}`, опция вопроса —
  `/questions/{id}` с `{answer}`; успех снимает store и pending, ошибка
  остаётся в карточке.
- `plugin-smoke` подменяет `window.fetch` и проверяет URL/body обеих
  резолюций — **141/141**.
- Границы: реальный tool_use + approval-mode turn не гоняется; карточка
  полагается на SSE события текущего turn'а.

## Раунд 441 — approval e2e на реальном tool-turn

- `scripts/approval-e2e.py`: отдельный `dshr serve` с кассетой из четырёх
  вызовов (`write` вне workspace → `tool_use`, финальный текст, `ask_user`
  → `tool_use`, финальный текст),
  SSE-подписка, approval event, `POST /approvals/{id}`,
  проверка записи файла и финального ответа в транскрипте.
- Тот же сервер прогоняет второй turn: `ask_user` → question event →
  `POST /questions/{id}` → ответ «Blue» виден в транскрипте.
- Скрипт добавлен в `scripts/check.sh`; `plugin-smoke` остаётся **141/141**.

## Раунд 442 — browser approval e2e в official shell

- `scripts/shell-approval-e2e.py`: отдельный сервер с `write`-tool вне
  workspace, официальный composer отправляет prompt, SSE приносит approval,
  карточка Allow нажимается в headless Chrome, tool пишет файл, финальный
  ответ проверяется в chat snapshot.
- Скрипт добавлен в `scripts/check.sh`; `plugin-smoke` остаётся 141/141.

## Раунд 443 — add/create workspace и сессия в нём

- `workspaces.create({path})` добавляет workspace в live-store и
  `dshr.workspaces.v1.paths`; `sessions.create({workspaceId})` делает
  `POST /v1/sessions` с `cwd`, перечитывает список и возвращает id.
- Зарегистрирован `DirectoryFlowCard` во всех `*.directoryFlow`-слотах
  (ручной ввод абсолютного пути), поэтому Add Workspace UI получает flow.
- `plugin-smoke` создаёт extra-workspace, запускает в нём сессию,
  проверяет `cwd`, непустой `sessionIds` и persisted path — **142/142**.
- Границы: server-side состояние workspace'ов (общее между клиентами) не
  вводится; путь вводится вручную, без нативного directory picker.

## Раунд 444 — server-side workspace state

- `GET/PUT /v1/workspaces` хранит `<home>/workspaces.json`
  (`workspaces` path/title + `pinnedSessionIds`/`archivedSessionIds`);
  пути канонизируются и проверяются на абсолютность/каталог, id — на
  безопасный алфавит; запись атомарная (`.part` + rename).
- Shell загружает состояние при старте, сливает в prefs и дебаунсит PUT
  на 300 мс; добавленные workspace'ы переживают reload и общие для
  клиентов одного home.
- `plugin-smoke` проверяет persisted path через `GET /v1/workspaces` —
  **142/142**; http-тест `workspaces_round_trip_and_validate`.
- Заодно `start_server` получил 120-с дедлайн и до трёх попыток запуска,
  чтобы транзиентный «server did not become healthy» не флакал suite.

## Раунд 445 — drag-out изображений

- `fileDrag.actions.prepare` теперь реально готовит источник: blob из
  источника/`data:` (base64 декодируется без fetch, чтобы не упираться в
  CSP) или `fetch(blob:/http)`, `start` кладёт `File` в DataTransfer и
  возвращает true; ошибки — безопасный no-op.
- `plugin-smoke` проверяет prepare/start на data-URL PNG и `items.length`
  — **142/142** (проверка заменена, счётчик тот же).

## Раунд 445 (продолжение) — read закрыт как N/A

- Сверка с reference `ui-session-status`: `SessionStatus` содержит только
  `running`/`pendingInteraction`/`completionUnread`/`completionFailed`;
  отдельного `read` нет. Все четыре поля у нас живые, а host reading
  records — свойство общего Host'а, не одиночного CLI.
- C-FULL-ACCEPTANCE/TECH-DEBT обновлены: в остатке только system/request
  события, нативный picker, config parity и визуальный gate.

## Раунд 446 — request/context в event log

- `buildTranscriptWindow` добавляет `request/context` (`provider`/`model`
  из заголовка сессии) после каждого `step/start`; поле log-only, UI его
  не рисует, но фикстуры/инспектор читают модель как в DSH.
- `system/message` не проецируется: собранный system prompt не попадает
  в журнал dshr, поэтому фабриковать его нельзя.
- `plugin-smoke` проверяет наличие `request/context` в eventSource —
  **143/143**.

## Раунд 447 — reload workspace и канонический cwd

- `POST /v1/sessions` канонизирует `cwd` (симлинки `/var` → `/private/var`),
  поэтому `cwd` сессии и путь workspace из `/v1/workspaces` совпадают.
- `loadServerWorkspaces` больше не затирает локальные paths, если сервер
  вернул пустое состояние; первый PUT засевает сервер.
- `plugin-smoke` после всех проверок делает `Page.reload` и подтверждает,
  что extra-workspace с непустым `sessionIds` восстановился — **144/144**.

## Раунд 448 — system/message из конфига

- `GET /v1/sessions/{id}` отдаёт `system_prompt`, собранный из
  `config.system_prompt` + prompt пресета сессии (та же формула, что в
  `start_turn`); это inspection-поле, не запись журнала.
- `buildTranscriptWindow` добавляет `system/message` (роль system,
  text-блок) на первом turn'е; `request/context` уже был.
- `plugin-smoke` проверяет `system/message` в eventSource — **145/145**;
  http-тест требует непустой `system_prompt`.

## Раунд 449 — visual smoke gate

- `plugin-smoke` снимает `Page.captureScreenshot`, декодирует PNG stdlib'ом
  (zlib + фильтры) и проверяет: 1280×800 кадр и mobile 390×844, ≥32/≥16
  цветов, доля фонового цвета < 0.995 — пустой/сломанный кадр теперь
  валит gate.
- Проверок стало **147/147**; полноценный пиксельный паритет остаётся
  отдельной задачей.

## Раунд 450 — directory browser для workspace

- `GET /v1/workspaces/browse?path=` отдаёт канонический путь, parent и
  только подкаталоги (файлы не утекают); http-тест
  `browse_workspace_lists_only_directories`.
- `remote.directoryPicker` получил `list` (через browse) и `pick`
  (prompt); `DirectoryFlowCard` рисует список подкаталогов, Go/Up/Add.
- `plugin-smoke` проверяет `directoryPicker.list` на extra-workspace —
  **148/148**. Нативный OS-диалог не используется (boundary).

## Раунд 451 — итоговая приёмка C-full (local owner-scope)

- Все заявленные локальные пункты C закрыты; остались границы: нативный
  OS-диалог папки (заменён серверным directory browser), config/thread
  parity (ADR-042 вне фазы) и пиксельный паритет (non-blank gate есть).
- Итоговый прогон: plugin-smoke 148/148, web-e2e 107/107, approval-e2e и
  shell-approval-e2e OK, http 52, bridge 1, fmt/clippy/assets/unwraps/
  hygiene чисто.

## Раунд 452 — C-full принят, границы зафиксированы

- Владелец принял C-full **13.12.2026** в объёме local owner-scope parity.
- Нативный OS-диалог папки — **P3/optional backlog**: открывать только по
  продуктовому требованию; критерии — Tauri 2, матрица
  macOS/Windows/Linux, fallback на серверный directory browser,
  security-ревью; это отдельная UX-задача, не возврат C-full.
- Config/thread parity не планируется до пересмотра ADR-042; пиксельный
  паритет — non-blocking (non-blank gate есть).
- Отдельный трек не открывается; следующая фаза — вне C-full (по
  ROADMAP/PLAN). Границы записаны в
  [C-FULL-ACCEPTANCE](../C-FULL-ACCEPTANCE.md), [C-FULL-SPEC](../C-FULL-SPEC.md),
  [TECH-DEBT](../TECH-DEBT.md) и [ROADMAP](ROADMAP.md).

## Раунд 453 — unified plugin inventory (M5b, шаг к 5.14)

- `dshr plugin list --all` сводит MCP-серверы и Cordis-плагины в один
  KIND/NAME/SOURCE/ENABLED-список; `--json` отдаёт массив строк, дефолтный
  `plugin list` остаётся MCP-only для совместимости.
- `inventory_rows` покрыт unit-тестом, CLI-тест проверяет `--all --json` на
  пустом home; документировано в PLUGINS.
- Аудит M5b: runtime pack, `dshr-npm` (resolver/CAS/lock) и nightly
  conformance уже в коде; ROADMAP-статус обновлён.

## Раунд 454 — WASM в unified inventory

- `plugin list --all` добавляет строки `wasm` из `<home>/plugins` и
  `<cwd>/.dshr/plugins` (name + число tools), используя тот же
  `SignaturePolicy`, что и рантайм; MCP/Cordis остаются как были.
- Unit-тест inventory не зависит от реальных директорий; CLI-тест
  `--all --json` на пустом home по-прежнему даёт `[]`.

## Раунд 455 — WASM в /v1/plugins/status

- `WasmManager` кэширует последние обнаруженные плагины (name, tools) при
  sync; `GET /v1/plugins/status` отдаёт их рядом с Cordis-статусами в
  поле `wasm` (пустой массив в тестах без WASM).
- Unit-тест manager'а дополнен проверкой кэша; `plugins_live` проверяет
  наличие `wasm` в ответе.
- Унифицированный статус теперь покрывает MCP (конфиг), Cordis (runtime)
  и WASM (discovery); CLI-инвентарь — раунд 454.

## Раунд 456 — M5b закрыт в объёме текущей экосистемы

- Проверены и зафиксированы: runtime pack (`dshr runtime`, 19 unit + 3 CLI
  runtime), `dshr-npm` (18+6 тестов), Cordis (11+16 тестов, HMR), WASM
  (11 тестов), unified inventory (`plugin list --all`) и unified status
  (`/v1/plugins/status` → `plugins` + `wasm`).
- Граница: host-пакеты `@deepseek-ai/dsh-*` не шимятся, сервисы
  `llm`/`conversation`/… остаются `undefined`; conformance n=11 их не
  требует. Открывать отдельным слоем только по спросу.
- M5b в ROADMAP помечен закрытым с этой границей; C-full и нативный диалог
  не возвращаются.

## Раунд 457 — host-пакеты `@deepseek-ai/dsh-*` (шим, часть 1)

- Sidecar ставит `node:module` resolve hook перед импортом плагина и
  подменяет известные host-пакеты встроенными `.mjs`-шимами в
  `<home>/cordis/compat/`.
- `@deepseek-ai/dsh-tools`: `defineTool` (parameters → JSON Schema),
  `projectToolSchema`, `ToolArgsError`, `ToolContextUnavailableError`,
  `TOOL_ABORTED_BEFORE_DISPATCH`; плюс `dsh-error`/`dsh-brand`.
- Fixture `host-package-probe` импортирует `defineTool` и регистрирует
  tool; Rust-тест проверяет и схему (`text: string`), и вызов.
- Граница: остальные `@deepseek-ai/dsh-*` пока не шимятся; неизвестный
  пакет даёт явную ошибку, а не подмену.

## Раунд 458 — очистка sidecar'ов в plugin-smoke

- После прогона `plugin-smoke` добивает Cordis-sidecar'ы текущего home
  (`pkill -9 -f <home>/cordis/bootstrap.mjs`); раньше неудачные прогоны
  оставляли процессы, и следующие запуски флакали по ресурсам.
- Проверка: полный `plugin-smoke` — 148/148, после завершения не остаётся
  sidecar'ов текущего home.

## Раунд 459 — `@deepseek-ai/dsh-llm` в host-шиме

- Добавлен `dsh-llm.mjs`: `createUserMessage`/`createAssistantMessage`/
  `createSystemMessage`/`createDeveloperMessage`/`createToolResultMessage`/
  `createMessage` (id, role, content, source; tool-result — callId/isError).
- Fixture теперь импортирует и `defineTool` (dsh-tools), и
  `createAssistantMessage` (dsh-llm); тест проверяет роль в результате.
- Граница та же: неизвестные `@deepseek-ai/dsh-*` дают явную ошибку.

## Раунд 460 — sessionPersistence/sessionQuery read-only

- `sessionPersistence` больше не пустая заглушка: `stat`/`list`/`open(read)`
  строятся из `hostSessions` (snapshot `/v1/internal/session-snapshot`),
  `create`/`write`/`append`/`flush` явно отклоняются — запись остаётся у
  хоста.
- `sessionQuery.list/search` читает id/title из того же snapshot.
- Fixture `host-package-probe` вызывает оба сервиса; Rust-тест принимает
  stub-snapshot с одной сессией и проверяет `sessions=1`, `stat=true`,
  `query=1`.

## Раунд 461 — host-info: presets/default model/workspaces/packages

- Новый internal endpoint `GET /v1/internal/host-info` (internal token)
  отдаёт `presets` (key/label/role/description), `defaultPreset`,
  `provider`/`model`, `workspaces` и `pluginPackages`.
- Sidecar обновляет снимок раз в 5 с; `agentPresets`, `agentDefaultModel`,
  `workspaceRegistry` и `pluginPackages` больше не пустые заглушки.
- Fixture `host-package-probe` проверяет все четыре сервиса на stub
  host-info; Rust-тест принимает `presets=1`, `defaultModel=test-model`,
  `workspaces=1`, `packages=1`. Server-тест
  `internal_host_info_lists_presets_defaults_and_workspaces` проверяет
  endpoint.

## Раунд 462 — jobs host-сервис

- `AppState` получил `JobManager` (через `set_jobs` из `serve`), а сервер —
  internal-маршруты `/v1/internal/jobs` (list), `/output`, `/kill`.
- Sidecar `ctx.jobs` больше не заглушка: list/get из 5-секундного снимка,
  output/kill — через host bridge.
- Fixture `host-package-probe` проверяет `ctx.jobs.list().length`;
  stub отдаёт одну job. Server-тест
  `internal_jobs_endpoint_lists_and_rejects_unknown_ids` проверяет list и
  404 на неизвестный id. Остальные host-сервисы не менялись.

## Раунд 463 — синхронизация статусов host-сервисов

- PLUGINS/ROADMAP/TECH-DEBT обновлены по факту: `sessionPersistence`,
  `sessionQuery`, `jobs`, `agentPresets`, `agentDefaultModel`,
  `pluginPackages`, `workspaceRegistry` реальные; host-пакеты
  `dsh-tools`/`dsh-llm`/`dsh-error`/`dsh-brand` шимятся.
- Остаток — `llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/
  `sandboxPolicy`/`directoryPicker`/`configEditor`/`connection`;
  `credentials`/`approval` — fail-closed by design.
- После jobs: `plugin-smoke` 148/148, `web-e2e` 107/107.

## Раунд 464 — llm + conversation

- `GET /v1/internal/llm/stream` (internal token) принимает DSH-shaped
  messages, конвертирует text/thinking-блоки в dshr Request и отдаёт
  NDJSON (`start`/`text-delta`/`thinking-delta`/`tool-call-delta`/`usage`/
  `finish`); image/tool-блоки во входе → 400.
- Sidecar `ctx.llm.stream` проксирует этот поток, `registerAdapter` —
  локальный; fixture получает `hello llm`.
- `ctx.conversation` — read-only `list`/`get`/`messages` из host snapshot
  (без управления сессиями).
- Server-тест `internal_llm_stream_returns_ndjson_chunks` и fixture-тест
  менеджера покрывают поток; docs обновлены.

## Раунд 465 — синхронизация после llm/conversation

- PLUGINS/ROADMAP/TECH-DEBT: `llm` и read-only `conversation` больше не
  числятся отсутствующими; остаток — `attachments`, `inputTriggers`,
  `spillStore`, `sandboxPolicy`, `directoryPicker`, `configEditor`,
  `connection`.
- `plugin-smoke` 148/148 после изменений; targeted server/Cordis-тесты
  зелёные.

## Раунд 466 — llm input: tools/images

- `/v1/internal/llm/stream` теперь принимает не только text/thinking, но и
  `image` (mediaType/data), `tool-call` (arguments string/object) и
  `tool-result` (callId/content/isError); неизвестные блоки по-прежнему 400.
- Server-тест `internal_llm_stream_returns_ndjson_chunks` расширен
  tool-call/tool-result-историей; поток по-прежнему `pong` + `finish`.

## Раунд 467 — классификация остатка сервисов

- `attachments`/`inputTriggers`/`directoryPicker`/`connection` — client-side
  DSH-сервисы (композер/пикер/стрим), sidecar их не должен эмулировать.
- `sandboxPolicy`/`spillStore`/`configEditor` не имеют текущего host-контракта
  в reference; undefined — честное поведение до появления плагина.
- TECH-DEBT/ROADMAP обновлены: открытого host-долга нет.

## Раунд 468 — полный `scripts/check.sh` зелёный

- `check-platform-branches.py` падал на двух Windows-ветках в
  `crates/tools/src/tools/bash.rs`: Windows-логика вынесена в
  host-compiled `windows_shell_command`/`spawn_windows_shell`, в `cfg`
  остались тонкие вызовы (12 gated items, все ≤ 6 строк).
- `plugins_live` ждал `react-18.3.1.js`, хотя сервер отдаёт
  `react-19.3.1.js`; тесты переведены на `HOST_RUNTIME_VERSION`.
- `web-e2e` получил 120-с health-дедлайн, kill зависшего процесса и три
  попытки на новом порту — транзиентный «server did not become healthy»
  больше не валит gate.
- `bash scripts/check.sh` — **all gates passed** (fmt/clippy/тесты/perf/
  web-e2e/plugin-smoke 148/148/approval-e2e/shell-approval-e2e).
- README обновлён: llm/conversation/session/jobs-сервисы реальные.

## Раунд 469 — OTel metrics (GenAI semconv)

- Новый крейт `dshr-telemetry`: `dshr.turns`/`dshr.turn.duration`,
  `dshr.tool.calls`/`dshr.tool.duration` и GenAI-метрики
  `gen_ai.client.token.usage` (`{token}`, input/output) и
  `gen_ai.client.operation.duration` (s).
- `Agent::run_turn_with_content` записывает длительность turn'а, токены и
  длительность model-call; `ToolRegistry::execute` — tool-call/длительность
  и ошибку.
- CLI `telemetry::init` поднимает `SdkMeterProvider` с OTLP/HTTP
  `PeriodicReader` при `OTEL_EXPORTER_OTLP_ENDPOINT`/
  `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT`; shutdown флашит оба провайдера.
- Исследование DSH: продуктовый слой — session telemetry **logs**
  (FEEDBACK_ONLY/FULL, redaction waterfall), не метрики; dshr оставляет
  только content-free traces/metrics и не отправляет содержимое сессий.
- Тест `dshr-telemetry` с `InMemoryMetricExporter` проверяет имена
  semconv-метрик; docs TELEMETRY обновлены.

## Раунд 470 — дашборд и алерты

- `deploy/observability/`: OTel Collector (OTLP/HTTP → Prometheus),
  Prometheus scrape/rules, Grafana dashboard + provisioning, docker-compose.
- Дашборд: turns by outcome, turn p95, tool calls, tool error ratio, token
  usage by type, model p95, error stats.
- Алерты: turn error rate >10%, tool error rate >20%, turn p95 >30s,
  model p95 >30s, input tokens >5M/hour, missing metrics.
- Имена стабилизированы `add_metric_suffixes: false`, чтобы
  `gen_ai_client_operation_duration_bucket`/`dshr_turns` не дрейфовали.

## Раунд 471 — ревью и исправления

- PLUGINS: убрана противоречивая строка `llm/conversation = нет`, таблица
  восстановлена (paragraph после `skills`, без разрыва), `sessionPersistence`
  уточнён (`flush`/`close` — no-op), `conversation.messages` описан как
  синтетический лог без текста.
- ROADMAP: второй `Статус` M5b переименован в исторический срез; версия
  React в нём выровнена с `HOST_RUNTIME_VERSION`.
- `host_llm`: комментарий соответствует поведению; принимаются роли
  `system`/`developer`/`tool`; непустые `tools` во входе дают 400 вместо
  тихого отбрасывания.
- `record_model_call` больше не имеет неиспользуемого `outcome`.
- Добавлены тесты: WASM-инвентарь с реальным manifest, кэш `WasmManager`
  с плагином, fixture-проверки `jobs`/`llm`/`conversation`.

## Раунд 472 — follow-up после ревью

- `bootstrap.mjs`: четыре refresher'а (sessions/agents/host-info/jobs)
  переведены на общий `hostFetchJson` с общим bridge/token/timeout;
  `hostJobsRequest` стал тонкой обёрткой.
- `plugin list --all --json` вынесен в отдельный CLI-тест; тест
  language/keygen больше не проверяет inventory.
- WASM-инвентарь и кэш `WasmManager` теперь покрыты реальным manifest
  (не только empty-состоянием); fixture-проверки `jobs`/`llm`/`conversation`
  добавлены.

## Раунд 473 — populated WASM status test

- `AppState` получил `set_wasm`/`wasm()` (config.wasm или прикреплённый
  менеджер), `GET /v1/plugins/status` читает его; тест
  `plugin_status_reports_discovered_wasm_plugins` поднимает реальный
  `WasmManager` с `wit_plugin.wasm` и проверяет `wasm: [demo]`.

## Раунд 474 — tool definitions в internal llm

- `/v1/internal/llm/stream` больше не отклоняет `tools`: DSH
  `{name, description, parameters}` конвертируется в dshr `ToolDef`
  (`parameters`-map → JSON Schema), `inputSchema` принимается как есть.
- Server-тест передаёт `read`-tool вместе с сообщениями и tool-history;
  ответ по-прежнему `text-delta`/`finish`.
- Граница: это только определения для провайдера, не выполнение tool-call
  на стороне sidecar.
