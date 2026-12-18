Русский | [English](desktop-updater-2026-12-17.en.md)

# Отчёт t11: пользовательские обновления desktop для Windows/Linux

Дата: 17.12.2026. Закрывает FP-12: updater `dshr-desktop` проверяет GitHub
Release, но скачивание и установка остаются отдельными действиями пользователя
(трей/Settings); автоматической замены файлов нет. Код:
`crates/desktop/src/updates.rs`, `crates/desktop/src/main.rs`,
`crates/desktop/Cargo.toml`.

## Что изменено

- `parse_release` выбирает платформенные ассеты:
  `dshr-<version>-setup.exe` (Windows), `dshr-<version>-linux-desktop.tar.gz` и
  `dshr_<version>_amd64.deb`/`_arm64.deb` (Linux), плюс `SHA256SUMS`,
  `SHA256SUMS.sig` и `SHA256SUMS.pub`.
- `choose_asset`: macOS — zip; Windows — `setup.exe`; Linux — `.deb` для
  системной установки (`/usr/...`, `/opt/...` или каталог без права записи) и
  portable tar для остальных; при отсутствии подходящего ассета — ошибка
  `asset`. Для `aarch64` выбирается `_arm64.deb`, если он опубликован.
- `SHA256SUMS` обязателен; SHA-256 считается встроенным `ring` (без внешних
  `shasum`/`sha256sum`). Если в релизе есть `SHA256SUMS.sig`, подпись
  проверяется по `SHA256SUMS.pub`. `DSHR_UPDATE_PUBLIC_KEY` (32-байтный hex)
  включает строгий режим: подпись обязательна и должна совпадать с закреплённым
  ключом. Неподписанные релизы допустимы (решение владельца); без закреплённого
  ключа подпись из того же релиза — проверка согласованности, не аутентификация.
- **Windows:** `download_update` сохраняет `setup.exe`, не распаковывая его.
  `install_downloaded_update` пишет `install-update.cmd`, который ждёт PID
  приложения, запускает `setup.exe /S` (per-user NSIS) и открывает
  `%LOCALAPPDATA%\dshr\dshr-desktop.exe` (иначе — текущий exe).
- **Linux:** `install_downloaded_update` для `.deb` запускает `xdg-open`
  (пользователь подтверждает установку в пакетном менеджере); для portable tar
  helper `install-update.sh` после выхода приложения заменяет
  `dshr-desktop` и `dshr` рядом с текущим бинарём и перезапускает его. Для
  системного каталога без права записи возвращается ошибка `install`.
- Settings (`update_install`) после успешного `Install` завершает приложение
  через 500 мс, чтобы helper мог заменить файлы; при ошибке окно остаётся
  открытым с типизированным статусом. Трей-кнопка уже завершала приложение.
- `classify_update_error` расширен: `signature` — новый тип, `asset` понимает
  Windows/Linux-ассеты, `install` — ошибки helper/каталога/`xdg-open`.
- Свободное место: `df -k` на macOS/Linux, PowerShell `Get-PSDrive` на Windows;
  минимум 250 МиБ, ошибка `disk`.
- Фоновая проверка в `app.rs` по-прежнему только уведомляет; скачивание и
  установка — только по явному действию пользователя.

## Проверки

- `cargo test --manifest-path crates/desktop/Cargo.toml` — 63 unit + 3
  `single_instance`; новые тесты: `selects_update_assets_and_checksums`,
  `selects_platform_specific_assets`, `verifies_checksums_and_signatures`,
  `fetches_and_verifies_the_release_signature`,
  `linux_install_helper_replaces_binaries_and_restarts`,
  `install_helpers_wait_for_exit_and_are_user_initiated`,
  `finds_platform_update_artifacts`.
- `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets --locked -- -D warnings`
  и `cargo fmt --manifest-path crates/desktop/Cargo.toml -- --check` — чисто.
- **Linux helper simulation** (на macOS-хосте, `#[cfg(unix)]` тест): stage с
  `dshr-desktop` (пишет marker при запуске) и `dshr`; helper с несуществующим
  PID заменяет target и `dshr`, marker появляется; проверено, что запущен новый
  бинарь.
- **Windows VM simulation** (Windows 11 24H2 QEMU): скрипт
  `WINDOWS_INSTALL_SCRIPT` скопирован как `C:\work\t11\install-update.cmd`;
  `target.cmd` пишет marker; в качестве setup использован
  `C:\Windows\System32\where.exe` (быстро завершается, exit 2) с `/S`; helper
  запущен с несуществующим PID и `LOCALAPPDATA=C:\work\t11\local`. Результат:
  `RAN:0`, `MARKERYES` — скрипт прошёл ветку setup и запустил target.
- Проверка скачивания подписи: `fetches_and_verifies_the_release_signature` читает
  `SHA256SUMS.sig`/`.pub` через `file://` (локальный fixture, без сети);
  проверка подписи сгенерированным `dshr_sign::keygen`; подмена подписи
  отклоняется.

## Остаточные границы

- Нет delta-обновлений: полный ассет скачивается заново; `updates/` не
  очищается автоматически.
- Ошибки helper после выхода приложения (занятый файл, отказ установщика,
  отсутствие обработчика `.deb`) не попадают в `desktop-update-state.json`;
  статус показывает последнее известное состояние до следующего запуска.
- Windows обновляет portable-сборку через установку в `%LOCALAPPDATA%`, а не
  заменой старых файлов; Linux `.deb` требует графического обработчика
  `xdg-open` и подтверждения пользователя; desktop-пакета для `aarch64` нет
  (только `amd64` `.deb` и общий tar).
- Без `DSHR_UPDATE_PUBLIC_KEY` подпись из того же релиза не даёт аутентификации;
  неподписанные сборки разрешены решением владельца. Полный список —
  [LIMITATIONS.md](../LIMITATIONS.md) §2.9.
