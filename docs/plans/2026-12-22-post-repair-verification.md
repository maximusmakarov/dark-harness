[English](2026-12-22-post-repair-verification.en.md) | Русский

# V2. Финальная верификация после ремонтов t16/t18 — вердикты привязаны к текущим bytes

- **Дата:** 22.12.2026 (Europe/Moscow); свежие команды выполнялись 2026-12-21
  15:41–15:45 UTC.
- **Задача:** t20 (V2 final), участник `verification-qa`, attempt id
  `267c13d1-b321-497f-9813-d7214a6c224a`. Только верификация; продуктовый код
  этим проходом не менялся.
- **Проверяемые bytes:** `git rev-parse HEAD` =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` + 111 изменённых/новых путей;
  `target/debug/dshr` mtime 2026-12-21 18:24:07 +03:00, sha256
  `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b`,
  `--version` → `dshr 0.3.0`. Продуктовых исходников новее бинаря нет.
- **Вердикт: PASS на текущих bytes.** Все свежие гейты зелёные. RV1-F1…F8
  (t16) и RV3-F1…F3 (t18) подтверждены закрытыми; четыре регрессии
  permission-default и новый тест permission проходят; findings V1/V2 по
  Settings остаются закрытыми. Этот отчёт **перепривязывает** вердикты t15
  (раунд 3), t7 (RV1), t9 (RV3), t10 (RV4) и результаты ремонтов t16/t18 к
  sha256 выше. Более ранние отчёты и логи остаются историей и описывают прошлые
  bytes.

## 1. Команды и exit codes

Свежие логи: [round4/auto](../reports/2026-12-22-verification/round4/auto).

| # | Команда | Exit | Наблюдаемый результат | Лог |
|---|---|---:|---|---|
| 1 | `./formal/run_tlc.sh` | 0 | 10/10 пар ok; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127 distinct states; `all models checked` | [run_tlc.log](../reports/2026-12-22-verification/round4/auto/run_tlc.log) |
| 2 | `./formal/run_negative.sh` | 0 | 16 негативных контролей + 20 witnesses воспроизведены; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-verification/round4/auto/run_negative.log) |
| 3 | `cargo test -p dshr-server -p dshr-agent -p dshr-llm-deepseek -p dshr-kernels` | 0 | **318 passed, 0 failed, 1 ignored** (server 237, agent 51, deepseek 22 + 1 ignored, kernels 8) | [cargo-test-suite.log](../reports/2026-12-22-verification/round4/auto/cargo-test-suite.log) |
| 4 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warning, 0 ошибок | [cargo-check-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-check-desktop.log) |
| 5 | `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed | [cargo-test-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-test-desktop.log) |
| 6 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **490/490 checks passed**, 0 FAIL | [web-e2e.log](../reports/2026-12-22-verification/round4/auto/web-e2e.log) |
| 7 | `python3 scripts/check-doc-pairs.py` | 0 | **157 pairs checked** (156 до добавления этой пары отчёта), 0 problems | [check-doc-pairs.log](../reports/2026-12-22-verification/round4/auto/check-doc-pairs.log) |
| 8 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 из 74 reference ui), 35 owner decision, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-verification/round4/auto/check-vendor-inventory.log) |

## 2. Перепривязка TLA+ (I4) — PASS

| Модель | Позитивные конфигурации | Distinct states | Safety-инварианты | Темпоральные свойства |
|---|---|---:|---|---|
| `TurnDelivery` | `.cfg`, `Live.cfg` | 1891 / 1891 | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | `AcceptedTurnTerminal`, `PendingQuestionResolved` при `Fairness` |
| `MarketInstall` | `.cfg`, `Live.cfg` | 7800 / 7800 | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` |
| `SettingsWrite` | `.cfg` | 4127 | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes` | `RevisionNeverDecreases` |

- Свежий `all models checked` (10 пар; старые счётчики 84100, 9216, 1369850,
  67, 67 не изменились). Свежий negative-прогон: 16/16 контролей нарушают
  названный инвариант/свойство, 20/20 witness достигают цели — невакуумность
  подтверждена.
- Правка RV3-F1 (cancel перепроверяется перед обоими Completed-коммитами)
  сохраняет соответствие `TurnDelivery`: `CancelMonotonic` теперь соблюдается на
  обоих completion-fence; timed cancel-тесты — в §4. Исправления/тесты
  F10–F13 остаются в свежем наборе (`quality_settings` 6/6, `plugin_index` 9/9,
  http 64/64 включая permission-регрессии). TLA-findings нет.

## 3. Закрытие RV1-F1…F8 (t16) — проверено на текущих bytes

| Finding | Evidence закрытия (свежее) |
|---|---|
| **RV1-F1** строка link-opening отсутствует | `file-sidebar.js` теперь регистрирует официальный тип вкладки `browser` и рисует реальную browser-вкладку (URL bar + sandboxed iframe); свежий e2e PASS "official ui-chat link-opening row registers because the browser sidebar tab type exists" и "link-opening row keeps both In-App Sidebar and Default Browser values across reloads". Код: `crates/server/assets/next/file-sidebar.js:611,2489,2582`. |
| **RV1-F2** deepseek-chat-import отсутствует | Новый реальный `crates/server/src/chat_import.rs` с маршрутами `/v1/deepseek-chat-import/{limits,upload,account}` (`crates/server/src/lib.rs:745-754`) и строка/диалог General→Data. Свежий e2e PASS: строка регистрируется, диалог предлагает From account / Upload ZIP + workspace picker, реальный deepseek_data ZIP импортируется в workspace, строка скрывается при отключённом namespace. |
| **RV1-F3** permission default несовпадает/инертен | `host_settings.rs:72` default — официальный `workspace-write`; `permission_default_access` применяется при создании сессии. Свежий server-тест `permission_default_preset_is_official_and_applies_to_new_sessions ... ok`; свежий e2e PASS "permission.defaultPreset=read-only becomes the access of a newly created session". |
| **RV1-F4** Subagent allowed-models — свободный текст | Страница Subagent теперь грузит `/v1/config/providers` и рисует catalog-backed multi-select с loading/retry/unavailable saved models/валидацией; свежий e2e PASS "Subagent allowed models come from the real /v1/config/providers catalog (multi-select)", "Subagent picker saves enabled + allowedModels through its namespace with validation", "removing the unavailable saved model persists and it stays gone after reload". Код `settings-panels.js:2447-2510`. |
| **RV1-F5** runtime-проекции инертны | `AgentConfig.max_parallel_tools` (`crates/agent/src/lib.rs:315-316`) режет read-only батчи (`lib.rs:978-982`), связано с `host_settings::max_parallel_tool_calls`; subagent maxDepth/maxActive/enabled/allowedModels применяются в `ServerSubagentRunner`. Свежий e2e PASS "Agent loop Save persists the namespace and drives tools.max_parallel". Остальные namespace'ы задокументированы как stored-only (см. §6). |
| **RV1-F6** черновик Models теряется при 409 | `ProviderEditor` ключуется по `provider.id` (не по revision), чистые черновики принимают свежий snapshot, грязные сохраняют поля; 409 запускает refresh провайдеров. Свежий e2e PASS "a 409 conflict keeps the dirty provider draft alive (not remounted/reset)" и "after 409 and an external revision refresh the same draft applies successfully". Код `settings-panels.js:1240-1261,1845-1870`. |
| **RV1-F7** Creator не стартует задачу | `/v1/agent-presets/creator` теперь вызывает `start_turn` с orchestration preset после создания сессии (`agent_presets.rs:342`); свежий e2e PASS "Creator starts a real new Session task through the Host (turn_start + user_message in its journal)". Roster — Standard/Chat/PTC/Minimal, PTC/Minimal под гейтом. |
| **RV1-F8** нет discovery в Custom-provider | Вкладка Custom формы AddProviderForm теперь вызывает реальный `/v1/config/providers/discover` (сначала credential reference, checkbox picker, Add selected, empty/error) и отправляет найденные модели при создании. Свежий e2e PASS "Custom Add provider discovers models through /v1/config/providers/discover and offers a picker", "the discovered picker creates a real custom provider with the selected model", cleanup PASS. Код `settings-panels.js:1555,1712-1735`. |

## 4. Закрытие RV3-F1…F3 (t18) — проверено на текущих bytes

| Finding | Evidence закрытия (свежее) |
|---|---|
| **RV3-F1** cancel неверно классифицируется в final-prose / commit fence | Агент маппит `Err(LlmError::Cancelled)` в final-prose запросе в `end_turn(Cancelled)` + `AgentError::Cancelled` и перепроверяет `cancel.is_cancelled()` перед обоими Completed-коммитами. Свежие тесты проходят: agent `cancel_during_the_final_prose_request_commits_cancelled`, `a_cancel_before_the_completed_commit_records_cancelled_not_completed`; server `final_prose_cancel_emits_cancelled_and_turn_end_cancelled`; `turn_delivery` 3/3. |
| **RV3-F2** нет структурированного логирования attempt/retry/terminal | `BroadcastObserver` несёт session_id и логирует attempt/retry/retry_started/streaming/failed с полями session/attempt/max/code/delay/retry-after/idle, но никогда failure_message; `start_turn` логирует terminal outcome/code/message_key. Свежий тест `turn_runtime::log_tests::attempt_progress_logs_carry_session_attempt_code_and_no_failure_text ... ok`; latency-документация исправлена. Остаточная оговорка — §6. |
| **RV3-F3** idle-хвост вне default-бюджета | Defaults теперь **20 s header / 30 s stream idle** (`crates/llm/src/attempt.rs:26,34`); `RetryPlan::worst_case_terminal_budget` включает idle-хвост: default 6×20 + 15.5×1.1 + 30 = **167.05 s ≤ 180 s**, `max_retries=0` → 50 s, always → None. Свежие тесты включают `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget ... ok`; формула/подписи UI обновлены на 20 s + 30 s idle; formal/latency-документы больше не показывают 25/60. Остаток раундов 1/3 про ~202 s idle-tail закрыт. |

## 5. Регрессии permission-default и свежие доказательства Settings/I2/I3

Четыре server-теста, падавшие во время незавершённой работы t16, теперь проходят
в свежем наборе из 318 тестов:

| Тест | Свежий результат |
|---|---|
| `agent_presets_roster_read_select_creator_and_coding_gate` | ok (строка лога 211) |
| `danger_full_does_not_bypass_read_only_server` | ok (строка 190) |
| `permission_requires_ack_for_danger_full` | ok (строка 221) |
| `session_permission_round_trips_and_validates` | ok (строка 232) |
| `permission_default_preset_is_official_and_applies_to_new_sessions` | ok (строка 227) |

Свежий e2e из 490 проверок также заново упражняет закрытия V1/V2 на текущем
бинаре: официальный диалог/nav Settings, Web/Desktop nav, Remote
QR/pairing/device flow, Custom-группа + Creator, гейтинг PTC/Minimal, Models
reasoning/drag/third-party/4 протокола, Desktop Nightly
unlock/confirm/spinner/toast/reload, General save/persist/reload, 409 conflict,
Plugins pages Save/Reset; market install до installed/enabled и честный сбой;
I3 progress, retry, timeout, idle, cancel, queue FIFO и restart reconciliation
(22 проверки I3 PASS). Server: `plugin_index` 9/9, `plugins_market` 4/4,
`turn_delivery` 3/3, `http` 64/64. Открытых findings нет.

## 6. Остаточные неблокирующие ограничения и что не проверялось

- **Нюанс discovery UX (RV1-F8):** Custom Add-provider picker — checkbox-список
  с Add selected/remove/empty/error; по-прежнему нет search, Select
  all/Deselect all и моноширинного original model id из R0 §2.4. I1-05
  ("Fetch available models works on fixture") выполнен и покрыт e2e; полный
  polish discovery из §2.4 не заявляется.
- **Нюанс логирования (RV3-F2):** `end_with_attempt` всё ещё логирует до 400
  символов классифицированного текста ошибки (`LlmError::Http` Display может
  содержать усечённое тело провайдера). Учётные данные в него не компонуются,
  а observer retry-логи полностью опускают failure_message (unit-тест
  утверждает отсутствие текста сбоя провайдера там).
- **Stored-only namespace'ы:** runtime-применение добавлено для
  `tools.max_parallel`, `permission.defaultPreset` и Subagent
  maxDepth/maxActive/enabled/allowedModels. Остальные settings-namespace'ы
  остаются stored settings без runtime-заявлений и задокументированы в
  `docs/plans/2026-12-22-settings-parity{,.en}.md`; этот отчёт не заявляет для
  них эффект.
- **Адаптеры Responses/Gemini:** UI предлагает варианты; Host возвращает
  типизированную ошибку неподдерживаемого протокола. End-to-end поддержка этих
  двух протоколов не реализована и не заявляется.
- **i18n:** кастомные страницы Dark Harness — en/ru с английским fallback для
  остальных шести языков; официальная оболочка переключает все восемь вживую
  (раунд 1).
- **Покрытие:** t20 не водил Tauri-окно Desktop вручную — его покрывают живой
  `desktop=1` shell, desktop-тесты 73+3 и чтение кода/URL. `cargo test`
  запускался для четырёх контрактных пакетов + desktop; остальные крейты вне
  контракта t20. Replay 50+ tool_result по-прежнему отсутствует (I3-09
  опирается на agent-тест прогресса после tool_result плюс e2e stall-путь).
  Полный UI draft-retention при 409 теперь покрыт e2e для Models; для остальных
  namespace'ов не заявляется.
- Продуктовый код, ассеты, formal-модели и скрипты этой верификацией не
  менялись; новые файлы — в `docs/plans/` и
  `docs/reports/2026-12-22-verification/round4/`.

## 7. Перепривязка, артефакты, воспроизведение

- **Перепривязанные вердикты:** t15 (V1 раунд 3 PASS) выдан на предыдущем
  бинаре `d281ad00…`; t7/t17 (RV1), t9/t19 (RV3), t10 (RV4) и результаты
  ремонтов t16/t18 относились к более ранним ревизиям. Свежие прогоны этого
  отчёта на `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b`
  заменяют их для финального дерева. Логи прошлых раундов остаются историей.
- **Свежие артефакты:** [run_tlc.log](../reports/2026-12-22-verification/round4/auto/run_tlc.log),
  [run_negative.log](../reports/2026-12-22-verification/round4/auto/run_negative.log),
  [cargo-test-suite.log](../reports/2026-12-22-verification/round4/auto/cargo-test-suite.log),
  [cargo-check-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-check-desktop.log),
  [cargo-test-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-test-desktop.log),
  [web-e2e.log](../reports/2026-12-22-verification/round4/auto/web-e2e.log),
  [check-doc-pairs.log](../reports/2026-12-22-verification/round4/auto/check-doc-pairs.log),
  [check-vendor-inventory.log](../reports/2026-12-22-verification/round4/auto/check-vendor-inventory.log).
- Исторические отчёты: [верификация раунда 3](2026-12-22-verification.md) и её
  логи в `round3/`; [latency fix](2026-12-22-latency-fix.md);
  [settings parity](2026-12-22-settings-parity.md).
- **Финальный вердикт: PASS** для t20 — открытых findings нет; остаточные
  ограничения §6 неблокирующие и явно не заявляются как реализованные.
