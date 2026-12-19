Русский | [English](RELEASE.en.md)

# Релизы

Тег `v<version>` запускает [release.yml](../.github/workflows/release.yml). Пайплайн
собирает пять архивов, аттестует их, объединяет контрольные суммы, подписывает их
(если задан ключ), рендерит бинарную Homebrew-формулу и создаёт GitHub Release.

| Артефакт | Назначение |
|---|---|
| `dshr-<version>-<target>.tar.gz` | бинарь + README + лицензии |
| `SHA256SUMS` | суммы всех архивов |
| `SHA256SUMS.sig` | Ed25519-подпись `SHA256SUMS` (при наличии ключа) |
| `SHA256SUMS.pub` | публичный ключ подписи |
| `dshr.rb` | бинарная Homebrew-формула с закреплёнными `sha256` |
| `dshr-<version>-macos.zip` | `.app` (ad-hoc; Developer ID/notarization не планируются) |
| `dshr-<version>.dmg` | установочный DMG (`.app` + Applications) |
| `dshr--<version>.<tag>.bottle.tar.gz` | Homebrew bottle для macOS/Linux (GitHub Releases) |
| `dshr-<version>-linux-desktop.tar.gz` | `dshr` + `dshr-desktop` (WebKitGTK build) |
| `dshr_<version>_amd64.deb` | Debian-пакет CLI+desktop (WebKitGTK depends) |
| `dshr-<version>-windows-desktop.zip` | `dshr.exe` + `dshr-desktop.exe` + `vcruntime140.dll` |
| `dshr-<version>-setup.exe` | per-user NSIS-инсталлятор (desktop + CLI + `vcruntime140.dll` + лицензии), см. [WINDOWS.md](WINDOWS.md) |

Таргеты: `x86_64`/`aarch64-apple-darwin`, `x86_64`/`aarch64-unknown-linux-gnu`,
`x86_64-pc-windows-msvc`. Linux `aarch64` собирается через `cross`. macOS-джоб
дополнительно собирает `dshr.app` (`scripts/package-desktop.sh`) и кладёт в zip.

Windows-архивы везут app-local `vcruntime140.dll` из `%SystemRoot%\System32`:
MSVC-бинарь линкуется с динамическим VC runtime, а на чистой Windows без
VC++ 2015-2022 загрузчик завершает процесс без единого байта вывода. Упаковка
падает, если DLL нет, и CI проверяет её внутри tar/zip — это доказано на
Windows 11 VM (загружается копия из каталога приложения, а не системная).

## Описание релиза

Каждый релиз, который уходит в GitHub Releases или GitLab Releases, обязан
содержать описание изменений. Оно генерируется из раздела
`CHANGELOG.en.md` с заголовком `## <version>` скриптом
`scripts/release-notes.sh`; если раздел отсутствует или пуст, публикация
падает вместо выпуска релиза без описания. Перед тегом перенесите записи из
`## Unreleased` в `## <version> — YYYY-MM-DD`.

Описание автоматически используется:

- `.github/workflows/release.yml` и `.github/workflows/publish-release.yml`
  передают его в GitHub Release;
- `.gitlab-ci.yml` на теге `v<version>` создаёт GitLab Release с тем же
  описанием изменений. Задача создаёт только Release и его заметки; сборка и
  доставка артефактов остаются за существующим релизным пайплайном.

Для ручного GitLab Release выполните `scripts/release-notes.sh <version>` и
передайте вывод в описание. Скрипт проверяется
`scripts/test-release-notes.sh`.

## Обновление desktop (Windows/Linux)

Встроенный updater (`crates/desktop/src/updates.rs`) проверяет GitHub Release и
только уведомляет о новой версии; скачивание и установка — отдельные действия
пользователя в трее/Settings. Для Windows он выбирает `dshr-<version>-setup.exe`:
после выхода приложения helper запускает установщик с `/S` (per-user) и открывает
`%LOCALAPPDATA%\dshr\dshr-desktop.exe`. Для Linux системная установка
(`/usr/...`, `/opt/...` или каталог только для чтения) получает
`dshr_<version>_amd64.deb` и открывает его через `xdg-open`; portable-установка
получает `dshr-<version>-linux-desktop.tar.gz`, а helper после выхода приложения
заменяет `dshr-desktop` и `dshr` рядом с текущим бинарём и перезапускает его.
macOS по-прежнему заменяет `.app`.

Перед скачиванием updater требует `SHA256SUMS` и сверяет выбранный ассет
встроенным SHA-256. Если в релизе есть `SHA256SUMS.sig`, он проверяется по
`SHA256SUMS.pub`; переменная `DSHR_UPDATE_PUBLIC_KEY` (32-байтный hex) делает
подпись обязательной и закрепляет ключ. Неподписанные релизы допустимы по
решению владельца, но без закреплённого ключа подпись из того же релиза — это
проверка согласованности, а не аутентификация. Ассеты desktop должны входить в
`SHA256SUMS` и публиковаться в том же GitHub Release.

## Проверка

```sh
shasum -a 256 -c SHA256SUMS                 # или sha256sum -c
dshr release verify SHA256SUMS \
  --signature SHA256SUMS.sig \
  --key "$(cat SHA256SUMS.pub)"
gh attestation verify dshr-<version>-<target>.tar.gz \
  --repo maximusmakarov/dark-harness
```

Подпись опциональна: если `DSHR_RELEASE_KEY` не задан, публикуются только суммы и
provenance. Отсутствие `.sig` видно по релизу и не маскируется.

Windows-архив собирается `Compress-Archive` (настоящий zip, а не `tar -a`), и
джоб `desktop-windows` до upload распаковывает его и проверяет PK-магию и оба
exe — поломка упаковки падает в CI, а не у пользователя.

## Ключ подписи

```sh
dshr release keygen --out release.key       # печатает публичный ключ
gh secret set DSHR_RELEASE_KEY < release.key
```

Приватный ключ — 32-байтная hex-строка; файл создаётся с правами `0600`. Публичный
ключ первого релиза стоит продублировать в этом документе, чтобы его можно было
проверить до скачивания артефактов.

## Локальная сборка архива

```sh
cargo build --release -p dshr-cli
scripts/package-release.sh 0.1.0 aarch64-apple-darwin
scripts/render-formula.sh 0.1.0 SHA256SUMS dshr.rb   # нужны все 4 таргета
```

`scripts/install.sh` умеет ставить из локального каталога:
`DSHR_RELEASE_BASE_URL=file://$PWD/dist DSHR_VERSION=0.1.0 DSHR_TARGET=... scripts/install.sh`.

## Dry-run (macOS)

Локально проверены: детерминированный tar.gz + sha256, bottle-layout,
`bottle do` (ruby -c), установка через install.sh (file://) и `dshr --version`.

## Bottles и GHCR

Джобы `build` собирают Homebrew-бутылки (`dshr--<ver>.<tag>.bottle.tar.gz`) для
macOS/Linux, а job `bottles-ghcr` публикует **все платформы одной версии одним
OCI-индексом** `ghcr.io/<owner>/<repo>/dshr:<version>`. Индекс адресуется тегом
версии и перезаписывается при каждом push, поэтому бутылки отправляются одним
вызовом `scripts/publish-bottle-ghcr.py`; пофайловый push оставлял в индексе
только последнюю платформу, и `brew install` ломался на остальных. Индекс
содержит по дочернему манифесту на платформу с аннотациями
`sh.brew.bottle.digest`, `sh.brew.tab` и `org.opencontainers.image.ref.name`.
Нужны `packages: write` и `GITHUB_TOKEN`.

Что проверено:

- mock-регистр: `scripts/test-publish-bottle-ghcr.py` в CI — две платформы
  (`x86_64_linux`, `aarch64_linux`) попадают в один индекс, без потерь и дублей;
- реальный push и анонимный pull в GHCR: run `43585903547` от 14.11.2026
  (тестовый тег `0.0.1`, одна платформа `x86_64_linux`);
- 16.11.2026 анонимный `GET /v2/<owner>/<repo>/dshr/manifests/0.0.1` и
  `tags/list` повторно подтверждены (`{"tags":["0.0.1"]}`), то есть пакет
  публичный и читается без учётных данных;
- сгенерированная формула проходит `brew audit --strict` без замечаний
  (Homebrew 7.0.13). Brew распознаёт `root_url "https://ghcr.io/v2/<owner>/<repo>"`
  как GitHub Packages (`DownloadStrategyDetector` → `CurlGitHubPackagesDownloadStrategy`)
  и запрашивает `…/<formula>/manifests/<version>` — ровно тот путь, куда пишет
  публикатор. Поэтому формула не содержит строки `version`: brew сканирует её
  из URL, а избыточная строка — замечание аудита. Блок `bottle do` сортируется
  (ARM macOS → Intel macOS → ARM Linux → Intel Linux) и выравнивается по
  самому длинному тегу, как требует тот же аудит.

Релизный прогон на теге проверен на `v0.1.0` (16.11.2026):

- `Release` (run `43832256936`) прошёл целиком: релиз содержит 17 ассетов,
  включая `dshr_0.1.0_amd64.deb` (его терял `desktop-linux` до фикса раунда 115),
  `dshr.rb`, `dshr-ghcr.rb` и `SHA256SUMS`;
- индекс `ghcr.io/maximusmakarov/dark-harness/dshr:0.1.0` содержит все
  четыре платформы (`arm64_sequoia`, `sonoma`, `aarch64_linux`, `x86_64_linux`) —
  агрегирующий push подтверждён на реальном релизе;
- `brew fetch maximusmakarov/dshr/dshr` скачал манифест индекса и бутылку
  `arm64_sequoia` из GHCR анонимно; sha256 совпал с формулой и с ассетом релиза
  (`1f086b6a…`);
- `brew install maximusmakarov/dshr/dshr` на Apple Silicon собрал из бутылки
  (`poured_from_bottle: true`, receipt указывает на tap `maximusmakarov/dshr`),
  `brew test dshr` и `dshr --version` проходят — установка из GHCR проверена
  end-to-end, не только fetch'ем.

### Tap

Tap существует: публичный `maximusmakarov/homebrew-dshr`, формула `0.1.0`
добавлена через
`scripts/sync-homebrew-tap.sh ../homebrew-dshr --formula dist/dshr-ghcr.rb --push`

С 15.12.2026 формула синхронизируется автоматически: workflow
`.github/workflows/sync-formula.yml` в репозитории `maximusmakarov/homebrew-dshr`
раз в 6 часов (и по `workflow_dispatch`) берёт `dshr-ghcr.rb` из последнего
GitHub Release и коммитит `Formula/dshr.rb`, если версия изменилась. Ручной
`sync-homebrew-tap.sh` остаётся для локальной проверки и аварийного запуска.
(скрипт проверяет `root_url`, bottle-`sha256` и `ruby -c`, коммитит
`dshr <version>`).

Homebrew 7 отказывается загружать формулу из стороннего tap без явного доверия,
поэтому установка начинается с `brew trust`:

```sh
brew trust maximusmakarov/dshr
brew install maximusmakarov/dshr/dshr
brew test dshr
```

Без `brew trust` brew отвечает `Refusing to load formula … from untrusted tap`.
Пакет GHCR должен оставаться публичным: анонимный pull — единственный способ,
которым brew забирает блоб.

## Dry-run релиза без тега

`release.yml` запускается и по `workflow_dispatch` с обязательным входом
`version`: собираются архивы, бутылки и desktop-артефакты (macOS `.app`/DMG,
Linux tar+deb, Windows zip), но `bottles-ghcr` и `publish` пропускаются — пакет
и GitHub Release не создаются. Это единственный способ прогнать desktop-джобы,
не выпуская релиз. Прогон 0.2.0 на `dc6b0e1` (14.12.2026) прошёл: `verify-version`, все пять binary-таргетов, desktop macOS/Linux/Windows; бутылки и публикация пропущены как задумано. Версия нормализуется `scripts/release-version.sh`
(`v0.1.0` и `0.1.0` → `0.1.0`, мусор отвергается).

## Bottle packaging

`package-bottle.sh` создаёт выходной каталог до записи архива; macOS/Linux
сборка бутылки проверена в Actions.

## Desktop CI

Linux/Windows desktop-сборка и упаковка проверены в Actions (tar+deb, zip);
Windows-ресурс использует `crates/desktop/icons/icon.ico`, `window-vibrancy`
подключён только для macOS.

## Notarization (macOS)

Секреты `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD`, `APPLE_CERTIFICATE`,
`APPLE_CERTIFICATE_PASSWORD`, `DSHR_CODESIGN_IDENTITY` включают импорт
сертификата, Developer ID-подпись и `notarytool submit --wait` + staple.
Без них `.app` подписывается ad-hoc. Частичная конфигурация секретов — ошибка
шага «check signing inputs», а не тихий ad-hoc. Для Windows секреты
`WINDOWS_CERTIFICATE` (base64 `.pfx`), `WINDOWS_CERTIFICATE_PASSWORD` включают
Authenticode-подпись `dshr.exe`, `dshr-desktop.exe` и NSIS-установщика. Без
секретов сборка остаётся ad-hoc/неподписанной; целостность всегда проверяется
через `SHA256SUMS`, provenance и сборку из исходников. Пайплайн подписи проверяем
без внешних секретов: `scripts/test-signing.sh` (macOS-CI) и
`scripts/test-sign-windows.ps1` (Windows-CI) — dry-run с временным
сертификатом (опционально); опциональные чек-листы Windows/Apple (подписи не планируются — решения владельца, B1/B2 сняты) — в
[SIGNING.md](SIGNING.md). После появления секретов `workflow_dispatch`-dry-run
на коммите-кандидате проверяет подпись (`Get-AuthenticodeSignature`/`codesign`)
до выпуска тега.

## Воспроизводимость

Сборка с `SOURCE_DATE_EPOCH=0`, `CARGO_INCREMENTAL=0` и
`RUSTFLAGS="--remap-path-prefix=$PWD=/dshr --remap-path-prefix=$PWD/target=/target -C debuginfo=0"`
даёт побайтово одинаковый бинарь при том же toolchain: проверка
`scripts/check-reproducible.sh` сравнивает два независимых target-каталога.
CI использует эти переменные; `cross`-сборка Linux aarch64 может отличаться
путями внутри контейнера.

## Границы

- Архивы детерминированы (одинаковый бинарь → одинаковый sha256), но сами бинари
  не воспроизводимы побайтово: зависят от toolchain и окружения раннера.
- `dshr.rb` (GitHub Releases) и `dshr-ghcr.rb` — бинарные формулы с блоками
  `bottle do`, а не `brew bottle`-выгрузки: бутылки собирает
  `scripts/package-bottle.sh`, поэтому они не сверяются с `brew bottle --merge`.
- Релизный прогон на теге `v0.1.0` проверен (16.11.2026); начиная с `0.2.0`
  процедура та же: зелёный `main`, `workflow_dispatch`-dry-run, затем тег на
  том же коммите. Старые теги и артефакты не перезаписываются.
- Ключ подписи один; ротации и отзыва ключей нет.
- Публичный ключ первого релиза (`SHA256SUMS.pub`) должен быть продублирован
  в этом документе после первого подписанного релиза; пока секрет
  `DSHR_RELEASE_KEY` может быть не задан и `.sig` отсутствует — это видно в
  списке ассетов и не маскируется.
- macOS-приложение подписывается ad-hoc; Developer ID/notarization не
  планируются (решение владельца 17.12.2026), пайплайн с `APPLE_*` остаётся
  опциональным на случай смены решения. Windows-бинари и NSIS-инсталлятор
  подписываются Authenticode при `WINDOWS_CERTIFICATE`; без секретов
  SmartScreen предупреждает о неизвестном издателе. Решение владельца (15.12.2026):
  платный сертификат не покупается, macOS — ad-hoc; SignPath Foundation отклонил
  заявку 16.12.2026, Windows-подпись не планируется (B1 снят). Сборка
  установщика из исходников описана в [WINDOWS.md](WINDOWS.md), порядок
  включения подписи — в [SIGNING.md](SIGNING.md).

## Windows installer

`dshr-<version>-setup.exe` собирает `scripts/package-windows.ps1` — тот же
скрипт, что документирован для самостоятельной сборки в
[WINDOWS.md](WINDOWS.md). Джоб `desktop-windows` в `release.yml` ставит NSIS
(Chocolatey), вызывает скрипт, упаковывает zip из его staging-каталога и
проверяет оба артефакта: zip (PK-магия, два exe, `vcruntime140.dll`),
установщик (PE-магия) и сценарий «тихая установка `/S` → файлы, ярлыки, запись
в HKCU, PATH → тихое удаление `/S` → чисто». Оба артефакта получают GitHub
build provenance; установщик входит в `SHA256SUMS` и в ассеты релиза.

Инсталлятор per-user (без прав администратора): `dshr.exe` + `dshr-desktop.exe`
+ app-local `vcruntime140.dll` + лицензии в `%LOCALAPPDATA%\dshr`, ярлыки в
Start Menu и на рабочем столе, запись в «Программы и компоненты» (HKCU),
опциональное добавление в пользовательский PATH; uninstaller удаляет файлы,
ярлыки, запись и PATH-запись, но **не трогает** `%USERPROFILE%\.dshr`.
Установщик проверяет x64 и WebView2 (без него предлагает официальную страницу
загрузки, а в тихом режиме завершается ошибкой). Установщик входит в релизы начиная с `v0.3.0`; в `v0.2.1` и раньше его нет.


### v0.2.0 (14.12.2026)

`v0.2.0` опубликован на коммите `5e98943`: 17 ассетов, GHCR-индекс
`ghcr.io/maximusmakarov/dark-harness/dshr:0.2.0` со всеми четырьмя
платформами. При штатном прогоне на теге джоба `build (aarch64-apple-darwin)`
дважды была отменена GitHub из-за нехватки macOS-раннеров (15-минутный лимит
очереди). Релиз собран recovery-workflow `.github/workflows/publish-release.yml`
из артефактов тега и `dist-aarch64-apple-darwin` успешного dry-run `dc6b0e1`
(код совпадает, отличается только документация). Tap
`maximusmakarov/homebrew-dshr` требует ручного `scripts/sync-homebrew-tap.sh`
после публикации формулы — у автоматики нет доступа к tap.


### v0.2.1 (15.12.2026)

`v0.2.1` опубликован штатным `release.yml` на теге `v0.2.1` (коммит `0ffd5d4`):
17 ассетов, GHCR-индекс `ghcr.io/maximusmakarov/dark-harness/dshr:0.2.1`
с четырьмя платформами. `SHA256SUMS` теперь строится из самих release-файлов
(14 строк, все с именами) и проверяется через `sha256sum -c`. Релиз содержит
исправление plugin-route auth для `EventSource`/XHR/`sendBeacon`, query-token
на HTTP-маршрутах, очистку credential-заголовков на upgrade, а также
исправления release-workflow и retry запуска Chromium.


### v0.3.0 (15.12.2026)

Первый релиз **Dark Harness** (`maximusmakarov/dark-harness`): 18 ассетов,
включая `dshr-0.3.0-setup.exe`, `dshr-0.3.0-macos.zip` с подписью
(ad-hoc, без notarization) и GHCR-индекс `ghcr.io/maximusmakarov/dark-harness/dshr:0.3.0`
на четырёх платформах. `SHA256SUMS` содержит 15 строк с именами файлов.
Homebrew tap обновлён автоматически workflow `sync-formula.yml` до 0.3.0.
Windows AppContainer включён по умолчанию; Windows Authenticode-подпись
поддерживается пайплайном, но без сертификата (`WINDOWS_CERTIFICATE`) установщик
и exe остаются неподписанными. Платная Apple-подпись/notarization не
используется — ad-hoc; SignPath Foundation отклонил заявку 16.12.2026, Windows-
подпись не планируется (личное использование, B1 снят).
