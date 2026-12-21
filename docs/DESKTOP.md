Русский | [English](DESKTOP.en.md)

# Desktop

## Текущий вид (18.12.2026)

Desktop-оболочка запускает локальный `dshr serve` и открывает тот же Web UI:
DSH-подобный sidebar, Settings с секциями Account/General/Agent presets/Connection/
Quality/Models/Web search/Plugins (включая Market и Official DSH bundles), Plugins
page, composer modes и access chip. Весь веб-UI (оболочка, Models,
Settings/Quality/Plugins/Market, ошибки) и нативные окна локализованы ru/en; язык
веб-UI переключается в Settings → General без перезагрузки. Окно — 1280×860 (min 720×480); транспорт — тот же HTTP/SSE, без
нативных API в странице.

![desktop](screenshots/ui/dshr-desktop-1280-dark.png)

Сборка и запуск:

```sh
trunk build --release --manifest-path crates/web/Cargo.toml  # from crates/web
scripts/package-desktop.sh 0.1.0
open dist/dshr.app
```

`scripts/package-desktop.sh` кладёт в bundle оба бинаря (`dshr-desktop` и
`dshr serve`), поэтому встроенный сервер отдаёт актуальный `crates/web/dist`.
Full access в access-меню открывается после DSH-style risk gate (checkbox +
disabled confirm). Встроенный сервер по умолчанию работает в
`workspace-write`; read-only сервер пункт отключает.

**Интерактивная macOS-проверка (19.12.2026):** CUA-прогон debug-сборки в
чистом temp `DSH_HOME` — 15/15 проверок: RU/EN onboarding, живое
переключение `ui.language` в Settings, RU Settings/Plugins/Market, access
chip, Full access risk gate + ack + persistent banner и возврат. Проверка
нашла macOS-краш при возврате языка на русский (tray-refresh из фонового
потока); после `run_on_main_thread` фикса повторный RU→EN→RU проходит без
краша. Подробности — [macos-gui-2026-12-19.md](reports/macos-gui-2026-12-19.md).

## Самодостаточное приложение (по умолчанию)

Как официальный DSH Desktop, `dshr-desktop` по умолчанию **самодостаточен**: при
запуске он поднимает встроенный `dshr serve` на loopback-порту со свежим
bearer-токеном, дожидается `/v1/health` и открывает UI в системном webview.
Отдельный сервер запускать не нужно; при выходе сервер останавливается.

Настройки — в окне **Settings** (трей → **Settings…**). Само оно на первом
запуске больше не открывается: приложение всегда открывает `/`, а onboarding на
`/` показывается по серверному `GET /v1/setup` (`needs_provider`). Нативное
окно Settings остаётся для привилегированных действий (провайдер и ключ,
OAuth-вход, сервер, обновления):

| Где | Секции | Куда сохраняется |
|---|---|---|
| Окно десктопа (трей → Settings…) — **одна страница в официальном design-system**: карточки-провайдеры с точкой состояния, редактор с API-ключом (маска + показ), base URL, модель и сервер; см. скриншоты ниже | `<home>/desktop.env` (0600) и `<home>/desktop-server.json` (0600) | ✅ |
| Веб-UI приложения — экран Settings с **сайдбаром секций** (Account / General / Agent presets / Connection / Quality / Models / Web search / Plugins); открывается кнопкой **Open app settings** в окне десктопа, трей → Settings → Open app settings) | **Quality** (лимиты шагов/токенов, output limit, компакция, эффективный reasoning effort, найденные AGENTS.md и skills; применяется со следующего хода), **Agent presets** (пресет по умолчанию), **Models** (каталог провайдеров, профиль, список моделей, активный маршрут), **Web search** (Brave key), **Plugins** (список Cordis-плагинов с переключателями) | `config.yaml` + `<home>/models.yaml` — через `/v1/config/model`, `/v1/config/quality`, `/v1/config/providers`, `/v1/config/search`, `/v1/plugins/*` |

Кнопка **Save and restart** валидирует поля (схема URL, `http(s)`), для attach
проверяет `/v1/health`, пишет файлы и перезапускает оболочку. Пустое поле токена
оставляет ранее записанный секрет.

Провайдер и модель больше не передаются флагами `--provider/--model`: их читает
`config.yaml` (секция `model`). Нативное окно Settings и веб-UI **Models** пишут
в один и тот же user-слой `config.yaml`, поэтому выбор не перетирается после
перезапуска; `desktop.env` хранит только креденшелы, а старые ключи
`DSHR_DESKTOP_PROVIDER/MODEL` мигрируются в `config.yaml` при старте.

### Оформление Settings

Окно собрано из **официальных** стилей: токены `design-platform.css` и
`base.css` (радиусы, шрифты) и классы `ModelsSection.module.css`
(`rowCard`/`credentialDot`/`editor`/`field`/`keyInput`) из
`@deepseek-ai/dsh-client-ui-theme` и `dsh-client-ui-settings-models` 0.2.2-rc.3,
взятые из установленного приложения без правок. Поэтому карточки, отступы,
точки состояния, кнопки и поле ключа совпадают с оригиналом, а не имитируют его.

![Settings](../docs/screenshots/desktop-settings.png)
![Settings, редактор провайдера](../docs/screenshots/desktop-settings-editor.png)

### Отмена и таймаут входа

Ожидание подтверждения в браузере ограничено `DSHR_DESKTOP_LOGIN_TIMEOUT_SECS`
(5–3600, по умолчанию 600); кнопка **Cancel sign-in** в Settings выставляет
флаг, и цикл ожидания завершается с сообщением `sign-in cancelled`. Оба пути
покрыты тестами вместе с полным round-trip против стаба платформы.

### Sign in with DeepSeek

Кнопка **Sign in with DeepSeek** запускает тот же браузерный OAuth, что и
официальный клиент (`@deepseek-ai/dsh-deepseek-account` 0.2.2-rc.3):

1. локальный callback-сервер на `127.0.0.1:<порт>/oauth/callback`, PKCE S256 и
   случайный `state`;
2. `POST https://platform.deepseek.com/auth-api/v0/dsh/auth_init` с пятью
   заголовками `x-client-*` (`bundle-id` пустой, `platform: desktop-mac`,
   `version`, `locale: en_US`, `timezone-offset`) и
   `login_source: "desktop"`;
3. системный браузер открывает выданный `authorize_url`, пользователь
   подтверждает вход;
4. платформа редиректит на callback с `code`, приложение проверяет `state` и
   делает `POST .../auth_exchange` (`code`, `code_verifier`, `redirect_uri`,
   `device_id`, `device_model`, `os_version`);
5. полученный grant сохраняется как `DSH_DEEPSEEK_TOKEN` в `desktop.env` (0600),
   после чего shell перезапускается.

Проверено 14.12.2026 на живом аккаунте: `auth_init` → подтверждение в
браузере Chrome → callback на loopback → `auth_exchange` вернул `token`.
Полученный `DSH_DEEPSEEK_TOKEN` проверен запросом к
`https://api.deepseek.com/anthropic/v1/messages` (HTTP 200, модель
`deepseek-flash`) и полным прогоном `dshr run` с провайдером
`deepseek-account` (`exit 0`, ответ модели получен). Round-trip против
локального стаба платформы остаётся тестом
`full_sign_in_round_trip_against_a_stub_platform`.

Альтернатива — вставить account token или API key вручную (ключи берутся на
[platform.deepseek.com](https://platform.deepseek.com/api_keys)).

## Attach-режим (опция)

Если нужно подключиться к уже работающему `dshr serve` (свой или удалённый),
выберите «Attach to a running dshr serve» в Settings и укажите URL/токен.
Приложение тогда ничего не запускает и не останавливает; провайдер/аккаунт —
забота того сервера. Файл `<home>/desktop-server.json`:

```json
{"mode": "attach", "url": "http://127.0.0.1:4317", "token": "…"}
```

Переменные окружения переопределяют файл: `DSHR_DESKTOP_SERVER_URL`,
`DSHR_DESKTOP_TOKEN`. Проверка без окна: `./target/release/dshr-desktop --check`.

## Принудительный локальный режим

`DSHR_DESKTOP_LOCAL=1` или флаг `--local` форсируют встроенный сервер, даже если
в `desktop-server.json` записан attach-URL (удобно для CI и отладки).

## Tauri (реализовано)

`crates/desktop` — тонкая Tauri v2-оболочка. Она не добавляет второй протокол и
не отдаёт нативные API в страницу: открывает Web UI (официальный React shell на `/`,
Leptos — fallback `/legacy`) в системном webview (в локальном режиме — на
поднятом ею loopback-сервере). Токен подставляется в URL
(`?token=…`) и сохраняется в `localStorage`.

```sh
CARGO_TARGET_DIR=target cargo build --release --manifest-path crates/desktop/Cargo.toml
./target/release/dshr-desktop
# headless-проверка без окна:
./target/release/dshr-desktop --check
```

Крейт вынесен из workspace (как `crates/web`), чтобы Tauri/WebKit не попадали в
Linux-CI; на macOS его тесты запускаются отдельным шагом CI.

`DSHR_BIN` задаёт путь к `dshr`, иначе берётся соседний бинарь или `PATH`;
`DSH_HOME` задаёт home, `DSHR_DESKTOP_PORT` — фиксированный порт (0 = случайный),
а первый позиционный аргумент — папка workspace (cwd сервера). Папку проекта можно выбрать в сайдбаре (**Workspaces**, `+` или иконка папки
в правом нижнем углу; в диалоге есть и дерево каталогов (Home раскрыт, корень `/` рядом), и поле пути), в трее (**Open project folder…**), в окне Settings
(трей → Settings… → **Project folder** → **Choose…**) или перетащить папку на
окно: выбор сохраняется в `<home>/desktop-folder`, сервер
перезапускается с этим cwd, и новые сессии создаются в нём. Каждая сессия
помнит свой `cwd`; при открытии старой сессии инструменты выполняются в её
папке, а не в текущей папке запуска (см. `docs/SERVER.md`).
Закрытие окна скрывает его в трей, а Quit завершает сервер.

Один экземпляр: `<home>/desktop.lock` берётся эксклюзивно на всё время работы.
Второй запуск печатает, что приложение уже работает, передаёт папку из argv
через `<home>/desktop-pending-folder` и выходит; запущенный shell подхватывает
её и перезапускает сервер. При рестарте из трея новый процесс ждёт lock до 3 с,
поэтому передача между поколениями не теряется.

Окружение логин-шелла: GUI-запуск на macOS/Linux не читает `~/.zshrc`, и ключи
провайдера оттуда не видны. Первый старт сервера один раз выполняет
`<login shell> -ilc 'env -0'` (между delimiters, stderr в null, таймаут
`DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS`, по умолчанию 10 000 мс, 1–2 147 483 647)
и передаёт окружение дочернему `dshr serve`. `PWD`/`OLDPWD`/`SHLVL`/`_`,
probe-переменные и имена, которыми владеет оболочка (`DSHR_*`, `TAURI_*`,
`DSH_HOME`), не переопределяются; Windows шаг пропускает — окружение там уже
приходит из реестра.

CLI: `<home>/bin/dshr` (и `dshr.cmd` на Windows) — launcher, запускающий `dshr`
из бандла с `--home` и активным профилем; он работает и при закрытом
приложении, а при старте перезаписывается, поэтому переезд бандла
подхватывается. Трей **Install CLI command…** дополнительно линкует его в
`~/.local/bin/dshr`, не перезаписывая чужую команду.

Язык оболочки (FP-13, t12 17.12.2026): `DSHR_DESKTOP_LANG=ru|en` — явный
override; иначе берётся `ui.language` из `<home>/config.yaml`, а при его
отсутствии — системная локаль. Переведены пункты трея и все нативные
поверхности: окно **Settings** (подписи, подсказки, кнопки и ошибки валидации),
recovery-окно (заголовок, подсказка, кнопки действий, списки профилей и
плагинов), статусы и сообщения обновлений (проверка, загрузка, установка,
замена, ошибка GitHub API) и уведомления трея. При смене `ui.language` в
Settings трей пересобирается в течение ~1 с (живое переключение), новые окна
Settings/recovery используют новый язык, а уже открытое окно Settings — после
повторного открытия или перезапуска; `DSHR_DESKTOP_LANG` и системная локаль
остаются override, неизвестные ключи — на английском. Язык веб-UI задаётся тем
же `ui.language` в `config.yaml` (Settings → General), применяется сразу без
перезагрузки; значение по умолчанию — `ru`. Plugin-фреймы получают активный
язык через host-state (`ctx.locale`/`ctx.get('locale')`: `{active, locale}`
ru/en, fallback en; `bind`/`t()` переключаются без перезагрузки). В трее есть **About dshr**
(версия, home, профиль, платформа) и **Developer tools** (Tauri devtools окна).

Трей: Show/Hide, Open in browser, Open terminal, Open config folder, Restart in
safe mode / Restart normally,
New profile…, Export diagnostics…, Check for updates…, Profile (список
`default` + `<home>/profiles/*`, переключение через `desktop-profile` и рестарт
shell) и Quit. Окно: трей Window → Compatibility/Enhanced/Extended и Material (macOS vibrancy,
прозрачность). Extended — overlay title bar со сдвинутыми traffic lights (macOS); на Linux/Windows
— frameless-окно с кастомным titlebar (drag/minimize/maximize/close через Tauri).
Настройки хранятся в `<home>/desktop-window.json`; смена перезапускает shell.

Папка: аргумент `<folder>`, сохранённая `<home>/desktop-folder` или
drag-and-drop папки на окно (перезапуск сервера с новым cwd).

Терминал: открывается скрипт `<home>/terminal.sh` с `DSHR_HOME`, профилем и
`<home>/bin` в PATH (приватный shim `dshr`).

Трей **Network**: Local only / LAN (0.0.0.0, с предупреждением о токене) /
Set port… (0 = случайный). Настройки — `<home>/desktop-network.json`; смена
перезапускает shell.

После успешного health профиль (не `default`) пишется в `<home>/desktop-last-good`;
трей **Rollback profile** переключается на него и перезапускает shell.

Notarization: при наличии `DSHR_CODESIGN_IDENTITY`, `APPLE_ID`, `APPLE_TEAM_ID`,
`APPLE_APP_PASSWORD` (и сертификата) release подписывает Developer ID и делает
notarytool + staple; иначе — ad-hoc подпись.

Disable plugins пишет `<home>/plugins-disabled` и сервер стартует с `--safe-mode`;
Enable plugins удаляет маркер.

Safe mode пишет маркер `<home>/desktop-safe-mode` и передаёт `--safe-mode` серверу
(пропускает MCP/Cordis/WASM-плагины); «Restart normally» убирает маркер.

Первый запуск создаёт home, `desktop-profile=default` и README. В локальном
режиме оболочка всегда запускает встроенный `dshr serve` (даже без ключа) и
всегда открывает `/`; onboarding на `/` показывается по серверному
`GET /v1/setup` (`needs_provider`), поэтому ключ из окружения/login env,
`<home>/credentials.json` или `<home>/desktop.env` учитывается и ложный первый
запуск не открывается. Нативное окно Settings само на первом запуске не
открывается и остаётся для привилегированных действий (провайдер и ключ,
OAuth-вход, сервер, обновления); его настройки по-прежнему пишутся в
`<home>/desktop.env` с правами `0600` и передаются дочернему `dshr serve`.
Tray → Provider setup… меняет их и перезапускает shell. Ошибка старта открывает отдельное recovery-окно (data URL): Retry, Safe mode,
Export diagnostics, Open config folder, Disable/Enable plugins, Quit, кнопки профилей и по-плагинные
кнопки Cordis (Disable/Enable <name>); кнопки вызывают
Tauri-команду `recovery_action` (профиль переключается и перезапускает shell). `--export-diagnostics` собирает `system-info.txt`,
`desktop.log`, вывод `dshr doctor` и упаковывает в `dshr-diagnostics-*.tar.gz`.

Сборка `.app` (macOS):

```sh
scripts/package-desktop.sh 0.1.0
# dist/dshr.app — ad-hoc подпись, внутри оба бинаря
./dist/dshr.app/Contents/MacOS/dshr-desktop --check
```

`--check` проверяет запуск sidecar-сервера без окна. Обновления: «Check for updates…» и фоновая проверка GitHub Releases (только уведомление, без скачивания и установки); «Download update…» скачивает платформенный ассет, сверяет `SHA256SUMS` и распаковывает macOS zip / Linux tar в `<home>/updates/<version>` либо сохраняет Windows `setup.exe` / Linux `.deb`. Трей **Install downloaded update…** и кнопка Install в Settings — только пользовательское действие: helper ждёт выхода приложения и затем
- macOS: заменяет текущий `.app` и открывает новый (ad-hoc; notarization не планируется, решение владельца 17.12.2026);
- Windows: запускает NSIS `dshr-<version>-setup.exe /S` (per-user) и открывает `%LOCALAPPDATA%\dshr\dshr-desktop.exe`;
- Linux: для системной установки (`/usr/...`, `/opt/...` или каталог только для чтения) открывает `.deb` через `xdg-open` (пользователь подтверждает установку в пакетном менеджере), для portable-каталога helper заменяет `dshr-desktop` и `dshr` в каталоге текущего бинаря и перезапускает его.

Проверка целостности: `SHA256SUMS` обязателен и сверяется встроенным SHA-256 (без внешних `shasum`/`sha256sum`). Если в релизе есть `SHA256SUMS.sig`, он проверяется по `SHA256SUMS.pub`; ключ `DSHR_UPDATE_PUBLIC_KEY` (32-байтный hex) включает строгий режим — подпись обязательна и должна совпасть с закреплённым ключом. Неподписанные релизы допустимы (решение владельца о Windows/Apple-подписи), но без `DSHR_UPDATE_PUBLIC_KEY` подпись из того же релиза — проверка согласованности, а не аутентификации. `README`/`RELEASE` описывают ключи и подпись.

Решение владельца (08.12.2026, подтверждено 17.12.2026): notarization не требуется — продукт для личного
использования, ad-hoc подписи достаточно. С раунда 199 то же самое доступно в Settings → **Updates**: канал Stable/Beta,
Check now / Download / Install и статус (фаза + версия + типизированная ошибка
`network|disk|checksum|signature|asset|install|other`). Каждый шаг пишет
`<home>/desktop-update-state.json`, который сервер отдаёт в `/v1/desktop/update`
(read-only), а веб-UI General показывает строку «Desktop update», когда файл
существует. Перед скачиванием проверяется свободное место (`df -k` на macOS/Linux, PowerShell `Get-PSDrive` на Windows, минимум 250 МиБ), чтобы полный диск был ошибкой `disk`, а не обрезанным архивом. После успешного Install из Settings приложение завершается, чтобы helper мог заменить файлы; при ошибке окно остаётся открытым с типизированным статусом. Recovery-окно
(Retry/Safe mode/Diagnostics/Config/плагины/профили/Quit) и режимы окна
(compatibility/extended/enhanced + Material) реализованы; матрица — [PARITY.md](PARITY.md),
официальный `apps/desktop` 0.2.2-rc.3 — там же.


## Правая панель файлов и предпросмотр (паритет DSH 0.3.0-rc.4, I1)

Официальный React-shell (`/`) получил правую боковую панель файлов, как в установленном
DeepSeek Harness 0.3.0-rc.4 (требования — `docs/plans/2026-12-20-dsh-parity-requirements.md` §3).
Панель живёт в слоте `rightbar` (`crates/server/assets/next/file-sidebar.js` +
регистрация в `next.js`), раскрывается кнопкой в заголовке разговора и запоминает
вкладки per-session в `localStorage['dsh.sidebar-right.v1.<sessionId>']`; ширины
колонок — `localStorage['dsh.layout.widths']` (clamp, no-op drag).

- **Открытие:** клик по файлу в дереве (guide → «Browse workspace files» → дерево)
  или файловая ссылка/`@`-ссылка/ссылка с `:line` в чате открывают файл в правой
  панели, не модалкой. Навигатор у preview заменяет текущую вкладку, страница files
  открывает новую; повторное открытие фокусирует существующую вкладку и шлёт новую
  ревизию.
- **Форматы (React-render, не `<pre>`):** Markdown (`ui.MarkdownText`: заголовки,
  emphasis, списки, цитаты, таблицы GFM, fenced code с подсветкой/копированием,
  ссылки, изображения); Code (Shiki-подсветка, номера строк, язык, copy, wrap);
  Plain text; изображения PNG/JPEG/GIF/WebP/BMP/ICO/SVG (Blob URL, SVG — только в
  `<img>`); PDF (нативный page viewer + доступный текст через `pdf-extract`);
  HTML (статический sandbox: srcdoc-iframe `sandbox=""`, CSP, без script/on*/href);
  Office `.docx/.pptx/.xlsx/.xls` (структурированный просмотр: документ, слайды,
  листы/ячейки; `.doc/.ppt` — понятная инструкция про LibreOffice-провайдер);
  таблицы `.csv/.tsv` (кавычки, экранирование, многострочные поля; Plain text/Code
  в меню выбора рендерера). Неизвестные бинарные контейнеры (`zip`, `mp4`, …) —
  unsupported без чтения; NUL/не-UTF8 — `not-text`; >32 MiB — `too-large`.
- **Управление:** меню «Open with» (только при >1 кандидате), wrap (только
  Code/Plain text, по умолчанию включён), Reload (сохраняет scroll), индикатор
  загрузки, баннер «Файл изменён на диске» + Reload now, Load more для страниц
  >5000 строк, переход к строке `params.line` с подсветкой (Code/Plain text).
  Вкладки: закрытие чипом, закрытие последней сворачивает колонку, одиночная
  guide-вкладка не закрывается; fullscreen-переключатель и auto-fullscreen <768px;
  `ctx.sidebarRight` даёт `isFullscreen/enterFullscreen/exitFullscreen`.
- **Сервер:** `crates/server/src/fs_api.rs` — `/v1/workspace-files/{stat,read,bytes,list,changes,office,pdf-text}`
  относительно `session.header.cwd`; containment после canonicalize (Windows —
  case-insensitive, POSIX — case-sensitive); перенос `\`→`/`; лимиты 32 MiB
  (bytes/read), 5000 строк/2 MiB на страницу, 2000 записей листинга, 16 MiB/250k
  ячеек для Office-модели. `crates/office` получил `preview()` (docx-блоки,
  pptx-слайды, xlsx-листы через calamine).
- **Ограничения:** P2-пункты R1 (`newFilePreview`/Find in file, поиск по workspace
  и `workspace.files`, scripted HTML, полный FortuneSheet, split/float dockkit,
  контекстное меню вкладок) не реализованы и задокументированы в матрице
  `docs/UI-PARITY-MATRIX.md` §6. Вендор-инвентарь 74 пакетов 0.3.0-rc.4 —
  передача INT (t10).
- **Проверки:** `cargo test -p dshr-server` (включая `tests/workspace_files.rs`),
  `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` —
  блок `I1:` покрывает дерево, все форматы, меню рендерера, wrap, reload,
  changed-banner, line-navigation, fullscreen, персистентность и изоляцию сессий.

## DMG

`scripts/package-dmg.sh <version>` собирает `dist/dshr-<version>.dmg` из `.app`
(Applications-ссылка, UDZO); release-workflow добавляет его в релиз; нотаризация не планируется
(решение владельца, B2 снят), пайплайн остаётся опциональным.

## Linux / Windows

Release workflow собирает `dshr-<version>-linux-desktop.tar.gz` и
`dshr-<version>-windows-desktop.zip` (оба бинаря) и NSIS-установщик
`dshr-<version>-setup.exe` — установка, проверка и самостоятельная сборка
описаны в [WINDOWS.md](WINDOWS.md). Linux-сборка требует WebKitGTK
(CI ставит `libwebkit2gtk-4.1-dev` и appindicator).

## PWA

Web UI отдаёт PWA-манифест и иконки; установите его как отдельное приложение из браузера:

```sh
dshr serve --port 4317
# открыть http://127.0.0.1:4317, затем «Установить приложение» (Chrome/Edge)
```

Что есть:
- `manifest.webmanifest`, `display: standalone`;
- иконки 192/512;
- офлайн-режим не поддержан: UI работает только при запущенном `dshr serve`.
