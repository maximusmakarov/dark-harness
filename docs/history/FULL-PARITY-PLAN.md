Русский | [English](FULL-PARITY-PLAN.en.md)

# План полного паритета: «Где „полноценно“ заканчивается»

Исполнимо-проверяемая матрица, собранная аудитом t1 (17.12.2026) из списка
границ раздела «Где „полноценно“ заканчивается». Код в рамках t1 не менялся.
Связанные документы: [COMPATIBILITY-GAPS.md](../COMPATIBILITY-GAPS.md),
[LIMITATIONS.md](../LIMITATIONS.md), [PLUGINS.md](../PLUGINS.md),
[CONFIG.md](../CONFIG.md), [DESKTOP.md](../DESKTOP.md), [SIGNING.md](../SIGNING.md),
[C-FULL-ACCEPTANCE.md](../C-FULL-ACCEPTANCE.md), [SECURITY.md](../../SECURITY.md),
[QUALITY.md](../QUALITY.md).

Правила: строка закрывается только доказательством — тестом, гейтом,
CI-прогоном, отчётом стенда или записанным решением владельца. Перенос в
другой документ закрытием не считается. Каждая строка имеет тип, трек
`t2`–`t15`, критерий готовности и проверку.

## 1. Типы строк

| Тип | Значение | Критерий закрытия |
|---|---|---|
| код | Разрыв закрывается изменением кода/тестов/пайплайна | Тест, гейт или live-прогон зелёный; документация синхронизирована |
| решение владельца | Нужно зафиксированное решение владельца, код следует за ним | Решение записано в документе и не противоречит коду/тестам |
| навсегда граница | Внешняя граница продукта, которую не планируется снимать | Граница записана, подтверждена тестом/проверкой и не переоткрывается без нового решения |

## 2. Решения владельца

| ID | Решение | Статус | Где зафиксировано |
|---|---|---|---|
| OR-1 | Официального индекса DeepSeek для plugin market не существует; DSH его не поставляет. По умолчанию подключается сторонний индекс `https://cdn.dsh.so/market/index.json`, который пользователь может удалить или заменить через `plugins.market_indexes` | зафиксировано | [CONFIG.md](../CONFIG.md), [PLUGINS.md](../PLUGINS.md), [LIMITATIONS.md](../LIMITATIONS.md) |
| OR-2 | B1/B2 не переоткрываются: Windows-подпись не планируется (SignPath Foundation отклонил заявку, платный сертификат для личного использования не нужен), Apple Developer ID/notarization не планируются (ad-hoc). Опциональный пайплайн сохраняется, целостность — `SHA256SUMS`, provenance и сборка из исходников | зафиксировано | [SIGNING.md](../SIGNING.md), [DESKTOP.md](../DESKTOP.md), [LIMITATIONS.md](../LIMITATIONS.md) |
| OR-3 | HTTP-индексы plugin market и lifecycle-скрипты допускаются только при явном opt-in: `plugins.allow_insecure_market_indexes: true` и подтверждение установки, скрипты — только после явного одобрения (`allow_lifecycle_scripts: true`, `allowBuilds`, `--allow-lifecycle-scripts`); по умолчанию запрещены | зафиксировано | [CONFIG.md](../CONFIG.md), [PLUGINS.md](../PLUGINS.md), `crates/server/src/plugin_index.rs`, `crates/npm/src/build_policy.rs` |
| OR-4 | MCP-серверы и Cordis-sidecar — доверенный пользовательский код. Трек t9 запустил их в платформенной песочнице по умолчанию (Seatbelt/Landlock/AppContainer), t17 добавил запуск Node/Cordis в AppContainer; вне песочницы — только явный opt-out с предупреждением | зафиксировано; t9/t17 выполнены | `SECURITY.md`, [MCP.md](../MCP.md), [PLUGINS.md](../PLUGINS.md), [LIMITATIONS.md](../LIMITATIONS.md) |
| OR-5 | Прежнее принятие read-scope «весь диск» (16.12.2026) пересмотрено; t10 реализовал `sandbox.read_scope: protected` по умолчанию (секреты закрыты, кэши/инструменты/workspace читаются) и явный `unrestricted` opt-out; оставшиеся границы — [LIMITATIONS.md](../LIMITATIONS.md) §2.3 | пересмотрено t1; t10 выполнено | [LIMITATIONS.md](../LIMITATIONS.md), [SECURITY.md](../../SECURITY.md) |
| OR-6 | Ключи модели — внешняя граница: `dshr` не содержит модели и ключей, реальные вызовы требуют ключа провайдера или бюджета; ключи читаются из окружения, не попадают в кассеты, логи и репозиторий | зафиксировано | [LIMITATIONS.md](../LIMITATIONS.md), [CONFIG.md](../CONFIG.md) |

## 3. Треки

| Трек | Владелец | Задача |
|---|---|---|
| t2 | client-engineer | Вендорить 24 официальных feature ui-* пакета |
| t3 | client-engineer | Полная SlotMap/owner-renderer/builtin-capture семантика |
| t4 | client-engineer | Официальный React shell по умолчанию на `/` и в desktop |
| t16 | client-engineer | Plugin-кадры и слоты в официальном shell по умолчанию (остаток t4) |
| t17 | platform-engineer | Windows: Cordis/Node-sidecar в AppContainer (остаток t9) |
| t18 | client-engineer | Полная SlotCore-семантика plugin-хоста official shell (chain/anchor/builtin-capture, остаток t16) |
| t5 | plugin-engineer | Mutating configEditor и полный config-движок |
| t6 | plugin-engineer | Projection-units, event-log и thread RPC |
| t7 | plugin-engineer | Локализация серверных ошибок без ломки протокола |
| t8 | package-engineer | pnpm-совместимый менеджер и разрешение пакетов |
| t9 | platform-engineer | Песочница для MCP-серверов и Cordis sidecar |
| t10 | platform-engineer | Ограничение read-scope для секретов |
| t11 | platform-engineer | User-initiated обновления Windows/Linux |
| t12 | client-engineer | Локаль plugin-фреймов и язык нативных окон |
| t13 | plugin-engineer | Совместимость официальных bundles после закрытия разрывов |
| t14 | qa-reviewer | Полная верификация и live-проверки паритета |
| t15 | architect | Актуализация документации и финальный отчёт паритета |

## 4. Матрица покрытия

| ID | Пункт «Где „полноценно“ заканчивается» | Тип | Текущее состояние на 18.12.2026 | Трек | Критерий готовности | Проверка |
|---|---|---|---|---|---|---|
| FP-1 | 24 feature-пакета `@deepseek-ai/dsh-client-ui-*` | код | Закрыто t2 (17.12.2026): вендорены 14 пакетов ядра и все 24 feature-пакета (38 из 67 reference-пакетов; версия, checksum, LICENSE, README, provenance в `decisions.json`); оставшиеся 29 — решения владельца (28 equivalent-in-shell, 1 external-boundary AB-2); `vendor-ui-smoke` материализует все 38 пакетов, включая 24 feature | t2 | Все 24 пакета либо вендорены (версия, checksum, LICENSE, запись в `THIRD_PARTY_NOTICES.md`), либо по каждому записано решение владельца с причиной; `decisions.json` и inventory-гейт обновлены; `plugin-smoke` или render-тест покрывает каждый вендоренный feature-пакет | `python3 scripts/check-vendor-inventory.py`; `bash scripts/check-runtime-assets.sh`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test --manifest-path crates/web/Cargo.toml` |
| FP-2 | Leptos vs официальный React shell | код | Закрыто t4 (17.12.2026): `/` и desktop отдают официальный React-shell (`ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat` на реальных сессиях + панели dshr Settings/Plugins/Market, `#settings`); Leptos остаётся fallback на `/legacy` с plugin-мостом и owner-renderer; `/next` — alias/probe. Остаток t4 закрыт t16 (17.12.2026): внешние Cordis client halves, plugin-слоты, ownerProps/store-seats/callback-мост и официальные слоты монтируются в официальном React shell на `/` и в desktop; t18 (17.12.2026) закрыл остаток t16 — chain-элекция, nested children/anchor и builtin-capture в official plugin host | t4, t16, t18 | Официальный React shell — штатный на `/` и в desktop; рабочие потоки chat, сессии, sidebar, Settings, Plugins, Market работают; Leptos остаётся fallback; обновлены ADR-040/042, карта маршрутов и `C-FULL-ACCEPTANCE`; e2e проверяет именно default-маршрут | `python3 scripts/web-e2e.py`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test --manifest-path crates/desktop/Cargo.toml`; `python3 scripts/check-doc-pairs.py` |
| FP-3 | SlotCore, builtin-capture, mounted-model | код | Закрыто t3 (17.12.2026): built-in записи SlotMap кадра (`conversation.chat.node` — 16 видов на priority 0, `conversation.chat.reasoning.body` — priority 100) видны в `slots.entries()` reference-формой (`component`/`inject`/`children`, live), `entriesOfSlot()` отдаёт shadowing-heads; `dsh-genui` затеняет и захватывает builtin assistant-step и рендерит его. Каталог 122 слотов, правила `SlotCore`, shadowing, `children`/deferred `inject`, chain owner-renderer, callback-мост ownerProps, store-seats, `hoc`-якоря; mounted-model — событийный адаптер над `/v1/sessions` + SSE, не полный SlotMap DSH; t18 (17.12.2026) перенёс chain-элекцию, nested children/anchor и builtin-capture в plugin-хост official shell | t3, t18 | Полная семантика SlotMap DSH, включая capture builtin; probe-тесты на shadowing core-узла, builtin-capture, обновление mounted-model по событиям; conformance n=11 без регрессий; ADR-040/042 и `C-FULL-ACCEPTANCE` обновлены | `cargo test -p dshr-cordis --test bridge`; `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/conformance.py` |
| FP-4 | Mutating `configEditor` | код | Закрыто t5 (17.12.2026): `configEditor` — мутирующий движок профиля (`entries`/`configuration`/`edit`/`editRow`/`insert`/`remove`, `watch`/`revision`); документ `<home>/cordis/profile.json` v2 со слоями defaults → base → profile → user, schema-валидацией fail-closed, revision-fence, межпроцессным lock и миграцией v1 → v2; 5 тестов `config_editor_*` и обновлённая probe зелёные; документация синхронизирована | t5 | Изменяющие операции `configEditor` (read/write/patch/watch) работают по референсному контракту; полные схемы, слои, ревизии, миграции; конкурентная безопасность и revision-fence; fail-closed на невалидной схеме; тесты с реальными плагинами; в документации `supported: false` не остаётся текущей границей | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `rg "supported: false" crates/cordis/src/bootstrap.mjs docs/PLUGINS.md` |
| FP-5 | Projection-unit registry, event-log, thread RPC | код | Закрыто t6 (17.12.2026): реестр `register(definition)` с `stateOf`/`readerFor`/`dispose`, persisted cache `<home>/cordis/projection-cache.json`, `checkpoint`/`restore`/`hydrate`, синхронный `onChanged`/`onEventChanged`; редактированный event-log и thread RPC (`session.events`/`thread`/`fork`/`rewind`, side/rewind origins, стабильные TurnId); тесты sidecar/server зелёные | t6 | Реализованы произвольный реестр projection units и persisted projection cache; полный event-log/thread RPC (side/rewind origins, стабильные TurnId); синхронный `onChanged` в момент события; privacy-границы сохранены (промпты/сообщения/tool-results не уходят); тесты с реальными плагинами и обновлённые `PLUGINS`/`API` | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `cargo test -p dshr-cordis --test bridge` |
| FP-6 | pnpm-менеджер, транзитивные git-зависимости, top-level file/git | код | **Закрыто t8 (17.12.2026):** собственный pnpm-совместимый резолвер ставит `file:`/`link:`/`portal:`/локальный `.tgz`, git-спеки (`git+https`/`git+ssh`/`git+file`, `github:` и др., `#ref`/`#semver:`, `::path:`), транзитивные git-зависимости и `workspace:` в локальном монорепозитории (`pnpm-workspace.yaml`/`package.json#workspaces`); lock хранит источник, `--offline` читает lock+store+git-кэш; legacy `npm` сужен до `http(s)://…tgz` и root `workspace:`; `pluginManager` остаётся CLI-фасадом (upstream pnpm-менеджер не портирован — записанная граница) | t8 | pnpm-совместимый резолвер; транзитивные git-зависимости разрешаются; top-level file/git работают собственным движком; CAS/offline/lock не регрессировали; тесты фикстур и обновлённые `PLUGINS`/`TECH-DEBT` | `cargo test -p dshr-npm` (27+18); `cargo test -p dshr-cli --test cli`; `cargo test -p dshr-server --test plugins_market`; `dshr plugin npm add` на фикстурах |
| FP-7 | Native addons | код | **Закрыто/подтверждено t8 (17.12.2026):** sidecar запускает Node с `--no-addons`; opt-in — `plugins.cordis[].allow_native_addons: true`, `--allow-native-addons`, `DSHR_ALLOW_NATIVE_ADDONS=1`; `.node`-файлы обнаруживаются с предупреждением; политика не менялась | t8 | Политика сохраняется: по умолчанию native addons запрещены, только явный opt-in с предупреждением о риске; тесты блокировки/загрузки `.node`; документация не противоречит коду | `cargo test -p dshr-cli`; `cargo test -p dshr-npm`; `cargo test -p dshr-cordis --test sidecar`; `python3 scripts/check-doc-pairs.py` |
| FP-8 | Локаль plugin-фреймов | код | Закрыто t12 (17.12.2026): `ctx.locale`/`ctx.get('locale')` plugin-фрейма следует активному `ui.language` через `host-state.language` (ru/en, fallback en); `getSnapshot`/`subscribe` live, `register`/`bind`/`t()` переключаются без reload; shell рассылает язык при смене в Settings | t12 | `ctx.locale`/`ctx.get('locale')` в plugin-фреймах следует активному `ui.language` (ru/en) с fallback; смена языка в Settings меняет фреймы без противоречий; тесты `plugin-smoke`/`web-e2e`/bridge | `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/web-e2e.py`; `cargo test -p dshr-cordis --test bridge` |
| FP-9 | Server error texts | код | Закрыто t7 (17.12.2026): middleware локализации добавляет в HTTP/API JSON стабильные `code`/`message_key` и `message` ru/en по `ui.language`, сохраняя английский `error` и `--json`; статус-онли ответы получают локализованное тело; SSE-ошибка хода и JSON-RPC локализованы с прежними кодами; тесты `dshr-server --test localization` и `dshr-i18n` покрывают ru/en и отсутствие утечек токена | t7 | Пользовательские error-тексты сервера локализованы ru/en по `ui.language` (или message key с fallback); стабильные машиночитаемые коды и `--json` не изменены; покрыты HTTP/API, SSE/ошибки хода, plugin-установка и market; тесты ru/en и отсутствия утечек секретов; docs обновлены | `cargo test -p dshr-server`; `cargo test -p dshr-i18n`; `cargo test -p dshr-cli`; `cargo test -p dshr-web` |
| FP-10 | MCP/Cordis вне песочницы | код | **Закрыто t9 (17.12.2026), уточнено t17 (18.12.2026):** stdio MCP, Cordis-sidecar и ACP stdio MCP по умолчанию идут через Seatbelt/Landlock/AppContainer (`workspace-write`; network allow на macOS/Linux, deny на Windows), `sandbox.mode`/`sandbox.network`, `danger-full-access` — явный opt-out с предупреждением, недоступный backend — fail-closed; Cordis пишет `<home>/cordis` и `grants.write`. t17: Node 24.21.0 и Cordis `plugin.mjs` запускаются в AppContainer (приватный window station/desktop + metadata ACE); остаточные границы: Windows deny-only, `network: allow` на Unix без ограничения, доверенный код OR-4, полный Cordis-прогон на QEMU/TCG VM — B8 (t14: штатный 30-с MCP timeout; повторить на стабильной VM) | t9, t17 | MCP/Cordis запускаются в платформенной песочнице по умолчанию с правами по политике, fail-closed; сохранены явные предупреждения там, где ограничение невозможно; тесты macOS/Linux/Windows, включая live-проверки на VM; остаточные границы задокументированы | `cargo test -p dshr-sandbox`; `cargo test -p dshr-cli`; `cargo test -p dshr-cordis`; отчёты [reports/mcp-cordis-sandbox-2026-12-17.md](../reports/mcp-cordis-sandbox-2026-12-17.md), [reports/full-parity-2026-12-18.json](../reports/full-parity-2026-12-18.json) |
| FP-11 | Read-scope всего диска | код | **Закрыто t10 (17.12.2026), подтверждено t14 (18.12.2026):** `sandbox.read_scope: protected` по умолчанию; `sandbox.deny_read`/`deny_names`/`allow_read`; секреты (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, `secrets.*`, `/etc/shadow`, …) не читаются, кэши/инструменты/workspace читаются; macOS (Seatbelt deny + regex), Linux (Landlock allow-list с разбиением), Windows (AppContainer allow-list + deny-ACL); `unrestricted` — явный opt-out. t14 исправил обход с явным `--readable` внутри `/tmp` (regression-тест). Остаточные границы — [LIMITATIONS.md](../LIMITATIONS.md) §2.3 | t10, t14 | Конфигурируемая политика чтения защищает секреты при сохранении кэшей/инструментов; macOS/Linux/Windows; fail-closed и явный opt-out; тесты escape и легитимных путей; `LIMITATIONS`/`SECURITY` обновлены | `cargo test -p dshr-sandbox`; `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-sandbox`; live-отчёт [reports/read-scope-2026-12-17.md](../reports/read-scope-2026-12-17.md) |
| FP-12 | Auto-update Windows/Linux | код | **Закрыт t11 (17.12.2026):** апдейтер выбирает платформенный ассет, проверяет SHA256SUMS/подпись, устанавливает setup.exe (`/S`), `.deb` (`xdg-open`) или portable tar (helper), типизирует ошибки, работает из трея/Settings; без авто-замены. Исходное состояние до t11: апдейтер проверяет GitHub Release, скачивает macOS `.zip`, сверяет `SHA256SUMS` и устанавливает `.app`; на Windows/Linux `install_downloaded_update` возвращает ошибку `silent install is implemented for macOS .app only`; статусы и установка для Windows/Linux отсутствуют | t11 | Пользовательский сценарий обновления Windows/Linux на паритете с macOS: проверка релиза, скачивание, проверка `SHA256SUMS`/подписи, установка/запуск установщика или замена артефакта, типизированные статусы и ошибки, трей/Settings; никакой автоматической замены без действия пользователя; учтены неподписанные сборки; тесты/симуляция и обновлённые `DESKTOP`/`RELEASE`/`LIMITATIONS` | `cargo test --manifest-path crates/desktop/Cargo.toml`; `powershell scripts/windows-gui-smoke.ps1`; `python3 scripts/check-doc-pairs.py` |
| FP-13 | i18n нативных окон и трея | код | Закрыто t12 (17.12.2026): `ui_lang()` выбирает `DSHR_DESKTOP_LANG` (override) → `ui.language` из `<home>/config.yaml` → системная локаль; трей пересобирается live при смене языка (~1 c), новые Settings/recovery окна используют новый язык; переводятся трей, Settings, recovery, обновления, уведомления | t12 | Нативные окна и трей следуют `ui.language` (живое переключение либо перезапуск окна/трея), при этом `DSHR_DESKTOP_LANG`/системная локаль остаются override; тесты desktop-окон и `web-e2e`; `docs/DESKTOP.md` обновлён | `cargo test --manifest-path crates/desktop/Cargo.toml`; `python3 scripts/web-e2e.py`; `python3 scripts/check-doc-pairs.py` |
| FP-14 | Официальные bundles (1 из 30 совместим) | код | **Закрыто t13 (18.12.2026):** все 30 записей перепроверены на 0.3.0-rc.1; `compatible: true` только `@deepseek-ai/dsh-experimental-badge-skill-bundle` → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1` (реальная установка + sidecar smoke `__dshr_skills` → `dsh-badge`); 29 записей `compatible: false` с конкретной `reason`, `missing` и `owner` (`dshr-host`/`dshr-runtime`/`dshr-desktop`); устаревшая причина «client UI (C-full)» удалена, `installable` только при непустой цели; отчёт [reports/official-bundles-2026-12-18.md](../reports/official-bundles-2026-12-18.md) | t13 | После t2/t4/t5/t8/t9 все 30 записей переоценены: каждая либо реально устанавливается и проходит smoke с обновлёнными `compatible`/install targets, либо остаётся `compatible: false` с конкретной причиной и владельцем; ни одного ложного `compatible: true`; тесты/UI/документация обновлены | `cargo test -p dshr-server --test official_bundles`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test -p dshr-server --test plugins_live` |
| FP-15 | Plugin market: официального индекса DeepSeek нет | навсегда граница | **Зафиксировано t15 (18.12.2026):** DSH не поставляет market index; dshr по умолчанию использует сторонний `https://cdn.dsh.so/market/index.json`, который можно удалить/заменить через `plugins.market_indexes`; центрального сервиса отзывов нет (peer-to-peer федерация); решение OR-1 не противоречит коду/тестам `dshr-config`/`plugin_index`/`reviews_federation` | t15 | Решение владельца OR-1 записано и не противоречит коду/тестам: `CONFIG`/`PLUGINS`/`LIMITATIONS`/`API` описывают отсутствие официального индекса; тесты проверяют default/пустой/заменённый `market_indexes`; никакого «официального» индекса не добавляется | `cargo test -p dshr-config`; `python3 scripts/check-doc-pairs.py`; `rg` по документации |
| FP-16 | Plugin market: недоверенные индексы | решение владельца | **Зафиксировано t15 (18.12.2026):** сторонние индексы — недоверенные источники; по умолчанию DSH.SO; установка идёт через preview и обязательный `confirm: true`, проверку `engines.dsh` и валидатор format-1; отзывы — peer-to-peer фиды; код и тесты уже это подтверждают | t15 | Решение OR-1/OR-3 зафиксировано: устанавливаются только индексы, которым доверяет пользователь; preview/confirm обязательны; автоустановки нет; тесты preview/confirm, несовместимых `engines.dsh`, федерации отзывов и документация подтверждают это | `cargo test -p dshr-server --test plugin_index`; `cargo test -p dshr-server --test reviews_federation`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-17 | Plugin market: HTTP-индексы только opt-in | решение владельца | **Зафиксировано t15 (18.12.2026):** `http://`-индексы отклоняются по умолчанию (`Config::validate` и market-endpoints); разрешены только `plugins.allow_insecure_market_indexes: true`; UI показывает предупреждение и блокирует добавление без opt-in; тесты config/endpoints зелёные | t15 | Решение OR-3 записано: HTTP только явный opt-in, по умолчанию запрет; тесты config/endpoints и документация подтверждают; тихого разрешения HTTP нет | `cargo test -p dshr-config`; `cargo test -p dshr-server --test plugin_index`; `python3 scripts/check-doc-pairs.py` |
| FP-18 | Plugin market: git-индексы | код | **Закрыто/подтверждено t14 (18.12.2026):** `git+https`/`git+ssh`/`git+file` с `?path=&ref=` (ветка или 40-hex SHA): shallow fetch, таймауты, лимит 16 MiB, кэш 5 минут, очистка `GIT_*`/credentials; локальные HTTP/git-тесты, публичный индекс и негативные кейсы зелёные в финальном прогоне | t14 | Поведение подтверждено финальным прогоном t14: git-индексные тесты и негативные кейсы зелёные, ограничения/кэш/security сохранены, документация синхронизирована, регрессий нет | `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-server --test plugin_index`; `python3 scripts/check.sh` |
| FP-19 | Plugin market: lifecycle-скрипты только opt-in | решение владельца | **Зафиксировано t15 (18.12.2026):** все пути по умолчанию передают `npm_config_ignore_scripts=1`; скрипты выполняются только после явного одобрения (`allow_lifecycle_scripts: true` + confirm, `build-policy.json`/`approve-builds`, `--allow-lifecycle-scripts`); preview предупреждает о lifecycle; тесты подтверждают | t15 | Решение OR-3 записано: lifecycle только явный opt-in; тесты «без подтверждения маркер не создан, с подтверждением создан», `pendingBuilds`/`approvedBuilds`, UI-предупреждение; документация синхронизирована | `cargo test -p dshr-npm`; `cargo test -p dshr-server --test plugin_index`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-20 | Подпись: B1/B2 не планируются | решение владельца | **Зафиксировано t15 (18.12.2026):** B1 снят 17.12.2026 — Windows-артефакты без подписи (SignPath отказал, платный сертификат не планируется); B2 снят — Apple ad-hoc без Developer ID/notarization; опциональный пайплайн сохранён; целостность — `SHA256SUMS`/provenance/исходники; драйверы/доки синхронизированы | t15 | Решение OR-2 записано в `SIGNING`/`WINDOWS`/`RELEASE`/`DESKTOP`/`LIMITATIONS`/`README`; B1/B2 не переоткрываются; опциональный пайплайн проходит dry-run; релизный процесс проверяет целостность; строки-блокеры не возвращаются | `bash scripts/test-signing.sh`; `powershell scripts/test-sign-windows.ps1` (Windows-хост); `python3 scripts/check-doc-pairs.py` |
| FP-21 | Ключи модели | навсегда граница | **Зафиксировано t15 (18.12.2026):** `dshr` — harness, а не модель; реальные вызовы требуют ключа провайдера или бюджета; ключи читаются из окружения, не попадают в кассеты, логи и репозиторий; тесты идут на кассетах/mock; `repo-hygiene` и `audit-unwraps` зелёные | t15 | Решение OR-6 записано в `LIMITATIONS` §2.2/`CONFIG`/`README`; в репозитории, кассетах и логах нет секретов; тесты не требуют реальных ключей; редакция секретов в логах проверена | `python3 scripts/repo-hygiene.py --check`; `cargo test` на кассетах; проверка документации |

## 5. Покрытие исходного списка

| Пункт исходного раздела | Строки матрицы | Трек |
|---|---|---|
| 24 feature `ui-*` пакета | FP-1 | t2 |
| Leptos vs официальный React shell | FP-2 | t4, t16, t18 |
| SlotCore, builtin-capture, mounted-model | FP-3 | t3 |
| Mutating `configEditor` | FP-4 | t5 |
| Projection-unit registry, event-log, thread RPC | FP-5 | t6 |
| pnpm-менеджер, транзитивный git, top-level file/git, native addons | FP-6, FP-7 | t8 |
| Локаль plugin-фреймов | FP-8 | t12 |
| Server error texts | FP-9 | t7 |
| MCP/Cordis вне песочницы | FP-10 | t9 |
| Read-scope всего диска | FP-11 | t10 |
| Auto-update Windows/Linux (закрыт t11) | FP-12 | t11 |
| i18n нативных окон и трея | FP-13 | t12 |
| Official bundles (1 из 30) | FP-14 | t13 |
| Plugin market: нет официального индекса, недоверенные индексы, HTTP opt-in, git, lifecycle | FP-15…FP-19 | t14, t15 |
| Подпись (B1/B2 не планируются) | FP-20 | t15 |
| Ключи модели | FP-21 | t15 |

Итог покрытия: 16 пунктов исходного списка → 21 строка FP-1…FP-21; ни один
пункт не потерян, у каждой строки есть тип, трек и проверяемый критерий.

## 6. Зависимости и порядок

- t2 (feature ui-пакеты) и t3 (SlotMap) питают t4 (официальный shell по умолчанию) и t13 (official bundles); t16 закрывает остаток t4 — plugin-кадры/слоты в официальном shell.
- t5 (configEditor/config-движок), t8 (pnpm/native addons) и t9 (песочница MCP/Cordis) также питают t13.
- t6, t7, t10, t11, t12 независимы и могут идти параллельно.
- t14 — финальная верификация после закрытия t2–t13; t15 — актуализация документации и итоговый отчёт после t14.

## 7. Проверка t1

Аудит t1 не менял код: изменены только документы
`docs/history/FULL-PARITY-PLAN.md`, `docs/history/FULL-PARITY-PLAN.en.md`,
`docs/COMPATIBILITY-GAPS.md`, `docs/COMPATIBILITY-GAPS.en.md`.
Двуязычная пара и ссылки проверяются гейтом:

```bash
python3 scripts/check-doc-pairs.py
```

Критерии приёмки t1: таблица покрытия полная (16/16 пунктов, FP-1…FP-21),
у каждой строки есть тип, трек `t2`–`t15`, критерий готовности и проверка;
`check-doc-pairs` зелёный; owner-решения OR-1…OR-6 зафиксированы и не
переоткрывают B1/B2.

## 8. Итог t15 и реальные остатки (18.12.2026)

t15 закрыл документацию: все 21 строка FP-1…FP-21 закрыты либо зафиксированы
как решение владельца/навсегда граница. Итоговый отчёт с полным списком
прогонов — [reports/full-parity-final-2026-12-18.md](../reports/full-parity-final-2026-12-18.md),
машиночитаемый отчёт t14 — [reports/full-parity-2026-12-18.json](../reports/full-parity-2026-12-18.json):
36 гейтов, 35 зелёных, 1 внешний блокер стенда. Внешний блокер — B8 (полный
Cordis-sidecar в Windows AppContainer на QEMU/TCG VM: штатный 30-с MCP timeout;
Node 24.21.0 и Cordis `plugin.mjs` в AppContainer работают). Остаточные
границы не являются открытым кодом:

| ID | Граница | Владелец/условие |
|---|---|---|
| B8 | Windows Cordis AppContainer на QEMU/TCG VM: полный интеграционный прогон с helper ACE и batch-шимами не завершён из-за таймаута стенда | platform-engineer/QA: стабильная гипервизорная VM или увеличенный таймаут; прямой Node/Cordis запуск проверен |
| AB-T14 | Linux ABI v3 downgrade path не переключается live на kernel 7.0 (ABI v8); v5 `IOCTL_DEV` проверен live, маппинг ABI покрыт t10 | стенд/окружение; на ABI v3/v4 `ioctl` не опосредуется — граница |
| Official bundles | 29 из 30 `compatible:false` с `reason`/`missing`/`owner` (`dshr-host`/`dshr-runtime`/`dshr-desktop`) | plugin-engineer; отдельные задачи при появлении требований |
| Plugin host | chain-слот при отказе всех plugin-кандидатов не подставляет stock fallback; `panel`/dshr-слоты без official region не рендерятся | принятая граница t18 |
| Read-scope | новые файлы в разбитом каталоге Linux, пропуск `node_modules`/`target`/`.git`, кэши целиком, Windows `unrestricted` не открывает диск; секреты под другими именами | принятая граница t10; недоверенный контент — VM/контейнер |
| MCP/Cordis sandbox | `network: allow` на Unix без ограничения; Windows `deny-only`; доверенный код OR-4; batch-шимы `npx.cmd`/`cmd /c` вне workspace не проверены отдельно | принятая граница t9/t17 |
| Updater | ошибки helper после выхода приложения не попадают в статус; Windows portable — установка в `%LOCALAPPDATA%`; Linux `.deb` требует `xdg-open`; aarch64 `.deb` не публикуется | принятая граница t11; [reports/desktop-updater-2026-12-17.md](../reports/desktop-updater-2026-12-17.md) |
| B1/B2, market, model keys | подпись не планируется; официального индекса нет; HTTP/lifecycle только opt-in; ключи модели внешние | решения владельца OR-1…OR-3, OR-6; не переоткрываются |

Проверки t15: `python3 scripts/check-doc-pairs.py`, `python3 scripts/repo-hygiene.py --check`,
`python3 scripts/audit-unwraps.py --check` — зелёные; код t15 не менял.
