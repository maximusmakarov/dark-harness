Русский | [English](non-elevated-appcontainer-2026-12-19.en.md)

# Non-elevated AppContainer: безымянная window station (19.12.2026)

**Итог: дефект исправлен и проверен на D-10 под обычным `b8user`; admin-регрессия
проходит.** Strict B8 (helper-only ACE, Cordis sidecar, default-30, повторный
прогон) остаётся задачей t3 — здесь закрыт только блокер спавна AppContainer.
QEMU/TCG по §5.1 — диагностический стенд.

## Причина

`vendor/sandboxrs-windows/src/backend/appcontainer/spawn.rs` →
`PrivateDesktop::create` вызывал
`CreateWindowStationW("dshr-<pid>-<seq>", 0, WINSTA_ALL_ACCESS, &attributes)`.
По MSDN имя window station может задавать только член группы Administrators,
поэтому у стандартного пользователя вызов возвращал `ERROR_ACCESS_DENIED (5)`.
Это и было `dshr sandbox: I/O error: Access is denied. (os error 5)` на фазе
`spawn()` (фазы `build`/`ancestors`/`hardening` уже проходили).

Изоляция (D-10, 19.12): под `b8user` именованная станция — err 5 в трёх
вариантах SD; безымянная `CreateWindowStationW(NULL, …)` — OK
(`Service-0x0-42e6c$`); под admin dshr именованная — OK.

## Механизм исправления

- `CreateWindowStationW(NULL, 0, WINSTA_ALL_ACCESS, &attributes)` — безымянная
  станция. Система сама выводит имя из logon session; фактическое имя
  читается через `GetUserObjectInformationW(station, UOI_NAME, …)` и
  используется в `STARTUPINFO.lpDesktop = "<station>\\<desktop>"`.
- Desktop создаётся по-прежнему с тем же `PipeSecurityDescriptor::desktop`
  (SDDL: current user + точный AppContainer SID + SY + BA + `ML;LW`), но с
  уникальным именем `dshr-<pid>-<seq>`: у безымянной станции имя общее на
  logon session, поэтому общий `"Default"` мог бы столкнуться у параллельных
  helper'ов. `WINSTA_ALL_ACCESS` и SD не ослаблены; WinSta0 не используется.
- Для неинтерактивных service-сессий (OpenSSH в session 0) безымянная форма
  недоступна даже администратору (проверено: err 5). Там, и только там,
  сохранена прежняя именованная форма как compatibility-ветка: она работает
  лишь у Administrators, стандартный пользователь её не получает (обе формы
  идут с одним и тем же unelevated token; fallback на elevation нет).
- Cleanup: `Drop`/error-пути по-прежнему закрывают desktop и станцию;
  inherited handles (`PROC_THREAD_ATTRIBUTE_HANDLE_LIST`, stdio pipes) и
  `CreateProcessW` не менялись.

Файл: `vendor/sandboxrs-windows/src/backend/appcontainer/spawn.rs`
(`PrivateDesktop::create`, новый `window_station_name`).

## Доказательства «до/после» (D-10, `b8user`, Medium, не admin)

| Сценарий | До (`dshr-a3.exe`, 19.12 ~11:40Z) | После (`dshr-fix.exe`, 12:03–12:07Z) |
|---|---|---|
| `__sandbox-exec --mode workspace-write` inside/outside | exit 125, `I/O error: Access is denied. (os error 5)`; `inside.txt` нет | exit 1 (отказ записи наружу), `inside.txt` есть, outside-файл отсутствует, в stderr `Access is denied.` на наружную запись |
| `__sandbox-exec … node.exe --version` | не запускался | `v24.21.0`, exit 0 |
| `--read-scope protected` | exit 125 | exit 0; `env_read.txt` = 0 байт, `ok_read.txt` = `ok` (секрет `.env` не прочитан) |
| `--mode read-only` | exit 125 | exit 1, `ro.txt` отсутствует |
| `--network deny` (`curl https://example.com`) | exit 125 | exit 6 (DNS fail, сети нет) |
| `--network allow` | exit 125 (Access denied) | exit 125 + `network access is not supported by the Windows AppContainer backend` |
| ACL workspace после выхода | per-run ACE нет | per-run ACE нет (`icacls`: только базовые записи) |
| два параллельных helper'а (`0009-concurrency`) | — | оба exit 0, оба файла внутри workspace созданы (спавн 450 и 784 мс; wait 5.0 и 11.2 с) |

Тайминги после фикса (DSHR_SANDBOX_TIMING=1): `build 290ms → ancestors 13ms →
hardening 67ms → spawn 322ms → setup 9.9s → wait 215ms` (TCG, первый прогрев);
последующие запуски — setup ~1 с. До фикса после `hardening` печаталось
`dshr sandbox: I/O error: Access is denied. (os error 5)`.

## Admin-регрессия

- `dshr-fix.exe __sandbox-exec --mode workspace-write --workspace C:\b8\d10\ws-admin-fix --read-scope protected -- cmd /C "echo inside>inside.txt"` под `dshr` (admin, SSH, session 0): **exit 0**, `inside.txt` есть, timing `spawn 250ms`.
- Здесь срабатывает именованная compatibility-ветка (в session 0 безымянная форма даёт err 5 даже админу). Это сохраняет прежнее поведение admin/CI.
- `cargo clippy -p sandboxrs-windows --target x86_64-pc-windows-gnu -- -D warnings` — OK;
  `cargo check -p dshr-cli --target x86_64-pc-windows-gnu` — OK; `rustfmt --check` изменённого файла — OK.

## Сборка и артефакты

- `dshr-fix.exe`: `cargo build --release -p dshr-cli --target x86_64-pc-windows-gnu`,
  78 291 456 Б, sha256 `0d881338a05737644a008d5f5519658842030a43c8df842e49ca7b227cb47ef2`
  (HEAD 3119e84 + незакоммиченные A-3 и эта правка); гостевая копия
  `C:\b8\d10\dshr-fix.exe` совпала по sha256.
- Скрипты/задания: `scripts/windows-d10/` (`winsta-probe.ps1`,
  `winsta-probe2.ps1`, `winsta-probe3.ps1`, `conc1.cmd`, `conc2.cmd`,
  `jobs/0005…0009`).
- Локальные логи (вне git): `.vm/d10/artifacts/0007-fix-smoke.out.txt`,
  `0008-fix-smoke.out.txt`, `0009-concurrency.out.txt`, `guest-logs.txt`.
  В гостевой VM: `C:\b8\d10\logs\*`, `C:\b8\d10\ws-smoke-fix\`.

## Что осталось

- Strict B8 на финальной сборке (helper-only ACE, Cordis sidecar, default-30,
  cleanup/repeat/non-elevated) — t3; этот отчёт B8 не закрывает.
- QEMU/TCG — только диагностика (§5.1); приёмочный B8 требует native или
  self-hosted Windows x64 с обычным пользователем.
- Windows live-тесты `windows_sandbox` (`--ignored`) не запускались: тестовый
  exe компилируется с абсолютным `CARGO_BIN_EXE_dshr` хоста, поэтому на гость
  его нужно переносить вместе с debug-бинарями; вместо этого выполнен
  документированный stand-прогон выше (те же сценарии A).
