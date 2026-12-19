Русский | [English](WINDOWS.en.md)

# Windows

## Что поставляет релиз

| Артефакт | Содержимое |
|---|---|
| `dshr-<version>-setup.exe` | NSIS-установщик: `dshr.exe`, `dshr-desktop.exe`, app-local `vcruntime140.dll`, лицензии, README; ярлыки, запись в «Программы и компоненты» (HKCU), опциональное добавление в пользовательский PATH и uninstaller |
| `dshr-<version>-windows-desktop.zip` | те же `dshr.exe` + `dshr-desktop.exe` + `vcruntime140.dll` без установщика (portable-вариант) |

Установщик **per-user**: ставит всё в `%LOCALAPPDATA%\dshr`, не требует прав
администратора и не пишет в машинный реестр. Пользовательские данные
`%USERPROFILE%\.dshr` (сессии, конфиг, ключи) установщик и uninstaller **не
трогают**. Установщик идёт в `SHA256SUMS` и в GitHub build provenance; начиная с `v0.3.0`; в `v0.2.1` и раньше его нет.

## Требования

- Windows 10/11 x64.
- Microsoft Edge WebView2 Runtime для desktop-окна (на Windows 11 есть,
  на Windows 10 обычно ставится вместе с Edge). Если его нет, установщик
  предлагает открыть официальную страницу загрузки; в тихом режиме (`/S`)
  он завершается ошибкой, ничего не установив.
- VC++ 2015–2022 x64 для запуска **исходных** бинарей не нужен: установщик и
  zip кладут `vcruntime140.dll` рядом с exe. Он нужен только для локальной
  сборки из исходников (см. ниже).

## Установка и удаление

Запустите `dshr-<version>-setup.exe` и следуйте мастеру. Проверка суммы и
provenance — в разделе «Проверка скачанного файла».

Тихие режимы:

```powershell
.\dshr-<version>-setup.exe /S
# удаление:
& "$env:LOCALAPPDATA\dshr\uninstall.exe" /S
```

Обычное удаление — «Параметры → Приложения → Установленные приложения» или
`uninstall.exe`. Uninstaller удаляет файлы, ярлыки, запись в реестре и
PATH-запись, которую добавил сам, но оставляет `%USERPROFILE%\.dshr`.
Секция «Add dshr to PATH (user)» в мастере отмечена по умолчанию; снимите её,
если CLI в PATH не нужен.

Проверено на Windows 11 24H2 (VM, x64): тихая установка, запуск установленного
`dshr.exe --version` с app-local `vcruntime140.dll`, тихое удаление. Файлы,
ярлыки, запись в реестре и PATH-запись после удаления исчезают, файл в
`%USERPROFILE%\.dshr` остаётся. CI на `windows-latest` выполняет ту же проверку
на каждом релизе.

## Проверка скачанного файла

Все релизные файлы перечислены в `SHA256SUMS`; для установщика дополнительно
опубликован GitHub build provenance (attestation).

```powershell
$setup = "dshr-<version>-setup.exe"
(Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
Select-String -Path SHA256SUMS -Pattern "dshr-<version>-setup.exe"
gh attestation verify $setup --repo maximusmakarov/dark-harness
```

Хеш из `Get-FileHash` должен совпасть со строкой в `SHA256SUMS`. Подпись
`SHA256SUMS.sig` (если она есть в релизе) проверяется командами из
[RELEASE.md](RELEASE.md). Windows-бинари и установщик подписываются Authenticode, когда в репозитории
заданы секреты `WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD`; без них
они не подписаны, и SmartScreen предупреждает о неизвестном издателе. Если вы не доверяете и этому,
соберите установщик сами — следующий раздел.

## Сборка установщика из исходников

Это поддерживаемый способ получить `setup.exe`, не доверяя опубликованному
бинарю: вы собираете его из того же исходного кода и тем же скриптом, который
запускает CI.

### Что нужно

- Windows 10/11 x64 и Git.
- Rust stable через [rustup](https://rustup.rs) (workspace требует Rust
  `rust-version = 1.97` из `Cargo.toml`).
- Visual Studio Build Tools 2022 с компонентом «Desktop development with C++»
  (MSVC и Windows SDK). Отдельный Visual Studio не нужен.
- NSIS 3.x ([nsis.sourceforge.io](https://nsis.sourceforge.io/Download) или
  `choco install nsis`).
- `vcruntime140.dll` в `%SystemRoot%\System32` — его кладёт Visual Studio Build
  Tools или «Microsoft Visual C++ 2015-2022 Redistributable (x64)».
- Node.js не нужен: собранный web-UI лежит в репозитории (`crates/web/dist`).

### Команды

```powershell
git clone https://github.com/maximusmakarov/dark-harness.git
cd dark-harness
git checkout v<version>
powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

Скрипт собирает `dshr-cli` и `dshr-desktop` в release, складывает оба exe,
`vcruntime140.dll`, лицензии и README в `dist\stage\dshr-<version>-windows-desktop`,
запускает `makensis` и печатает SHA-256 готового файла:

```text
installer: ...\dist\dshr-<version>-setup.exe
sha256:    <hex>
stage:     ...\dist\stage\dshr-<version>-windows-desktop
```

Рядом появится `dshr-<version>-setup.exe.sha256`. Если бинари уже собраны,
добавьте `-SkipBuild`; версию можно задать явно через `-Version <version>`.

### То же вручную

```powershell
cargo build --release --locked -p dshr-cli
$env:CARGO_TARGET_DIR = "$PWD\target"
cargo build --release --locked --manifest-path crates\desktop\Cargo.toml
$stage = "dist\stage\dshr-<version>-windows-desktop"
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item target\release\dshr.exe, target\release\dshr-desktop.exe, "$env:SystemRoot\System32\vcruntime140.dll", README.md, LICENSE, LICENSE-MIT, LICENSE-APACHE $stage
makensis /DVERSION=<version> /DSOURCE=$stage /DOUT=dist packaging\windows\dshr.nsi
```

`makensis` ищется в `PATH`, затем в `Program Files\NSIS` и
`Program Files (x86)\NSIS`. Скрипт `scripts\package-windows.ps1` — тот же
путь, только с проверками входов; CI (`.github/workflows/release.yml`, джоб
`desktop-windows`) вызывает именно его.

### Что это гарантирует и чего не гарантирует

- `--locked` не даёт сдвинуть зависимости: версии и контрольные суммы
  зафиксированы в `Cargo.lock`.
- Скрипт и `.nsi` — те же файлы, что в CI; репозиторий на теге — тот же код,
  который собирался в релиз. Сверьте `git rev-parse HEAD` с коммитом тега в
  описании релиза.
- SHA-256 **вашей** сборки, как правило, не совпадёт с SHA-256 опубликованного
  установщика: различаются пути, временные метки и версия toolchain. Совпадение
  хеша с релизом не является целью — доверие даёт сборка из проверенного
  исходника.
- Сборка всё равно обращается к сети: rustup/rustc, ящики crates.io (их
  целостность проверяет `Cargo.lock`), MSVC-компоненты и NSIS. Ставьте их из
  официальных источников.

## Ограничения

- Authenticode-подпись exe и установщика включается секретами
  `WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD`. Без них SmartScreen
  предупреждает о неизвестном издателе при первом запуске; целостность
  проверяйте по `SHA256SUMS`/provenance или собирайте из исходников. Текущий
  статус, чек-лист включения и dry-run — [SIGNING.md](SIGNING.md).
- Автоматической замены нет: фоновая проверка только уведомляет. В desktop
  (трей/Settings → Updates) пользователь вручную скачивает `dshr-<version>-setup.exe`
  и запускает установку; перед этим сверяются `SHA256SUMS` (и `SHA256SUMS.sig`,
  если есть; ключ `DSHR_UPDATE_PUBLIC_KEY` закрепляет Ed25519-ключ). Helper ждёт
  выхода приложения, запускает установщик с `/S` (per-user) и открывает
  `%LOCALAPPDATA%\dshr\dshr-desktop.exe`; подробности — [DESKTOP.md](DESKTOP.md).
- Установка только per-user; варианта «для всех пользователей» с правами
  администратора и установки в `Program Files` нет.
- Автоматическая проверка в CI: сборка установщика, PE-заголовок, тихая
  установка/удаление с проверкой файлов, ярлыков, реестра и PATH, а также
  GUI-smoke окна через WebView2/CDP (`windows-gui`). Иконка трея и визуальные
  детали остаются ручным чек-листом (см. [LIMITATIONS.md](LIMITATIONS.md)).

## Песочница (AppContainer)

- AppContainer включён по умолчанию. Запись внутри workspace разрешена, вне —
  `Access is denied`; `read-only` запрещает запись; сеть закрыта.
- **Сеть только deny (решение владельца 16.12.2026).** `--network allow`
  отклоняется fail-closed до построения контейнера (`network access is not
  supported ...`, exit 125): AppContainer создаётся без capability
  `internetClient`. `dshr doctor` печатает `appcontainer (network: deny-only;
  --network allow is rejected)`. Общая проверка `ensure_network_supported`
  покрыта host-тестом, отказ helper'а — `the_helper_rejects_network_allow` в
  Windows-CI. Включение allow возможно только после проверки на Windows-хосте
  и отдельного решения.
- **Стоимость ACL (принятая граница).** Setup — 0.2–0.4 с на пустом workspace и
  ~1.2–1.7 мс/файл на наследуемом ACL. Для реальных репозиториев используйте
  `dshr sandbox create <repo>` (клон или копия без `target/`/`node_modules/`) и
  запускайте сессию в нём. Воспроизводимый замер:
  `pwsh -File scripts\bench-windows-sandbox.ps1 -Files 0` и `-Files 2000`.
- **Журнал ACL, восстановление и repair (A-3).** Перед любым изменением ACL
  helper пишет `<home>/sandbox-acl/journal/<run_id>.json` (run_id — точное имя
  профиля AppContainer, SID, workspace, phase, roots и секреты с
  original/hardened SDDL и точным исходным security descriptor). DACL
  применяется одной операцией Windows API (`SetFileSecurityW`); `icacls` —
  только fallback. На выходе восстанавливается исходный DACL (включая
  `SE_DACL_PROTECTED`) и снимаются per-run ACE AppContainer profile SID `S-1-15-2-<subauthorities>`; фиксированный
  `S-1-15-2-2` на предках не снимается. Конкурентные helper'ы сериализуются
  через lock/refcount на workspace (`workspace/<key>.json`): секрет остаётся
  захардленным, пока жив последний helper. Ошибка hardening откатывает
  изменения (fail-closed). После kill/краха `dshr sandbox repair [--dry-run]
  [--json]` идемпотентно восстанавливает baseline/orphan ACE; `dshr doctor`
  печатает секцию `sandbox.acl` (active/stale runs, hardened paths, orphan ACE
  paths) и issue `sandbox_acl_stale`. `DSHR_SANDBOX_ACL_DIR` переопределяет
  каталог состояния (тесты/изолированный home). Принятая граница: секрет,
  созданный во время работы helper'а, не hardening'ится (набор секретов
  снимается до старта) — тест
  `acl_secret_created_during_run_is_not_hardened_boundary`. Home передаётся
  helper'у явно аргументом `--home <home>` (тот же, что разрешил CLI), поэтому
  `dshr --home X ...`, `dshr sandbox repair --home X` и
  `dshr doctor --home X` всегда смотрят в один `X/sandbox-acl`.
  `dshr sandbox repair` перечитывает state и журналы под lock workspace (новый
  helper, успевший `begin()`, не будет затёрт) и удаляет оставшиеся `done`
  журналы; doctor и repair одинаково считают shared baseline с живым holder'ом
  не-stale.
  Live ACL-тесты (7/7) на non-elevated b8user D-10 (TCG) — [отчёт](reports/a3-acl-live-2026-12-19.md); per-run SID имеет формат `S-1-15-2-<subauthorities>`, а `S-1-15-2-1`/`S-1-15-2-2` — well-known SIDs. Приёмочный B8 пройден на native Windows Server 2019 x64 — [b8-native-2026-12-19.md](reports/b8-native-2026-12-19.md).
  После возврата команд, владеющих долгоживущими helper'ами (`prompt`, `run`, `tui`, `serve`, `acp`, `schedule`, `plugin`), CLI сам восстанавливает ACL-состояние helper'ов, убитых `kill_on_drop` (`sandbox_acl::reclaim_after_command`: ограниченный retry repair под lock workspace; живой helper не трогается) — ручной `dshr sandbox repair` после `dshr prompt` не нужен. `doctor` и `repair` остаются read-only/явными.
  `RunGuard::finish` при потерянном state сливает все не-DONE журналы workspace (case-insensitive) в baseline; reclaim выходит рано при только чужом живом helper'е и печатает подсказку `dshr sandbox repair` при оставшемся pending; `doctor` показывает нечитаемое/битое ACL-состояние как stale (`sandbox_acl.errors`). Per-run SID распознаётся только в реальном формате 7 subauthorities, orphan ACE снимаются только для SID из наших журналов workspace. Lossy `icacls /inheritance:e` fallback для restore удалён: ошибка точного restore сохраняет baseline для repair.
- Read-scope — весь диск, как и на других ОС: см.
  [LIMITATIONS.md](LIMITATIONS.md) §2.3.
- `start /b` может унаследовать консольные handles и дописать строку в пайп;
  для фоновых задач используйте `jobs` или редирект в файл (маркер и следующий
  вызов при этом не ломаются, см.
  `windows_tests::background_output_does_not_leak_into_the_next_call`).

Живая проверка HEAD-сборки на Windows 11 VM (17.12.2026): [windows-live-2026-12-17.json](reports/windows-live-2026-12-17.json) — `doctor` печатает `appcontainer (network: deny-only; --network allow is rejected)`, запись внутри workspace разрешена, вне — `Access is denied`, сеть при `deny` не резолвится, `--network allow` отклоняется с exit 125, read-only запрещает запись. GNU-сборка использовалась как верификационная; релиз собирается MSVC.

### Стенд D-10 (non-elevated Windows x64)

Локальный QEMU/TCG стенд: Windows 11 Enterprise Evaluation 24H2 (10.0.26100, x64), пользователь `b8user` (только `Users`, Medium integrity), autologon в консольную сессию; задача `dshr-d10-agent` (AtLogOn, `InteractiveToken`, RunLevel Limited) исполняет `C:\b8\d10\jobs\*.cmd` внутри сессии `b8user` (`WinSta0`, `SessionId=1`). Node 24.21.0 установлен в `C:\b8\d10\node-v24.21.0-win-x64` (`DSHR_NODE`). `doctor` видит `appcontainer`. Изначально `__sandbox-exec` под обычным пользователем падал с `Access is denied` (exit 125): `PrivateDesktop::create` создавал **именованную** window station, а имя может задавать только Administrators. Исправлено: станция создаётся безымянной, её фактическое имя читается через `GetUserObjectInformationW(UOI_NAME)` для `lpDesktop`; именованная форма осталась только compatibility-веткой для неинтерактивных service-сессий (OpenSSH session 0), где она доступна только Administrators. Проверено на стенде: workspace-write inside/outside, protected read, read-only, network deny/allow, `node --version` в AppContainer, два параллельных helper'а; admin-регрессия — OK. Strict B8 на этом TCG-стенде — диагностический; приёмочный прогон ниже. Отчёт D-10 — [d10-stand-2026-12-19.md](reports/d10-stand-2026-12-19.md), [JSON](reports/d10-stand-2026-12-19.json), фикс — [non-elevated-appcontainer-2026-12-19.md](reports/non-elevated-appcontainer-2026-12-19.md), скрипты — [scripts/windows-d10](../scripts/windows-d10/agent.ps1).

### Native B8 acceptance (self-hosted Windows Server 2019 x64)

19.12.2026: strict `cordis_sidecar_starts_from_helper_only_aces` и все 18
Windows sandbox-тестов прошли на native x64 Windows Server 2019 Datacenter
(10.0.17763.8276) на VMware-VM (`HypervisorPresent=true`, не QEMU/TCG) —
`b8_verdict: passed`. Тесты шли в интерактивной сессии 2 под UAC-filtered
Medium токеном `MARVEL\marvell_pytest` (`IsAdmin=False`, Administrators —
deny only). `manual_aces_before=[]`, `startup_timeout_secs=30`,
`acl_restored_after_run/repeat=true`, repeat OK. Стенду был нужен временный
admin `WDAC` grant на `C:\` и `C:\Users` для этого пользователя (чтобы helper
мог выставить ancestor-metadata ACE); после прогона grant снят, baseline
очищен. Отчёт — [b8-native-2026-12-19.md](reports/b8-native-2026-12-19.md),
[JSON](reports/b8-native-2026-12-19.json).

## Node runtime pack

Cordis-sidecar сам обеспечивает Node и на Windows: `ensure_node` скачивает
запиненный Node **24.21.0** (`win-x64.zip`/`win-arm64.zip`, sha256 из
`crates/cordis/src/runtime/mod.rs`), распаковывает его в
`<home>/runtimes/node/24.21.0` и берёт `node.exe` из корня пака. Порядок выбора:
`DSHR_NODE` → установленный pack → `node` из PATH. `DSHR_RUNTIME_AUTO=0`
отключает авто-скачивание; при отсутствии `curl`, сети или ошибке скачивания
sidecar предупреждает и откатывается на системный `node`. Без Node и без сети
sidecar не стартует и предлагает установить pack вручную:
`dshr runtime install node@24.21.0 --from <zip> --sha256 <hex>`. Пины обеих
Windows-платформ проверяет тест `pinned_node_covers_desktop_platforms`.

## Автоматический GUI-smoke (B3 / PL-8)

`scripts\windows-gui-smoke.ps1` запускает `dshr serve` во временном home,
`dshr-desktop.exe` в attach-режиме с `DSHR_DESKTOP_WEBVIEW_ARGS=--remote-debugging-port=…`
и через CDP проверяет: процесс окна и WebView2 (видимость/размер окна),
загрузку Web UI (`New session`, hero), открытие Settings и Plugins, создание
сессии через UI, повторный запуск окна. Отчёт пишется в JSON
(`-ReportPath`), а логи/артефакты остаются рядом.

CI-джоба `windows-gui` (`.github/workflows/ci.yml`) собирает `dshr.exe` и
`dshr-desktop.exe` и запускает скрипт на `windows-latest` с загрузкой отчёта.
Записанный отчёт с локальной Windows 11 VM (`.vm/`, GNU-сборка как
верификационный носитель): [windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json)
— 7/7 проверок (окно `1028×749`, `visibility=visible`, Web UI, Settings,
Plugins, сессия `count=1`, relaunch).

Иконка в трее и визуальное качество по-прежнему проверяются вручную на
Windows-хосте/VM:

1. Установите релизный `dshr-<version>-setup.exe` (или соберите
   `scripts\package-windows.ps1` и запустите `dshr-desktop.exe`).
2. Убедитесь, что установлен WebView2 Runtime; запустите `dshr` из меню
   «Пуск».
3. Проверьте: иконка и меню в трее, отправка сообщения с реальной моделью,
   закрытие/повторный запуск, визуальные детали окна (тема/масштаб).
4. Приложите версию Windows, версию `dshr`, коммит, результат и скриншот в
   релизный issue/PR.

## Подпись

Текущий статус и чек-лист включения: [SIGNING.md](SIGNING.md). Пайплайн
подписывает и проверяет подпись при наличии секретов; без них сборка остаётся
неподписанной (SmartScreen предупреждает). Dry-run пути подписи —
`scripts/test-sign-windows.ps1` в Windows-CI.
