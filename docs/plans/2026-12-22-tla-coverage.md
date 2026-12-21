Русский | [English](2026-12-22-tla-coverage.en.md)

# I4 — TLA+: покрытие функциональных протоколов, находки и исправления (t5)

**Дата:** 22.12.2026 · **Область:** `formal/`, `crates/server`, `crates/agent`,
`docs/formal`, `docs/testing`
**Проверка:** `./formal/run_tlc.sh`, `./formal/run_negative.sh`,
`cargo test -p dshr-agent -p dshr-server -p dshr-kernels`

## 1. Что сделано

До I4 в `formal/` было 3 модели / 5 конфигураций (`ApprovalGate`,
`ClientAssets`, `CordisSupervisor`). Аудит 21.12.2026
(`docs/plans/2026-12-21-tla-coverage-audit.md`) зафиксировал, что turn loop,
LLM/SSE, очередь, `ask_user`, запись Settings и магазин плагинов — вне TLA.

Добавлено 3 модели и 5 положительных конфигураций, все в `pairs` в
`formal/run_tlc.sh`:

| Модель | Конфигурации | Safety | Liveness / temporal | Distinct states (TLC) |
|---|---|---|---|---|
| `TurnDelivery.tla` | `.cfg`, `Live.cfg` | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | `AcceptedTurnTerminal`, `PendingQuestionResolved` (`LiveSpec` с `Fairness`) | 1 891 / 1 891 |
| `MarketInstall.tla` | `.cfg`, `Live.cfg` | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` | 7 800 / 7 800 |
| `SettingsWrite.tla` | `.cfg` (safety + `PROPERTY RevisionNeverDecreases`) | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes` | temporal property `RevisionNeverDecreases` | 4 127 |

`./formal/run_tlc.sh` → **all models checked**, 0 FAILED; все 10 пар (старые 5 +
новые 5) проходят. Старые счётчики не изменились:
`CordisSupervisor` 84 100, `CordisSupervisorLiveness` 9 216, `ClientAssets`
1 369 850, `ApprovalGate` 67, `ApprovalGateLive` 67.

### 1.1. Негативные контроли и достижимость

`formal/run_negative.sh` запускает 16 негативных контролей
(`formal/counterexamples/*.cfg`, каждый обязан нарушить названный инвариант или
темпоральное свойство) и 20 witness-конфигураций
(`formal/witnesses/*.cfg`, каждая обязана достичь целевого состояния — это
доказательство невакуумности safety-инвариантов). Скрипт завершается
`all negative and witness controls reproduced`.

- TurnDelivery: 6 негативных (`compaction_drop_end` → `TerminalRecorded`,
  `cancel_keeps_pending` → `TerminalClean`, `cancel_drops_result` →
  `ToolUseMatched`, `queue_jump` → `QueueFIFO`, `cancel_defers` →
  `CancelMonotonic`, отсутствие fairness → нарушение `AcceptedTurnTerminal`) и
  8 witness-состояний (question, tool_pending, retry_wait, cancelled, error,
  done, max_steps, queue length 2).
- MarketInstall: 6 негативных (`sticky_cache` → `ErrorNotSticky`,
  `unconfirmed` → `InstallRequiresConfirm`, `ignore_compat` →
  `NoIncompatibleInstall`, `scripts_always` → `ScriptsOnlyWithOptIn`,
  `false_ok` → `NoFalseInstalled`, `stale_target` → `InstallTargetExact`) и
  8 witness-состояний (preview, confirm, running, done, failed, error lookup,
  cached error hit, cached ok).
- SettingsWrite: 4 негативных (`crash_window` → `ConfigRevisionAtomic`,
  `no_fence` → `StaleRejected`, `stale_write` → `NoLostUpdate`,
  `mirror_wrong` → `MirrorConsistent`) и 4 witness-состояния (conflict,
  recovering, оба поля закоммичены, revision ≥ 2).

`Bug` — константа модели; положительные конфигурации задают `Bug = "none"`,
негативные — конкретный режим. Это mutation/negative-control набор: если
удалить guard или вернуть историческое поведение, TLC падает на названном
инварианте.

### 1.2. Что модель НЕ доказывает

- **Время.** TLC не выражает секунды. 20 s на попытку, 30 s idle, 1 s
  heartbeat, 1 s cancel, 180 s install, 300 s `ask_user`, 600 s approval,
  300 s/2 s TTL — это timed-тесты (`crates/server/tests/turn_delivery.rs`,
  `crates/server/src/plugin_index.rs` unit, `scripts/web-e2e.py` I3-*).
  Liveness — «в конце концов при fairness», не «за N секунд».
- **Сеть и байты.** SSE-транспорт, HTTP-коды, npm/git-загрузка, JSON/YAML,
  fsync и сигналы процессов не моделируются; они покрыты unit/integration/e2e.
- **Fairness-оговорки.** `TurnDeliveryLive` — слабая справедливость
  продвигающих действий провайдера/пользователя. `MarketInstallLive`
  `RetryEventuallySucceeds` требует, чтобы upstream оставался здоровым
  (`[] upstream[selected] = "ok"` в антецеденте); бесконечно «мигающий»
  upstream вне этой liveness-оговорки (safety при этом проверяется для всех
  поведений). `SettingsWrite` моделирует in-process `settings_lock`; запись
  `config.yaml` другим процессом (CLI/desktop) — внешняя оговорка, см. §4.
- **Гранулярность.** TurnDelivery абстрагирует шаг до одного tool_use за шаг;
  аргументы инструментов, несколько tool-call'ов в одном assistant-сообщении и
  реальные тексты не моделируются. MarketInstall — один выбранный индекс и один
  плагин с двумя версиями. SettingsWrite — два writer'а и два поля.

## 2. Матрица покрытия функциональных подсистем

Полная таблица — в [`docs/formal/README.md`](../formal/README.md) и
[`docs/formal/README.en.md`](../formal/README.en.md) (§«Матрица покрытия»).
Кратко: TLA покрывает протоколы с конкурентным разделяемым состоянием и
жизненным циклом (approvals, turn delivery/queue/ask_user/cancel, capability
билеты, Cordis lifecycle, market cache/preview/install, settings fence);
чистая логика, сеть/IO, внешние процессы и UI-рендер сознательно не являются
TLA-моделью и перечислены с конкретными тестами.

## 3. Находки

| ID | Где | Суть | Severity | Статус |
|---|---|---|---|---|
| **F10** | `crates/agent/src/lib.rs:494-520` (исторические строки R0 `AG:485-495`) | Ошибка `maybe_compact` возвращалась из `run_turn_impl` без `assistant_attempt`/`turn_end`: turn оставался «принятым» в журнале навсегда. Контрпример модели: `formal/counterexamples/TurnDeliveryCompactionDropEnd.cfg` (`Bug="compaction_drop_end"`) → нарушение `TerminalRecorded`. | High | Исправлено в I3/t4: ветка идёт через `end_with_attempt` (`lib.rs:518`), тест агента `compaction_failure_closes_the_turn_with_attempt_and_turn_end` и `turn_delivery.rs`; модель `TurnDelivery.cfg` проходит. |
| **F11** | `crates/server/src/plugin_index.rs:41-43,617-625,634-665,2225` | Негативный результат fetch кэшировался на `CACHE_TTL=300 s`, UI игнорировал ошибку `/indexes` и шёл в `/index`, а установка отвечала HTTP 200 `{ok:false}` при UI «Installed». Контрпримеры модели: `MarketInstallStickyCache.cfg` (`Bug="sticky_cache"`) → `ErrorNotSticky`; `MarketInstallFalseOk.cfg` → `NoFalseInstalled`. | High | Исправлено в I2/t3: `NEGATIVE_CACHE_TTL=2 s`, `refresh=true` bypass, preview/install не принимают кэшированную ошибку (`fetch_index_with(&url, false, false)`), install failure → HTTP 500 `{ok:false,...}`. Тесты: `plugin_index.rs:775,838,899`. Модель `MarketInstall.cfg` проходит. |
| **F12** | `crates/server/src/settings_api.rs:47,85-100,166-193` | `config.yaml` и `config.revision` — два независимых rename'а. Падение между ними оставляет новый конфиг со старым revision; клиент со старым `expected_revision` проходит fence, а revision двух разных записей совпадает. Контрпример: `SettingsWriteCrashWindow.cfg` (`Bug="crash_window"`) → `ConfigRevisionAtomic`. | High | Исправлено в этой задаче: перед записью `config.yaml` пишется durable intent `config.revision.pending`; `read_config_revision` завершает pending bump до обслуживания читателя/писателя, затем удаляет маркер. Регрессия: `crates/server/tests/quality_settings.rs:366` (`a_pending_revision_marker_closes_the_config_revision_crash_window`). |
| **F13** | `crates/server/src/settings_api.rs:288-345,429-460` (бывшие `write_user_config` без lock/fence); GET `527-545,773-785` | `set_model_config` и `set_search_config` писали `config.yaml` без `settings_lock` и без bump revision: параллельный Quality/UI-save мог потерять поле (lost update), а клиент со старым `expected_revision` не получал 409. Кроме того, GET `ui`/`quality` читали конфиг и revision вне lock — возможен torn snapshot. Обнаружено при сверке модели `SettingsWrite` с реализацией: модель требует, чтобы все writer'ы `config.yaml` входили в один locked/fenced протокол. | High | Исправлено: оба writer'а берут `settings_lock` и пишут через `save_user_config_fenced(None)` (revision растёт, другие поля сохраняются); `get_ui_config`/`get_quality_config` читают пару под тем же lock. Ответы `POST /v1/config/model|search` теперь содержат `revision`. Регрессия: `quality_settings.rs:430` (`model_and_search_writes_share_the_revision_fence`). |
| **F14** | `formal/SettingsWrite.tla`, `formal/MarketInstall.tla`, `formal/TurnDelivery.tla` | Границы абстракции: cross-process writer'ы `config.yaml` не входят в in-process lock (оговорка); liveness магазина предполагает стабильно здоровый upstream; реальные секунды не выражаются. | Boundary | Задокументировано в README/AUDIT и комментариях моделей; timed- и process-тесты покрывают соответствующие свойства. |

Проверенные и **не** подтверждённые как баги подозрения:

- `ToolUseMatched` при отмене: `CancelCommit` добавляет синтетический
  `tool_result` и очищает `toolOpen`; witness `TurnDeliveryReachCancelled`
  достижим, а негативный `cancel_drops_result` ловится.
- `PendingQuestion` после terminal: `TerminalClean` + `CancelCommit` очищают
  `pendingQuestion`/`pendingApproval`; контрпример `cancel_keeps_pending`
  ловится.
- `MarketInstall` false-ok/несовместимость/скрипты без opt-in — все
  контролируются guard'ами `InstallRun`/`InstallFail` и ловятся при удалении.

## 4. Соответствие коду I1–I3

- **TurnDelivery** отражает I3-протокол §3
  `docs/plans/2026-12-22-latency-fix.md`: журнал видит `turn_start` +
  `user_message`, `assistant_message`, `assistant_attempt`, `tool_result`
  (включая synthetic cancel), `turn_end(Completed|Error|Cancelled|MaxSteps)`;
  live attempt/retry/heartbeat в журнал не пишутся и в модели не являются
  токенами журнала. `CompactionFail` идёт через `end_with_attempt` (t4).
  Очередь FIFO: `DrainNext` берёт только `Head(queue)`; `DrainJump` —
  негативный контроль.
- **MarketInstall** отражает I2-фикс: `CachedIndex` с TTL ok/error,
  `FetchFresh`, `Refresh` (refresh=true), preview → exact target, confirm,
  compatibility, lifecycle opt-in, honest result. `Update`-режимы I2
  (Retry, error/Retry UI) — тесты `plugin_index.rs` и `scripts/web-e2e.py`.
- **SettingsWrite** отражает I1 Host settings и legacy `settings_api`:
  per-writer read/stage, `expected_revision` fence → 409, read-modify-write под
  `settings_lock`, два rename'а + pending marker, `settings/document-updated`
  mirror. Host-документ `settings.json` хранит revision и namespaces в одном
  атомарном файле (тесты `http.rs::host_settings_*`), поэтому его покрывает
  та же модель как частный случай одного атомарного rename'а (оговорка явно
  указана в README).

## 5. I4-01…I4-06

| ID | Где доказано |
|---|---|
| I4-01 | `formal/run_tlc.sh`: 10 пар, `all models checked`; счётчики состояний в §1 и README. |
| I4-02 | По ≥3 содержательных safety-инварианта на модель (см. §1); liveness у TurnDelivery (+ MarketInstall); 16 негативных контролей и 20 witness-конфигураций в `formal/run_negative.sh`. |
| I4-03 | TurnDelivery: `TerminalClean`, `TerminalRecorded`, `AssistantOnlyAfterStart`, `ToolUseMatched` (synthetic cancel), `QueueFIFO`, `BusyExclusive`, `CancelMonotonic`, `NoLostTurnRecord`; liveness `AcceptedTurnTerminal`, `PendingQuestionResolved`; ограничение про секунды — в комментарии модели и README. |
| I4-04 | MarketInstall: `ErrorNotSticky` + `MarketInstallStickyCache.cfg` (до фикса — контрпример, после фикса `MarketInstall.cfg` проходит); `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `PreviewFromSelected`, `OriginTruthful`; TTL/cache в тиках; сверка с `plugin_index.rs:41-43,617-665,2225`. |
| I4-05 | SettingsWrite: `StaleRejected` (+`NoFence` контроль), `NoLostUpdate` (+`StaleWrite` контроль), `RevisionMonotonic`/`RevisionNeverDecreases`, `ConflictReturnsCurrent`, `MirrorConsistent` (+`MirrorWrong`), `ConfigRevisionAtomic` (+`CrashWindow`); реализация — `settings_api.rs:47-193,288-345,429-460`; тесты `quality_settings.rs:366,430`. |
| I4-06 | `docs/formal/README{,.en}.md`, `docs/formal/AUDIT{,.en}.md`, `docs/testing/test-cases{,.en}.md`, `docs/plans/2026-12-21-tla-coverage-audit{,.en}.md` обновлены; тесты I2/I3/I1 ссылаются на модели в шапках (`plugin_index.rs`, `turn_delivery.rs`, `quality_settings.rs`). |

## 6. Проверки

```sh
./formal/run_tlc.sh          # all models checked (10 pairs; TurnDelivery 1891,
                             # MarketInstall 7800, SettingsWrite 4127 distinct states)
./formal/run_negative.sh     # all negative and witness controls reproduced
cargo test -p dshr-agent -p dshr-server -p dshr-kernels
```

Наблюдаемый результат (22.12.2026): `./formal/run_tlc.sh` → `all models checked`
(10 пар, 0 FAILED); `./formal/run_negative.sh` → `all negative and witness
controls reproduced` (16 + 20); `cargo test -p dshr-agent -p dshr-server -p
dshr-kernels` → 25 тестовых бинарей, **288 passed, 0 failed, 0 ignored**
(включая 2 новых регрессионных теста в `quality_settings.rs` и новый
`install_requires_confirmation_and_rejects_incompatible_versions` в
`plugin_index.rs`). Дополнительно: `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1
python3 scripts/web-e2e.py --binary target/debug/dshr` → `437/437 checks
passed` (I1+I2+I3 после правок settings_api).

## 7. Изменённые файлы

- `formal/TurnDelivery.tla`, `formal/TurnDelivery.cfg`,
  `formal/TurnDeliveryLive.cfg`
- `formal/MarketInstall.tla`, `formal/MarketInstall.cfg`,
  `formal/MarketInstallLive.cfg`
- `formal/SettingsWrite.tla`, `formal/SettingsWrite.cfg`
- `formal/counterexamples/*.cfg` (16), `formal/witnesses/*.cfg` (20)
- `formal/run_tlc.sh`, `formal/run_negative.sh`, `formal/tlc-env.sh`
- `crates/server/src/settings_api.rs`
- `crates/server/tests/quality_settings.rs`, `crates/server/tests/plugin_index.rs`,
  `crates/server/tests/turn_delivery.rs`
- `docs/formal/README{,.en}.md`, `docs/formal/AUDIT{,.en}.md`,
  `docs/testing/test-cases{,.en}.md`,
  `docs/plans/2026-12-21-tla-coverage-audit{,.en}.md`,
  `docs/plans/2026-12-22-tla-coverage{,.en}.md`
