Русский | [English](b8-non-elevated-2026-12-19.en.md)

# B8: strict-прогон на non-elevated D-10 (19.12.2026)

> **Native-приёмка (19.12.2026): финальный `b8_verdict: passed`.** Этот отчёт
> остаётся историческим для QEMU/TCG-диагностики; приёмочный прогон на native
> Windows Server 2019 x64 — [b8-native-2026-12-19.md](b8-native-2026-12-19.md).

> **Retest t17 (19.12.2026, после t15/t16, финальное дерево):** пересобраны
> `dshr.exe` sha256 `6c6b97e1…c796` (78 304 768 Б) и test exe `d753e9cc…aa1d`;
> гостевое sha совпало; baseline снова очищен (`manual_aces_before=[]`).
> 1) strict Cordis `cordis_sidecar_starts_from_helper_only_aces` — **PASSED**
> (105.96 с): `acl_restored_after_run=true`, `acl_restored_after_repeat=true`,
> `profile_cleanup` asserted (exact DACL restored, per-run ACE снят, журнал/state
> clean), marker `outside=DENIED secret=DENIED node=v24.21.0`, repeat_ok=true,
> `startup_timeout_secs=30` без override; `acl_before==acl_after` (icacls).
> 2) A-3 ACL live — **7/7 passed** (job 0032, все exit=0: 26.09/11.52/42.85/
> 35.62/41.13/17.86/27.68 с).
> 3) `npx_cmd_shim_is_executable`: как есть — FAILED на TCG (85.97 с, `:1326`,
> 60-с test-level `DSHR_SANDBOX_TIMEOUT_SECS`); диагностический прогон с этим
> timeout 240 (только в тесте, прод-дефолты 30 с не тронуты) — **PASSED**
> (47.74 с) → TCG-тайминг, не продуктовый дефект.
> Итог: `b8_verdict: blocked_external` — единственная оставшаяся граница:
> QEMU/TCG не приёмочный стенд по §5.1 (нужен native/self-hosted Windows x64
> non-elevated). Разделы ниже — исторический первый прогон t3.


> **Обновление t15 (19.12.2026):** после исправлений A-3 все 7 live ACL-тестов
> прошли на этом же стенде (non-elevated `b8user`): [a3-acl-live-2026-12-19.md](a3-acl-live-2026-12-19.md).
> Раздел «A-3 ACL live-тесты: 0/7» ниже — исторический первый прогон; вердикт B8
> (`blocked_external`, QEMU/TCG не приёмочный стенд) не меняется.

**`b8_verdict: blocked_external` — B8 НЕ закрыт.** Strict-тест
`cordis_sidecar_starts_from_helper_only_aces` прошёл под обычным `b8user`
(`test_verdict: passed`), но приёмочные условия §5.1 не выполнены:
стенд QEMU/TCG — только диагностика; после `dshr prompt` секрет остаётся
захардленным (`acl_restored_after_run=false`, `acl_restored_after_repeat=false`);
все 7 Windows live ACL-тестов A-3 упали. Машинный манифест:
[b8-non-elevated-2026-12-19.json](b8-non-elevated-2026-12-19.json).

## Кто, где, когда

- Стенд D-10: QEMU 11.1.4, TCG (multi-thread), Windows 11 Enterprise Evaluation
  24H2 **10.0.26100.10251** x64 (UBR вырос с 1742 после установки обновлений,
  пока VM простаивала). Образ `.vm/win11.qcow2` (mutable, sha256 не считался);
  ISO sha256 `755a90d4…622ae`.
- Пользователь: `DESKTOP-SUFJGS1\b8user`, SID `…-1002`, только `Users`,
  Medium integrity, `IsAdmin=False`, интерактивная консольная сессия 1
  (`WinSta0`, `UserInteractive=True`), задачa `dshr-d10-agent` (AtLogOn,
  InteractiveToken, Limited). Это тот же non-elevated вход, что в D-10.
- Node ровно `v24.21.0`: `C:\b8\d10\node-v24.21.0-win-x64\node.exe`
  (sha256 `ba4e6d11…c6c32`), absolute `DSHR_NODE`, `DSHR_RUNTIME_AUTO=0`.
- Бинарь: release `x86_64-pc-windows-gnu` `dshr.exe` 78 291 456 Б,
  sha256 `764e9a9691ad1b123595801b0c25317ed93a96bffd8951e80a07041dc18341a0`
  (HEAD `3119e84` + незакоммиченные A-3/t12 и др., сборка 19:00 local).
  Его же положили по пути `CARGO_BIN_EXE_dshr`, который вшит в тестовый exe:
  `C:\Users\maksim\DeepSeekHarnessRust\target\x86_64-pc-windows-gnu\debug\dshr.exe`.
- Тестовый exe `windows_sandbox.exe` (build `0f5b5412…`, sha256 `15c47462…88d01`)
  запускался из `C:\b8\d10\b8test` через `scripts/windows-d10/run-b8-test.cmd`
  заданиями `0010…0014` в сессии b8user.
- Время прогона: strict B8 — `16:18:53Z–16:22:24Z` (135.88 с); остальные
  батчи — `16:24Z–16:31Z`. Манифест — `2026-12-19T16:32:08Z`.

## Базовый ACL перед прогоном

Перед strict-тестом `manual_aces_before=[]`. Чтобы этого добиться, сняты
S-1-15-2-2 metadata ACE (`0x100080`), оставшиеся на предках от прошлых
helper-прогонов (`C:\`, `C:\Users`, `C:\Users\b8user\AppData\Local\Temp` и
родители, `C:\b8`, `C:\b8\d10`); после чистки все предки дают S-1-15-2-2=0
(`scripts/windows-d10/clean-baseline*.ps1`). Других изменений ACL не вносилось.
После прогона helper сам добавил S-1-15-2-2 на ожидаемых предках
(`manual_aces_after`: Temp-цепочка, `C:\b8\d10`, `C:\b8`, `C:\` и т.д.).

## Strict B8 (cordis): что прошло

`windows_sandbox.exe --ignored --exact cordis_sidecar_starts_from_helper_only_aces --nocapture`,
`DSHR_REQUIRE_LIVE=1`, default policy, `startup_timeout_secs=30` (без override,
assert в тесте; `startup_timeout_overridden=false`):

- `cordis__probe__probe` зарегистрирован; `bootstrap.mjs` записан;
- маркер: `outside=DENIED secret=DENIED node=v24.21.0`; outside-файла нет;
- B-repeat: второй `dshr prompt` тоже успешен (`repeat_ok=true`);
- helper-only ACE: `manual_aces_before=[]`, гранты добавил helper;
- `dshr cordis timing: mcp-startup 12.806s`, `ready 12.809s`;
  helper: `build 6.27s`, `hardening 46ms`, `spawn 209ms`, `setup 7.54s`
  (под TCG первый grant node-dir — 5.47 с);
- `test result: ok. 1 passed; 0 failed; finished in 135.88s`.

## Strict B8: что НЕ выполнено

- **ACL не восстановлен после выхода**: `acl_restored_after_run=false` и
  `acl_restored_after_repeat=false`. После prompt `.env` имеет
  `b8user:(F) Administrators:(F) SYSTEM:(F)` — наследование выключено.
  Helper убивается при drop долгоживущего MCP-клиента (`kill_on_drop`), его
  restore не выполняется; prompt-flow не вызывает `dshr sandbox repair`.
  Журнал позволяет восстановить (repair/следующий `begin`), но §5.1 требует
  восстановленный ACL уже после выхода.
- **Стенд не приёмочный**: QEMU/TCG по §5.1 — только диагностика; нативного
  non-elevated Windows x64 / self-hosted раннера в этом окружении нет.
- **A-3 live-тесты**: 0/7 прошли (ниже).
- `npx_cmd_shim_is_executable` упал (см. ниже).

## Остальные targeted-тесты (D-10, b8user)

| Тест | Класс | Результат |
|---|---|---|
| `cordis_sidecar_starts_from_helper_only_aces` | B8 | passed, 135.88 с (но см. «не выполнено») |
| `direct_node_plugin_in_appcontainer` | A | passed, 13.52 с |
| `mcp_cmd_shim_outside_workspace` | C | passed, 10.45 с |
| `npx_cmd_shim_is_executable` | C | **failed**, 95.60 с — assert `windows_sandbox.rs:1256`: «npx failed without an explicit network/cache error»; вывод — только helper-timing (похоже на срабатывание 60-с `DSHR_SANDBOX_TIMEOUT_SECS` под TCG; перепроверить на native) |
| `setup_timeout_does_not_kill_long_lived_child` | F1 | passed, 8.60 с |
| `setup_failure_stays_fail_closed` | F1 | passed, 1.02 с |
| `mcp_sidecar_survives_past_setup_timeout` | F1 | passed, 22.21 с |
| `persistent_shell_survives_setup_timeout_and_dies_with_session` | F1 | passed, 7.58 с |
| `appcontainer_protected_read_scope_denies_workspace_secrets` | AppContainer | passed, 3.85 с |
| `appcontainer_allows_workspace_write_and_denies_outside` | AppContainer | passed, 2.72 с |
| `the_helper_rejects_network_allow` | AppContainer | passed, 0.25 с |

## A-3 ACL live-тесты: 0/7 passed (findings)

| Тест | Ошибка / строка |
|---|---|
| `acl_journal_restores_original_dacl_after_normal_exit` | `:1564` icacls `.env` после выхода != до: после есть `(I)` у SYSTEM/Administrators/b8user, до — без `(I)`; exact-original-DACL restore не совпал |
| `acl_journal_records_run_sid_roots_sddls_and_phase` | `:1627` `journal["sid"]` не начинается с `S-1-15-2-1-` |
| `acl_kill_helper_journal_is_repaired_idempotently` | `:1471` timeout 30 с: не дождались hardened secret при живом helper |
| `acl_hardening_failure_rolls_back_and_keeps_secret_closed` | `:1844` exit helper `Some(1)`, ожидался `Some(125)` при инъекции отказа hardening |
| `acl_concurrent_helpers_keep_secret_hardened_until_last_exit` | `:1471` timeout 30 с: не дождались active первого helper |
| `acl_secret_created_during_run_is_not_hardened_boundary` | `:2018` `per_run_ace_present(workspace)=false`, пока helper активен |
| `acl_explicit_home_flag_is_shared_with_repair_and_doctor` | `:1471` timeout 30 с: не дождались journal под явным `--home` |

Это первые live-исполнения этих тестов (на macOS были только host-unit и
Windows-GNU check). Часть таймаутов может быть ускорена TCG-медленностью
(30-с `wait_until`), но падения `:1564`, `:1627`, `:1844`, `:2018` —
функциональные расхождения, которые нужно разобрать и исправить до B8.

## Артефакты и что осталось

- В репозитории: этот отчёт + `.en.md`, [JSON-манифест](b8-non-elevated-2026-12-19.json),
  `scripts/windows-d10/run-b8-test.cmd`, `jobs/0010…0014`, `clean-baseline*.ps1`.
- Локально (`.vm/d10/artifacts/`, вне git): `b8-cordis-run.txt` (полный вывод
  strict-теста + artifact `cordis-sidecar.json`), `cordis-sidecar.json`,
  `0011-strict-ac.out.txt`, `0012-f1.out.txt`, `0013-acl.out.txt`,
  `0014-appcontainer.out.txt`, `b8-npx_cmd_shim_is_executable.out.txt`,
  `b8-acl-normal-exit.out.txt`, `baseline-before.txt`, `baseline-after2.txt`.
- В гостевой VM: `C:\b8\d10\logs\b8-*.out`, `0010…0014-*.out`,
  `C:\Users\maksim\DeepSeekHarnessRust\target\x86_64-pc-windows-gnu\tmp\windows-b8\cordis-sidecar.json`.

**Осталось:** (1) исправить A-3 live-падения (`:1564`, `:1627`, `:1844`, `:2018`,
затем таймауты); (2) обеспечить восстановление hardened ACL/снятие per-run
ACE после `dshr prompt` (вызывать repair/finish в prompt-flow или дождаться
graceful helper exit); (3) перепроверить `npx_cmd_shim_is_executable` на
native; (4) повторить strict B8 на нативном/self-hosted Windows x64 под
обычным пользователем — только тогда возможен `b8_verdict: passed`.
QEMU/TCG-прогон остаётся диагностическим доказательством.
