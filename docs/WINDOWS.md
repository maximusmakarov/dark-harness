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
трогают**. Установщик идёт в `SHA256SUMS` и в GitHub build provenance; из
`v0.2.1` и раньше его нет — он появляется со следующего тега.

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
  проверяйте по `SHA256SUMS`/provenance или собирайте из исходников.
- Нет автообновления: новый релиз ставится поверх старого установщиком.
- Установка только per-user; варианта «для всех пользователей» с правами
  администратора и установки в `Program Files` нет.
- Автоматическая проверка в CI ограничена: сборка установщика, PE-заголовок и
  тихая установка/удаление с проверкой файлов, ярлыков, реестра и PATH. Само
  окно desktop-приложения на Windows в CI не запускается (см.
  [LIMITATIONS.md](LIMITATIONS.md)).
