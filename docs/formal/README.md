Русский | [English](README.en.md)

# Формальные модели и верификация

Проект проверяет критические протоколы двумя независимыми формальными
слоями, а весь остальной код — тестами:

1. **TLA+ / TLC** — конкурентные протоколы (approval-gate, capability-билеты
   ассетов, жизненный цикл Cordis-сайдкаров, доставка turn'а и очередь,
   `ask_user`/retry/cancel, магазин плагинов, запись Settings с revision-fence).
   TLC проверяет инварианты (safety) и, где осмысленно, темпоральные свойства
   (liveness).
2. **Anneal / Lean 4** — скалярный read-only allowlist политики approvals
   (`dshr-kernels::read_only_allowed_code`), для которого доказываются
   отсутствие fault'ов, завершаемость и постусловие «возвращает `true` ровно
   когда код ≤ 5» на MIR Profile v1. Anneal — alpha-инструмент:
   x86-64 Linux, выбранные функции, без ссылок/структур/зависимостей; см.
   [`formal/anneal/README.md`](../../formal/anneal/README.md).
3. **Rust-тесты** — исполняемая проверка каждого действия моделей и
   исчерпывающая эквивалентность перенесённой политики
   ([`docs/testing/test-cases.md`](../testing/test-cases.md)).

Карта покрытия, находки и честные границы — в
[`AUDIT.md`](AUDIT.md).

## TLA+

```sh
./formal/run_tlc.sh            # все положительные пары, JDK 17+ и tla2tools.jar
./formal/run_negative.sh       # 16 негативных контролей + 22 witness-состояния
TLA2TOOLS_JAR=/path/tla2tools.jar ./formal/run_tlc.sh
```

`run_tlc.sh` ищет `tla2tools.jar` в `formal/tools/`, `$TLA2TOOLS_JAR` и нескольких
стандартных местах; `JAVA_HOME` или `/opt/homebrew/opt/openjdk@21` задают JDK.
Общий поиск JDK/jar вынесен в `formal/tlc-env.sh`.
`run_negative.sh` запускает `formal/counterexamples/*.cfg` (каждая обязана
нарушить названный инвариант/свойство — это mutation/negative controls) и
`formal/witnesses/*.cfg` (каждая обязана достичь целевого состояния — проверка
невакуумности). Положительные пары в `run_tlc.sh` всегда `Bug = "none"`.

## Anneal

```sh
# x86-64 Linux, JDK не нужен
cargo install cargo-anneal --version 0.2.0-alpha.16 --locked
cargo anneal setup
./scripts/formal-verify.sh --anneal --require-anneal
```

`scripts/formal-verify.sh` без аргументов запускает TLA+ всегда, а Anneal —
только на x86-64 Linux; на macOS lane пропускается с явным сообщением (если не
передан `--require-anneal`). В CI тяжёлый Anneal-lane вынесен в
`.github/workflows/formal.yml` (schedule/manual и push в `main` при изменениях formal/kernels), а TLA+ — в тот же workflow:
он запускается на push в `main`, на PR, затрагивающие `formal/**` или
`crates/kernels/**`, и по расписанию.

## Модели

| Модель | Что формализует | Конфиги | Инварианты |
|---|---|---|---|
| `CordisSupervisor.tla` | жизненный цикл sidecar'ов, zero-downtime reload и hot-swap реестра инструментов (`CordisManager`, `ToolRegistry`) | safety (`AllowReload=TRUE`, `AllowFailure=TRUE`), liveness (`AllowReload=FALSE`, `AllowFailure=FALSE`) | `RegisteredImpliesStarted`, `StoppedHasNoTools`, `RunningGenerationMatches`, `GenerationSound`, `InflightSound`, `ReloadPreservesService`; liveness `<>[] enabled ~> <>[] running`, `<>[] disabled ~> <>[] stopped` |
| `ClientAssets.tla` | capability-билеты для ассетов клиентской половины | `MaxRequests=3`, `MaxTick=4`, `TTL=2` | `ServedIssued`, `ServedConfined`, `ServedWithinTTL`, `OutsideNeverAllowed`, `UnissuedNeverAllowed`, `LateNeverAllowed`, `OneTicketPerCapability`, `IssuedExactness` |
| `ApprovalGate.tla` | approval-gate агентского цикла, включая отмену pending-решений | safety (`Policy="ask"`), liveness (каждое pending-решение рано или поздно принято) | `NoUnapprovedExecution`, `ExecutedNotDenied`, `ApprovalDecisionDisjoint`, `PendingUndecided`, `FinishedTurnClean`; liveness `PendingEventuallyDecided` |
| `TurnDelivery.tla` | доставка turn'а: user → attempt → стрим → tool_use/approval/`ask_user` → tool_result → следующий шаг → terminal; persisted journal, FIFO-очередь, отмена | safety (`MaxAttempts=2`, `MaxSteps=2`, `Prompts={p1,p2,p3}`), liveness (`Live.cfg`, `Fairness`) | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord`; liveness `AcceptedTurnTerminal`, `PendingQuestionResolved` |
| `MarketInstall.tla` | магазин плагинов: кэш индекса (positive/negative TTL, refresh), точный preview target, confirm, compatibility-gate (advisory/unknown не блокируют; capability-блок требует явного `force`), lifecycle opt-in, honest install result | safety (`MaxTime=5`, `PositiveTtl=3`, `NegativeTtl=2`), liveness (`Live.cfg`, `Fairness`) | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `CapabilityBlockRequiresForce`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful`; liveness `RetryEventuallySucceeds`, `InstallEventuallyDecided` |
| `SettingsWrite.tla` | запись Settings: read/stage/commit с `expected_revision`, 409, read-modify-write под lock, два rename'а `config.yaml`+`config.revision`, mirror | safety + `PROPERTY RevisionNeverDecreases` (`MaxRevision=4`) | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes`; temporal `RevisionNeverDecreases` |

## Матрица покрытия функциональных подсистем

TLA+ применяется там, где есть конкурентное разделяемое состояние или
жизненный цикл с гонками. Чистая логика, сеть/IO, внешние процессы и
UI-рендер сознательно не являются TLA-моделью — для них указано, чем свойство
проверено.

| Подсистема / протокол | TLA+ | Чем покрыто (если не TLA) |
|---|---|---|
| Approval gate (pending/approved/denied/executed, cancel) | `ApprovalGate` (+`Live`) | AGT-05…AGT-09, `crates/agent/src/tests.rs` |
| Turn delivery: user → step → tool/ask_user → final/cancel, journal | `TurnDelivery` (`TerminalRecorded`, `NoLostTurnRecord`, liveness) | timed-тесты `crates/server/tests/turn_delivery.rs`, e2e I3-01…I3-10; секунды не моделируются |
| LLM attempts / retry / timeout / cancel | `TurnDelivery` (`ModelStart`, `StreamTimeout`, `RetryStart`, `CancelRequestedAction`, `CancelCommit`, `CancelMonotonic`) | unit-тесты `crates/llm*`, `crates/llm-deepseek`, `DSHR_LLM_*_TIMEOUT_MS`, e2e I3-01…I3-06; сеть/байты не моделируются |
| `ask_user` / pending question / approval | `TurnDelivery` (`AskUser`, `Answer`, `QuestionTimeout`, `CancelCommit`, `TerminalClean`) + `ApprovalGate` | `crates/server/tests/ask_user.rs`, `cancellation_clears_a_pending_question`, `cancel_clears_every_pending_question`, e2e |
| Persisted follow-up queue / busy exclusivity / FIFO drain | `TurnDelivery` (`QueueAdd`, `DrainNext`, `DrainJump` контроль, `QueueFIFO`, `BusyExclusive`) | `session_queue_persists_and_validates`, `a_drain_starts_the_queued_turn_through_the_self_endpoint`, e2e I3-07 |
| Session journal append / resume / reconcile | `TurnDelivery` (terminal record; `TurnDeliveryReachError/Done/Cancelled/MaxSteps`) | `crates/server/tests/turn_delivery.rs`, `reconcile` unit, `crates/session-jsonl` tests, e2e I3-10; fsync/файлы не моделируются |
| LLM wire / SSE transport | — (сеть, байтовый поток, нет разделяемого протокольного состояния) | mock/replay/wire-тесты `crates/llm*`, `crates/llm-deepseek`, `crates/llm-openai`, `scripts/web-e2e.py` |
| Client capability tickets | `ClientAssets` | CLI-10…CLI-14 |
| Cordis sidecar lifecycle / reload / generations | `CordisSupervisor` (+liveness) | SUP-01…SUP-13, `crates/cordis/tests/manager.rs`, plugin smoke |
| Market index cache/fetch / preview / confirm / install / lifecycle opt-in | `MarketInstall` (+`Live`) | `crates/server/tests/plugin_index.rs` (`transient_index_failure_is_not_sticky…`, `index_listing_reports…`, `failed_install_returns…`), `plugins_market.rs`, unit `plugin_index.rs`, e2e; npm/сеть/секунды не моделируются |
| Plugin install/remove/toggle/update/reload, settings/proxy | частично `MarketInstall` (install/result) и `CordisSupervisor` (reload) | `crates/server/tests/plugins_live.rs` (29), `plugin_registry`/`plugin_control`/`plugin_proxy` unit, plugin smoke; toggle/remove — одиночные файловые мутации без конкурентного инварианта |
| Settings write / revision fence / mirror (`config.yaml`+`config.revision`) | `SettingsWrite` (`NoLostUpdate`, `ConfigRevisionAtomic`, `StaleRejected`, `MirrorConsistent`, `LockSerializes`) | `crates/server/tests/quality_settings.rs`, `ui_config.rs`, `provider_settings.rs`, `http.rs::host_settings_*`; host `settings.json` — один атомарный rename (частный случай модели) |
| Model/provider config apply & live reload | `SettingsWrite` (fence/запись) | `crates/server/tests/live_reload.rs`, `model_config.rs`, `provider_settings.rs`; сетевой провайдер не моделируется |
| Account / credentials / token lifecycle | — (локальные файлы, внешний OAuth/balance) | `provider_settings.rs` (credentials), честные unsupported-состояния I1, e2e |
| MCP startup/timeout/fallback | — (spawn/IO/таймауты, нет разделяемого протокольного состояния) | unit `crates/mcp/src/lib.rs` (`mcp_startup_timeout_*`), `crates/cli/tests/cli.rs` (`mcp_failure_does_not_block_prompt`, `plugin_manager_adds_lists_and_removes_mcp_servers`), `windows_sandbox.rs` |
| Workspace files / file sidebar / limits / symlinks | — (path confinement — чистая валидация + I/O) | `crates/server/tests/workspace_files.rs` (11: session cwd, paging, limits, symlink outside, office, PDF), `http.rs::workspace_file_rejects_a_path_outside_the_workspace` |
| Slash-команды (`/plan`, `/export`, `/compact`, `/feedback`, …) | — (диспетчер/валидация без разделяемого состояния) | `crates/server/tests/slash_commands.rs` (10), e2e |
| Sessions API / rename / delete / export / attachments | — (CRUD + файловый I/O) | `http.rs` session tests, `crates/server/tests/ask_user.rs`, attachments/tests, e2e |
| Subagent / team / workflow / schedule / jobs | — (async-оркестрация, деревья задач) | `crates/agent` tests (AGT-10 бюджет дерева), `crates/team`, `crates/workflow`, `crates/jobs`, `crates/schedule` |
| Tools (`bash`, `read`, `write`, `edit`, `search`, `web_fetch`, `skills`, `prompt`, `compaction`) | частично `ApprovalGate` (политика) и `TurnDelivery` (`CompactionFail`) | unit/integration `crates/tools`, `crates/search`, `crates/compaction`, `crates/skills`; внешние процессы не моделируются |
| Sandbox / kernels policy | Anneal (Lean) + `ApprovalGate` (протокол) | matrix test 7 200 случаев, `crates/kernels`, platform tests |
| LSP / browser / Office | — (внешние процессы/форматы) | `crates/lsp`, `crates/browser`, `crates/office`, `workspace_files.rs` office/pdf tests |
| Web UI (Settings modal, магазин, официальные пакеты, чат) | — (UI-состояние/рендер, не конкурентный протокол) | `scripts/web-e2e.py` (437 проверок I1–I3), `scripts/plugin-smoke.py`, `crates/web` unit |
| i18n / локализация | — (таблицы строк) | `crates/server/tests/localization.rs`, `crates/i18n` tests |
| Desktop / Tauri / updater | — (ОС/UI) | `crates/desktop` tests, `cargo check --locked`, `desktop_update_reads_the_shell_state_file` |

## Абстракции и что не моделируется

- `CordisSupervisor`: набор инструментов плагина — один атомарный элемент
  реестра (`registered[p]`); сам реестр — множество таких элементов.
  `MaxGen` — бюджет состояний, а не ограничение реализации (u64-генерации не
  переполняются). Релоад-шторм и перезапуск процесса не моделируются:
  liveness проверяется при стабильном конфиге и выключенном триггере reload.
  Zero-downtime reload моделируется фазой `reloading`: старые инструменты
  остаются зарегистрированными, пока новый sidecar подключается, затем
  `ConnectReload` атомарно меняет generation; `FailReload` возвращает старый
  running-generation. Реальная смерть sidecar замечается лениво (по ошибке
  вызова), поэтому фаза `failed` — абстракция восстановления, а не отдельное
  состояние супервизора.
- `ClientAssets`: один плагин; `InsidePaths`/`OutsidePaths` — абстракция
  принадлежности файла пакету. Криптография билета не моделируется (билет —
  непрозрачный идентификатор; TTL и scope — моделируются). TTL строгий:
  билет действует при `now < expires`; `now == expires` — уже истёк.
- `ApprovalGate`: инструменты — атомарные действия без аргументов; политика
  `never` соответствует `DangerFull`-режиму, `ask` — approvals в UI. Политика
  `never` — нижняя граница «спрашиваний»: код может спросить для write вне
  workspace, но unknown/MCP-инструменты в Full access больше не спрашивают
  (R1, вариант A, 20.12.2026); предохранители read-only/preset/path сохранены.
  Safety-контракт `NoUnapprovedExecution` проверяется для `ask`.
- `TurnDelivery`: один tool_use на шаг; аргументы инструментов, несколько
  tool-call'ов в одном assistant-сообщении и тексты не моделируются. Реальные
  секунды (20 s попытка, 30 s idle, 1 s heartbeat/cancel, 300 s `ask_user`,
  600 s approval) не выражаются TLA — это timed-тесты
  (`crates/server/tests/turn_delivery.rs`, `scripts/web-e2e.py` I3-*).
  Liveness — «в конце концов при слабой справедливости продвигающих действий
  провайдера/пользователя», а не «за N секунд». Live-события attempt/retry/
  heartbeat не являются токенами журнала; `CompactionFail` идёт через
  `end_with_attempt` после фикса I3/t4.
- `MarketInstall`: один выбранный индекс, один плагин и две версии
  (`Versions={v1,v2}`, `CapabilityBlockedVersions={v1}`,
  `AdvisoryVersions={v2}`); `InstallRun` принимает явный `forceRequested`:
  advisory/unknown (`AdvisoryVersions`) ставятся без `force`, а
  capability-blocked (`CapabilityBlockedVersions`) — только с `force:true`
  (`CapabilityBlockRequiresForce`; witness `ReachAdvisoryRunning` подтверждает
  advisory-путь без force, `ReachBlockedForced` — обход блокера явным force,
  контрпример `MarketInstallBlockedNoForce.cfg` — что без force блокер не
  обходится). TTL — тики
  (`PositiveTtl=3`, `NegativeTtl=2`), не секунды 300/2. npm/git-сеть,
  таймаут установки 180 s и HTTP-коды не моделируются. Liveness
  `RetryEventuallySucceeds` предполагает, что upstream остаётся здоровым
  (`[] upstream[selected] = "ok"` в антецеденте); постоянно «мигающий»
  upstream — вне этой оговорки (safety проверяется для всех поведений).
  Preview/Select запрещены во время running-install (сериализация установки).
- `SettingsWrite`: два writer'а (`w1`→`e1`, `w2`→`e2`) и два поля; модель
  покрывает in-process `settings_lock` и revision-fence `settings_api`.
  Запись `config.yaml` другим процессом (CLI/desktop) — внешняя оговорка, не
  modelled. Host-документ `settings.json` хранит revision и namespaces в одном
  атомарном файле и покрыт как частный случай одного rename'а (тесты
  `http.rs::host_settings_*`). `Bug`-режимы — только негативные контроли.
- Anneal: Profile v1 поддерживает только скалярные/fieldless-enum функции без
  вызовов; `read_only_allowed_code` специально сделан call-free, а полная
  `decide_code` (`u8`/`bool`) и тонкая обёртка `decide` со структурами/строками
  покрыты тестами и TLA. Anneal-лейн доказывает safety/termination **и**
  функциональное постусловие `read_only_guard` (раунд 249); `decide_code`
  остаётся вне scope.

## Результаты

Все десять пар TLC проходят без нарушений (`./formal/run_tlc.sh` → `all models
checked`): `CordisSupervisor` 84 100, `CordisSupervisorLiveness` 9 216,
`ClientAssets` 1 369 850, `ApprovalGate`/`ApprovalGateLive` 67/67,
`TurnDelivery`/`TurnDeliveryLive` 1 891/1 891, `MarketInstall`/
`MarketInstallLive` 18 720/18 720, `SettingsWrite` 4 127 различных состояний.
`./formal/run_negative.sh` воспроизводит 16 негативных контролей и 22
witness-состояний (`all negative and witness controls reproduced`).
Предупреждения TLC о совпадении fingerprint'ов в больших прогонах — артефакт
64-битных хешей, а не ошибка модели.

Anneal-лейн (x86-64 Linux) проверяет `dshr-kernels::read_only_allowed_code` —
safety/termination и постусловие `read_only_guard`; receipt содержит scope,
assumptions и digest'ы входов. На macOS lane не запускается —
это ограничение alpha-инструмента, а не проекта.

Найденные моделью дефекты формализации (исправлены в моделях, не в коде):
`Start` без снятия stale-инструментов нарушал `RegisteredImpliesStarted`;
`Stop` при включённом желании и `WF(Stop)` делали недостижимой liveness;
`Cancel` без очистки `pending` нарушал `FinishedTurnClean`.

Аудит 09.12.2026 добавил: дефект кода — отмена turn'а не очищала pending
approval (F1); дефекты спецификаций — reload-модель расходилась с
zero-downtime реализацией (F2), `Call`/`FinishCall` делали `InflightSound`
вакуумным (F3), TTL-граница `<=`/`<` (F4); дефект каталога тестов — AGT-08 без
теста (F5). Подробности и статусы — в [`AUDIT.md`](AUDIT.md).

I4/t5 добавил `TurnDelivery`, `MarketInstall`, `SettingsWrite` и закрыл
находки F10–F13: исторические дефекты доставки turn'а (compaction без
`turn_end`, F10) и магазина (sticky negative cache / false «Installed», F11)
воспроизводятся контрпримерами моделей и уже исправлены I3/I2; заново найдены
и исправлены crash-window `config.yaml`/`config.revision` (F12, durable
`config.revision.pending`) и запись model/search-конфига вне lock/fence (F13,
lost update). Подробный отчёт — [`docs/plans/2026-12-22-tla-coverage.md`](../plans/2026-12-22-tla-coverage.md).

## Связь с тестами

Каждое действие модели имеет тест-кейс в
[`docs/testing/test-cases.md`](../testing/test-cases.md) (секции `SUP`, `REG`,
`CLI`, `AGT`, `TD`, `MKT`, `SET`). Модель — источник сценариев, тест —
исполняемая проверка. Исключение — абстракции, перечисленные выше: для них
тест проверяет реализацию, а модель — протокол. Тесты I2/I3/I1 ссылаются на
модели в шапках `plugin_index.rs`, `turn_delivery.rs`, `quality_settings.rs`.
