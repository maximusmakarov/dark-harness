Русский | [English](PARITY.en.md)

# Паритет с DSH Desktop (0.2.2-rc.3, `apps/desktop`)

Матрица пользовательских сценариев оригинала и `dshr`. Источники: официальный
upstream `deepseek-harness@39163dd` (0.2.2-rc.3, `apps/desktop`, `packages/client`),
reference-клон community-плагина `dsh-desktop@233b76c`, установленный DSH
0.2.2-rc.2 и собственные ADR. Статусы: ✅ есть, ⚠️ частично, ❌ нет,
⏸ сознательно отложено.

> **Пин обновлён 07.12.2026:** reference-клон поднят до
> `deepseek-harness@da0d984` (`0.2.3-alpha.4`) для perf-аудита
> ([PERF-PLAN](history/PERF-PLAN.md)). Эта матрица остаётся замороженной на
> `39163dd`/`0.2.2-rc.3`: переносить её на новый пин — отдельная задача
> паритета, а не часть ускорения harness.

## Desktop

| Сценарий оригинала | dshr | Статус |
|---|---|---|
| Первый запуск, профиль по умолчанию, настройка | авто-создание home/README/desktop-profile; окно Settings (Account + Server) с **Sign in with DeepSeek** или ручным токеном, `desktop.env 0600`; wizard'а бандлов нет | ✅ |
| Вход по аккаунту DeepSeek (browser PKCE) | **Sign in with DeepSeek**: `auth_init`/`auth_exchange` на `platform.deepseek.com` с PKCE S256, loopback callback, отмена и таймаут; токен — `desktop.env 0600`; автотест полного цикла против стаба платформы, живые `auth_init`/`auth_exchange` проверены | ✅ |
| Запуск с папкой (`dsh-desktop <folder>`, drag-and-drop) | аргумент, сохранённая `desktop-folder` и drag-and-drop папки на окно (рестарт с новым cwd) | ✅ |
| Профили: список в трее, переключение с рестартом, last-known-good | CLI `--profile`/`DSH_PROFILE`; трей: список, New profile…, переключение пишет `desktop-profile` и перезапускает shell | ✅ |
| Профиль как композиция бандлов/зависимостей/патчей | config-слои + `bundles` с `requires`/semver + bundle/profile `patches` + Cordis-sidecar | ⚠️ |
| Режимы окна (compatibility/extended/enhanced), материалы macOS | Compatibility/Enhanced/Extended: overlay title bar на macOS, frameless+кастомный titlebar на Linux/Windows; Material (macOS vibrancy) | ⚠️ |
| Локальный web-порт: random/фиксированный, LAN-подтверждение | трей Network: local/LAN с предупреждением, фиксированный/случайный порт; как в оригинале — без отдельного LAN-диалога подтверждения | ✅ |
| Трей: show/hide, profile, terminal, updates, quit; закрытие окна = hide | трей: show/hide, профили, браузер, терминал, диагностика, quit; close-to-tray | ⚠️ |
| Web UI: тема | light/dark через кнопку Theme, localStorage и `?theme=light`; live-тема для iframe-плагинов | ✅ |
| Web UI: настройки | экран Settings с сайдбаром Account / General / Agent presets / Connection / Quality / Models / Web search / Plugins. Models — порт React-секции (5 провайдеров, кастомный провайдер, модели в `<home>/models.yaml` с revision-fence, discovery, live apply/SSE, reasoning effort, onboarding, credentials 0600); Quality — merged-config (defaults → bundles → profile → user), `revision` + `expected_revision` (409), live-применение; General/Connection — тема, язык ru/en, доступ, сервер; Plugins — Installed, Built-in, Official bundles и Market (t12). Весь веб-UI локализован ru/en (shell, Models, Settings/Quality/Plugins/Market), язык переключается в Settings → General без перезагрузки | ✅ |
| Web UI: карточки инструментов и diff | карточка `tool_start` показывает сводку и превью изменений (`-old`/`+new` для `edit`, `+` для `write`, тело `apply_patch`), `tool_end` — результат | ✅ |
| Plugin market | Plugins UI: Market с format-1 индексами (http(s)/git+https/git+ssh/git+file), preview + подтверждение, фильтры/сортировки/пагинация/выбор версии, проверка `engines.dsh`, http-индексы только по opt-in; Official DSH bundles/recommendations (30 записей, 1 совместимая) с явной маркировкой; установленный менеджер, npm search/info, оценки/отзывы в home. Официального индекса DeepSeek и общей базы отзывов нет | ⚠️ |
| Плагины: `dsh plugin --profile add/remove/update`, рестарт | CLI add/remove/update/list/enable/disable + Web-менеджер (installed, toggle/remove/install) для активного профиля | ✅ |
| Терминал из трея с приватными shim'ами | terminal.sh с DSHR_HOME/профилем/PATH и shim `<home>/bin/dshr` | ✅ |
| Обновления: фоновая проверка, канал, installer, Linux → download page | проверка (уведомление), каналы Stable/Beta, пользовательские скачивание и установка: macOS zip, Windows `setup.exe` (`/S`), Linux `.deb` (`xdg-open`) или portable tar (helper), обязательный `SHA256SUMS`, опциональная подпись `SHA256SUMS.sig`/`DSHR_UPDATE_PUBLIC_KEY`; без авто-замены; ad-hoc; Developer ID/notarization не планируются (B2 снят) | ⚠️ |
| Recovery/safe mode: plugin management, rollback, switch profile, diagnostics | при сбое старта — recovery-окно (Retry/Safe mode/Diagnostics/Config/Disable+Enable всех plugins/по-плагинные Cordis/профили/Quit); safe-mode, last-known-good + Rollback profile | ⚠️ |
| `--export-diagnostics`: zip с логами, crash dumps, system-info | `--check`, `--export-diagnostics` (zip: логи, конфиг, system-info) | ✅ |
| Платформы: macOS/Windows installer, Linux deb/AppImage/tar.gz | macOS `.app` + DMG, Linux `.deb`/tar.gz и Windows zip + NSIS-инсталлятор в release CI; Authenticode — опционально при наличии секретов (B1 снят: не планируется, личное использование), Developer ID/notarization не планируются (B2 снят) | ⚠️ |
| Автообновление/подпись/notarization | stable/beta + установка macOS/Windows/Linux (setup.exe/`.deb`/portable tar, пользовательский запуск, SHA256SUMS/подпись); ad-hoc по умолчанию; Developer ID/notarization не планируются (B2 снят; пайплайн опционален), Windows Authenticode — опционально при `WINDOWS_CERTIFICATE` (B1 снят: не планируется, личное использование); пайплайны и dry-run опциональны | ⚠️ |

## Официальный `apps/desktop` (`0.2.2-rc.3`, `39163dd`)

Сверка поведения официальной Electron-оболочки с `dshr-desktop`. Рантайм
(bundled Node/pnpm, `app.asar`, runtime descriptor) не переносится — только
поведение; дистрибуция и обновления официальной оболочки отложены владельцем
16.11.2026.

| Поведение `apps/desktop` | `dshr-desktop` | Статус |
|---|---|---|
| Single-instance lock до чтения профиля, единоличное владение home | `desktop.lock` (exclusive; ожидание до 3 с для передачи при рестарте), второй запуск форвардит папку и выходит | ✅ |
| Login-shell environment (`-ilc env -0`, delimiters, таймаут) | `login_env.rs`: один прогон на процесс, `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` (1–2 147 483 647 мс, по умолчанию 10 000), фильтр probe/owned-переменных | ✅ |
| Bundled CLI launcher, работает при закрытом приложении | `<home>/bin/dshr` (+`.cmd`), трей «Install CLI command…» → `~/.local/bin/dshr`, чужая команда не перезаписывается | ✅ |
| Welcome: browser sign-in (PKCE) и API-key page | окно Settings с **Sign in with DeepSeek** (публичный OAuth `platform.deepseek.com`, PKCE S256) и ручным токеном/API-key; `desktop.env` 0600 | ✅ |
| NSIS-инсталлятор: локали, uninstall-data, restart-banner | per-user NSIS (`packaging/windows/dshr.nsi`): ru/en, ярлыки, HKCU-запись, опциональный user PATH, uninstaller не трогает `%USERPROFILE%\.dshr`; собирается в `release.yml` (джоб `desktop-windows`), CI проверяет тихую установку/удаление; uninstall-data-диалога и restart-banner нет; Authenticode опционален при `WINDOWS_CERTIFICATE`, иначе SmartScreen предупреждает (B1 снят: не планируется) — [WINDOWS.md](WINDOWS.md) | ⚠️ |
| Обновления: каналы, mandatory-policy, журнал, переиспользование блоков | Stable/Beta, скачивание с SHA256SUMS, установка macOS/Windows/Linux; mandatory-policy, журнал и переиспользование блоков не портированы | ⏸ отложено |
| Подпись: Windows EV, publisher | Windows-подпись не планируется (решение владельца 17.12.2026: SignPath Foundation отклонил заявку 16.12.2026, платная подписка/сертификат — личное использование, без подписи; B1 снят), пайплайн и dry-run (`test-sign-windows.ps1`) остаются опциональными; macOS Developer ID/notarization не планируются (ad-hoc, B2 снят) | ⚠️ |
| Recovery: журнал операций, backup patch, диагностический отчёт | recovery-окно (профили, плагины, safe mode), `--export-diagnostics` | ⚠️ |
| Browser guests и file-drag bridge | CUA через Chrome; drag-and-drop папки на окно | ⚠️ иначе |
| i18n оболочки (8 языков) и локализованные нативные меню | ru/en по `DSHR_DESKTOP_LANG` или системной локали на всех нативных поверхностях (трей, Settings, recovery, обновления, уведомления, ошибки), плюс весь веб-UI (shell, Models, Settings/Quality/Plugins/Market); 8 языков нет | ⚠️ |
| DevTools, About, нативные меню | трей: **About dshr** (версия/home/профиль/платформа) и **Developer tools** (Tauri devtools); нативных меню нет | ⚠️ |

## Host и инструменты

| Область | dshr | Статус |
|---|---|---|
| LLM-провайдеры, tool-loop, сессии, resume/fork/rewind, compaction | DeepSeek + OpenAI-совместимые | ✅ |
| Node-runtime для Cordis-sidecar | авто-провижининг запиненного Node 24.21.0 (macOS/Linux — `.tar.gz`, Windows — `.zip` с `node.exe`, с раунда 221), sha256, `DSHR_RUNTIME_AUTO=0`, fallback на PATH | ✅ |
| Инструменты fs/shell/search/todo/present/web | есть | ✅ |
| `apply_patch` (DSH-формат) | есть, multi-file add/update/delete/move | ✅ |
| LLM-заголовки сессий | `run`, HTTP server и TUI генерируют заголовок провайдером (DSH-промпт), fallback — первая строка | ✅ |
| Импорт сессий DSH v4 | `sessions import` / `--all` (zstd JSONL → наша модель, title/tool calls) | ✅ |
| `ask_user` | TUI, Web, ACP elicitation (при capability клиента); headless fail-closed | ✅ |
| persistent bash, diff-view | `bash` — persistent shell на Unix (cwd/env между вызовами, изоляция сессий); Windows stateless; TUI diff-детали | ✅ |
| MCP: stdio/HTTP, tools/resources/prompts/sampling, OAuth refresh, elicitation | elicitation в stdio, HTTP POST-SSE и фоновом GET-SSE | ✅ |
| ACP v1: сессии, permissions, fs, terminal, image/audio/resource, MCP | есть; `session/list`, `session/set_mode`, `session/close`, `session/resume` | ✅ |
| Плагины: WASM core/component, Ed25519, Cordis-sidecar | Cordis: audit-log, fs-гранты, hot reload (watcher + endpoint); клиентская половина — 38 официальных ui-пакетов (14 ядра + 24 feature; React 19.3.1), контракт 1.2, shell-context, SlotMap/owner-renderer/store-seats, conformance n=11; host-сервисы/config/thread — эквиваленты t5/t6; установка — собственный резолвер/CAS/lock, lifecycle policy, native addons opt-in; оставшиеся 36 reference-пакетов — решения владельца (23 equivalent-in-shell, 5 implemented-in-shell, 7 accepted-gap, 1 external-boundary AB-2), `/` и desktop — официальный React-shell (t4), Leptos — fallback `/legacy` | ⚠️ |
| Плагин-маркет/экосистема (official bundles, recommendations) | `GET /v1/plugins/official` и `/v1/plugins/recommendations` (30 записей, 1 совместимая; перепроверены 18.12.2026), установка совместимых через `plugin npm add`, несовместимые помечены reason/missing/owner; веб-UI секция Official DSH bundles с владельцем; отзывы — локальные + peer-to-peer федерация (`plugins.review_federation`) | ⚠️ |
| Субагенты, teams, workflows, schedules, jobs (durable), LSP, Office, CUA | есть | ✅ |
| Windows sandbox/network | AppContainer включён по умолчанию, fail-closed; сеть только deny — решение владельца (`--network allow` отклоняется, `ensure_network_supported`); CI гоняет argv/runtime-тесты и `the_helper_rejects_network_allow` | ✅ |
| i18n ru/en | TUI/CLI, справка и рантайм-сообщения ru/en; весь веб-UI ru/en (shell, Models, Settings/Quality/Plugins/Market), переключение живьём; desktop — ru/en; пользовательские ошибки сервера (HTTP/API, SSE хода, plugin/market) локализованы ru/en по `ui.language` с `code`/`message_key`; `DshrError`/`--json` — en по дизайну | ⚠️ |
| OTel, SDK, rate-limit, OpenAPI | есть | ✅ |

## Дистрибутивы и CI

| Пункт | dshr | Статус |
|---|---|---|
| Бинарные архивы 5 таргетов, SHA256SUMS, Ed25519, provenance | есть | ✅ |
| Homebrew: бинарная формула | binary + бутылки; `bottles-ghcr` публикует OCI в GHCR; реальный push и анонимный pull манифеста подтверждены в Actions | ✅ |
| Reproducible builds | архивы детерминированы; бинарь воспроизводим при том же toolchain с remap/SOURCE_DATE_EPOCH (проверено локально); cross-Linux может отличаться | ✅ |
| Desktop в release CI | macOS `.app`; Linux/Windows desktop-сборки и упаковка проверены в Actions (tar+deb, zip) | ✅ |
| Windows/Linux desktop packages | Linux tar.gz + `.deb`, Windows zip и NSIS-инсталлятор; сборка, упаковка и тихая установка/удаление проверены в release CI | ✅ |

## Приоритеты паритета

Актуально на 16.12.2026 (compat-hardening t2–t14; полный реестр — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md)).

- **P0/P1 закрыты:** трей/close-to-tray, профили, порт/LAN, drag-and-drop, диагностика,
  `apply_patch`, `ask_user`, обновления stable/beta, recovery-окно, first-run home,
  single-instance, login-shell env, CLI-launcher; plugin market получил format-1
  индексы (http(s)+git), preview/confirm, фильтры/сортировки/пагинацию/версии,
  официальные bundles/recommendations; Settings → Quality с merged-config и
  revision-fence; ACP compaction; web/desktop в clippy/fmt/CI; i18n ru/en для
  Settings/Quality/Plugins/Market и нативных окон desktop; скриншоты обновлены.
- **C-full закрыт в объёме local owner-scope parity (t8 16.12.2026, t2 17.12.2026):**
  38 официальных ui-пакетов (14 ядра + 24 feature; React 19.3.1), контракт 1.2,
  shell-context v1, SlotMap/owner-renderer/store-seats/`hoc`, официальный shell — штатный на `/` и в desktop (t4), Leptos — fallback `/legacy`;
  conformance n=11. Принятые границы: оставшиеся 36 reference-пакетов — решения
  владельца (23 equivalent-in-shell, 5 implemented-in-shell, 7 accepted-gap, 1 external-boundary AB-2),
  builtin-capture реализован (t3), golden-diff — ручной; `crates/server/assets/vendor/decisions.json`.
- **Host/config/thread:** эквиваленты t5/t6 (`sandboxPolicy`/`spillStore`/`configEditor`
  с мутирующими операциями, слоями, ревизиями и миграциями profile-документа,
  settings schema/layers/revision/provenance, `pluginManager` BundleInfo, lineage +
  `turnOutline`, произвольный реестр projection units, persisted cache,
  event-log/thread RPC и синхронный `onChanged`); границы — pnpm-менеджер,
  per-agent skills, один модуль на sidecar в profile-движке.
- **Установка плагинов:** собственный pnpm-совместимый резолвер с CAS/lock/offline,
  npm-алиасами, `workspace:`, `file:`/`.tgz`, git (включая транзитивные), lifecycle
  policy `build-policy.json`, native addons opt-in; legacy npm — только URL-тарболы
  и root `workspace:`.
- **Осталось/вне объёма:** официального индекса DSH и центрального сервиса отзывов
  нет (есть peer-to-peer федерация); подпись Windows/Apple не планируется (решения владельца), специализированные
  хосты — B7 (закрыты VM-отчётами 17.12.2026); MCP/Cordis-sidecar в платформенной песочнице по умолчанию (t9; остаточные границы — Windows deny-only и read-scope t10); WASM без отзыва ключей/CT; серверные
  error-тексты локализованы ru/en (t7), plugin-frame локаль следует `ui.language` (t12); `DshrError`/`--json` — английские машинные форматы.

## Проверка (16.11.2026)

- `cargo build --release --workspace --locked` и `cargo deny check` — чисто.
- `cargo test --workspace`: **658 passed + 2 ignored, 0 failed** (10.12.2026);
  desktop 53 (50 unit + 3 integration); web-крейт 65 unit; web-e2e 107 проверок.
  Прежние 376/38/11/425 были верны на 16.11.2026; цифры синхронизированы
  10.12.2026 вместе с README (см. «Слабые стороны» в TECH-DEBT).
  К прежним 21 desktop-тестам добавлены single-instance lock, форвард папки и
  передача между поколениями, парсер login-shell env, таймаут, CLI-шим и ссылка
  в `~/.local/bin`, а также `tests/single_instance.rs` — второй запуск бинаря под
  чужим lock (с папкой и без) и отказ до старта Tauri. Web-тесты покрывают
  затенение встроенного рендера ядра (C5.1) и fallback упавшего рендерера
  (C5.2).
- `scripts/check-reproducible.sh`: два независимых билда дали одинаковый sha256
  (`abdca627…`).
- `dshr-desktop --check` живьём: `desktop check ok`, в `desktop.log` —
  `login shell environment: 54 variables from /bin/zsh`.
- `package-desktop.sh` + `package-dmg.sh`: `.app` проходит `codesign --verify`,
  DMG собран (UDZO); установочный/архивный dry-run проверен ранее.
- Headless Chrome: light-тема, версия, Plugins; `/v1/tools`, `/v1/plugins/catalog`,
  `/v1/plugins/ratings` отвечают.
- Браузерный e2e (`scripts/web-e2e.py`, stdlib CDP): «New session» → промпт →
  модалка approval для `bash` → Allow → выполнение → стрим ответа → карточка
  инструмента → файл реально записан → сессия в журнале; 18 проверок (второй ход
  с `edit`/diff, настройки провайдера, turn ordinal и смонтированные регионы),
  джоба `web-e2e` в CI. Чистый прогон 16.11.2026 — **18/18**; ранее в песочнице
  агента было 17/18, потому что `bash`-инструмент не мог вложить seatbelt
  (`sandbox-exec: Operation not permitted`) — ограничение окружения, а не кода.
  Для таких окружений остаётся opt-in `DSHR_E2E_DANGER=1` (danger-full-access),
  но он меняет approval-сценарий и гейт не заменяет.
- Linux/Windows desktop: [run 43591784883](https://github.com/maximusmakarov/dark-harness/actions/runs/43591784883)
  — обе сборки и упаковка успешны; `.deb` проверен `dpkg-deb --info`.
- Cordis hot reload проверен на живом `serve`: правка entry перезагружает плагин
  (генерация 1→2), добавление/удаление плагина в `profile.yaml` стартует/останавливает
  sidecar, `POST /v1/plugins/reload` отвечает, `GET /v1/plugins/status` отражает
  состояние; `/v1/plugins/installed` следует за супервизором.
- Клиентская половина: `python3 scripts/plugin-smoke.py` — 97
  проверок в headless Chrome: eager registry-кадры всех половин, монтаж слота в
  регион по таблице `slot key → регион` (31 регион), fallback незнакомого имени
  в панель, `context` повторяющихся регионов, адресный `resize`, live-тема,
  `ctx.action` (`close`/`reload`/`compose`/`notify` и отказ для неизвестного),
  открытие/закрытие диалогов монтирует/снимает их регионы, многофайловый
  capability-бандл и module-table бандл рендерятся, reload поднимает версию всех
  фреймов плагина; plugin-shipped runtime (`dsh.client.runtime`) обнаруживается
  в `/v1/plugins/clients`, host-страница исполняет его до бандла, а
  module-table бандл резолвит `require` из `window.__DSHR_MODULES__` и рендерит
  свой mini-framework; PoC тира B: `host_modules` виден в `/v1/plugins/clients`,
  `/v1/runtime/react-19.3.1.js` отдаётся с immutable-кэшем, opt-in host-страница
  ссылается на рантайм и не встраивает React, а smoke-фикстура `hosted` без React
  в бандле рендерит реальный интерактивный React-компонент (`useState`) из общего
  рантайма (React 19.3.1 PoC раунда 77 — отдельно, вручную); C-lite (раунд 79):
  React-компонент слота рендерится через `ctx.slots.register(entry, Component)`,
  hooks-фикстура получает `useTheme()`/`useSession()`/`useSessions()`/`wide` из
  `host-state` и `ctx.get('sessions')`, ui-kit-фикстура берёт
  `@deepseek-ai/dsh-client-ui-primitives` из общего рантайма, а реальный плагин
  `@kt11/dsh-deepseek-balance@0.2.1` рендерит карточку в
  `sidebar.footer.action`, вставляет свой CSS и открывает popup; раунд 80:
  `dsh-remote@1.1.2` обнаруживается в `/v1/plugins/clients` (с
  примитивами в `host_modules`), его registry-кадр активируется без ошибок при
  отсутствии опциональных сервисов, а React-слот `conversation.session.header.actions`
  монтируется в регион `conversation.header`; раунд 81 (C-lite n=4):
  `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` рендерит плавающий бейдж в
  `shell.overlay` (`t()` из `ctx.locale.register`, `ctx.interval`), а
  `dsh-genui@0.3.3` — тумблер GenUI в `conversation.input.left` с keyed-слотом
  `conversation.chat.node` (принимаются типы `React.memo`/`forwardRef`; общий
  рантайм-артефакт — 149 442 байта с шимом из 7 примитивов); раунд 82 (C-lite
  n=6): `dsh-session-superagent@0.10.12` монтирует composer dock в регион
  `composer.actions`, а `dsh-mnemon@0.5.46` (крупный multi-region) активируется,
  публикует слоты и сверяет собственные shadow-регистрации через
  `ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`; раунд 83 (C-lite n=9):
  `dsh-plugin-market@1.2.2` монтирует кадр в регион `sidebar.footer`,
  `dsh-plugin-codegraph-panel@0.6.5` публикует панель `settings.section`, а
  `@goodandready/dsh-plugin-notify@0.4.9` — строки `plugins.item`/
  `plugins.row.config`; все три активируются и публикуют слоты; раунд 84 (C1):
  реальная host-половина `@kt11/dsh-deepseek-balance` больше не застаблена, и
  из кадра плагина проверено, что её маршруты проксируются: `/dsh-balance/deepseek`
  → `500 {ok:false, code:"not-configured"}` (без ключа), `/dsh-usage/sessions?tz=UTC`
  → `200` с JSON и массивом `sessions`, неизвестный путь → dshr 404; серверный
  integration test `proxies_plugin_host_routes` покрывает GET/query/POST/OPTIONS/
  404/reserved-префиксы и снятие маршрутов при остановке плагина, а
  `plain_frames_stay_network_free` — что кадры без `host_modules` остаются с
  `connect-src 'none'`; раунд 85 (C2): дерево всех смоделированных примитивов
  рендерится в host-React кадре (12 текстовых маркеров, портальные
  Menu/Modal/Toast), а реальные вклады `dsh-plugin-notify`/`dsh-mnemon`
  монтируются в диалоге Plugins без `__DSHR_LAST_ERROR__`; conformance n=11 —
  `dsh-plugin-debugging@0.8.1` и `dsh-plugin-studio@0.3.1` активируются без
  ошибок, их settings-UI оставался инертным без host-сервисов
  `pluginManager`/settings до C1.2; общий рантайм-артефакт раунда 85 вырос до 176 725 байт (React + ReactDOM UMD + `bootstrap.js`
  + `primitives.js` с 30+ экспортами); раунд 86 (хардненинг C1): server
  integration tests покрывают prefix-маршруты (`/probe-prefix`, `/probe-prefix/a/b`),
  per-plugin `routes` в `GET /v1/plugins/status`, отсутствие MCP-псевдо-инструментов
  в `tools` и loopback-only политику (`0.0.0.0:0` без флага → 403, с
  `allow_plugin_routes_lan` → 200), smoke раунда 86 остался 79/79 (проверки не
  менялись); раунд 87 (C1.1) добавил проверку моста: smoke опрашивает
  `/dsh-usage/sessions?tz=UTC` из кадра реального balance-плагина и требует
  `sessions` ≥ 1 и totals — всего 80/80; раунд 89 (C1.2) добавил две проверки
  рендера реальных settings-UI: кадр `dsh-plugin-studio` в
  `settings.plugins.tab` внутри диалога Settings рендерит вкладки через
  seat-`inject` (и его собственный CSS), а карточка `dsh-plugin-debugging` в
  `plugins.bundle.config` рендерится, переключается и сохраняется через
  `configForms` — всего 82/82. Раунд 91 (C1.3) новых smoke-проверок не
  добавлял (набор остаётся 82/82; synthetic-фикстуры дополнены обязательным
  `key` для keyed-слотов, словарь — 124 ключа включая 2 legacy), а bridge
  harness вырос до **98** (+8: undeclared/keyed/chain/duplicate throws, single
  shadowing, catalog standard kit, ownerProps, plain values). Раунд 92 (C1.4)
  добавил 4 проверки контракта `configForms` (форма-контракт, стабильный
  snapshot, set с числовой ревизией, unset) — bridge harness **102**; smoke
  остался 82/82, а server `plugins_live` расширен правилами duplicate-route и
  trailing-slash. Раунд 93 (C2.1) новых проверок не добавлял: smoke остаётся
  82/82 (два зелёных прогона подряд), но C2-probe усилен до структурных
  проверок reference-контрактов — `role=switch` с `aria-label`, `data-tone`,
  `tablist`-табы, число `svg` (иконки инлайнены, а не спрайтом),
  `label.dshr-checkbox`, `textContent` у `[data-path-label]`; synthetic-фикстуры
  приведены к reference-контрактам (`StateDot state:"done"`, `Tooltip` с
  element-child), bridge harness 102, cordis lib 26, server `plugins_live` 16,
  workspace 366 passed + 3 ignored (desktop 21, итого 387), web-e2e 16/16;
  общий рантайм-артефакт на конец раунда 93 вырос до **375 894 байт** (React + ReactDOM UMD + `bootstrap.js` + портированный `primitives.js` с атомами и 204 иконками), раунд 94 (C2.2) — полный reference-порт `Tooltip` (placement-engine, `ShortcutKeys`, `input-modality`; smoke остаётся 82/82) — довёл его до **387 613 байт**, а раунд 95 (C2.3) — ядро `Menu`/`MenuItemButton` по reference-ядру (smoke остаётся 82/82) — до **405 323 байт**, а раунд 96 (C2.4) — reference submenu page-layout, 200-мс hover grace и `MenuGroup`/`observeStickyMenuGroups` (smoke остаётся 82/82; C2-probe рендерит `MenuGroup` и submenu-родителя и требует `menuRows >= 3`) — до **415 972 байт**, а раунд 97 (C2.5) — reference `JsonBlock` и dependency-free GFM-подмножество `MarkdownText` (smoke остаётся 82/82; C2-probe рендерит `MarkdownText` и `JsonBlock` и проверяет DOM/текст) — до **424 801 байта**, а раунды 98–101 (C2.6 submenu-механика, C3.1 store-seats, C1.5 fallback-маршруты и ownerProps-plumbing; smoke остаётся 82/82 с добавленным store-engine check, bridge harness 105, server `plugins_live` 17) — до **430 139 байт**, а раунд 102 (C4.1: chat/turn-модель шелла, реальные owner shares трёх render-сайтов и chain-элекция по `select(ownerProps)`; smoke 82/82, bridge harness **107**, web-e2e **18/18**, server `plugins_live` 17) — артефакт не менял (те же **430 139 байт**).
- Server `plugins_live`: 17 (+2: `internal_session_snapshot_feeds_the_host_bridge` —
  снимок сессий с usage-полями, 401 при неверном токене и 404 без него;
  `proxies_the_plugin_fallback_seat` — fallback-маршрут отвечает на
  не-зарезервированный путь, reserved-путь в fallback не уходит; frame-config
  тест проверяет `ownerProps` и отклонение не-объекта;
  `plugin_routes_are_loopback_only_unless_opted_in`; `proxies_plugin_host_routes`
  расширен prefix/status/meta-tools, а раунд 92 (C1.4) — ещё и правилами
  duplicate-route (`/probe-route` бросает) и отклонения trailing-slash).
- Replica-оценка клиентской половины (`replica-diff`): 98.1/100, must 13/13 —
  `docs/replica/client-half-parity.md` (три добавленные could-строки про
  plugin-shipped runtime, shared host module table и C-lite React-компоненты —
  dshr-дополнения вне скоринга; раунд 80 расширил строку C-lite сервисами моста
  и conformance n=2, раунд 81 — доработками React-контракта и conformance n=4,
  раунд 82 — conformance n=6, раунд 83 — conformance n=9, раунд 84 — C1
  host-маршрутами, раунд 85 — C2 (30+ экспортов design-system шима и
  conformance n=11), раунд 86 — хардненингом C1 (prefix-маршруты, `routes` в
  статусе, фильтр MCP-псевдо-инструментов, loopback-only политика), раунд 87 —
  мостом `sessions`/`sessionProjections` (C1.1, снимок сервера), а раунд 89 —
  C1.2 (seat-`inject`, Cordis-генераторы, `configForms` и оживший settings-UI
  studio/debugging) — та же строка, новых скоринговых строк не добавлено;
  раунд 91 — C1.3 (сгенерированный каталог слотов DSH + SlotMap-регистрация:
  kinds/scopes/standard-kit, undeclared/keyed/chain/duplicate, winners,
  children/deferred inject), а раунд 92 — C1.4 (host-сервисы `webServer`/
  `ctx.baseUrl`/`configForms` по reference-контракту), а раунд 93 — C2.1
  (атомы design-system и все 204 иконки портированы из reference), а раунд 94 —
  C2.2 (полный reference-порт `Tooltip`: placement-engine, `ShortcutKeys`,
  `input-modality`), а раунд 95 — C2.3 (ядро `Menu`/`MenuItemButton` по
  reference: ряды/selection/aria, клавиатурный walk, one-level submenu,
  dismissal), а раунд 96 — C2.4 (reference submenu page-layout: single-page
  back-row, 200-мс hover grace, `MenuGroup`/`observeStickyMenuGroups`), а раунд 102 — C4.1
  (chat/turn-модель шелла, реальные owner shares и chain-элекция по
  `select(ownerProps)`)
  расширили ту же строку — additions остаются `original=no`,
  знаменатель не растёт;
  арифметика та же:
  must 13 × 3 = 39, should 6 × 2 = 12, should partial 1 × 2 × ½ = 1,
  could 1 × 1 = 1 → 39 + 12 + 1 + 1 = 53 из 54 = 98.15 → 98.1).
- Формализация: `./formal/run_tlc.sh` — 3 модели / 5 конфигов TLC без нарушений
  (`CordisSupervisor` safety+liveness, `ClientAssets`, `ApprovalGate` safety+liveness);
  модели и абстракции — `docs/formal/README.md`.
- Каталог тест-кейсов `docs/testing/test-cases.md`: ~150 кейсов с ID, уровнями,
  привязкой к инвариантам TLA+ и статусами; baseline покрытия —
  `cargo llvm-cov --workspace --summary-only`: 72.9% строк (66.9% функций).

## Итог 101 раунда и состояние на 18.12.2026

Раунды 1–101 (исторический контекст) закрыли desktop, plugins, host, дистрибутивы и
client-мост; свежие изменения и текущее состояние — в [ROUNDS.md](history/ROUNDS.md),
[TECH-DEBT.md](TECH-DEBT.md) и [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md).

Состояние на 18.12.2026 (compat-hardening и full-parity-hardening t2–t18, документация t15):

- plugin market: format-1 индексы (http(s)+git+https/git+ssh/git+file), preview +
  подтверждение, фильтры/сортировки/пагинация/версии/`engines.dsh`; официальные
  bundles/recommendations (30, совместима 1); 22 проверки Market в web-e2e;
- client runtime: C-full закрыт в объёме local owner-scope parity (38 официальных
  ui-пакетов: 14 ядра + 24 feature, React 19.3.1, контракт 1.2, shell-context,
  SlotMap/owner-renderer, conformance n=11; официальный React-shell — штатный на
  `/` и в desktop (t4), plugin-кадры/слоты (t16), chain/anchor/builtin-capture
  (t18); Leptos — fallback `/legacy`; принятые границы — 36 reference-пакетов
  с решениями владельца, golden-diff ручной);
- host/config/thread: эквиваленты t5/t6 с границами (см. TECH-DEBT/COMPATIBILITY-GAPS);
- установка: собственный pnpm-совместимый резолвер/CAS/lock, npm-алиасы,
  `workspace:`/`file:`/`link:`/`.tgz`/git и транзитивные git-зависимости,
  lifecycle policy (opt-in), native addons opt-in; pnpm-менеджер upstream не
  портирован (CLI-эквивалент);
- платформы/подпись: Windows network deny-only, Linux ABI v3 (+ `ioctl` на ABI v5+),
  read-scope t10 (`protected` по умолчанию, подтверждено t14), Windows Authenticode не планируется (B1 снят), macOS ad-hoc (Developer ID/notarization
  не планируются, B2 снят), Windows GUI-smoke автоматизирован (VM-отчёт), специализированные хосты (B7 закрыт VM-отчётами);
- quality: merged-config, revision-fence, ACP compaction;
- i18n: ru/en для Settings/Quality/Plugins/Market и desktop-окон, скриншоты
  обновлены; shell веб-UI полностью ru/en (ShellLabels, live-переключение).

Вне объёма/принятые границы: pnpm upstream, per-agent
skills,
нативный OS-пикер, `dsh.client.external`, отзыв ключей/CT
WASM, остаточные границы MCP/Cordis-песочницы (read-scope t10, Windows deny-only), 29 официальных bundles
с `owner` и остаточные границы plugin-хоста (t18). Полный список с владельцами — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md) и [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md);
итоговый отчёт — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).

## Известные блокеры

- **B1 — Windows Authenticode:** снят решением владельца 17.12.2026: SignPath
  Foundation отклонил заявку 16.12.2026 (недостаточно публичной узнаваемости),
  платная подписка/сертификат для личного использования не планируются; артефакты
  остаются без подписи, SmartScreen предупреждает — целостность проверяется по
  `SHA256SUMS`, provenance или сборкой из исходников. Пайплайн (`WINDOWS_CERTIFICATE`/
  пароль, `sign-windows.ps1`, `package-windows.ps1`, `release.yml`, dry-run
  `test-sign-windows.ps1`) остаётся опциональным ([SIGNING.md](SIGNING.md), [WINDOWS.md](WINDOWS.md)).
- **B2 — Apple Developer ID/notarization:** снят решением владельца 17.12.2026:
  Developer ID/notarization не планируются, продукт для личного использования,
  подпись ad-hoc; пайплайн (`APPLE_*`/`DSHR_CODESIGN_IDENTITY`,
  `notarize-app.sh --dry-run`, `test-signing.sh` в macOS-CI) остаётся
  опциональным на случай смены решения.
- **B3 — Windows GUI-стенд:** закрыт 17.12.2026: `scripts/windows-gui-smoke.ps1`
  (WebView2/CDP), CI-джоба `windows-gui`, отчёт с Windows 11 VM
  (`docs/reports/windows-gui-smoke-2026-12-17.json`, 7/7); иконка трея и визуальные
  детали — ручной чек-лист в WINDOWS.md.
- **B4 — центральная база отзывов market:** закрыто федерацией 17.12.2026:
  `GET /v1/plugins/reviews/federation` + `plugins.review_federation.sources`
  (peer-to-peer, без центрального сервиса).
- **B7 — специализированные ОС-хосты:** закрыт 17.12.2026: Windows live-проверка
  (AppContainer, сеть, read-only) — `docs/reports/windows-live-2026-12-17.json`;
  Linux ABI v5 `ioctl` проверен на Linux 7.0.0 VM (Landlock ABI v8, тест
  `landlock_v5_denies_ioctl_on_device_outside_workspace`); на ABI v3/v4 `ioctl` —
  задокументированная граница (см. TECH-DEBT).
- **GHCR-бутылки:** закрыто на `v0.1.0` — tap `maximusmakarov/homebrew-dshr`, бутылки из
  GHCR анонимно; требуется `brew trust maximusmakarov/dshr` (Homebrew 7).
- **Desktop CI/brew:** release-джобы выполняются только на теге; локально — dry-run.

Полный реестр с критериями и привязкой к строкам — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md).
