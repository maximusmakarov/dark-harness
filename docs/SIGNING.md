Русский | [English](SIGNING.en.md)

# Политика подписи сборок

Целостность релизов Dark Harness проверяется через `SHA256SUMS`, GitHub build provenance
(attestation) и сборку из исходников по тегу. Подпись кода — отдельный слой:
она снимает предупреждение ОС, но не заменяет проверку контрольных сумм.
Внешних блокеров подписи нет: `B1` снят решением владельца 17.12.2026 (SignPath Foundation отклонил заявку 16.12.2026, платная подписка/сертификат не планируются — личное использование, сборка без подписи); `B2` снят решением владельца 17.12.2026 — Apple Developer ID/notarization не планируются (личное использование, ad-hoc).

## Текущий статус

| Платформа | Артефакты | Сейчас | Блокер |
|---|---|---|---|
| Windows | `dshr.exe`, `dshr-desktop.exe`, `dshr-<version>-setup.exe` | не подписаны (решение владельца: Windows-подпись не планируется; SignPath Foundation отклонил заявку 16.12.2026, платная подписка/сертификат не планируются); SmartScreen предупреждает; пайплайн и dry-run опциональны | — (B1 снят) |
| macOS | `.app` в `dshr-<version>-macos.zip` и DMG | ad-hoc (`codesign --sign -`), без notarization; решение владельца 17.12.2026: Developer ID/notarization не планируются, пайплайн остаётся опциональным | — (B2 снят) |

## Windows Authenticode

### Что уже готово

- `scripts/sign-windows.ps1` берёт base64 `.pfx` из `WINDOWS_CERTIFICATE` и пароль
  из `WINDOWS_CERTIFICATE_PASSWORD`, подписывает файлы `signtool sign /fd SHA256`
  с timestamp DigiCert и проверяет их `signtool verify /pa /v`. Без сертификата
  скрипт — явный no-op; частичная конфигурация (пароль без сертификата,
  сертификат без пароля) — ошибка, а не тихий пропуск.
- `scripts/package-windows.ps1` подписывает staged `dshr.exe`/`dshr-desktop.exe`
  и затем NSIS-установщик при наличии `WINDOWS_CERTIFICATE`.
- `.github/workflows/release.yml`: джоб `build` подписывает и проверяет
  Windows CLI, джоб `desktop-windows` подписывает exe/установщик и отдельным
  шагом проверяет `Get-AuthenticodeSignature` со статусом `Valid` для обоих exe
  и установщика.
- `scripts/test-sign-windows.ps1` — dry-run без внешних секретов: создаёт
  временный самоподписанный сертификат, доверяет ему в текущем пользователе,
  подписывает копию системного PE (`whoami.exe`) и проверяет подпись. CI
  выполняет его на `windows-latest`; timestamp для dry-run отключается
  `DSHR_SIGN_TIMESTAMP_URL=none`, релиз всегда ставит timestamp.
- `B1` снят решением владельца (17.12.2026): SignPath Foundation отклонил заявку
  16.12.2026 из-за недостаточной публичной узнаваемости; платная подписка/сертификат
  не планируются (личное использование), артефакты остаются без подписи.

### Чек-лист включения (B1, если решение изменится)

1. Получить подписывающий материал одним из путей:
   - **SignPath Foundation (бесплатно для OSS):** заявка отклонена 16.12.2026;
     повторная заявка или платная подписка SignPath — только при смене решения,
     затем подключить GitHub App / action и выпустить сертификат;
   - **платный Authenticode-сертификат:** выпустить code-signing сертификат,
     экспортировать `.pfx`, закодировать в base64.
2. Для PFX-пути выставить секреты репозитория `WINDOWS_CERTIFICATE` (base64 `.pfx`)
   и `WINDOWS_CERTIFICATE_PASSWORD`. Для SignPath-пути — секреты/переменные
   SignPath по его документации; если подпись делает SignPath, сохранить
   проверку `Get-AuthenticodeSignature` после шага подписи, а `sign-windows.ps1`
   оставить для локальной сборки и PFX-варианта.
3. Запустить `release.yml` через `workflow_dispatch` с версией (dry-run без
   публикации релиза) на коммите-кандидате.
4. Проверить в логе шаги «sign Windows ...» и «verify Windows signatures» и
   отсутствие ошибок; при красном — не выпускать тег.
5. Скачать артефакты dry-run и проверить:

```powershell
Get-AuthenticodeSignature .\dshr-<version>-setup.exe | Format-List Status, SignerCertificate
Get-AuthenticodeSignature .\dshr.exe | Format-List Status, SignerCertificate
```

6. Записать номер зелёного прогона, коммит и версию в `RELEASE.md`/реестр
   решений. SmartScreen должен показывать издателя вместо «неизвестный издатель».

### Проверка подписи

```powershell
$sig = Get-AuthenticodeSignature .\dshr-<version>-setup.exe
$sig.Status            # Valid
$sig.SignerCertificate.Subject
```

## macOS: ad-hoc и Developer ID

### Решение владельца

Apple Developer ID и notarization не планируются (решение владельца 17.12.2026):
продукт только для личного пользования. `.app` подписывается ad-hoc
(`scripts/package-desktop.sh`, `codesign --force --deep --sign -`) и не
нотаризуется. Пайплайн Developer ID/notarization остаётся в репозитории как
опциональный на случай изменения решения; чек-лист ниже — не план, а заготовка.

### Что уже готово

- `scripts/package-desktop.sh` при заданном `DSHR_CODESIGN_IDENTITY` подписывает
  Developer ID с `--options runtime --timestamp`, иначе — ad-hoc; в обоих
  случаях проверяет `codesign --verify --deep --strict`.
- `scripts/notarize-app.sh` подписывает, проверяет, отправляет `notarytool
  submit --wait`, делает `stapler staple`/`validate` и `spctl --assess`.
  Режим `--dry-run` проверяет полноту входов и печатает команды, не обращаясь
  к Apple; без любого из `DSHR_CODESIGN_IDENTITY`/`APPLE_ID`/`APPLE_TEAM_ID`/
  `APPLE_APP_PASSWORD` скрипт падает.
- `.github/workflows/release.yml`: джоб `desktop` проверяет, что подписывающие
  секреты заданы либо все, либо ни одного (частичная конфигурация — ошибка),
  импортирует `.p12`, нотаризует при наличии секретов и проверяет, что подпись —
  именно `Developer ID Application`.
- `scripts/test-signing.sh` — dry-run в macOS-CI: синтаксис скриптов, отказ при
  каждом отсутствующем секрете, `--dry-run` с полным окружением и `.app`.
- `B2` снят решением владельца (17.12.2026): платный сертификат не покупается,
  Developer ID/notarization не планируются.

### Чек-лист включения (B2, если решение изменится)

1. Оформить Apple Developer Program и выпустить сертификат
   `Developer ID Application`; создать app-specific password для `notarytool`.
2. Экспортировать сертификат и ключ в `.p12` с паролем, закодировать в base64.
3. Выставить секреты репозитория: `APPLE_ID`, `APPLE_TEAM_ID`,
   `APPLE_APP_PASSWORD`, `APPLE_CERTIFICATE` (base64 `.p12`),
   `APPLE_CERTIFICATE_PASSWORD`, `DSHR_CODESIGN_IDENTITY` (точное имя
   identity из `security find-identity -v -p codesigning`).
4. Запустить `release.yml` через `workflow_dispatch` на коммите-кандидате;
   проверить шаги «check signing inputs», «import signing certificate»,
   «notarize» и «verify macOS signature».
5. Скачать `.app`/DMG из dry-run и проверить:

```bash
codesign --verify --deep --strict --verbose=2 dshr.app
codesign -dv --verbose=4 dshr.app 2>&1 | grep "Authority=Developer ID Application"
xcrun stapler validate dshr.app
spctl --assess --type execute --verbose=2 dshr.app
```

6. Записать прогон/коммит и обновить решение владельца в документации. При
   ad-hoc сборке `spctl`/Gatekeeper может предупредить — это ожидаемое поведение.

## Проверка скачанного

```bash
shasum -a 256 -c SHA256SUMS
gh attestation verify <artifact> --repo maximusmakarov/dark-harness
```

Сообщения о подозрительных или скомпрометированных сборках: maximus.makarov@mail.ru.
