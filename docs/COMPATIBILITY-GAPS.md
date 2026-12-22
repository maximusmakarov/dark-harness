Русский | [English](COMPATIBILITY-GAPS.en.md)

# Пробелы совместимости Dark Harness с DeepSeek Harness

> **Статус 19.12.2026:** B8 закрыт native-приёмкой — strict Cordis B8 и 18/18
> Windows sandbox-тестов прошли на self-hosted VMware Windows Server 2019 x64
> под non-elevated Medium-токеном. См.
> [b8-native-2026-12-19.md](reports/b8-native-2026-12-19.md). Исторические
> статус-разделы ниже, где B8 ещё назван внешним остатком, сохранены как
> история.

## Статус 21.12.2026: паритет 0.3.0-rc.4 (t10 INT)

Паритет R1/I1–I3 по 0.3.0-rc.4 закрыт: правая панель файлов и preview,
«/»-меню, Full access/unknown/MCP; ревью RV1–RV3 и V1 пройдены; вендор-инвентарь
обновлён (74 reference-пакета, 38 вендоренных `ui-*` 0.3.0-rc.4, cordis 4.2.1,
пять R1-пакетов — `implemented-in-shell`, 7 новых — `accepted-gap`). Отчёт:
[plans/2026-12-20-parity-integration.md](plans/2026-12-20-parity-integration.md).
Числовые сведения о 67 пакетах / 0.2.3-alpha.4 в исторических разделах ниже
относятся к состоянию до t10; актуальное — `crates/server/assets/vendor/decisions.json`.

Принятые ограничения (не открытые разрывы): Office `.docx/.pptx/.xlsx/.xls` —
P1 best-effort, `.doc/.ppt` — guidance, PDF-конвертация через LibreOffice — P2;
`newFilePreview` (CodeMirror 6/Find in file) и workspace search — P2; `/goal` —
явная ошибка (B-07 P0 частично), `/plan off` process-local, вложения с `/plan`
отклоняются, `/feedback` — свой synced JSONL-стор; 36 reference-пакетов не
вендорятся по owner-решению (23 `equivalent-in-shell`, 5 `implemented-in-shell`,
7 `accepted-gap`, 1 `external-boundary` AB-2); Windows GUI в этой сессии не
перепроверялся (компиляция target'ов и CLI-смоук — зелёные).

Реестр разрывов, ограничений и не-лучших практик, собранный аудитом
16.12.2026 по `docs/TECH-DEBT.md`, `docs/LIMITATIONS.md`, `docs/PARITY.md`,
`docs/COMPATIBILITY.md`, `docs/C-FULL-SPEC.md`, `docs/C-FULL-ACCEPTANCE.md`,
`docs/PLUGINS.md`, `docs/QUALITY.md`, `docs/CONFIG.md`,
`docs/history/EXTERNAL-REVIEW-2026-12-10-flash.md`, `docs/history/ROUNDS.md` и коду
(`crates/cordis`, `crates/server`, `crates/npm`, `crates/cli`, `crates/sandbox`,
`crates/acp`, `crates/web`, `crates/desktop`). Код в рамках аудита не менялся.

Это рабочий лист команды `compat-hardening`: каждая строка имеет проверяемый
критерий готовности и владельца-трек. Строка закрывается только доказательством
(тест, гейт, CI-прогон, решение владельца), а не переносом в другой документ.

## Как читать

- **Открытые разрывы** — что нужно закрыть кодом/тестом/документом.
- **Принятые границы** — осознанные решения или внешние зависимости; критерий
  здесь — подтверждение границы (документ, тест, решение владельца), а не код.
- **Тип:** `compat` — отличие от контракта DSH; `security` — безопасность;
  `UX` — пользовательский опыт; `process` — процесс/гейты/документация.
- **Владелец-трек** — задача команды (`t2`–`t15`); в разделе «Актуализация t1»
  и матрице FP-1…FP-21 действует актуальная нумерация `full-parity-hardening`,
  в исторических таблицах и статус-разделах — нумерация `compat-hardening`.
- **Внешний блокер** — ссылка на раздел «Внешние блокеры» (`B1`–`B7`) или «—».

### Актуализация t1: матрица полного паритета (17.12.2026)

Аудит раздела «Где „полноценно“ заканчивается» открыл остаточные разрывы
FP-1…FP-21; исполнимо-проверяемая матрица и owner-решения — в
[FULL-PARITY-PLAN.md](history/FULL-PARITY-PLAN.md). Пересекающиеся строки CF-1, CF-2,
CF-3, CF-5, HS-1, TM-1, PK-1…PK-4, MK-3, PL-4, AB-6, AB-12 и UX-2 переоткрыты
треками t2–t13 до закрытия доказательством. Исторические разделы
«Статус закрытия…» ниже сохранены как история команды `compat-hardening` и
используют прежнюю нумерацию треков.

**Решения владельца:**

| ID | Решение |
|---|---|
| OR-1 | Официального индекса DeepSeek нет; DSH его не поставляет; по умолчанию сторонний `https://cdn.dsh.so/market/index.json`, удаляемый/заменяемый через `plugins.market_indexes` |
| OR-2 | B1/B2 не переоткрываются: Windows без подписи, Apple ad-hoc; опциональный пайплайн сохранён; целостность — `SHA256SUMS`, provenance, сборка из исходников |
| OR-3 | HTTP-индексы и lifecycle-скрипты только явный opt-in; по умолчанию запрещены (`allow_insecure_market_indexes: false`, `npm_config_ignore_scripts=1`) |
| OR-4 | MCP/Cordis — доверенный пользовательский код; t9 запускает их в платформенной песочнице по умолчанию (закрыт 17.12.2026), вне песочницы — только явный opt-out с предупреждением; остаточные границы — AB-6 |
| OR-5 | Прежнее принятие read-scope «весь диск» пересмотрено: t10 реализовал политику чтения, защищающую секреты (`sandbox.read_scope: protected` по умолчанию, явный `unrestricted` opt-out); остаточные границы — LIMITATIONS §2.3 |
| OR-6 | Ключи модели — внешняя граница: ключ провайдера нужен для реальных вызовов, в кассеты/логи/репозиторий не попадает |

**Треки full-parity-hardening (актуальная нумерация):**

| Трек | Владелец | Задача |
|---|---|---|
| t2 | client-engineer | Вендорить 24 официальных feature ui-* пакета |
| t3 | client-engineer | Полная SlotMap/owner-renderer/builtin-capture семантика |
| t4 | client-engineer | Официальный React shell по умолчанию на `/` и в desktop |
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

**Покрытие пунктов аудита t1:**

| Пункт | Строки FP | Трек |
|---|---|---|
| 24 feature `ui-*` пакета | FP-1 | t2 |
| Leptos vs официальный React shell | FP-2 | t4 |
| SlotCore, builtin-capture, mounted-model | FP-3 | t3 |
| Mutating `configEditor` | FP-4 | t5 |
| Projection-unit registry, event-log, thread RPC | FP-5 | t6 |
| pnpm-менеджер, транзитивный git, top-level file/git, native addons | FP-6, FP-7 | t8 |
| Локаль plugin-фреймов | FP-8 | t12 |
| Server error texts | FP-9 | t7 |
| MCP/Cordis в песочнице (закрыт t9) | FP-10 | t9 |
| Read-scope секретов (закрыт t10) | FP-11 | t10 |
| Auto-update Windows/Linux (закрыт t11) | FP-12 | t11 |
| i18n нативных окон и трея | FP-13 | t12 |
| Official bundles (1 из 30) | FP-14 | t13 |
| Plugin market: нет официального индекса, недоверенные индексы, HTTP opt-in, git, lifecycle | FP-15…FP-19 | t14, t15 |
| Подпись (B1/B2 не планируются) | FP-20 | t15 |
| Ключи модели | FP-21 | t15 |

**Строки FP-1…FP-21: критерии и итоговый статус (18.12.2026):**

| ID | Пункт | Тип | Трек | Критерий готовности | Проверка |
|---|---|---|---|---|---|
| FP-1 | 24 feature-пакета `@deepseek-ai/dsh-client-ui-*` | код | t2 | Все 24 пакета вендорены (версия, checksum, LICENSE, `THIRD_PARTY_NOTICES`) или по каждому записано решение владельца с причиной; inventory-гейт и `decisions.json` обновлены; render-проверка каждого вендоренного пакета | `python3 scripts/check-vendor-inventory.py`; `bash scripts/check-runtime-assets.sh`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-2 | Leptos vs официальный React shell | код | t4 | Официальный React shell — штатный на `/` и в desktop; chat, сессии, sidebar, Settings, Plugins, Market работают; Leptos — fallback; ADR-040/042, карта маршрутов и `C-FULL-ACCEPTANCE` обновлены; e2e проверяет default-маршрут | `python3 scripts/web-e2e.py`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test --manifest-path crates/desktop/Cargo.toml` |
| FP-3 | SlotCore, builtin-capture, mounted-model | код | t3 | Полная семантика SlotMap DSH, включая capture builtin; probe-тесты shadowing core-узла, builtin-capture и mounted-model по событиям; conformance n=11 без регрессий; ADR-040/042 и `C-FULL-ACCEPTANCE` обновлены | `cargo test -p dshr-cordis --test bridge`; `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/conformance.py` |
| FP-4 | Mutating `configEditor` | код | t5 | Изменяющие операции `configEditor` работают по референсному контракту; схемы, слои, ревизии, миграции; конкурентная безопасность и revision-fence; fail-closed на невалидной схеме; тесты с реальными плагинами; `supported: false` не остаётся текущей границей | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `rg "supported: false" crates/cordis/src/bootstrap.mjs docs/PLUGINS.md` |
| FP-5 | Projection-unit registry, event-log, thread RPC | код | t6 | Реализованы произвольный реестр projection units и persisted cache; полный event-log/thread RPC (side/rewind origins, стабильные TurnId); синхронный `onChanged`; privacy-границы сохранены; тесты с реальными плагинами и docs обновлены | `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; `python3 scripts/conformance.py`; `cargo test -p dshr-cordis --test bridge` |
| FP-6 | pnpm-менеджер, транзитивный git, top-level file/git | код | t8 | pnpm-совместимый менеджер; транзитивные git-зависимости разрешаются; top-level file/git работают собственным движком или через минимальный документированный fallback; CAS/offline/lock не регрессировали; тесты и docs | `cargo test -p dshr-npm`; `cargo test -p dshr-cli --test cli`; `cargo test -p dshr-server --test plugins_market` |
| FP-7 | Native addons | код | t8 | Политика сохранена: по умолчанию запрещены, только явный opt-in с предупреждением о риске; тесты блокировки/загрузки `.node`; документация не противоречит коду | `cargo test -p dshr-cli`; `cargo test -p dshr-npm`; `cargo test -p dshr-cordis` |
| FP-8 | Локаль plugin-фреймов | код | t12 | `ctx.locale`/`ctx.get('locale')` следует активному `ui.language` (ru/en) с fallback; смена языка меняет фреймы; тесты bridge/`plugin-smoke`/`web-e2e` | `cargo test --manifest-path crates/web/Cargo.toml`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `python3 scripts/web-e2e.py` |
| FP-9 | Server error texts | код | t7 | Пользовательские error-тексты сервера локализованы ru/en по `ui.language` (или message key с fallback); коды и `--json` стабильны; покрыты HTTP/API, SSE, plugin/market; тесты ru/en и отсутствия утечек секретов | `cargo test -p dshr-server`; `cargo test -p dshr-i18n`; `cargo test -p dshr-cli`; `cargo test -p dshr-web` |
| FP-10 | MCP/Cordis в песочнице (закрыт t9) | код | t9 | **Закрыто t9 (17.12.2026):** stdio MCP, Cordis-sidecar и ACP stdio MCP по умолчанию идут через Seatbelt/Landlock/AppContainer (`workspace-write`; network allow на macOS/Linux, deny на Windows), политика `sandbox.mode`/`sandbox.network`, `danger-full-access` — явный opt-out с предупреждением, недоступный backend — fail-closed; Cordis пишет `<home>/cordis` и `grants.write`. Тесты `mcp_server_runs_in_the_platform_sandbox`, `cordis_sidecar_runs_in_the_platform_sandbox`, `confined_fails_closed_without_a_backend`; live-отчёт [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.md). Остаточные границы: read-scope t10 protected, network allow на Unix без ограничения, Windows deny-only, доверенный код OR-4. t17 (18.12.2026): Node 24.21.0/Cordis запускаются в AppContainer (приватный window station/desktop + metadata ACE); полный интеграционный прогон Cordis с ACE от helper и batch-шимы требуют повторной проверки | `cargo test -p dshr-sandbox`; `cargo test -p dshr-cli`; `cargo test -p dshr-cordis`; отчёты `docs/reports/` |
| FP-11 | Read-scope секретов (закрыт t10) | код | t10 | **Закрыто t10 (17.12.2026):** `sandbox.read_scope: protected` по умолчанию; `sandbox.deny_read`/`deny_names`/`allow_read`; секреты (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, `secrets.*`, `/etc/shadow`, …) не читаются, системные кэши/инструменты/workspace доступны; macOS (Seatbelt deny + regex), Linux (Landlock allow-list с разбиением каталогов), Windows (AppContainer allow-list + deny-ACL); `unrestricted` — явный opt-out. Тесты `protected_read_policy_denies_common_secret_names_and_home_secrets`, `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`, `seatbelt_protected_read_scope_denies_secrets`, `seatbelt_protected_read_scope_denies_extra_path_through_symlink`, `landlock_protected_read_scope_denies_secrets_and_allows_workspace`, `appcontainer_protected_read_scope_denies_workspace_secrets`, `config_read_scope_denies_and_allows_secrets`; live-отчёт [reports/read-scope-2026-12-17.md](reports/read-scope-2026-12-17.md). Остаточные границы: новые файлы в разбитом каталоге Linux, пропуск `node_modules`/`target`/`.git`, кэши целиком, Windows `unrestricted` не открывает диск | `cargo test -p dshr-sandbox`; `cargo test -p dshr-config`; `cargo test -p dshr-cli`; `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-sandbox`; live-отчёты |
| FP-12 | Auto-update Windows/Linux (закрыт t11) | код | t11 | **Закрыто t11 (17.12.2026):** updater выбирает `setup.exe` (Windows) / portable tar или `.deb` (Linux); обязательный `SHA256SUMS` и встроенный SHA-256; `SHA256SUMS.sig`/`.pub` и строгий `DSHR_UPDATE_PUBLIC_KEY`; helper ждёт выхода приложения, запускает NSIS `/S` (Windows), `xdg-open .deb` или заменяет `dshr-desktop`/`dshr` (Linux portable); типизированные ошибки `network|disk|checksum|signature|asset|install|other`; трей/Settings (Settings завершает приложение после успешного Install); фоновый check только уведомляет. Тесты `cargo test --manifest-path crates/desktop/Cargo.toml` (62+3, включая выбор ассетов, checksum/signature, helper-симуляцию Linux); отчёт [reports/desktop-updater-2026-12-17.md](reports/desktop-updater-2026-12-17.md). Остаточные границы — LIMITATIONS §2.9 | `cargo test --manifest-path crates/desktop/Cargo.toml`; `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets -- -D warnings`; live Windows/Linux helper-симуляция в отчёте |
| FP-13 | i18n нативных окон и трея | код | t12 | Нативные окна и трей следуют `ui.language` (живое переключение или перезапуск окна/трея), `DSHR_DESKTOP_LANG`/системная локаль — override; тесты desktop и `web-e2e`; `DESKTOP` обновлён | `cargo test --manifest-path crates/desktop/Cargo.toml`; `python3 scripts/web-e2e.py` |
| FP-14 | Official bundles (1 из 30; закрыт t13) | код | t13 | **Закрыто t13 (18.12.2026):** все 30 записей перепроверены на 0.3.0-rc.1; совместима только badge-запись (реальная установка + smoke `__dshr_skills` → `dsh-badge`); 29 — `compatible: false` с `reason`, `missing`, `owner`; устаревшие причины про client UI удалены; см. «Актуализация t13» и [reports/official-bundles-2026-12-18.md](reports/official-bundles-2026-12-18.md) | `cargo test -p dshr-server --test official_bundles`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr`; `cargo test -p dshr-server --test plugins_live` |
| FP-15 | Plugin market: официального индекса DeepSeek нет | навсегда граница | t15 | OR-1 записано: `CONFIG`/`PLUGINS`/`LIMITATIONS`/`API` описывают отсутствие официального индекса; тесты проверяют default/пустой/заменённый `market_indexes`; официальный индекс не добавляется | `cargo test -p dshr-config`; `python3 scripts/check-doc-pairs.py` |
| FP-16 | Plugin market: недоверенные индексы | решение владельца | t15 | OR-1/OR-3: устанавливаются только индексы, которым доверяет пользователь; preview и `confirm: true` обязательны; автоустановки нет; тесты preview/confirm, `engines.dsh`, федерации отзывов подтверждают | `cargo test -p dshr-server --test plugin_index`; `cargo test -p dshr-server --test reviews_federation`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-17 | Plugin market: HTTP-индексы только opt-in | решение владельца | t15 | OR-3: HTTP только при `plugins.allow_insecure_market_indexes: true`, по умолчанию запрет; тесты config/endpoints и docs подтверждают; тихого разрешения HTTP нет | `cargo test -p dshr-config`; `cargo test -p dshr-server --test plugin_index` |
| FP-18 | Plugin market: git-индексы | код | t14 | Финальный прогон подтверждает git-индексные тесты и негативные кейсы, ограничения/кэш/security сохранены, документация синхронизирована, регрессий нет | `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-server --test plugin_index`; `python3 scripts/check.sh` |
| FP-19 | Plugin market: lifecycle-скрипты только opt-in | решение владельца | t15 | OR-3: lifecycle только явный opt-in; тесты «без подтверждения маркер не создан, с подтверждением создан», `pendingBuilds`/`approvedBuilds`, UI-предупреждение; docs синхронизированы | `cargo test -p dshr-npm`; `cargo test -p dshr-server --test plugin_index`; `python3 scripts/plugin-smoke.py --binary target/debug/dshr` |
| FP-20 | Подпись: B1/B2 не планируются | решение владельца | t15 | OR-2 записано в `SIGNING`/`WINDOWS`/`RELEASE`/`DESKTOP`/`LIMITATIONS`/`README`; B1/B2 не переоткрываются; опциональный пайплайн проходит dry-run; целостность релиза проверяется | `bash scripts/test-signing.sh`; `powershell scripts/test-sign-windows.ps1`; `python3 scripts/check-doc-pairs.py` |
| FP-21 | Ключи модели | навсегда граница | t15 | OR-6 записано в `LIMITATIONS` §2.2/`CONFIG`/`README`; в репозитории, кассетах и логах нет секретов; тесты не требуют реальных ключей; редакция секретов проверена | `python3 scripts/repo-hygiene.py --check`; `cargo test` на кассетах; проверка документации |

Итог t15 (18.12.2026): открытых строк FP нет. FP-1…FP-14 закрыты треками
t2–t13 (FP-10 уточнён t17, FP-11 и FP-18 подтверждены t14); FP-15…FP-17,
FP-19 и FP-20 — решения владельца, FP-21 — навсегда граница. Доказательства —
статус-разделы ниже; свободная матрица — [FULL-PARITY-PLAN.md](history/FULL-PARITY-PLAN.md);
итоговый отчёт — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).
B8 закрыт native-приёмочным прогоном 19.12.2026 —
[b8-native-2026-12-19.md](reports/b8-native-2026-12-19.md); QEMU/TCG-прогон
остаётся историческим.

### Актуализация t8: pnpm-совместимый резолвер и установка пакетов (17.12.2026)

Трек t8 закрыл строку FP-6 и подтвердил FP-7. Собственный резолвер `dshr-npm`
больше не ограничен registry: `file:`/`link:`/`portal:`/локальный путь
(каталог или `.tgz`), git-спеки (`git+https://`, `git+ssh://`, `git+file://`,
`git@host:path`, `github:`/`gitlab:`/`bitbucket:`, `https://…repo.git`, `#ref`,
`#semver:<range>`, `&path:/…`/`::path:…`) и транзитивные git-зависимости
ставятся собственным движком; `workspace:` внутри локального монорепозитория
(`pnpm-workspace.yaml`/`package.json#workspaces`) разрешается в соседний пакет;
lock записывает источник (registry/git/local) и повторно используется, а
`--offline` читает lock+store+git-кэш без кэша metadata. Legacy `npm` fallback
сужен до `http(s)://…tgz` и root `workspace:`.

| ID | Статус | Доказательство |
|---|---|---|
| FP-6 | закрыт | `crates/npm` (`git.rs`, `workspace.rs`, `install.rs`); `cargo test -p dshr-npm` (27 unit + 18 integration): локальный каталог/`link:`/`.tgz`, относительный `file:`-граф, `workspace:*`/`workspace:^2.0.0` в монорепозитории, транзитивная git-зависимость registry-пакета, top-level git с pin коммита, git-подкаталог `::path:`, выбор тега по `#semver:^1.0.0`, offline-повтор по lock+store+git-кэшу, pin диапазона и свежий dist-тег; CLI-тесты `plugin_npm_add_installs_a_local_file_package_without_npm`, `plugin_npm_add_runs_local_lifecycle_scripts_only_with_approval`, `plugin_npm_add_installs_a_git_spec_without_npm` (с `DSHR_NPM=/nonexistent/npm`); `cargo test -p dshr-cli --test cli`; `cargo test -p dshr-server --test plugins_market` |
| FP-7 | подтверждён | политика не менялась: sidecar `--no-addons` по умолчанию, opt-in `plugins.cordis[].allow_native_addons`/`--allow-native-addons`/`DSHR_ALLOW_NATIVE_ADDONS=1`; `cargo test -p dshr-cordis --test sidecar` (блокировка/загрузка `.node`), `cargo test -p dshr-cli`, `cargo test -p dshr-npm` |
| PK-1 | закрыт t8 | (историческая строка) алиасы, `workspace:`/`file:`/`link:`/`portal:` и git-спеки разрешаются, включая транзитивные git-зависимости |
| PK-2 | подтверждён t8 | lifecycle только opt-in: собственный резолвер скрипты при установке не запускает, `build-policy.json`/`pendingBuilds`/`approvedBuilds`/`--allow-lifecycle-scripts`; legacy fallback передаёт `npm_config_ignore_scripts=1` |
| PK-3 | закрыт t8 | top-level `file:`/`link:`/`portal:`/git обслуживает собственный движок; `npm` нужен только для `http(s)://…tgz` и root `workspace:`; для git-спеки нужен системный `git` с понятной ошибкой |
| PK-4 | подтверждён t8 | native addons запрещены по умолчанию, загрузка только по явному opt-in с предупреждением; документация синхронизирована с кодом |

Остаточные допустимые отличия (не блокируют FP-6/FP-7, зафиксированы в
`PLUGINS` в разделе npm-резолвера и в `TECH-DEBT`): legacy `npm` fallback для
`http(s)://…tgz` и root `workspace:`; собственный формат lock вместо
`pnpm-lock.yaml`; `allowBuilds` в JSON `build-policy.json` вместо pnpm YAML;
git-подмодули не скачиваются; `peerDependencies` best-effort; `workspace:`/
`link:`/`file:` в опубликованных registry-зависимостях переписываются в
registry; `link:`/`portal:`/workspace-пакеты материализуются hard-link копией,
а не симлинком; `devDependencies` не устанавливаются; pnpm-менеджер upstream
(bundle-патчи, registry-планы, version-exemptions) остаётся не портированным
(это не резолвер пакетов; см. `PLUGINS`, сервис `pluginManager`).

### Актуализация t5: `configEditor` и config-движок (17.12.2026)

Трек t5 закрыл строку FP-4: `configEditor` больше не заглушка. В
`crates/cordis/src/bootstrap.mjs` реализован движок профиля: документ
`<home>/cordis/profile.json` (version 2, patch items `insert`/override) с
миграцией v1/`entries`/`rows`/item-list на старте; контракт `entries()`,
`configuration()`, `edit()`, `editRow()`, `insert()`, `remove()` плюс
`watch()`/`revision`; слои schema defaults → composition base → profile →
settings user (`settings.json`), слой `profile` виден в provenance settings;
полная schema-валидация до персиста (fail-closed), запрет правки, затенённой
более высоким user-слоем, межпроцессный lock `<profile>.lock` и атомарная
запись, revision-fence по снимку записи или `options.expectedRevision`;
`insert` только для модуля sidecar (строка чужого модуля не стартует),
`remove` только для строки из `insert`, `disabled`-строка хранит конфиг через
`editRow`. Sidecar получает `DSHR_CORDIS_ENTRY_ID` (`plugins.cordis[].name`).
Тесты: `config_editor_mutations_layers_and_revisions`,
`config_editor_rows_migration_and_switched_off_rows`,
`config_editor_invalid_schema_fails_closed`,
`config_editor_refuses_newer_profile_documents`,
`config_editor_concurrent_writers_preserve_both_rows`,
`settings_clone_preserves_live_config_references`, обновлённый
`host_services_probe_matches_reference_contracts`;
`cargo test -p dshr-cordis --test sidecar`.

Допустимые отличия (не блокируют FP-4): один модуль на sidecar (строки
принадлежат модулю sidecar), `profile.json` — JSON-эквивалент
`cordis.patch.yml` без JS-выражений, пользовательский settings-слой выше
profile-слоя; миграции — собственные версии документа (в reference API
миграций нет). Документы синхронизированы: `PLUGINS`, `TECH-DEBT`,
`LIMITATIONS`, `PARITY`, `COMPATIBILITY`, `README`.

| ID | Статус | Доказательство |
|---|---|---|
| FP-4 | закрыт | `crates/cordis/src/bootstrap.mjs` (profile-движок `configEditor`, вместо `supported: false`), `crates/cordis/src/lib.rs` (`DSHR_CORDIS_ENTRY_ID`), `crates/cordis/tests/sidecar.rs` (5 тестов `config_editor_*` + обновлённая probe); полный `cargo test -p dshr-cordis --test sidecar` зелёный; `rg "supported: false" crates/cordis/src/bootstrap.mjs docs/PLUGINS.md` пуст |
| HS-1 | закрыт (уточнение t5) | `configEditor` реализован как mutating-движок (см. выше); `sandboxPolicy`/`spillStore` и явный список client-only сервисов без изменений; матрица сервисов `docs/PLUGINS.md`/`.en.md` обновлена |
| CE-1 | закрыт (уточнение t5) | `settings` получил слой `profile` между base и user и валидирует запись с ним; DSH profile-patch rows и миграции реализованы `configEditor`; `settings.*`-тесты sidecar зелёные |

### Актуализация t6: projection units, event-log и thread RPC (17.12.2026)

Трек t6 закрыл строку FP-5. В `crates/cordis/src/bootstrap.mjs` реализован
reference-реестр `SessionProjectionRegistry`: `register(definition)` с
`key`/`stateSchema`/`stateVersion`/`init`/`apply`/`wire {viewSchema, view,
summary}`, handles `stateOf`/`readerFor`/`dispose`, общие регистрации по
ключу/версии и отклонение несовместимых версий/`summary`; встроенные units
`sessionStats`/`tokenUsage`/`turnOutline` зарегистрированы через тот же
контракт; чтение `snapshot`/`snapshotData`/`cachedSnapshot`/`summaryKeys`/
`checkpoint`/`restoreFloor`/`viewCheckpoint`/`restore`/`hydrate`.
`onChanged`/`onEventChanged` вызываются синхронно при обработке очередного
live-события (feed-кадр или обновление снимка): `apply` и `Object.is`-гейт
срабатывают до возврата обработчика. Persisted projection cache пишет
checkpoint-строки `(ver, seq, val)` атомарно в
`<home>/cordis/projection-cache.json` v1 с lifecycle
`createdAt`/`cwd`/`isSeeded`; холодное чтение стартует из валидной строки и
докладывает только суффикс событий; сервис `sessionProjectionCache` отдаёт
`cachedSnapshot(header, keys?)`/`invalidate(id)`.

Сервер отдаёт редактированный журнал событий (`events` в снимке и
`session.events` RPC: `seq`, DSH-подобный `type`, `at`, стабильный `turn_id`,
ordinal, ограниченные preview ≤50/120, метаданные tool/result без содержимого)
и полный thread RPC: `session.thread` (ancestors/children/lineage с событиями
каждой сессии), `session.fork {origin}` (`side`/`rewind`) и `session.rewind`
(дочерняя сессия с `origin: "rewind"`). Sidecar дополнительно отдаёт
`sessions.eventLog`/`events`/`readEvents`/`thread`, `session.readEvents`/
`eventAt`/`snapshotEvents`/`seq`/`lastSeq`/`inheritedEventCount`.

Тесты: sidecar `projection_registry_drives_units_and_persists_cache`,
`session_thread_and_event_log_surface`, обновлённые
`session_projections_expose_turn_outline_threads_and_change_feeds` и
`real_deepseek_balance_usage_route_reads_session_projections`; server
`session_rpc_exposes_redacted_event_log_thread_and_origins` и обновлённые
`internal_session_snapshot_*` (privacy: полные промпты/сообщения/tool-results
отсутствуют в снимке и RPC). Документы: `PLUGINS`, `API`, `LIMITATIONS`,
`PARITY`, `COMPATIBILITY`, `TECH-DEBT`, `FULL-PARITY-PLAN`.

| ID | Статус | Доказательство |
|---|---|---|
| FP-5 | закрыт | `crates/cordis/src/bootstrap.mjs` (реестр проекций, persisted cache, event-log/thread surface, синхронный `onChanged`), `crates/server/src/sessions_api.rs`/`turn_api.rs` (редактированный `events`, `session.events`/`thread`/`fork`/`rewind`), `crates/session-jsonl/src/lib.rs` (`fork_with_origin`); тесты sidecar/server зелёные; `cargo test -p dshr-cordis --test sidecar`; `cargo test -p dshr-server`; conformance n=11 |
| TM-1 | закрыт (уточнение t6) | Полный event-log/thread RPC (side/rewind origins, стабильные TurnId), произвольный реестр projection units, persisted projection cache и синхронный `onChanged` реализованы; privacy-границы сохранены (только bounded preview/метаданные) |

Допустимые отличия: sidecar получает события от сервера в редактированном виде
(полные сообщения физически отсутствуют в sidecar); встроенные `sessionStats`/
`tokenUsage` объявлены summary-ключами, `turnOutline` — нет; `session.rewind`
создаёт дочернюю сессию с `origin: "rewind"`, а CLI `sessions rewind`
по-прежнему обрезает журнал на месте.

### Актуализация t7: локализация серверных ошибок (17.12.2026)

Трек t7 закрыл строку FP-9. В `crates/server/src/errors.rs` добавлен
middleware локализации: язык запроса читается из живого `ui.language`
(тот же merged config, что у `/v1/config/ui`), запрос оборачивается
task-local языком; HTTP 4xx/5xx JSON сохраняет прежнее английское поле
`error` и получает стабильные `code`/`message_key` и локализованный
`message`; ответы только со статусом получают локализованное JSON-тело;
вложенные ошибки индексов market получают те же поля. SSE-ошибка хода
теперь несёт `{type:"error", code, message_key, message}` с локализованным
текстом, JSON-RPC сохраняет числовой код и получает локализованные
`error.message` и `error.data.message_key`/`fallback`. Каталог
`crates/i18n/src/server.rs` покрывает HTTP/API, plugin-установку, market,
настройки/модели и ошибки хода; известные сообщения переведены полностью,
неизвестные диагностические детали остаются fallback после локализованного
префикса статуса. `DshrError`/`ToolError` и `--json` не изменялись. Веб-хелперы
`get_json`/`post_json`/… показывают `message` с fallback на `error`; UI Market
показывает локализованное сообщение источника.

Тесты: `cargo test -p dshr-i18n` (каталог ru/en, стабильные коды,
английский fallback); `crates/server/tests/localization.rs` (HTTP/API,
plugin-установка, market, rate-limit, JSON-RPC, SSE-ошибка хода; ru/en,
стабильные `error`/коды, отсутствие утечки серверного токена); существующие
server/cli/web тесты зелёные. Документы: `API`, `COMPATIBILITY`, `PARITY`,
`TECH-DEBT`, `FULL-PARITY-PLAN`.

| ID | Статус | Доказательство |
|---|---|---|
| FP-9 | закрыт | `crates/server/src/errors.rs`, `crates/server/src/turn_api.rs`/`turn_runtime.rs` (SSE), `crates/i18n/src/server.rs`, `crates/web/src/ui/net.rs`; `cargo test -p dshr-server --test localization`; `cargo test -p dshr-i18n`; полный `cargo test -p dshr-server` |
| AB-12 | закрыт (уточнение t7) | Пользовательские ошибки сервера локализованы ru/en с fallback; `DshrError`/`ToolError` и `--json` остались стабильными английскими машинными форматами |
| UX-1 | закрыт (уточнение t7) | Серверные error-тела больше не остаются английской границей: `message` локализован, `message_key`/`code` стабильны |

### Актуализация t13: официальные bundles (18.12.2026)

Все 30 записей `@deepseek-ai/dsh-official-bundles` 0.3.0-rc.1 перепроверены
после t2/t4/t5/t6/t8/t9/t12/t16/t18. Клиентский UI больше не является
границей (официальный shell + plugin-кадры/слоты), поэтому причины
переписаны на фактический остаток: host-сервисы, запись сессий и
`connection`, bundle-patch, нативные/внешние runtime и desktop-only
frame-forwarding. Каталог получил `verified`, `verified_against`, `owner` и
`verified` у записи; `installable` теперь истинно только при непустой
install-цели; API и Web UI показывают `owner` и не показывают Install для
несовместимых. Единственная совместимая запись —
`@deepseek-ai/dsh-experimental-badge-skill-bundle` →
`@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`: реальная установка в чистый home,
`serve` с `running: true`, MCP-вызов `__dshr_skills` вернул `dsh-badge`.
Для остальных 29 записей проверены npm-метаданные и entry-код pinned-версии;
timeline реально установлен и с адаптерами хоста доходит до `apply`, но
останавливается на `tools.guard`, а затем требует записи plugin-record и
`connection` RPC. Адаптеры хоста: реальные `@deepseek-ai/dsh-*` пакеты
предпочитаются шимам, `dsh-brand.brandNumber`, `Service`-мост
`@deepseek-ai/cordis`, `loader.entries()`, `ctx.reflect.provide`; conformance
11/11, `dshr-cordis` 30.

Полная матрица с владельцами и `missing` — в
[reports/official-bundles-2026-12-18.md](reports/official-bundles-2026-12-18.md).
Тесты: инварианты всех 30 записей и отказа установки в
`crates/server/tests/official_bundles.rs`, unit-тесты каталога в
`plugin_control.rs`; UI-тексты ru/en (`official_owner`), `dshr-i18n`,
web-тесты.

### Треки команды compat-hardening (историческая нумерация)

| Трек | Владелец | Задача |
|---|---|---|
| t2 | plugin-engineer | Безопасная установка из plugin market (preview, подтверждение, http, lifecycle) |
| t3 | plugin-engineer | Полная совместимость индексов plugin market с DSH (git-индексы, валидатор, сортировки) |
| t4 | plugin-engineer | Официальные bundles/рекомендации DSH |
| t5 | plugin-engineer | Host-сервисы и config-движок DSH |
| t6 | plugin-engineer | Thread-модель и sessionProjections DSH |
| t7 | plugin-engineer | pnpm-совместимый резолвер, lifecycle-скрипты и native addons |
| t8 | client-engineer | Полный клиентский рантайм DSH (C-full) |
| t9 | harness-engineer | Платформы, песочница и подпись |
| t10 | harness-engineer | Единый merged-config для quality и ACP compaction |
| t11 | harness-engineer | Web/Desktop в clippy/fmt/CI-гейтах |
| t12 | ui-engineer | Market UI: подтверждение, фильтры, пагинация, версии |
| t13 | ui-engineer | Локализация ru/en и обновление скриншотов |
| t14 | architect | Актуализация документации и матрицы совместимости |
| t15 | qa-reviewer | Финальная верификация и интеграционная приёмка |

### Покрытие пунктов прошлого аудита капитана

| Пункт | Строки | Треки |
|---|---|---|
| C-full / design-system / React-контекст | CF-1…CF-6 | t8 |
| Host-сервисы / config-движок / thread-модель | HS-1…HS-4, CE-1…CE-2, TM-1 | t5, t6 |
| pnpm-резолвер и lifecycle-скрипты | PK-1…PK-3 | t7 (подтверждение в UI — t2, t12) |
| Native addons | PK-4 | t7 |
| Market: git-индексы | MK-1, MK-2 | t3 |
| Market: official bundles | MK-3 | t4 |
| Market: safety | MK-4, MK-5, PK-2 | t2, t12, t7 |
| Платформы / песочница / подпись | PL-1…PL-8; AB-4…AB-8 | t9 |
| Quality-настройки | QS-1…QS-3 | t10 |
| i18n / скриншоты | UX-1…UX-3 | t13 |
| Web/Desktop гейты | GT-1, GT-2 | t11 |
| Документация | DOC-1…DOC-5 | t14 |
| Финальная верификация | VF-1, PR-1 | t15 |

## Реестр разрывов: постановка и критерии

Актуализация t15 (16.12.2026): все строки CF-1…DOC-5 закрыты треками t2–t14, PR-1
и VF-1 закрыты t15 — доказательства в разделах «Статус закрытия…» ниже; открытых
строк реестра нет. Внешних блокеров не остаётся: B1/B2 сняты решениями владельца, B3/B4/B7 закрыты (таблица «Внешние
блокеры»). Таблицы ниже сохраняют исходную постановку аудита 16.12.2026
(«поведение dshr» на момент аудита); текущее поведение и доказательства — в
статус-разделах и профильных документах
(LIMITATIONS/PLUGINS/COMPATIBILITY/TECH-DEBT/PARITY).

Актуализация t1 (17.12.2026): аудит раздела «Где „полноценно“ заканчивается»
открыл строки FP-1…FP-21 (раздел «Актуализация t1» выше и
[FULL-PARITY-PLAN.md](history/FULL-PARITY-PLAN.md)). Пересекающиеся строки CF-1, CF-2,
CF-3, CF-5, HS-1, TM-1, PK-1…PK-4, MK-3, PL-4, AB-6, AB-12 и UX-2 считаются
переоткрытыми до закрытия треками t2–t13; статус-разделы ниже сохраняют силу
как история compat-hardening.

### C-full, design-system и React-контекст

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| CF-1 | Неполный официальный design-system `@deepseek-ai/dsh-client-ui-*` | Все экраны штатного UI строятся на официальных ui-пакетах: примитивы, тема и feature-пакеты — единый слой | Вендорены 14 ui-пакетов (`ui-chat`, `ui-context-menu`, `ui-conversation`, `ui-layout`, `ui-primitives`, `ui-react`, `ui-renderer`, `ui-responsive`, `ui-session`, `ui-shortcuts`, `ui-sidebar`, `ui-slots`, `ui-theme`, `ui-workspace`) плюс `cordis`/`zod`; feature-пакеты (`ui-settings`, `ui-plugin-manager`, `ui-models`, `ui-approval`, `ui-user-questions`, `ui-tool`, …) отсутствуют; основной `/` — Leptos-шелл, официальный стек — только на `/next` и `/conversation-probe?demo=shell` | compat/UX | `crates/server/assets/vendor/`, `crates/server/src/plugin_web.rs`, `crates/server/src/next_shell.rs`, `crates/web/src/main.rs`, `crates/cordis/src/client/bridge.js`, `docs/C-FULL-ACCEPTANCE.md`, `docs/PLUGINS.md` | Скрипт/тест сверяет список reference `packages/client/ui-*` с `crates/server/assets/vendor/`: разница либо пуста, либо каждая отсутствующая запись имеет записанное решение владельца; у каждого вендоренного пакета есть LICENSE, checksum и запись в `THIRD_PARTY_NOTICES.md`; `plugin-smoke` рендерит представительный экран каждого вендоренного feature-пакета | — | t8 |
| CF-2 | Нет общего React-контекста и состояния шелла; композиция плагинов ограничена | React-шелл DSH держит общий контекст (тема, сессия, слоты, сервисы); плагины компонуются в одном React-дереве и видят изменения друг друга | Основной шелл — Leptos; каждый plugin iframe исполняет рантайм в своём JS-реалме; наружу передаются только host-state (`theme`, `wide`, `session`, `sessions`), ownerProps и store-seats; React Context между кадрами и плагинами не разделяется | compat | `crates/web/src/ui/slots.rs`, `crates/cordis/src/client/bridge.js`, `crates/server/src/next_shell.rs`, `crates/web/src/main.rs`, `docs/adr/040-react-client-half.md`, `docs/adr/042-c-full-phase.md` | Официальный React-шелл — штатный; `plugin-smoke`: два плагина и официальный слот наблюдают одно обновление shell-контекста из единого источника (без локальной копии состояния в кадре); conformance n=11 без регрессий; ADR-040/042 обновлены | — | t8 |
| CF-3 | Остаток SlotMap / owner-renderer / mounted-model | Встроенный рендер — запись SlotMap; плагин может затенять и захватывать builtin; mounted-model сессий строится из событий | Реализованы каталог 122 слотов, правила `SlotCore`, shadowing-winners, `children`/deferred `inject`, chain owner-renderer, callback-мост ownerProps, store-seats, `hoc`-якоря; builtin-capture реализован t3 (17.12.2026): built-in записи SlotMap кадра (`conversation.chat.node` — 16 видов на priority 0, `conversation.chat.reasoning.body` — priority 100) и захват через `slots.entries()`; шелл рендерит два core-узла чата как builtin, пока ячейка не затенена; mounted-model — DSH-shaped адаптер над `/v1/sessions` + SSE, а не полный SlotMap DSH | compat | `crates/cordis/src/client/bridge.js`, `crates/cordis/src/client/slot-catalog.json`, `crates/web/src/ui/slots.rs`, `crates/server/src/sessions_api.rs`, `docs/PLUGINS.md`, `docs/adr/042-c-full-phase.md` | Probe-тесты на каждый остаточный пункт: shadowing core-узла, builtin-capture (реализован или явно принят владельцем), обновление mounted-model по событиям; список остатков в ADR-042 пуст или каждая строка имеет принятое решение; `plugin-smoke` и `bridge` harness зелёные | — | t8 |
| CF-4 | Контракты `dsh.client.runtime` и `dsh.client.host_modules` экспериментальны | Контракт модулей клиентской половины версионирован и стабилен | Classic script (не ESM), рантайм исполняется в каждом кадре, лимит 8 МиБ, отдельной подписи нет; две ветки (свой runtime или общий host-рантайм), версия React закреплена за сервером (19.3.1) | compat/security | `crates/cordis/src/client/bridge.js`, `crates/server/src/plugin_web.rs`, `docs/PLUGINS.md`, `docs/adr/040-react-client-half.md` | Контракт версионирован и описан; тесты совместимости обеих веток; проверка размера, checksum и (при наличии) подписи runtime-артефакта; план устаревания веток зафиксирован; `plugin-smoke` покрывает обе ветки | — | t8 |
| CF-5 | Официальный shell не является штатным | Штатный `apps/web`/desktop DSH — официальный React-shell | Закрыто t4 (17.12.2026): `/` и desktop отдают официальный React-shell (layout/sidebar/workspace/conversation/chat + панели dshr Settings/Plugins/Market); Leptos — fallback на `/legacy`; `/next` — alias/probe; plugin-кадры/слоты в официальном shell — t16 (17.12.2026) | compat/UX | `crates/server/src/next_shell.rs`, `crates/web/src/main.rs`, `crates/server/src/lib.rs`, `crates/desktop/src/`, `docs/C-FULL-ACCEPTANCE.md` | `/` и штатные маршруты desktop отдают официальный стек; e2e на `/` (не на probe-маршруте) проверяет официальные слоты, chat view, composer, approval; либо решение владельца с картой маршрутов и дедлайном | — | t8 |
| CF-6 | Нет автоматического гейта визуального паритета | Визуальный эталон DSH; UI-регрессии ловятся сравнением с эталоном | В `plugin-smoke` только non-blank 1280/mobile gate; эталонное сравнение — ручное ревью; скриншотного regression-gate нет | UX/process | `scripts/plugin-smoke.py`, `scripts/web-e2e.py`, `docs/screenshots/ui/`, `docs/UI-PARITY-MATRIX.md`, `docs/C-FULL-ACCEPTANCE.md` | Golden screenshots согласованных экранов в `docs/screenshots/ui/` и автоматическое сравнение с порогом (или отчёт diff) в `plugin-smoke`/`web-e2e`; либо зафиксированное владельцем решение с ручным чек-листом | — | t8 (baseline — t13) |

### Host-сервисы, config-движок и thread-модель

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| HS-1 | Отсутствуют host-сервисы `sandboxPolicy`, `spillStore`, `configEditor`; `attachments`, `inputTriggers`, `directoryPicker`, `connection` не предоставляются sidecar-ом | Плагины резолвят эти сервисы через `ctx.get` и ожидают референсный контракт | В `crates/cordis/src/bootstrap.mjs` сервисов `sandboxPolicy`, `spillStore`, `configEditor` нет (нет текущего контракта); `attachments`/`inputTriggers`/`directoryPicker`/`connection` — клиентские/шелловые, sidecar их не отдаёт | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/lib.rs`, `crates/server/src/plugin_control.rs`, `crates/server/src/sessions_api.rs`, `docs/PLUGINS.md` | Для каждого сервиса: реализован референсный контракт с тестом на реальном/пробном плагине либо явно объявлен unsupported с причиной и без TypeError; матрица сервисов в `docs/PLUGINS.md` обновлена; conformance n=11 без регрессий | — | t5 |
| HS-2 | Мостовые сервисы — подмножество референсных | Полный набор host-сервисов DSH; плагины рассчитывают на их методы и события | `loader`/`profileContext` — честные заглушки; `credentials`/`approval` — fail-closed; `subagents` — только реестр (нет `start`/`startActivation`); `conversation` — read-only синтетический лог; `sessionPersistence`/`sessionQuery` — read-only; `skills` — `control.signal` не передаётся, `invalidate()` no-op, per-agent провайдеры не мостятся | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/skills_bridge.rs`, `crates/server/src/sessions_api.rs`, `docs/PLUGINS.md` | По каждому пункту — контрактный тест с референсной формой вызова; там, где семантика DSH неприменима (секреты/approval), — записанная политика и fail-closed тест; ни один вызов из conformance-плагинов не даёт `TypeError`/missing method | — | t5 |
| HS-3 | Неизвестные host-пакеты `@deepseek-ai/dsh-*` не шимятся | Пакеты хоста доступны плагинам как единый контракт | Шимятся только `dsh-tools`, `dsh-llm`, `dsh-error`, `dsh-brand`; остальные дают явную ошибку резолва | compat | `crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/runtime/`, `crates/cordis/src/lib.rs`, `docs/PLUGINS.md` | Инвентаризация host-пакетов по reference и conformance-плагинам; каждый пакет либо шимится с тестом, либо внесён в таблицу «не поддержан» с причиной; установка плагина с неподдержанным пакетом даёт понятную ошибку до запуска | — | t5 |
| HS-4 | `pluginManager` — фасад над CLI, а не порт pnpm-менеджера | Upstream `PluginManager` — pnpm-движок: bundle-патчи, registry-планы, `allowBuilds`, version-exemptions | Фасад `list`/`listBundles`/`status`/`setPluginEnabled`/`installBundle`/`removeBundle` поверх CLI-операций; bundle-патчи, registry-планы, `allowBuilds` и version-exemptions не воспроизведены | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/plugin_control.rs`, `crates/server/src/plugin_index.rs`, `crates/server/src/plugin_registry.rs`, `docs/PLUGINS.md` | Контракт `pluginManager` покрыт тестами: list/status/install/remove/toggle; `allowBuilds`/`pendingBuilds` проходит через политику (см. PK-2); bundle-патчи и registry-планы либо реализованы, либо явно объявлены эквивалентом с тестом; conformance `plugin-manager-probe` зелёный | — | t5 (политика сборок — t7) |
| CE-1 | Семантика config-движка DSH не воспроизведена | Settings-движок DSH: схемы, слои, ревизии, миграции; `Config` плагина — namespace | `Config` регистрируется как settings-namespace; слои defaults → base → user; числовая ревизия; импорт legacy `settings.yaml`; нет полной семантики схем/слоёв/миграций и provenance | compat | `crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/manager/settings.rs`, `crates/cordis/src/settings_import.rs`, `crates/server/src/settings_api.rs`, `docs/PLUGINS.md`, `docs/CONFIG.md` | Контрактные тесты `register`/`describe`/`get`/`update`/`replace`/`mutate`/`watch`, именованного `Config` и миграций (или документированного эквивалента с тестом); слои и ревизия совместимы с reference; UI `dsh-plugin-studio`/`dsh-plugin-debugging` работает | — | t5 |
| CE-2 | Browser-`configForms` — in-memory; host-формы — файловые; живого зеркала настроек нет | Формы настроек и настройки читают/пишут один store с ревизией | В кадре форма in-memory (правки не переживают reload); у host-половин — файл `<home>/cordis/config-forms/<entry>.json`; отдельного live RPC-зеркала настроек нет | compat | `crates/cordis/src/bootstrap.mjs`, `crates/server/src/config_forms.rs`, `crates/server/src/settings_api.rs`, `docs/PLUGINS.md` | Browser-формы сохраняются и переживают reload либо имеют live-зеркало серверного store; тесты двух писателей, блокировки и revision-fence (409 на устаревшую ревизию) зелёные; conformance settings-плагинов без регрессий | — | t5 |
| TM-1 | Нет полной thread-модели DSH и полного `sessionProjections` | DSH хранит thread/turn-модель: `turnOutline`, история тредов, проекции для родительских и дочерних сессий, live-обновления | `sessions`/`sessionProjections` строятся из снимка сервера (≤ 5 с) и live-фида `session-events`; отдаются только `sessionStats`/`tokenUsage`; истории тредов и `turnOutline` нет; содержимое сообщений и промпты не покидают сервер; субагентские сессии самостоятельны | compat | `crates/server/src/sessions_api.rs`, `crates/cordis/src/bootstrap.mjs`, `crates/web/src/ui/sessions_sync.rs`, `docs/PLUGINS.md`, `docs/API.md` | Референсные projection-формы (`turnOutline`, thread history) реализованы/портированы и проходят conformance с реальным плагином; история родитель/потомок доступна; live-обновления идут событиями; тест приватности подтверждает, что промпты/содержимое не уходят сверх разрешённого; `docs/API.md` и `docs/PLUGINS.md` обновлены | — | t6 |

### Статус t7: pnpm-совместимый резолвер, lifecycle и native addons (16.12.2026)

| ID | Статус | Доказательство |
|---|---|---|
| PK-1 | закрыт эквивалентом | Собственный резолвер понимает npm-алиасы (`alias@npm:target@range`, зависимости `"alias": "npm:target@range"`; каталог alias, packument/tarball target), `workspace:*`/`workspace:range` и `link:`/`file:`/`portal:` в транзитивных зависимостях переписывает в registry; `PackageSpec::parse`/`manifest_spec`/display сохраняют алиас в lock/wrapper. Top-level `file:`/`link:`/`git+` уходят в legacy npm fallback (контракт зафиксирован). Тесты: `installs_npm_aliases_under_their_dependency_name`, `installs_workspace_ranges_from_the_registry`, unit `npm_aliases_split_install_name_from_registry_target`, `workspace_specs_are_downgraded...`, `local_path_dependencies_fall_back...`; существующие CAS/integrity/lock/offline тесты зелёные. Транзитивная git-зависимость registry-пакета даёт явную ошибку. |
| PK-2 | закрыт | Все пути по умолчанию `npm_config_ignore_scripts=1`; собственный резолвер скрипты не запускает. `dshr-npm::build_policy` ведёт `<home>/cordis/build-policy.json` (`allowBuilds`: true/false/undecided), сканирует `preinstall`/`install`/`postinstall`, CLI `pending-builds`/`approve-builds`/`--approved-build`/`--allow-lifecycle-scripts`; одобренные скрипты выполняются напрямую с npm-подобным env и `node_modules/.bin`, denied — никогда. `POST /v1/plugins/install` и market-install возвращают `pendingBuilds`/`approvedBuilds`, `pluginManager.installBundle` пробрасывает `approvedBuilds` (старый `allowBuilds` — алиас). Тесты: `build_policy_records_pending_then_runs_only_approved_postinstall`, `legacy_file_fallback_is_safe_and_runs_only_approved_builds`, build_policy unit, server market command tests; UI-предупреждение из t2/t12 сохранено. |
| PK-3 | закрыт эквивалентом | Legacy fallback проверяет `npm`/`git` (`ensure_tool`, понятная ошибка отсутствия), сохраняет `npm_config_ignore_scripts=1` и `npm_config_offline=true` при `--offline`, имя установленного пакета берёт из фактического `package.json` (`installed_package_name`), `--name` нужен только при невыводимом имени. Тесты: `legacy_file_fallback_is_safe_and_runs_only_approved_builds`, `missing_fallback_tool_has_a_clear_error`, `git_specs_keep_the_legacy_delegation_contract`; офлайн собственного резолвера закреплён существующим `offline_install_reuses_cached_metadata_and_store`. Офлайн-контракт: root git/file/link требуют npm/git и работают без сети только с прогретым npm-кэшем; own resolver — cached metadata/store. |
| PK-4 | закрыт | Sidecar по умолчанию запускает Node с `--no-addons`; opt-in — `plugins.cordis[].allow_native_addons: true`, `--allow-native-addons` при `npm add` (пишет поле) или `DSHR_ALLOW_NATIVE_ADDONS=1`. При установке `.node`-файлы обнаруживаются с предупреждением о риске, включённый opt-in логируется. Тесты: `native_addons_are_blocked_by_default_and_require_opt_in` (реальные Node-коды `ERR_DLOPEN_DISABLED` vs попытка загрузки), `native_addon_scan_detects_node_binaries`; `docs/LIMITATIONS`/`docs/PLUGINS` исправлены. |

### Статус t6: thread-модель и sessionProjections (16.12.2026)

| ID | Статус | Доказательство |
|---|---|---|
| TM-1 | закрыт эквивалентом с записанными границами (уточнение t6: границы сняты, см. «Актуализация t6») | `SessionHeader` получил optional `parent_session`/`origin`/`delegation_depth` (обратимо совместимо, serde default); `SessionStore::create_child` связывает subagent-сессии server/CLI (`origin: "subagent"`, depth = parent+1), fork ссылается на источник. Внутренний снимок отдаёт `cwd`, `turn_outline` (reference-форма `{turn, seq, prompt, response}`, preview ≤50/120, response фиксируется на `turn/end`), `last_seq`, `parent_session`, `origin`, `delegation_depth`, `root_session`; полные промпты/сообщения/tool-results не покидают сервер. Sidecar: `sessions.list/get` несут `header.parentSession/origin/delegationDepth` и `thread {parentSession, rootSession, origin, delegationDepth, children}`; `sessionProjections` реализует `getProjections`/`snapshot`/`snapshotData`/`getProjectionsFromCache` → `{asOfSeq, values, meta}`, `summaryKeys()` (без `turnOutline`), `onChanged((session,key,value,seq))`, `onEventChanged((session,changes,seq))`; live-обновления `session-events` обновляют проекции и уведомляют подписчиков. Тесты: `internal_session_snapshot_exposes_turn_outline_and_thread_lineage` (включая приватность), `session_projections_expose_turn_outline_threads_and_change_feeds`; `docs/API.md`/`.en.md` и `docs/PLUGINS.md`/`.en.md` обновлены. На момент compat-hardening границы: произвольный реестр projection units/persisted projection cache, полный event-log/thread RPC и синхронный `onChanged` в момент события не портированы; live-обновления приходят на ближайшем feed-событии (≤ интервала фида). С t6 эти границы сняты. |

### Статус t5: host-сервисы и config-движок (16.12.2026)

| ID | Статус | Доказательство |
|---|---|---|
| HS-1 | закрыт (уточнение t5: `configEditor` теперь мутирующий движок, см. «Актуализация t5») | В `bootstrap.mjs` добавлены `sandboxPolicy` (`defaultMode`/`workspaceRoot`/`additionalWritableRoots`, `resolve`, `registerWritableRoot`, `overrideOf`; принуждение остаётся в Rust-хосте), `spillStore` (`saveText` → приватный файл, `locator`/`bytes`/`retrievalHint`), `configEditor` (на момент compat-hardening — контрактные методы и reject с причиной вместо TypeError; с t5 — полный движок профиля). Client-only `attachments`/`inputTriggers`/`directoryPicker`/`connection` явно перечислены в `ctx.dshr.unsupportedServices`/`ctx.unsupportedServices`; `ctx.get`→undefined, `ctx.inject` пропускает. Матрица сервисов обновлена в `docs/PLUGINS.md`/`.en.md`; тест `host_services_probe_matches_reference_contracts`. |
| HS-2 | закрыт в объёме t5 с записанными границами | `skills` control получил `signal` и рабочий `invalidate()` (сброс кэшированного провайдера; `skills_control_passes_signal_and_invalidate_rebuilds_provider`); `loader`/`profileContext` — заглушки, `credentials`/`approval` — fail-closed, `subagents` — реестр без `start` (по построению), read-only `conversation`/`sessionPersistence`/`sessionQuery` и per-agent skill-провайдеры задокументированы в матрице; существующие conformance-тесты sidecar/manager зелёные. |
| HS-3 | закрыт | Шимы: `dsh-tools`, `dsh-llm`, `dsh-error`, `dsh-brand`, `dsh-skill` (последний проверен импортом в `host_services_probe...`); инвентаризация reference 0.3.0-rc.1 и причины для нешимованных семейств (`client*`, `mcp*`, `host*`, `api*`, `typert*`, management-пакеты) внесены в `docs/PLUGINS.md`; неизвестный пакет даёт явную ошибку резолва, официальные несовместимые записи блокируются каталогом. |
| HS-4 | закрыт эквивалентом (политика сборок — t7) | `pluginManager.list`/`listBundles({names})` возвращают BundleInfo-совместимый массив с фильтром и полями `name/package/official/availability/version/enabled/installed/optional/removable/rows`; ошибки HTTP сохраняют `error`/`body`; `plugin-manager-probe` проверяет list/toggle/listBundles. DSH pnpm-менеджер (bundle-патчи, registry-планы, version-exemptions) заменён CLI-путём `dshr plugin npm add` — эквивалент задокументирован; `allowBuilds` только пробрасывается, `pendingBuilds`/политика скриптов — t7 (PK-2). |
| CE-1 | закрыт эквивалентом (уточнение t5: добавлен слой `profile` и реализованный `configEditor`) | `settings`: `register/describe/get/update/replace/mutate/watch`, слои schema defaults → base → profile → user, числовая revision, provenance (`value/base/profile/user/revision/applies`), валидация записи полной schema до персиста, legacy `settings.yaml`; тесты `settings_service_resolves_and_persists`, `settings_control_tool_lists_and_updates`, `settings_reject_invalid_schema_writes_and_support_replace_mutate`, `plugin_config_is_a_settings_namespace`. DSH profile-patch rows и миграции — эквивалент `configEditor` (TECH-DEBT); API миграций в reference отсутствует. |
| CE-2 | закрыт (подтверждено тестами) | Browser-`configForms` — view серверного store с relay через shell (`config-form-read/mutate`), файлы `<home>/cordis/config-forms/<entry>.json`, общий lock и revision-fence; тесты `config_forms_persist_with_a_revision_fence`, `config_forms_wait_for_the_writer_lock`, `config_forms_address_scoped_entries`, sidecar `config_forms_adopt_external_writes_and_share_the_lock`, bridge harness configForms. |
| TM-1 | вне t5 — t6 | Thread-модель и полные `sessionProjections` остаются задачей t6. |

### pnpm-резолвер, lifecycle-скрипты и native addons

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| PK-1 | Резолвер поддерживает не все npm/pnpm-спеки | pnpm/DSH разрешают `npm:`-алиасы, git-спеки, `workspace:`, `file:`/`link:` и диапазоны в транзитивных зависимостях | Собственный резолвер понимает registry-имена, диапазоны, dist-теги; `workspace:*`/`^`/`~` и `link:`/`file:`/`portal:` переписывает в registry-latest с WARN; `npm:`-алиасы и git-спеки в зависимостях отклоняются | compat | `crates/npm/src/lib.rs`, `crates/npm/src/install.rs`, `crates/npm/src/registry.rs`, `crates/cli/src/plugin_cmd.rs`, `docs/PLUGINS.md` | Тесты установки фикстур с `npm:`-алиасом, git-зависимостью, `workspace:<range>`, `file:`/`link:`; резолвер разрешает их (или явно делегирует с записанным контрактом); CAS/integrity/lock не регрессировали; `dshr plugin npm add` на этих спеках зелёный без ручных правок | — | t7 |
| PK-2 | Lifecycle-скрипты не глушатся на всех путях установки; нет `pendingBuilds`/`approvedBuilds` | pnpm/DSH не запускает build-скрипты без явного одобрения (`allowBuilds`/`pendingBuilds`) | Собственный резолвер скрипты не запускает; legacy-путь `npm install` (`file:`/git+/npm-string) запускает их по умолчанию; политики подтверждения build-скриптов нет | security | `crates/cli/src/plugin_cmd.rs`, `crates/npm/src/install.rs`, `crates/server/src/plugin_index.rs`, `crates/web/src/plugin_market_index.rs`, `docs/PLUGINS.md` | Для всех путей установки (собственный резолвер, legacy npm, market) по умолчанию `npm_config_ignore_scripts=1`; запуск скриптов — только явным opt-in с предупреждением; тест: пакет с `postinstall`-маркером не создаёт файл без подтверждения и создаёт с подтверждением; UI market показывает предупреждение | — | t7 (UI/подтверждение — t2, t12) |
| PK-3 | `file:`/`git+` и npm-string зависят от системного `npm`/`git` | pnpm/DSH устанавливает git/file-спеки собственным движком без системного npm | `PackageSpec::parse` отдаёт такие спеки в `npm_add_legacy`, который вызывает системный `npm` (`DSHR_NPM`) в `install_dir` | compat | `crates/cli/src/plugin_cmd.rs`, `crates/npm/src/install.rs`, `docs/PLUGINS.md` | Резолвер поддерживает git/file-спеки сам либо fallback остаётся с записанным контрактом: проверка наличия `npm`/`git`, понятная ошибка, безопасное окружение (см. PK-2), тест отсутствия `npm` и тест успешной установки; офлайн-поведение задокументировано | — | t7 |
| PK-4 | Native addons: нет политики загрузки `.node`/N-API | pnpm/DSH допускает нативные аддоны через одобренные сборки; неподтверждённые не запускаются | Sidecar запускает Node без ограничений: `.node`/N-API загружается по умолчанию; в документации всё ещё записано «dlopen закрыт» | security | `crates/cordis/src/lib.rs`, `crates/cordis/src/manager/mod.rs`, `crates/cordis/src/runtime/`, `crates/cli/src/plugin_cmd.rs`, `docs/LIMITATIONS.md`, `docs/PLUGINS.md` | Явная политика: по умолчанию native addons запрещены или требуют opt-in с проверкой риска; тест `.node`-фикстуры (заблокирована без opt-in, загружается с ним); conformance n=11 без регрессий; документация исправлена | — | t7 |

### Plugin market: индексы, официальные bundles, безопасность и UI

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| MK-1 | Индексы market не поддерживают git-источники | DSH format-1 источники допускают `git+https`/`git+ssh` (получение JSON из репозитория с ref/path, таймауты, кэш) | `normalize_index_url` принимает только `http://`/`https://`; git+https/git+ssh адреса индексов отклоняются | compat | `crates/server/src/plugin_index.rs`, `crates/server/tests/plugin_index.rs`, `crates/server/src/lib.rs`, `docs/PLUGINS.md`, `docs/API.md` | Тесты: локальный HTTP-индекс, локальный git-индекс (ref + path), реальный публичный format-1 индекс, негативные кейсы; получение git-индекса с таймаутом и кэшем, без утечки credentials; API/UI позволяют добавить git-источник | B5 (нет официального индекса; для живого теста нужен публичный/локальный стенд) | t3 |
| MK-2 | Валидатор/формат и сортировки не доведены до всех правил reference | Формат 1: localized-поля, metadata (`categories`/`labels`/`sortKeys`), sources, engines, `publishTimestamp`, иконки, лимиты; сортировки по `sortKeys`, фильтры, установка любой версии | Валидатор покрывает format/title/plugins/versions/source/engines/publishTimestamp/иконки/metadata; `engines.dsh` проверяется только как непустая строка; `sortKeys` валидируются, но не используются для сортировки; фильтры category/label есть в API, но не в UI; живого публичного индекса и полного набора негативных кейсов нет | compat | `crates/server/src/plugin_index.rs`, `crates/server/tests/plugin_index.rs`, `crates/web/src/plugin_market_index.rs`, `docs/PLUGINS.md`, `docs/API.md`, `crates/server/ui/openapi.json` | Сортировки по объявленным `sortKeys`, фильтры и постраничность в API/UI; проверка `engines.dsh` как advisory по DSH API-профилю (не блокирует установку; capability-блок — внятный отказ `400` без `force`); тесты на реальном публичном format-1 индексе и негативном наборе (пути ошибок указаны); `docs/PLUGINS.md`/`API.md`/OpenAPI обновлены | B5 | t3 |
| MK-3 | Нет совместимости с официальными bundles и рекомендациями DSH | DSH поставляет официальные optional/on-demand bundles и `plugin-recommendations`; установка проверяет совместимость | В dshr списка официальных бандлов/рекомендаций нет; API/UI их не показывают и не устанавливают | compat | `crates/server/src/plugin_index.rs`, `crates/server/src/plugin_control.rs`, `crates/web/src/plugins_dialog.rs`, `crates/web/src/plugin_market_index.rs`, `docs/PLUGINS.md`, `docs/API.md` | API/UI получают список официальных optional/on-demand записей, показывают совместимость, устанавливают совместимые npm-пакеты; несовместимые C-full бандлы явно помечены с причиной; тесты списка/установки/маркировки; заведомо несовместимые пакеты не устанавливаются | — | t4 |
| MK-4 | Установка из market без preview/подтверждения; http-индексы допускаются без opt-in | DSH показывает выбранный пакет/версию/источник и предупреждает о lifecycle-скриптах; установка требует подтверждения; http-источники — только осознанный выбор | `POST /v1/plugins/market/install` сразу запускает установку (вызывает `dshr plugin npm add`); `preview`/обязательного флага подтверждения нет; http-индексы принимаются наравне с https; UI ставит версию по умолчанию без диалога | security/UX | `crates/server/src/plugin_index.rs`, `crates/server/tests/plugin_index.rs`, `crates/web/src/plugin_market_index.rs`, `crates/cli/src/plugin_cmd.rs`, `docs/PLUGINS.md`, `docs/API.md` | Новый preview-endpoint с `name`/`version`/`source`/`spec`/`registry`/`commit` и предупреждением о lifecycle; install отклоняется без явного флага подтверждения (тест); http-индексы запрещены по умолчанию с явным `plugins.allow_insecure_market_indexes` и предупреждением; UI показывает диалог подтверждения | — | t2 |
| MK-5 | UI Market не соответствует сценарию DSH | DSH UI: фильтры category/label, пагинация, выбор версии, состояния загрузки/ошибки | UI показывает только поиск и кнопку Install для `defaultVersion`; фильтров, пагинации, выбора версии, подтверждения и состояний ошибки нет | UX | `crates/web/src/plugin_market_index.rs`, `crates/web/src/plugins_dialog.rs`, `scripts/web-e2e.py`, `docs/screenshots/ui/`, `docs/PLUGINS.md` | Фильтры category/label и пагинация работают; выбор версии из списка; диалог подтверждения с источником/версией/риском скриптов; предупреждение/блокировка http; `web-e2e`: клик Install → подтверждение → установка/ошибка; сборка web зелёная | — | t12 |

### Платформы, песочница и подпись

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| PL-1 | Windows: `--network allow` отклоняется fail-closed | Политика песочницы поддерживает явное разрешение сети | `WindowsBackend::confine` и `__sandbox-exec` отвечают `network access is not supported …` (exit 125) до построения AppContainer | compat/security | `crates/cli/src/sandbox_exec/windows.rs`, `crates/sandbox/src/lib.rs`, `crates/cli/src/sandbox_cmd.rs`, `docs/LIMITATIONS.md`, `docs/WINDOWS.md` | Либо `--network allow` реализован на Windows (AppContainer capability) и проверен на Windows-хосте, либо зафиксировано решение владельца с явным тестом отказа и отражением в `doctor`; `LIMITATIONS`/`WINDOWS` синхронизированы | B7 (нужен Windows-хост для проверки сети; локальная VM есть) | t9 |
| PL-2 | Windows AppContainer: стоимость установки ACL растёт с деревом | Песочница запускает команды в рабочем дереве без dedicated-копии | Прямой запуск на репозитории с `target/` — ~1,2–1,7 мс/файл на каждый вызов; рекомендуется `dshr sandbox create` (клон/копия без тяжёлых каталогов); persistent helper не сделан | compat | `crates/cli/src/sandbox_exec/windows.rs`, `crates/cli/src/sandbox_cmd.rs`, `docs/LIMITATIONS.md`, `docs/WINDOWS.md` | Либо persistent helper/иной механизм удерживает setup в бюджете (например, < 1 с на 2000 файлах) и это проверено тестом/бенчмарком, либо граница явно принята с воспроизводимым замером и инструкцией `sandbox create` | B7 | t9 |
| PL-3 | Linux: требуется Landlock ABI v3; `ioctl` не покрыт | Песочница DSH использует доступные права Landlock/seccomp | На ядрах 5.13–6.1 помощник возвращает ошибку fail-closed; ABI v3+ (REFER/TRUNCATE) обязателен; `ioctl` (ABI v5, 6.10+) вне покрытия; `network: deny` дополнительно запрещает io_uring | compat/security | `crates/cli/src/sandbox_exec/linux.rs`, `crates/sandbox/src/lib.rs`, `docs/LIMITATIONS.md`, `docs/TECH-DEBT.md` | Тесты ABI v3+ на Ubuntu-хосте (truncate/symlink escape, DENIED внутри), тест fail-closed на старом ABI; покрытие `ioctl` реализовано или документировано как граница; `LIMITATIONS` обновлён | B7 (для `ioctl` нужен хост с ABI v5) | t9 |
| PL-4 | Read-scope секретов (закрыт t10) | DSH ограничивает чтение политикой песочницы | **Закрыт t10 (17.12.2026):** `sandbox.read_scope: protected` по умолчанию; Seatbelt — `(allow file-read*)` + явные `deny` для путей и regex имён; Landlock — allow-list систем/caches/workspace с разбиением каталогов; AppContainer — allow-list + deny-ACL в выданных корнях; `unrestricted` — явный opt-out. Секреты (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, …) закрыты, кэши/инструменты/workspace читаются. Остаточные границы — LIMITATIONS §2.3; отчёт [reports/read-scope-2026-12-17.md](reports/read-scope-2026-12-17.md) | security | `crates/sandbox/src/lib.rs`, `crates/config/src/lib.rs`, `crates/cli/src/sandbox_exec/{linux,windows}.rs`, `docs/LIMITATIONS.md`, `docs/SECURITY.md` | Политика чтения защищает секреты при сохранении кэшей/инструментов; macOS/Linux/Windows; fail-closed/opt-out; тесты escape/легитимных путей; docs обновлены | — | t10 |
| PL-5 | Windows Authenticode-подпись не выполняется | Официальные сборки DSH подписаны | Пайплайн подписывает exe и NSIS при `WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD`; без секретов артефакты не подписаны, SmartScreen предупреждает. SignPath Foundation отклонил заявку 16.12.2026 (недостаточно публичной узнаваемости); платная подписка/сертификат не планируются (личное использование) | process/security | `.github/workflows/release.yml`, `scripts/sign-windows.ps1`, `scripts/package-windows.ps1`, `packaging/windows/dshr.nsi`, `docs/SIGNING.md`, `docs/WINDOWS.md`, `docs/RELEASE.md` | Решение владельца 17.12.2026: Windows-подпись не планируется; пайплайн остаётся опциональным; целостность — `SHA256SUMS`, provenance, сборка из исходников | — (B1 снят) | t9 |
| PL-6 | macOS: ad-hoc подпись без notarization | Официальные сборки DSH подписаны Developer ID и нотаризованы | `.app` подписывается ad-hoc; Developer ID/notarization не планируются (решение владельца 17.12.2026, личное использование); опциональный пайплайн (`APPLE_*`/`DSHR_CODESIGN_IDENTITY`, `scripts/notarize-app.sh`) остаётся на случай смены решения | process/security | `.github/workflows/release.yml`, `scripts/notarize-app.sh`, `scripts/package-desktop.sh`, `docs/SIGNING.md`, `docs/RELEASE.md` | Решение владельца зафиксировано (ad-hoc, не планируется); пайплайн тестируем через dry-run | — (B2 снят) | t9 |
| PL-7 | Windows: Node-runtime pack (закрыто в t9) | DSH поставляет/поднимает свой Node-рантайм | `ensure_node` авто-скачивает Node 24.21.0 на macOS/Linux/Windows (Windows — `.zip` с `node.exe` в корне; пины `win-x64`/`win-arm64`); при отсутствии `curl`/сети предупреждает и откатывается на системный `node`; `runtime install` поддерживает zip вручную | compat | `crates/cordis/src/runtime/node.rs`, `crates/cordis/src/runtime/mod.rs`, `crates/cli/src/runtime_cmd.rs`, `docs/PLUGINS.md`, `docs/WINDOWS.md` | Закрыто: `pinned_node_covers_desktop_platforms` проверяет обе Windows-платформы, `download_pack_installs_a_zip_pack_with_its_own_bin` — zip-путь; поведение без Node/сети описано в PLUGINS/WINDOWS; живая проверка на Windows — B7 | B7 | t9 |
| PL-8 | Windows desktop-окно не запускается в CI | DSH проверяет desktop на Windows | CI проверяет сборку установщика, PE-заголовок, тихую установку/удаление; само окно Tauri на Windows в CI не запускается | process | `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `scripts/package-windows.ps1`, `docs/WINDOWS.md`, `docs/LIMITATIONS.md` | Windows GUI-smoke (запуск окна/страницы) в CI или на выделенном Windows-стенде с записанным отчётом; либо явная граница владельца с ручным чек-листом в `WINDOWS.md` | B3 | t9 (отчёт — t15) |

### Quality-настройки

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| QS-1 | Server `effective_quality` читает только user-слой, CLI — merged config | DSH применяет единый эффективный конфиг (defaults/profile/bundle/user) и в CLI, и в сервере/UI | `effective_quality` читает только `read_user_config`; `serve` берёт `max_steps`/`max_tokens` из CLI-аргументов, `output_limit` — из merged на старте; `dshr run`/ACP limits — `agent_limits::resolve` по merged конфигу; при `agent.*` в profile/bundle значения CLI и сервера расходятся | compat | `crates/server/src/settings_api.rs`, `crates/server/src/lib.rs`, `crates/cli/src/serve_cmd.rs`, `crates/cli/src/agent_limits.rs`, `crates/server/tests/quality_settings.rs`, `docs/QUALITY.md`, `docs/CONFIG.md` | Server `effective_quality` читает merged config (defaults → profile → bundle → user) с ревизиями; тест: одинаковый конфиг (profile/bundle) даёт одинаковые `agent.*`/`tools.output_limit_chars` в CLI и server; `docs/QUALITY.md`/`CONFIG.md` обновлены | — | t10 |
| QS-2 | ACP игнорирует `config.agent.compaction` | ACP-сессия применяет настроенную компакцию | `AcpServer` строит `AgentConfig` с `compaction: Some(CompactionConfig::default())`; `AcpConfig` поля компакции не имеет; `config.agent.compaction` не доходит | compat | `crates/acp/src/lib.rs`, `crates/cli/src/acp_cmd.rs`, `crates/cli/src/agent_limits.rs`, `docs/CONFIG.md`, `docs/API.md` | `AcpConfig` несёт `compaction` из `config.agent.compaction`; тест: заданные threshold/keep_last/max_summary доходят до ACP-агента; ACP e2e/юнит-тесты зелёные | — | t10 |
| QS-3 | У Quality API нет revision-fence | Models/providers API защищены ревизией; UI обрабатывает 409 | `GET/POST /v1/config/quality` не возвращает revision и не принимает expected revision; `set_quality_config` пишет user-слой под lock, но без проверки устаревшей ревизии (last-writer-wins) | compat/security | `crates/server/src/settings_api.rs`, `crates/server/src/lib.rs`, `crates/server/tests/quality_settings.rs`, `crates/web/src/quality_settings.rs`, `crates/server/ui/openapi.json`, `docs/API.md` | `GET /v1/config/quality` возвращает `revision`; `POST` с устаревшей ревизией → 409; UI обрабатывает конфликт (refresh/retry); тесты stale/valid fence; OpenAPI/API docs обновлены | — | t10 |

### i18n, локализация и скриншоты

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| UX-1 | Веб-UI: язык по умолчанию ru, а строки оболочки на английском | DSH UI локализован согласованно | `ui.language` по умолчанию ru, но `dshr-i18n` покрывает Models и CLI/TUI; Quality, Market, Settings, Plugins и ошибки в `crates/web` — жёстко зашитый английский | UX | `crates/i18n/src/lib.rs`, `crates/web/src/quality_settings.rs`, `crates/web/src/plugin_market_index.rs`, `crates/web/src/settings_dialog.rs`, `crates/web/src/plugins_dialog.rs`, `crates/web/src/shell_settings.rs` | Все экраны/строки, затронутые в этой работе (Quality, Market, Settings, Plugins, ошибки), локализованы через `dshr-i18n` ru/en; выбор языка меняет их без перезагрузки; тест/греп на непереведённые ключи; либо явное решение владельца + исправление противоречия с дефолтом ru | — | t13 |
| UX-2 | Desktop: трей переведён, нативные окна — нет | DSH Desktop локализован | `crates/desktop/src/i18n.rs` переводит только строки трея/меню; HTML Settings-окна, recovery-окно и update-сообщения — английские | UX | `crates/desktop/src/i18n.rs`, `crates/desktop/src/settings.rs`, `crates/desktop/src/recovery.rs`, `crates/desktop/src/updates.rs`, `docs/DESKTOP.md` | Нативные окна desktop (Settings, Recovery, обновления, ошибки) используют ru/en по `DSHR_DESKTOP_LANG`/локали; тест ключевых строк; `docs/DESKTOP.md` отражает языки | — | t13 |
| UX-3 | Скриншоты устарели/неполны | DSH UI-документация показывает актуальные экраны | Большинство `docs/screenshots/ui/*` сняты 8.12.2026 (до Settings → Quality, Market, новых настроек; `official-shell` — 13.12.2026); нет скриншотов Quality, Market, Connection; README-ссылок на baseline нет | UX/process | `docs/screenshots/`, `docs/QUALITY.md`, `docs/DESKTOP.md`, `README.md`, `docs/PLUGINS.md`, `scripts/plugin-smoke.py` | Пересняты и обновлены скриншоты Settings, Quality, Market, Connection (1440×900 и 1280×800, light/dark по согласованному списку), обновлены ссылки в документации; скриншоты соответствуют текущему UI; `check-doc-pairs` зелёный | — | t13 |

### Web/Desktop гейты

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| GT-1 | `crates/web` вне workspace: clippy/fmt не гоняются | Web-часть собирается и проверяется общим CI | `crates/web` исключён из `Cargo.toml` workspace; `scripts/check.sh` делает только тесты + wasm check; CI `web`-джоба — тесты + wasm check; clippy/fmt для web не запускаются, в web есть 4 замечания clippy и расхождения форматирования | process | `Cargo.toml`, `crates/web/Cargo.toml`, `scripts/check.sh`, `.github/workflows/ci.yml`, `crates/web/src/`, `docs/DEVELOPMENT.md` | `cargo clippy --manifest-path crates/web/Cargo.toml --all-targets -- -D warnings` и `cargo fmt` для web добавлены в `scripts/check.sh` и CI (macOS/Ubuntu); существующие 4 замечания исправлены; `docs/DEVELOPMENT.md` описывает гейт; регрессия ловится | — | t11 |
| GT-2 | `crates/desktop` вне workspace: clippy/fmt не гоняются | Desktop собирается и проверяется общим CI | `crates/desktop` — отдельный workspace со своим lockfile; `check.sh` делает тесты + fmt (только macOS), clippy нет; CI desktop-джоба — только тесты, без clippy/fmt | process | `crates/desktop/Cargo.toml`, `scripts/check.sh`, `.github/workflows/ci.yml`, `crates/desktop/src/`, `docs/DEVELOPMENT.md` | `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets -- -D warnings` и fmt-check добавлены в `check.sh` и CI (macOS); `docs/DEVELOPMENT.md` описывает гейт; ноль предупреждений | — | t11 |

### Документация и процесс

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий готовности | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| DOC-1 | `LIMITATIONS` §2.4 противоречит коду и сам себе | Документация DSH — источник контракта | В `docs/LIMITATIONS.md` §2.4 всё ещё есть «своего npm-резолвера/CAS и lock-файла нет», «нативные аддоны: `dlopen` закрыт», «`registerUpgrade` в sidecar не поддержан» — при том что тот же раздел выше говорит «поддержаны с C1.5/C4.2», а код и TECH-DEBT говорят обратное | process | `docs/LIMITATIONS.md`, `docs/LIMITATIONS.en.md`, `docs/TECH-DEBT.md`, `docs/PLUGINS.md`, `docs/PARITY.md` | §2.4 переписан в «текущее состояние»; `rg` по перечисленным фразам не находит противоречий; двуязычная пара обновлена и `check-doc-pairs` зелёный | — | t14 |
| DOC-2 | `PLUGINS` описывает npm-резолвер и C1-маршруты неверно | — | Раздел «npm-резолвер и content-addressed store» утверждает «не вызывает npm» и «`workspace:`/`link:`/`file:` отклоняются», хотя `install.rs` переписывает их, а `file:`/`git+` идут через legacy `npm`; в §C1 всё ещё «нет SSE/WebSocket/стриминга», в conformance — «`dsh-skills-manager` падает» и устаревший `/v1/runtime/react-18.3.1.js` | process | `docs/PLUGINS.md`, `docs/PLUGINS.en.md`, `docs/LIMITATIONS.md`, `docs/CONFORMANCE.md`, `docs/CONFORMANCE.en.md` | Все утверждения о резолвере/lock/CAS/lifecycle соответствуют `crates/npm` и `crates/cli/src/plugin_cmd.rs`; conformance-таблица синхронизирована; ссылки и пара валидны | — | t14 |
| DOC-3 | Расхождение версии React и статуса design-system | — | `PLUGINS` (раздел C-lite, host_modules и конец) говорит о React 18.3.1/частичном шиме, `COMPATIBILITY`/`LIMITATIONS` — о React 19.3.1 и вендоренных официальных пакетах | process | `docs/PLUGINS.md`, `docs/LIMITATIONS.md`, `docs/COMPATIBILITY.md`, `docs/TECH-DEBT.md`, `docs/README`-ссылки | Единая версия React/runtime и единый статус design-system во всех документах; проверка `/v1/runtime`/манифеста против документа; пара EN/RU синхронна | — | t14 |
| DOC-4 | Дрейф версии reference и счётчиков | — | В `LIMITATIONS` reference `0.2.3-alpha.4`, в `PARITY` — `0.2.2-rc.3`, в `C-FULL-SPEC` — `39163dd`; счётчики тестов/коммитов/ADR в разных файлах расходятся | process | `docs/PARITY.md`, `docs/LIMITATIONS.md`, `docs/C-FULL-SPEC.md`, `README.md`, `docs/TECH-DEBT.md` | Один источник для версии reference (зафиксировать в одном месте и ссылаться) и счётчиков; проверка `rg` не находит старых значений; README-таблица ADR соответствует `docs/adr` | — | t14 |
| DOC-5 | Матрица совместимости и справочники не обновлены под реализацию | — | `COMPATIBILITY`/`PLUGINS`/`QUALITY`/`CONFIG`/`API`/OpenAPI/`DEVELOPMENT` содержат как устаревшие, так и опережающие утверждения (Quality = user-слой, старые лимиты ownerProps, статусы npm/i18n/подписи) | process | `docs/COMPATIBILITY.md`, `docs/PLUGINS.md`, `docs/QUALITY.md`, `docs/CONFIG.md`, `docs/API.md`, `crates/server/ui/openapi.json`, `docs/DEVELOPMENT.md`, `docs/DESKTOP.md` | После реализации t2–t13 документация не противоречит коду: статусы обновлены, внешние блокеры и принятые границы отражены, OpenAPI соответствует роутам; прогон `check-doc-pairs`, проверка ссылок и выборочный `rg` по старым формулировкам | — | t14 |
| PR-1 | Локальные live-гейты при отсутствии Chrome/Node молча пропускаются (exit 0) | CI DSH требует живые интеграции | `scripts/web-e2e.py`/`plugin-smoke.py` при отсутствии Chrome/Node завершаются 0; в CI выставлен `DSHR_REQUIRE_LIVE=1` (skip → fail), локально `check.sh` может пройти без браузера | process | `scripts/web-e2e.py`, `scripts/plugin-smoke.py`, `scripts/check.sh`, `.github/workflows/ci.yml`, `docs/DEVELOPMENT.md` | Локальный пропуск всегда печатает явную причину и список непройденных проверок; `DSHR_REQUIRE_LIVE=1` документирован и применяется в CI; отчёт `check.sh` различает pass/skip; CI-джобы остаются блокирующими | B6 | t15 |
| VF-1 | Нет финальной верификации результата | — | После реализации t2–t14 гейты ещё не прогнаны одним прогоном | process | `docs/COMPATIBILITY-GAPS.md`, отчёт QA (в задаче t15) | Прогнаны: `cargo test` (workspace/server/cli/config/prompt/agent), clippy/fmt включая web/desktop, `check-doc-pairs`, `audit-unwraps`, `web-e2e`/`plugin-smoke`, conformance/real-index тесты, проверка preview/confirm/lifecycle и quality hot-reload; каждый красный оформлен как внешний блокер с точной причиной и владельцем; результаты и остаточные блокеры записаны | B1–B7 | t15 |

## Статус закрытия t2, t3, t4 и t12 (plugin market и UI, 16.12.2026)

Разрывы MK-1…MK-5 закрыты (PK-2 — в разделе t7). Внешний блокер B5 снят: t3
прогнал публичный format-1 индекс `https://cdn.dsh.so/market/index.json`
(16 687 плагинов) и локальные HTTP/git-стенды.

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| MK-1 | Закрыт (t3) | Git-индексы `git+https`/`git+ssh`/`git+file` с `?path=&ref=` (ветка или 40-hex SHA); отклонение credentials/fragment/лишних опций; `git fetch --depth 1 --filter=blob:none --no-tags` во временный bare-репозиторий, чтение только обычного файла (`ls-tree`/`cat-file`), таймауты команд/операции, лимит 16 MiB, общий кэш 5 минут; очистка `GIT_*`, allowlist протоколов, без prompt/hooks/fsmonitor. Тесты: локальный HTTP, локальный git ref+path, публичный индекс (16 687), негативные кейсы. API/UI принимают git-источник | — |
| MK-2 | Закрыт (t3) | Валидатор повторяет `@deepseek-ai/dsh-plugin-market-index`: localized id, null-семантика, metadata categories/labels/sortKeys, source/commit/URL, иконки (`data:` ≤32 KiB, https; на git — только https/data), `publishTimestamp` целый диапазон, `engines.dsh` node-semver. Поиск/сортировка: `sort=index/relevance/published/<sortKey>/key:<id>`, `direction`, `labels`/`all`, `nextOffset`, DSH-shaped metadata; per-version `install`/`compatibility` (DSH API-профиль `0.3.0-rc.4`, статусы `declared-compatible`/`advisory-mismatch`/`unknown`/`capability-blocked`), `defaultVersion` исключает только blocked; `engines.dsh`-несовпадение — advisory (не блокирует), `400` только для capability-блока без `force:true` (обновлено при введении DSH API-профиля) | — |
| MK-3 | Закрыт (t4) | Каталог 30 официальных записей из `@deepseek-ai/dsh-official-bundles` 0.3.0-rc.1 (21 optional + 2 on-demand + 7 connectors; en/ru, experimental/hidden); `GET /v1/plugins/official` и `/v1/plugins/recommendations`, `POST /v1/plugins/official/install`; совместим `@deepseek-ai/dsh-experimental-badge-skill-bundle` → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`, остальные `compatible:false` с `reason`/`missing` и без Install; generic install и `/v1/plugins/official/install` по-прежнему отклоняют заведомо несовместимые имена; market показывает их как `capability-blocked` (preview 200, install 400 без `force:true`, с `force:true` доходит до установщика); UI-секция Official DSH bundles; тесты `official_bundles` | — |
| MK-4 | Закрыт (t2) | `POST /v1/plugins/market/preview` возвращает name/version/source/spec/npm_spec/registry/commit + предупреждение о lifecycle; `install` без `confirm:true` → 400; http-индексы запрещены по умолчанию (`Config::validate` и все market-endpoints, `insecure` в списке) и включаются только `plugins.allow_insecure_market_indexes:true`; npm-fallback ставит `npm_config_ignore_scripts=1` и запускает скрипты только при `confirm:true` + `allow_lifecycle_scripts:true`; CLI `--allow-lifecycle-scripts`; UI-диалог/чекбокс/предупреждение; docs/API/CONFIG/OpenAPI обновлены | — |
| MK-5 | Закрыт (t12) | UI Market: preview + диалог подтверждения (пакет/версия/источник/spec/registry/commit, warning, opt-in скриптов), фильтры category/labels, сортировка (index/relevance/published/sortKeys + направление), пагинация 10/20/50/100 («Showing X–Y of N»), выбор версии с advisory-пометкой `engines.dsh`-несовпадения (Install активен) и блокировкой Install только для capability-блока с явным «Установить всё равно» (`force:true`), состояния загрузки/ошибок/пустого списка, http-предупреждение и блокировка добавления; `MarketLabels` ru/en; web-e2e 130/130 (22 Market-проверки: установка 1.0.0 и ошибка отсутствующего пакета); скриншоты `dshr-market-*.png`; PLUGINS RU/EN; dist пересобран | — |

## Статус закрытия t14 (документация, 16.12.2026)

| ID | Статус | Доказательство |
|---|---|---|
| DOC-1 | Закрыт | `docs/LIMITATIONS.md` §2.4 переписан под текущее состояние (host-половина, резолвер/CAS/lock, lifecycle/native addons, host-сервисы, клиентская половина, thread/projections, market) и §10 «Итог»; удалены «своего npm-резолвера/CAS и lock-файла нет», «нативные аддоны: dlopen закрыт», «registerUpgrade не поддержан», «React 18.3.1», «нет SSE», «падает на инициализации»; §2.7 уточняет два пина reference; EN-зеркало синхронно |
| DOC-2 | Закрыт | `docs/PLUGINS.md`: вводный тезис «не вызывает npm» уточнён (registry — собственный резолвер, top-level file/link/git/URL — legacy npm), C1-раздел описывает SSE/chunked, WebSocket-upgrade и fallback, `configForms` — серверный store с relay/lock/revision, host_modules — React 19.3.1 и контракт 1.2, design-system — вендоренные официальные пакеты, conformance — `skills-manager` не падает, runtime route `react-19.3.1.js`, «Ограничения» актуализированы; EN-зеркало синхронно |
| DOC-3 | Закрыт | Единая версия React 19.3.1 и статус официальных ui-пакетов в PLUGINS/LIMITATIONS/COMPATIBILITY/TECH-DEBT/README; `rg "React 18.3.1\|react-18.3.1"` по целевым документам пуст |
| DOC-4 | Закрыт | `LIMITATIONS §2.7` и шапка `PARITY` объясняют два пина (контрактный reference 0.2.3-alpha.4/`da0d984` и замороженная матрица 0.2.2-rc.3/`39163dd`); README исправлен на ADR-000…052 (52 ADR + README = 53 файла) и актуальные счётчики не дублирует; исторические «Проверка (16.11.2026)» оставлены с датой |
| DOC-5 | Закрыт | COMPATIBILITY переписана под текущее состояние; TECH-DEBT (C-full/t8, Open, Deferred, W1, desktop-проверки), PARITY (market, подпись, плагины, приоритеты, итог, блокеры), DESKTOP (текущий вид, notarization, DMG), README (статус, ADR, C-full, границы) обновлены; QUALITY/CONFIG/API/OpenAPI/DEVELOPMENT обновлены треками t2–t13; `check-doc-pairs` и `repo-hygiene` зелёные |
| PR-1 | Закрыт (t15) | Скрипты live-гейтов печатают `SKIP:` с причиной и списком групп проверок, `DSHR_REQUIRE_LIVE=1` превращает пропуск в FAIL; `check.sh` различает PASS/SKIP и печатает `gate report`; CI выставляет `DSHR_REQUIRE_LIVE=1`. Доказательства — в разделе «Статус закрытия t15» |
| VF-1 | Закрыт (t15) | Финальный полный прогон `scripts/check.sh` и целевых гейтов 16.12.2026 — в разделе «Статус закрытия t15» |

## Принятые границы

Здесь строки не требуют закрытия кодом в этом треке: критерий — граница
подтверждена документом/тестом/решением владельца и не противоречит коду.
Статус на 17.12.2026: AB-1 — закрыта федерацией (17.12.2026); AB-2 — подтверждена t8;
AB-3/AB-4 — закрыты/подтверждены t8; AB-5/AB-7/AB-8 — закрыты/подтверждены t9;
AB-9/AB-10 — принятые процессные риски; AB-11 — подтверждён t5.
Актуализация t1: AB-6 переоткрыт треком t9 (MCP/Cordis в платформенную
песочницу, FP-10); AB-12 переоткрыт треком t7 (локализация серверных ошибок,
FP-9); PL-4 переоткрыт треком t10 (read-scope секретов, FP-11).

| ID | Ограничение | Поведение DSH | Поведение dshr | Тип | Затронутые файлы | Критерий подтверждения | Внешние блокеры | Трек |
|---|---|---|---|---|---|---|---|---|
| AB-1 | Нет центральной/федеративной базы отзывов plugin market | DSH-экосистема централизована | Закрыто 17.12.2026: каждый инстанс экспортирует локальные отзывы (`GET /v1/plugins/reviews/federation`, схема `dshr.plugin-reviews.v1`) и агрегирует настроенные фиды (`plugins.review_federation.sources`) в `/v1/plugins/reviews` и каталоге; UI показывает общий average/count, атрибуция `source`, ошибки фидов — в `federation` | compat/process | `crates/server/src/plugin_reviews.rs`, `crates/config/src/lib.rs`, `crates/server/tests/reviews_federation.rs`, `docs/PLUGINS.md`, `docs/API.md`, `docs/CONFIG.md` | Закрыто: peer-to-peer федерация (без центрального сервиса), HTTPS по умолчанию, `token_env`, лимиты 16 фидов/2 MiB/таймаут/кэш, dedupe, тесты и docs | — | t17 (B4) |
| AB-2 | Нативный OS-диалог выбора папки не реализован | DSH использует системный picker | Серверный directory browser `/v1/workspaces/browse` + `remote.directoryPicker.list/pick`; fallback работает | UX | `crates/cordis/src/bootstrap.mjs`, `crates/web/src/`, `docs/C-FULL-ACCEPTANCE.md` | Решение владельца (P3/optional backlog) записано; fallback покрыт e2e; security-ревью при появлении требования | — | t8 |
| AB-3 | `dsh.client.external` не поддерживается | DSH подключает внешние модули | Контракт внешних модулей отклоняется; бандл самодостаточен (`dsh.client.runtime`/`host_modules`) | compat | `crates/cordis/src/client/`, `docs/TECH-DEBT.md`, `docs/PLUGINS.md` | Явная ошибка при попытке `dsh.client.external`; граница записана в TECH-DEBT/PLUGINS; тест отказа | — | t8 |
| AB-4 | CSP opt-in-кадров открывает origin сервера; `--allow-unsafe-eval` ослабляет CSP | DSH-плагины работают в доверенном шелле | Кадры с `host_modules` получают `script-src`/`connect-src` на origin сервера; без `host_modules` — `connect-src 'none'`; `'unsafe-eval'` только по флагу с предупреждением и `/v1/health.unsafe_eval` | security | `crates/server/src/plugin_web.rs`, `crates/server/src/lib.rs`, `docs/TECH-DEBT.md`, `docs/PLUGINS.md` | Компромисс записан и покрыт тестами (`plugin_frame_unsafe_eval_is_opt_in`, CSP-проверки); внешней сети у кадров нет; флаг по умолчанию выключен | — | t8 |
| AB-5 | Подпись WASM/плагинов без отзыва ключей и прозрачного журнала; нет hot reload/кэша грантов у WASM | DSH-плагины доверяют подписи/источнику | Ed25519-подпись над именем и sha256, `plugins.trusted_keys`; отзыва/CT-журнала нет; WASM hot reload только рестартом | security | `crates/wasm/`, `crates/cli/src/plugin_cmd.rs`, `docs/PLUGINS.md`, `docs/TECH-DEBT.md` | Модель угроз подписи описана; критерий отзыва ключей/журнала — отдельное решение владельца; тесты проверки подписи и отказа при недоверенном ключе зелёные | — | t9 |
| AB-6 | MCP-серверы и Cordis-sidecar запускаются в платформенной песочнице (закрыт t9) | DSH также запускает доверенный пользовательский код sidecar/плагинов | **Закрыт t9 (17.12.2026):** stdio MCP, Cordis-sidecar и ACP stdio MCP по умолчанию идут через Seatbelt/Landlock/AppContainer (`workspace-write`; network allow на macOS/Linux, deny на Windows); `sandbox.mode`/`sandbox.network`; `danger-full-access` — явный opt-out с предупреждением; недоступный backend — fail-closed; Cordis пишет `<home>/cordis` и `grants.write`, MCP на Windows читает каталог команды/PATH. Остаточные границы: read-scope t10 protected, `network: allow` на Unix без ограничения, Windows deny-only (сетевые функции и loopback host-bridge требуют opt-out), доверенный код (OR-4). t17 (18.12.2026): Node 24.21.0/Cordis запускаются в AppContainer (приватный window station/desktop + metadata ACE); полный интеграционный прогон Cordis с ACE от helper и batch-шимы требуют повторной проверки. Отчёт [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.md) | security | `crates/cordis/src/`, `crates/mcp/`, `crates/sandbox/`, `crates/cli/src/sandbox_exec/`, `docs/LIMITATIONS.md`, `docs/SECURITY.md` | MCP/Cordis запускаются в платформенной песочнице с правами по политике, fail-closed; сохранены явные предупреждения там, где ограничение невозможно; тесты macOS/Linux/Windows с live-проверками | — | t9 |
| AB-7 | Windows bash: `start /b` может дописать служебную строку в пайп | — | Один живой `cmd` на сессию, per-call `.cmd` и файл вывода; фон через `start /b` может унаследовать консольные handles; маркер и следующий результат не ломаются | compat | `crates/cli/src/sandbox_exec/windows.rs`, `crates/tools/`, `docs/LIMITATIONS.md`, `docs/TECH-DEBT.md` | Граница записана; тест «маркер в выводе/фон не ломает протокол» зелёный; для фона документированы `jobs`/редирект | B7 | t9 |
| AB-8 | macOS Seatbelt: недокументированный формат профилей | DSH использует свои механизмы | `sandbox-exec` работает; Apple не документирует формат, возможны изменения в новых ОС; read-scope описан в LIMITATIONS | compat/process | `crates/sandbox/src/lib.rs`, `docs/LIMITATIONS.md`, `docs/SECURITY.md` | Набор seatbelt-тестов (запись/чтение/escape/symlink) гоняется на текущей macOS; ограничение и процедура пересмотра записаны | — | t9 |
| AB-9 | Bus factor = 1; внешнее ревью разовое | DSH — активный upstream с несколькими мейнтейнерами | Один автор; разовое внешнее ревью 10.12.2026 (W1) закрыло только факт отсутствия ревью; второго мейнтейнера нет | process | `docs/TECH-DEBT.md`, `docs/history/ROUNDS.md`, `CONTRIBUTING.md`, `SECURITY.md` | Риск записан в TECH-DEBT; релизный чек-лист требует независимого ревью/второго читателя; результат очередного ревью приложен | — | t14 (решение владельца) |
| AB-10 | DSH быстро меняется; reference заморожен | — | Reference 0.2.3-alpha.4 (`da0d984`), PARITY заморожена на `39163dd`; обновление — по возможностям раз в квартал | process | `docs/LIMITATIONS.md`, `docs/PARITY.md`, `docs/PLUGINS.md` | Версия reference зафиксирована в одном месте; процедура обновления и периодичность описаны; дрейф не считается регрессией без решения | — | t14 |
| AB-11 | Legacy `settings.yaml` импортируется один раз | DSH хранит настройки в JSON | `settings.yaml` конвертируется в `settings.json` до старта sidecar; источник переименовывается в `settings.yaml.imported`; существующий JSON выигрывает | compat | `crates/cordis/src/settings_import.rs`, `docs/PLUGINS.md`, `docs/CONFIG.md` | Поведение записано и покрыто тестами (импорт, конфликт JSON, битый YAML); повторный импорт не выполняется | — | t5 |
| AB-12 | Тексты ошибок `DshrError`/`ToolError` намеренно английские; `--json` не зависит от языка | DSH локализует UI, а не машинные форматы | Локализованы TUI/CLI/рантайм-сообщения; ошибки ядра и `--json` — английские; переоткрыто t1 (FP-9), закрыто t7: пользовательские error-тексты сервера локализованы ru/en (`message`/`message_key`/`code`) при сохранении английского `error` и стабильных кодов/`--json` | UX | `crates/i18n/src/lib.rs`, `crates/core/`, `crates/server/`, `docs/TECH-DEBT.md`, `docs/QUALITY.md` | Пользовательские ошибки сервера локализованы ru/en по `ui.language` (или message key с fallback); коды и `--json` стабильны; тесты ru/en; документация обновлена | — | t7 |

## Внешние блокеры

| ID | Блокер | Что именно недоступно | Какие строки затрагивает | Владелец/условие снятия |
|---|---|---|---|---|
| B1 | Сертификат Windows Authenticode | Снят решением владельца 17.12.2026: SignPath Foundation отклонил заявку 16.12.2026 (недостаточно публичной узнаваемости), платная подписка/сертификат для личного использования не планируются; артефакты без подписи, SmartScreen предупреждает; целостность — `SHA256SUMS`, provenance, сборка из исходников | PL-5 | Владелец; решение зафиксировано, пайплайн и опциональный чек-лист — [SIGNING.md](SIGNING.md) |
| B2 | Apple Developer ID и notarization | Снят решением владельца 17.12.2026: Developer ID/notarization не планируется — продукт только для личного пользования, подпись ad-hoc; пайплайн остаётся опциональным на случай смены решения | PL-6 (закрыто) | Владелец; решение зафиксировано, чек-лист — [SIGNING.md](SIGNING.md) |
| B3 | Windows GUI-стенд для CI | Снят 17.12.2026: `scripts/windows-gui-smoke.ps1` + CI-джоба `windows-gui`; отчёт с Windows 11 VM — [reports/windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json) (7/7: окно/WebView2, Web UI, Settings, Plugins, сессия, relaunch) | PL-8, VF-1 (снято; иконка трея/визуал — ручной чек-лист) | Закрыт; стенд — local VM или `windows-latest` |
| B4 | Инфраструктура общей базы отзывов market | Снят 17.12.2026: peer-to-peer федерация (`GET /v1/plugins/reviews/federation` + `plugins.review_federation.sources`); центральный сервис не требуется | AB-1 (закрыто федерацией) | Закрыт; схема `dshr.plugin-reviews.v1` и конфиг — [PLUGINS.md](PLUGINS.md) / [CONFIG.md](CONFIG.md) |
| B5 | Официальный публичный format-1 индекс DeepSeek | Снят как блокер тестов: t3 прогнал публичный `https://cdn.dsh.so/market/index.json` (16 687 плагинов) и локальные HTTP/git-стенды; официального индекса DSH не существует — by design | MK-1, MK-2 (снято) | — |
| B6 | Chrome/Node/сеть на машине разработчика | Локальные `web-e2e`/`plugin-smoke`/conformance пропускаются без Chrome/Node; CI ставит их и требует live (`DSHR_REQUIRE_LIVE=1`) | PR-1, VF-1 | Окружение разработчика/CI; локальный skip должен быть явным |
| B7 | Специализированные ОС-хосты | Снят 17.12.2026: Windows live-проверка и Linux ABI v5 `ioctl` выполнены на VM; отчёты — [reports/](reports/); ABI v3/v4 `ioctl` остаётся границей | PL-1, PL-2, PL-3, PL-7, AB-7 (снято, кроме ABI v3/v4 `ioctl`) | Закрыт; стенды — Windows 11 VM (`.vm/`) и Linux 7.0.0 VM (Lima) |
| B8 | Полный Cordis-sidecar в Windows AppContainer | **Закрыт 19.12.2026**: strict Cordis B8 и 18/18 Windows sandbox-тестов прошли на native Windows Server 2019 x64 (VMware, non-elevated Medium token), `manual_aces_before=[]`, default 30s, ACL restored; временный admin `WDAC` precondition снят после. [Отчёт](reports/b8-native-2026-12-19.md) | FP-10, AB-6, D-10 | Закрыт native-приёмкой; QEMU/TCG остаётся диагностикой |

Актуально на 18.12.2026: открытых строк кода нет; B1 снят решением владельца
(SignPath Foundation отклонил заявку 16.12.2026, платная подпись/сертификат не
планируются, артефакты без подписи), B2 снят (Apple Developer ID не
планируется, личное использование/ad-hoc), B3/B4 сняты (GUI-smoke/стенд и
федерация отзывов), B5 снят (публичный индекс), B6 — локальное окружение
(CI требует live), B7 закрыт (кроме границы ABI v3/v4 `ioctl`), B8 — внешний
остаток стенда (Windows Cordis AppContainer на QEMU/TCG, см. отчёт t14).

## Статус закрытия t9 (16.12.2026)

Код, тесты и пайплайн трека t9 закрывают всё, что не требует внешних секретов
или специализированного хоста; B1 снят решением владельца, B2/B3/B7 закрыты 17.12.2026;
имеют чек-лист в [SIGNING.md](SIGNING.md) и [WINDOWS.md](WINDOWS.md).

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| PL-1 | Закрыто решением владельца | Windows остаётся network deny-only: `ensure_network_supported` + `appcontainer_refuses_network_allow_on_every_host`, Windows `the_helper_rejects_network_allow`, `doctor` печатает `network: deny-only`; LIMITATIONS/WINDOWS/SECURITY синхронизированы | B7 только для будущего allow (Windows-хост + capability `internetClient`); сейчас не требуется |
| PL-2 | Граница принята | `scripts/bench-windows-sandbox.ps1 -Files 0\|2000`, `dshr sandbox create`, LIMITATIONS §2.3 и WINDOWS.md | persistent helper не реализован (не требуется) |
| PL-3 | Закрыто | ABI v3: `landlock_v3_requires_linux_6_2_and_the_landlock_lsm`, `partial_or_missing_enforcement_fails_closed`, `sandbox_denies_truncate_outside_workspace`, `landlock_denies_symlink_escape`, `landlock_read_scope_is_whole_disk`; ABI v5+ (Linux 6.10+): `IOCTL_DEV` + тест `landlock_v5_denies_ioctl_on_device_outside_workspace` (Linux 7.0.0 VM, ABI v8), unit `selects_landlock_abi_from_kernel_release`; LIMITATIONS/TECH-DEBT/SECURITY обновлены | На ядрах ABI v3/v4 `ioctl` не опосредуется — граница старых ядер |
| PL-4 | Закрыт (t10) | read-scope: `protected_read_policy_denies_common_secret_names_and_home_secrets`, `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`, `seatbelt_protected_read_scope_denies_secrets`, `seatbelt_protected_read_scope_denies_extra_path_through_symlink`, `landlock_protected_read_scope_denies_secrets_and_allows_workspace`, `appcontainer_protected_read_scope_denies_workspace_secrets`, `config_read_scope_denies_and_allows_secrets`; SECURITY.md и LIMITATIONS §2.3; отчёт reports/read-scope-2026-12-17.md | новые файлы в разбитом каталоге Linux, пропуск тяжёлых каталогов, кэши целиком, Windows `unrestricted` |
| PL-5 | Закрыто решением владельца | Windows-подпись не планируется (SignPath Foundation отклонил заявку 16.12.2026; платная подписка/сертификат — личное использование, без подписи); пайплайн (`sign-windows.ps1`, `package-windows.ps1`, `release.yml`, `test-sign-windows.ps1`) опционален; целостность — SHA256SUMS/provenance/исходники | — |
| PL-6 | Закрыто решением владельца | Apple Developer ID/notarization не планируется (личное использование), подпись ad-hoc; `package-desktop.sh`, `notarize-app.sh --dry-run`, `test-signing.sh` в macOS-CI остаются опциональным пайплайном; release.yml fail-closed при неполных секретах | — |
| PL-7 | Закрыто | Windows zip-пак в `ensure_node`, пины `windows` `x86_64`/`aarch64` в `node_pack_spec`, `pinned_node_covers_desktop_platforms`, поведение без Node/сети описано в PLUGINS/WINDOWS | B7 только для живой проверки на Windows (код-путь покрыт unit-тестами) |
| PL-8 | Граница владельца + чек-лист | ручной чек-лист в WINDOWS.md; CI проверяет установщик/подпись, окно — нет | B3 |
| AB-5 | Модель угроз описана | PLUGINS.md/SECURITY.md, тесты подписи `rejects_*`; решение по отзыву/CT — отдельное | — |
| AB-6 | Закрыт (t9) | песочница по умолчанию для MCP/Cordis/ACP MCP, `sandbox.mode`/`sandbox.network`, fail-closed и предупреждения об opt-out; тесты `mcp_server_runs_in_the_platform_sandbox`, `cordis_sidecar_runs_in_the_platform_sandbox`, `confined_fails_closed_without_a_backend`; MCP.md/PLUGINS.md/SECURITY.md/TECH-DEBT/LIMITATIONS §2.3; отчёт reports/mcp-cordis-sandbox-2026-12-17.md | read-scope t10 protected; остаточные границы (Windows deny-only, network allow на Unix) записаны |
| AB-7 | Закрыто | `windows_tests::marker_text_in_output_does_not_desynchronise`, `background_output_does_not_leak_into_the_next_call`; фон `jobs`/редирект в LIMITATIONS/WINDOWS/TECH-DEBT | B7 (Windows-прогон в CI) |
| AB-8 | Закрыто | seatbelt-набор (write/read-only/escape/symlink/temp/read-scope) в macOS-CI с `DSHR_REQUIRE_LIVE=1`; процедура пересмотра в LIMITATIONS/SECURITY | — |

Примечание: AB-4 (CSP opt-in кадров) относится к t8, не к t9.

## Статус закрытия t10 (16.12.2026)

Разрывы QS-1…QS-3 закрыты кодом, тестами и документацией; внешних блокеров нет.

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| QS-1 | Закрыто | `effective_quality` читает merged-конфиг через `ConfigLoader` (`defaults → bundles → profile → user → patches`), явные `serve --max-steps/--max-tokens` идут в `QualityOverrides`; `GET /v1/config/quality` отдаёт те же `agent.*`/`tools.output_limit_chars`, что CLI; тесты `effective_quality_reads_the_merged_profile_and_bundle_config` (server) и `resolve_uses_the_same_merged_layers_as_the_server` (CLI); docs/QUALITY.md и CONFIG.md обновлены | — |
| QS-2 | Закрыто | `AcpConfig.compaction` несёт `CompactionConfig` из `config.agent.compaction` (`agent_limits::resolve`), `run_prompt` передаёт его в `AgentConfig.compaction`; e2e `applies_the_configured_compaction` проверяет реальную компакцию сессии (COMPACTION-событие) с threshold/keep_last/max_summary | — |
| QS-3 | Закрыто | `GET /v1/config/quality` и `/v1/config/ui` возвращают `revision` (общая монотонная ревизия `<home>/config.revision`), `POST` принимает `expected_revision` в теле/query и на устаревшую отвечает `409` без записи; UI Quality/General перечитывает значения при 409; тесты `quality_and_ui_writes_share_a_revision_fence`, `ui_writes_are_revision_fenced`; OpenAPI/API docs обновлены | — |

## Статус закрытия t11 (16.12.2026)

Гейты GT-1/GT-2 включены в локальную проверку и CI; внешних блокеров нет.

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| GT-1 | Закрыто | `crates/web`: `cargo fmt --manifest-path crates/web/Cargo.toml -- --check` и `cargo clippy --manifest-path crates/web/Cargo.toml --all-targets -- -D warnings` зелёные (исправлены `too_many_arguments` в `palette::run`/`fetch_entries`/`market_index_path` и redundant rebinding в `session_new`/`session_open`/`sessions_sync`, форматирование выровнено); оба шага добавлены в `scripts/check.sh` (`web_check`), CI-джоб `web` (Ubuntu) и macOS-ногу `test`; `docs/DEVELOPMENT.md`/.en.md описывает четыре гейта | — |
| GT-2 | Закрыто | `crates/desktop`: `cargo fmt --manifest-path crates/desktop/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets --locked -- -D warnings` и тесты зелёные; добавлены в `scripts/check.sh` (`desktop_check`) и macOS-шаг `desktop check` в CI; docs/DEVELOPMENT обновлён | — |

## Статус закрытия t13 (16.12.2026)

Разрывы UX-1…UX-3 закрыты в объёме перечисленных экранов; внешних блокеров нет.

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| UX-1 | Закрыто | Новые экраны переведены через `dshr-i18n`: Quality (`quality_labels` + методы), Settings (`settings_labels`, `access_label`, `preset_*`, статусы `settings_status_*`), Plugins (`plugins_labels`, official bundles, карточки Discover, Plugin detail, статусы/ошибки `plugin_*`), Plugin settings (`plugin_settings_labels`), Market (t12). `lang` — сигнал: выбор языка в Settings → General меняет все эти строки без перезагрузки. `crates/web/src/i18n_audit_tests.rs` запрещает возврат английских литералов и проверяет чтение меток из `dshr-i18n`; тесты `dshr-i18n::web` проверяют полноту ru/en. `web-e2e` (130/130) и `plugin-smoke` (155/155) зелёные; оба пинят `ui.language: en` для английских селекторов | Строки оболочки вне списка UX-1 локализованы отдельным срезом 17.12.2026 — см. «Статус закрытия shell i18n» ниже |
| UX-2 | Закрыто | `crates/desktop/src/i18n.rs`: расширенная таблица `tr_for` (трей, LAN/порт, recovery, уведомления), `settings_strings`/`localize_settings_template` для `ui/settings.html` (все `{{T_*}}`), хелперы статусов обновлений и ошибок; `settings.rs`, `recovery.rs`, `updates.rs`, `tray.rs`, `app.rs`, `main.rs` используют `ui_lang()` (`DSHR_DESKTOP_LANG`/локаль). Тесты: `russian_shell_strings_differ_from_english`, `settings_template_uses_only_known_translation_keys`, `desktop_windows_follow_the_selected_language`, `updater_messages_are_localized`; `docs/DESKTOP.md`/.en.md обновлены | — |
| UX-3 | Закрыто | `python3 scripts/web-e2e.py --screenshots` снимает матрицу Settings/General, Connection, Quality, Market для 1440×900 и 1280×800 в dark/light (16 PNG) и подтверждение Market; файлы `dshr-{settings,connection,quality,market}-{1440,1280}-{dark,light}.png` и `dshr-market-confirm-1440-dark.png` в `docs/screenshots/ui/`, README.md/.en.md переписан (актуальная матрица + ранние baseline), ссылки добавлены в README, `docs/QUALITY`, `docs/PLUGINS`; `check-doc-pairs` зелёный | Старые baseline-ы shell/chat/slash/access/desktop/official-shell и Plugins/Models сняты ранее и в t13 не переснимались |

## Статус закрытия shell i18n (17.12.2026)

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| UX-1-shell | Закрыто | `ShellLabels` (108 полей) и параметризованные методы в `crates/i18n/src/web.rs`; `lang`-сигнал проброшен через `UiState` и компоненты оболочки: sidebar/список сессий, chat area/feed/node, composer, queue dock, модальные окна (полный доступ, папка, переименование, удаление), overlays (файл, вызов инструмента, панель плагина), workspace tree, approval/question-диалоги, command palette, статусы событий/сессий/вложений; `crates/web/src/i18n_audit_tests.rs` покрывает 19 файлов оболочки и запрещает возврат английских литералов; переключение в Settings → General меняет всю оболочку без перезагрузки. Проверки: `cargo test -p dshr-i18n` 17, web 74, `web-e2e` 132/132 (включая русскую оболочку по `ui.language=ru` и live-переключение en→ru→en), `plugin-smoke` 155/155, `shell-approval-e2e` OK; fmt/clippy web+i18n, doc-pairs 116, repo-hygiene, audit-unwraps зелёные | Серверные тексты ошибок локализованы t7 (`message`/`message_key`/`code`, английский `error` сохранён); локаль plugin-фреймов следует `ui.language` с t12 (fallback en); исторические скриншот-baseline-ы не переснимались |

## Статус закрытия B1, B2, B3, B4, B7 (17.12.2026)

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| B1 | Закрыт решением владельца 17.12.2026 | SignPath Foundation отклонил заявку 16.12.2026 (недостаточно публичной узнаваемости); платная SignPath-подписка/сертификат для личного использования не планируются; Windows-артефакты остаются без подписи, SmartScreen предупреждает; пайплайн (`WINDOWS_CERTIFICATE`, `test-sign-windows.ps1`, `release.yml`) остаётся опциональным; целостность — `SHA256SUMS`/provenance/сборка из исходников | Не блокер; при изменении решения — чек-лист в [SIGNING.md](SIGNING.md) |
| B2 | Закрыт решением владельца 17.12.2026 | Apple Developer ID и notarization не планируются (личное использование); `.app`/DMG подписываются ad-hoc; пайплайн Developer ID остаётся опциональным, решение зафиксировано в [SIGNING.md](SIGNING.md), `DESKTOP`, `LIMITATIONS`, `RELEASE` | Не является блокером; при изменении решения — чек-лист в SIGNING.md |
| B3 | Закрыт | `scripts/windows-gui-smoke.ps1` + CI-джоба `windows-gui`; отчёт с Windows 11 VM: [reports/windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json) — 7/7 (окно/WebView2 visible `1028×749`, Web UI, Settings, Plugins, сессия, relaunch); GNU-сборка как верификационный носитель | Иконка трея и визуальные детали — ручной чек-лист в [WINDOWS.md](WINDOWS.md); hosted Windows runner для WebView2 не гарантирует интерактивный рабочий стол, поэтому CI-джоба диагностическая (`continue-on-error`), стенд — VM |
| B4 | Закрыт | Peer-to-peer федерация: `plugin_reviews` (экспорт `GET /v1/plugins/reviews/federation`, агрегация `plugins.review_federation.sources`, HTTPS по умолчанию, `token_env`, 16 источников, 2 MiB, таймаут/кэш, атрибуция `source`, dedupe, ошибка фида не скрывает локальные отзывы), `GET /v1/plugins/reviews` и каталог агрегируют; тесты `reviews_federation` (2) + config; docs CONFIG/API/PLUGINS/OpenAPI | Центральный сервис не требуется; для закрытых фидов нужен `token_env` на пире |
| B7 | Закрыт | Windows live-проверка 17.12.2026: [reports/windows-live-2026-12-17.json](reports/windows-live-2026-12-17.json) (doctor `appcontainer`, запись внутри OK, вне `Access is denied`, сеть deny — DNS не резолвится, `--network allow` exit 125, read-only запись запрещена); Linux: `linux.rs` выбирает ABI v5 на 6.10+ и ABI v3 на 6.2–6.9, на ABI v5+ запрашивает `IOCTL_DEV`; тест `landlock_v5_denies_ioctl_on_device_outside_workspace` (Linux 7.0.0 VM, Landlock ABI v8), unit-тесты выбора ABI; старые ядра ABI v3/v4 остаются границей для `ioctl` | На ABI v3/v4 `ioctl` не опосредуется — задокументированная граница; macOS Seatbelt остаётся недокументированным API |

## Статус закрытия t8 (16.12.2026)

Разрывы CF-1…CF-6 и границы AB-2/AB-3/AB-4; подробности —
[ADR-042](adr/042-c-full-phase.md) §«Compat-hardening t8»,
[ADR-040](adr/040-react-client-half.md) §«Compat-hardening t8» и
[C-FULL-ACCEPTANCE](C-FULL-ACCEPTANCE.md).

| ID | Статус | Доказательство | Остаток |
|---|---|---|---|
| CF-1 | Закрыт по критерию; 24 feature-пакета закрыты t2 | `crates/server/assets/vendor/reference-ui-packages.txt` (67 reference-пакетов), `decisions.json` (решения владельца), `scripts/check-vendor-inventory.py` в `check-runtime-assets.sh`, `plugin-smoke`/`vendor-ui-smoke`; все 24 feature-пакета вендорены — [статус t2](#статус-закрытия-t2-feature-ui-пакеты-17122026) | закрыто t2: 29 оставшихся reference-пакетов — решения владельца (28 equivalent-in-shell, 1 external-boundary AB-2) |
| CF-2 | Единый shell-контекст реализован; официальный shell — по CF-5 | bridge harness + `plugin-smoke` (два плагина видят одно обновление из одного источника); граница межреалмовой изоляции записана в ADR-040 | закрыто t4/t16/t18: официальный React-shell штатный, plugin-кадры/слоты и chain/anchor/builtin-capture в нём |
| CF-3 | Закрыт; builtin-capture закрыт t3 | web `renderer_tests` (shadowing, default priority), bridge harness (builtin-capture в `entries()`), web `probe_mounted_model_updates_from_session_events`, `plugin-smoke` (live-сессия через SSE без reload) | закрыто t3: builtin-capture реализован (17.12.2026) |
| CF-4 | Закрыт | контракт `1.2` в `/v1/health.client_contract`; `runtime_bytes`/`runtime_sha256` в `/v1/plugins/clients`; `X-DSHR-Runtime-Sha256`; unit-тесты cordis; server health test; `plugin-smoke` (обе ветки, checksum) | отдельной подписи JS-runtime нет (пакет+checksum) — записанная граница |
| CF-5 | Закрыт t4 (17.12.2026), plugin-кадры — t16/t18 | `/` и desktop — официальный React-shell, Leptos — fallback `/legacy`; plugin-кадры/слоты/chain/anchor/builtin-capture в официальном SlotCore (t16, t18); карта маршрутов ADR-040 | chain-слот с plugin-кандидатами при отказе всех кандидатов не подставляет fallback stock-записи; `panel`/dshr-слоты без official region не рендерятся |
| CF-6 | Закрыт альтернативой критерия | решение владельца 13.12.2026 (non-blocking) + ручной чек-лист `docs/UI-PARITY-MATRIX.md` §3; non-blank 1280/mobile gate в `plugin-smoke` | автоматического golden-diff нет по решению владельца |
| AB-2 | Граница подтверждена | решение владельца (P3/optional backlog) в `C-FULL-ACCEPTANCE.md`; fallback `/v1/workspaces/browse` + `remote.directoryPicker.list/pick` покрыт `plugin-smoke`; security-ревью — при появлении требования | нативный OS-пикер не реализован (не требуется) |
| AB-3 | Закрыт | discovery отвергает `dsh.client.external` явной ошибкой; unit-тест `rejects_the_unsupported_external_modules_contract`; PLUGINS/TECH-DEBT | — |
| AB-4 | Граница подтверждена | компромисс записан в PLUGINS/TECH-DEBT; `plugin_frame_unsafe_eval_is_opt_in` (флаг off по умолчанию, `'unsafe-eval'` только в script-src плагин-кадра, `/v1/health.unsafe_eval`), CSP-проверки `connect-src`/`script-src`, внешней сети у кадров нет | — |

## Статус закрытия t15 прошлой команды (финальная верификация, 16.12.2026)

Полный прогон на macOS arm64 (Chrome, Node 26.13.0, сеть доступны) 16.12.2026:
`scripts/check.sh` — **21 passed, 0 skipped**, итог `all gates passed`; доступные
live-гейты выполнены, а не пропущены. Внешних блокеров не остаётся: B1/B2 сняты решениями владельца, B3/B4/B7 закрыты
внешними; B6 на этой машине не проявился.

| ID | Статус | Доказательство |
|---|---|---|
| PR-1 | Закрыт | `scripts/web-e2e.py`, `scripts/plugin-smoke.py` и `scripts/shell-approval-e2e.py` при отсутствии Chrome/Node печатают `SKIP:` с причиной и списком групп проверок (`report_skip`; проверено: код 0 без `DSHR_REQUIRE_LIVE` и 1 при `DSHR_REQUIRE_LIVE=1`); `check.sh` печатает `== PASS:`/`== SKIP:` и итоговый `gate report: N passed, M skipped` (quick — 15 passed, 6 skipped; полный — 21 passed, 0 skipped), ошибка шага сохраняет код возврата; CI выставляет `DSHR_REQUIRE_LIVE=1` в macOS-ноге `test` и джобе `web-e2e`; `docs/DEVELOPMENT.md`/`.en.md` описывают живые гейты и пропуски |
| VF-1 | Закрыт | `scripts/check.sh`: 21 passed / 0 skipped; `cargo test --workspace` 770 passed / 0 failed / 3 ignored (ignored: live DeepSeek eval ×2 и синтетический бенчмарк); `web_check` 74 passed (fmt, clippy, host tests, wasm check); `desktop_check` 58 passed (fmt, clippy, тесты); `cargo test -p dshr-cli --test evals` 2 passed / 1 ignored; perf-бюджеты 8/8 PASS; `web-e2e` 130/130; `plugin-smoke` 155/155; `approval-e2e` и `shell-approval-e2e` OK; `cargo-deny`, `audit-unwraps`, `repo-hygiene`, `check-doc-pairs` (116 пар), `vendor-ui-smoke`, `check-runtime-assets` — PASS. Целевые проверки: `dshr-server` (quality_settings/plugin_index/plugins_market/ui_config) 16 passed; `dshr-npm` 29 passed (резолвер, `build_policy`, lifecycle); `dshr-config`/`dshr-prompt`/`dshr-agent` 81 passed; `DSHR_REQUIRE_LIVE=1 cargo test -p dshr-browser -p dshr-lsp -p dshr-sandbox` 40 passed / 0 ignored; публичный format-1 индекс `validates_public_format_one_index_when_online` 1 passed (сеть, `cdn.dsh.so`, ~12,9 МБ); conformance-матрица (`scripts/conformance.py`, 11 плагинов, Node 26): install=0 и mount=0 у всех 11, один WARN у `dsh-mnemon` (`cordis plugin skipped`, sidecar MCP закрыт); live quality hot-reload на `dshr serve`: GET → POST с `expected_revision` (без перезапуска), устаревшая ревизия → 409, внешняя правка `config.yaml` видна следующим GET; `scripts/test-signing.sh` (macOS dry-run) зелёный; `cargo check -p dshr-cli --target x86_64-pc-windows-gnu` зелёный |

Примечания: в прогоне conformance на Node 26 `dshr-session-superagent`
смонтировался (16 инструментов), `dsh-remote` отдал 28 инструментов — матрица
`scripts/conformance.py` отчётная (nightly) и отражает upstream-дрейф, а не
регрессию. Локальная cross-check сборка под `x86_64-pc-windows-msvc` недоступна
без Windows C-тулчейна для `zstd-sys` (её выполняет Windows-нога CI);
`test-sign-windows.ps1` требует Windows-хоста; GUI-smoke и live-проверки B3/B7 выполнены на Windows 11 VM (отчёты в reports/).

## Статус закрытия t2 (feature ui-пакеты, 17.12.2026)

Строка FP-1 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) и CF-1 закрыты треком t2:
все 24 feature-пакета `@deepseek-ai/dsh-client-ui-*` вендорены из pinned
reference `0.2.3-alpha.4`.

- `crates/server/assets/vendor/` — 38 из 67 reference-пакетов (14 ядра + 24
  feature), у каждого `client.js`, `LICENSE`, `checksums.txt`,
  `README.dshr.md`; provenance tarball sha256/integrity в
  `crates/server/assets/vendor/decisions.json` (`schema: 2`, `vendored`);
  оставшиеся 29 — решения владельца (28 equivalent-in-shell, 1 external
  boundary AB-2) в `missing`.
- `scripts/check-vendor-inventory.py` проверяет provenance/README/версию;
  `scripts/check-runtime-assets.sh` гоняет checksums всех vendor-каталогов;
  `scripts/vendor-ui-smoke.mjs` материализует entry каждого вендоренного
  пакета; 24 feature-пакета добавлены в shell/probe runtime и проверяются в
  `plugin-smoke` (браузерная проверка наличия и материализации).
- Проверки: `check-vendor-inventory.py` clean (40 vendored, 38/67 ui, 29
  decisions, 40 provenance); `check-runtime-assets.sh` OK;
  `vendor-ui-smoke.mjs` OK (38 packages, 24 feature); `plugin-smoke` 155/155;
  `cargo test --manifest-path crates/web/Cargo.toml` 74 passed.
- Остаток: монтирование feature-пакетов в official shell по умолчанию закрыто
  t4/t16/t18 (FP-2); 29 решений владельца (28 equivalent-in-shell, 1 AB-2) остаются.

CF-1 в таблицах ниже остаётся историей compat-hardening; актуальное состояние —
этот раздел и строка FP-1 в FULL-PARITY-PLAN.

## Статус закрытия t3 (SlotCore/builtin-capture, 17.12.2026)

Строка FP-3 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) и остаток CF-3 закрыты
треком t3.

- В `crates/cordis/src/client/bridge.js` built-in виды чата стали записями
  SlotMap кадра: 16 видов `conversation.chat.node` на `priority: 0` и
  `conversation.chat.reasoning.body` на `priority: 100`. Они не публикуются
  шеллу как плагинные слоты, но видны в `slots.entries()` и `entriesOfSlot()`.
- `slots.entries()` отдаёт reference-форму (`component`, `options`, `inject`,
  `children`, `select`, `store`) и live-объекты: мутация `entry.children`
  сохраняется (dsh-genui borrow-ит reasoning body). `entriesOfSlot()` возвращает
  shadowing-heads по ячейкам, `chain` — всех кандидатов.
- Конфликт priority 0 с builtin-ячейкой — ошибка SlotCore; плагин затеняет
  core-узел только `priority < 0`. Захваченный builtin-компонент рендерит
  node-данные из owner props (React 19); шелл рендерит свой Leptos-builtin для
  незатенённых ячеек.
- Проверки: `cargo test -p dshr-cordis --test bridge` — 1 passed (bridge harness
  probes); `python3 scripts/plugin-smoke.py --binary target/debug/dshr` —
  158/158 (новые: genui builtin capture, рендер захваченного builtin, shadow
  core-узла, плюс существующий mounted-model); `cargo test --manifest-path
  crates/web/Cargo.toml` — 74 passed; `python3 scripts/conformance.py --dshr
  ./target/debug/dshr --node-pack ~/.dshr/runtimes` — 11/11, install=0 и
  mount=0 у всех, наборы инструментов/команд совпадают с базовой матрицей
  (регрессий нет).
- Остаток: mounted-model остаётся DSH-shaped событийным адаптером над
  `/v1/sessions` + SSE (не полный SlotMap DSH); два core-узла чата рендерит
  шелл, пока ячейка не затенена.

## Статус закрытия t4 (официальный shell по умолчанию, 17.12.2026)

Строка FP-2 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) и CF-5 закрыты треком t4.

- `/` и desktop отдают официальный React-shell (`next_shell::page` +
  `/next-runtime.js`/`/next.js`): `ui-layout`/`ui-sidebar`/`ui-workspace`/
  `ui-conversation`/`ui-chat` на реальных сессиях; chat/сессии/sidebar,
  approval/question, file viewer. Панели dshr Settings/Plugins/Market
  (`#dshr-official-toolbar`) используют серверные API; `#settings` открывает
  Settings (включая desktop-окно настроек).
- Leptos-шелл сохранён как fallback на `/legacy` (прежние потоки, plugin-кадры,
  owner-renderer/chain, ownerProps callbacks, store-seats, hoc); `/next` —
  alias официального shell и probe-режимы; `/conversation-probe` — probe.
- `plugin-smoke` проверяет официальный shell на default `/` (включая Settings и
  Plugins), legacy-потоки — на `/legacy`; `web-e2e` проверяет legacy на
  `/legacy`, а на default `/` — официальный shell, сессии/sidebar/composer,
  Settings, Plugins, Market (локальный индекс + preview) и `/#settings`;
  `cargo test -p dshr-server --test http` проверяет маршруты `/` и `/legacy`.
- Проверки: `plugin-smoke` — 163/163; `web-e2e` — 138/138;
  `cargo test --manifest-path crates/desktop/Cargo.toml` — 58 passed (55 unit + 3 integration);
  `cargo test -p dshr-server --test http` — 53 passed.
- Остаток: plugin-мост/owner-renderer/SlotMap живут в Leptos fallback `/legacy`;
  официальный shell предоставляет официальные слоты/owner-renderer, а
  dshr-специфичные панели — его расширения. Регрессии в default `/` не
  допускаются.

## Статус закрытия t12 (локаль plugin-фреймов и язык нативных окон, 17.12.2026)

Строки FP-8 и FP-13 из [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) закрыты.

- Plugin-фреймы: Leptos-шелл передаёт `host-state.language` = активный
  `ui.language` и перерассылает при смене в Settings; `ctx.locale` /
  `ctx.get('locale')` в `crates/cordis/src/client/bridge.js` отдают
  `{active, locale}`, поддерживают live-`subscribe`, `register`/`bind`/`t()`,
  fallback `en` для отсутствующих ключей и до первого контекста.
- Desktop: `ui_lang()` = `DSHR_DESKTOP_LANG` → `ui.language` из
  `<home>/config.yaml` → системная локаль; трей пересобирается live (~1 c),
  новые Settings/recovery окна используют новый язык.
- Проверки: bridge harness (locale-пробы); plugin-smoke — 166/166 (live смена
  языка в legacy Settings меняет `ctx.locale` plugin-фрейма); web-e2e —
  138/138 (live en→ru→en и ru-дом); desktop — 60 passed (57 unit + 3 integration); web crate — 74 passed.
- Остаток: серверные error-тексты остаются английскими (t7); уже открытое окно
  Settings desktop обновляется при повторном открытии/перезапуске.

## Статус закрытия t16 (plugin-кадры и слоты в официальном shell, 17.12.2026)

Остаток t4 закрыт: внешние Cordis client halves и их слоты монтируются в
официальном React shell на `/` и в desktop, Leptos `/legacy` остаётся fallback.

- `next.js`: registry-кадры всех `/v1/plugins/clients` (`shell=official`) и
  слот-кадры в официальном SlotCore через `scope.slots.inject`/`register`;
  bridge-хост обрабатывает `ready`/`slots`/`resize`/`error`/`action` (owner
  callbacks)/`store`/config-forms, рассылает `shell-context` (сессии, тема,
  `language`), `theme` и ownerProps.
- `bridge.js`: boundary перемонтируется при приходе `owner-props`, чтобы
  поздний owner-share не оставлял слот в ошибке.
- `GET /slot-catalog.json` (next_shell.rs/lib.rs) отдаёт каталог слотов для
  разделения standard/owner props.
- Проверки: plugin-smoke — 172/172 (внешний `@smoke/official-probe`:
  shell.overlay, ownerProps в sidebar.session.action, store-seat с
  персистентностью, owner-callback в conversation.chat.turnTail; реальные
  плагины в official-слотах); web-e2e — 139/139 (внешний
  `@web-e2e/official-probe` в shell.overlay на default `/`); `/legacy`,
  `/next`, `/conversation-probe`, CSP и панели Settings/Plugins/Market
  сохранены.
- Остаток t16 закрыт t18 (17.12.2026): chain-элекция, вложенные
  children/anchor-слоты и builtin-capture работают в official plugin host; см.
  раздел «Статус закрытия t18».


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
  `/legacy` и панели Settings/Plugins/Market без регрессий.
- Остаток: chain-слот с plugin-кандидатами при отказе всех кандидатов не
  подставляет stock fallback; `panel`/dshr-слоты без official region не
  рендерятся.
## Статус закрытия t15 (документация и итоговый отчёт, 18.12.2026)

t15 актуализировал документацию по результатам t2–t18 и полной верификации
t14: все 21 строка FP-1…FP-21 закрыты либо зафиксированы как решение
владельца/навсегда граница; открытых строк кода нет. Код t15 не менял.

| ID | Статус | Доказательство |
|---|---|---|
| FP-1…FP-14 | Закрыты | Статус-разделы t2/t3/t4/t5/t6/t7/t8/t9/t10/t11/t12/t13/t14/t16/t17/t18; FP-10 уточнён t17, FP-11 и FP-18 подтверждены t14 |
| FP-15…FP-17, FP-19, FP-20 | Решения владельца (OR-1, OR-3, OR-2) | Записаны в FULL-PARITY-PLAN §2 и профильных документах; тесты `dshr-config`/`plugin_index`/`reviews_federation`/`dshr-npm` подтверждают поведение |
| FP-21 | Навсегда граница (OR-6) | `LIMITATIONS` §2.2, `CONFIG`, `README`; `repo-hygiene` и `audit-unwraps` зелёные |
| B8 | Внешний остаток стенда | Windows Cordis AppContainer на QEMU/TCG: 30-с MCP timeout t14; прямой Node/Cordis запуск проверен; повтор на стабильной VM — platform-engineer/QA |
| Документы | Обновлены | FULL-PARITY-PLAN, COMPATIBILITY-GAPS, TECH-DEBT, PARITY, PLUGINS, LIMITATIONS, COMPATIBILITY, DESKTOP, SECURITY, README, C-FULL-ACCEPTANCE, ADR-040/042; итоговый отчёт [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md) |

Проверки t15: `python3 scripts/check-doc-pairs.py` (зелёный),
`python3 scripts/repo-hygiene.py --check` (clean),
`python3 scripts/audit-unwraps.py --check` (production=0).
Машиночитаемый отчёт t14 — [reports/full-parity-2026-12-18.json](reports/full-parity-2026-12-18.json)
(36 гейтов, 35 зелёных, 1 внешний блокер B8).

## Проверка реестра

Актуализировано t15 (18.12.2026). Проверяемость:

```bash
# двуязычная пара и ссылки
python3 scripts/check-doc-pairs.py
# гигиена репозитория
python3 scripts/repo-hygiene.py --check
# production panic sites
python3 scripts/audit-unwraps.py --check
# отсутствие устаревших утверждений в целевых документах
grep -nE "React 18\.3\.1|react-18\.3\.1|не вызывает .npm.|нет SSE|dlopen закрыт|своего npm-резолвера|падает на инициализации" docs/LIMITATIONS.md docs/PLUGINS.md docs/COMPATIBILITY.md docs/PARITY.md docs/DESKTOP.md docs/TECH-DEBT.md README.md
```

Критерии приёмки t15 выполнены: документация не противоречит коду и тестам,
все пункты [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) отмечены закрытыми или
обоснованными границами, doc-гейты зелёные; итоговый отчёт с доказательствами
и списком прогонов — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).

1. Каждая строка таблиц имеет владельца-трек (`t2`–`t18`) и проверяемый
   критерий готовности.
2. Покрыты все пункты аудита t1: C-full/design-system/React-контекст;
   host-сервисы/config-движок/thread-модель; pnpm-резолвер и lifecycle-скрипты;
   native addons; market (git-индексы, official bundles, safety);
   платформы/песочница/подпись; quality-настройки; i18n/скриншоты;
   web/desktop гейты; документация и финальная верификация.
3. Внешние блокеры вынесены в отдельную таблицу и привязаны к строкам;
   единственный внешний остаток — B8 (QEMU/TCG стенд Windows Cordis).
4. Реализованные пункты отмечены статус-разделами с доказательствами; открытых
   строк нет — B1/B2/B3/B4/B7 закрыты, B8 — внешний стенд.
