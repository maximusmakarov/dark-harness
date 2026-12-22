Русский | [English](AUDIT.en.md)

# Аудит реализации по формальным спецификациям

**Дата:** 09.12.2026, обновлено 22.12.2026 (I4/t5) · **Область:** весь workspace `dshr` (36 крейтов) + desktop
**Инструменты:** TLC 2.19 (TLA+), Anneal 0.2.0-alpha.16 (Lean 4), Rust 1.100
**Статус:** аудит завершён, найденные дефекты исправлены, проверки перезапущены.

Документ отвечает на три вопроса: что именно проверено формально, где
спецификация расходилась с реализацией, и что осталось вне формальной
верификации. Он не заменяет отчёт Anneal: машинно-проверяемый результат —
это receipt, а здесь — карта покрытия и журнал находок.

## 1. Метод

Проверка шла тремя независимыми слоями:

1. **TLA+ (TLC).** Десять положительных пар `.tla`/`.cfg` в
   [`formal/`](../../formal/) проверяют safety и liveness шести протоколов:
   approval-gate, capability-билеты клиентских ассетов, жизненный цикл
   Cordis-сайдкаров, доставку turn'а/очередь/`ask_user`, магазин плагинов и
   запись Settings с revision-fence. 16 негативных контролей и 22
   witness-состояний — в `formal/counterexamples`, `formal/witnesses`,
   `./formal/run_negative.sh`.
2. **Anneal (Lean 4).** Выделенное чистое ядро политики approvals
   (`dshr-kernels::read_only_allowed_code`) проверяется на отсутствие fault'ов и
   завершаемость для всех входов профиля MIR Profile v1. Это единственный
   участок workspace, который укладывается в альфа-профиль Anneal
   (x86-64 Linux, без ссылок/структур/внешних зависимостей; аргументы — `bool`/`u8`-коды).
3. **Rust-тесты.** Для каждого действия TLA-модели есть исполняемый тест
   ([`docs/testing/test-cases.md`](../testing/test-cases.md)); для переноса
   политики в ядро добавлен матричный тест эквивалентности (4 режима × 5 access ×
   5 пресетов × 18 имён × 4 формы `path` = 7 200 случаев) плюс отдельный тест
   для ненормализованного workspace.

## 2. Находки

| ID | Где | Суть | Severity | Статус |
|---|---|---|---|---|
| **F1** | `crates/agent`, `crates/server` | Отмена turn'а во время ожидания approval не пробуждала ожидающий `Approver`: `cancel_turn` только отменял токен, а `check()` ждал oneshot. Turn мог висеть до ответа UI; `HttpApprover` оставлял запись в `approvals`. TLA `ApprovalGate!Cancel` требует очистки `pending`. | **High** | Исправлено: `check()` использует `biased select!` с `cancel.cancelled()`, повторно проверяет токен перед запуском инструмента, `cancel_turn` дренирует approvals и questions, `HttpApprover` снимает слот RAII-гардом, `ask_user` ждёт ответ через `select!` с токеном, а отмена пишет синтетический `ToolResult{cancelled}` + `TurnEnd{Cancelled}`. Тесты: agent `cancellation_clears_a_pending_approval`, `cancellation_wins_a_race_with_a_ready_approval`, server `cancel_denies_every_pending_approval`, `dropping_a_pending_http_approval_removes_its_slot`. |
| **F2** | `formal/CordisSupervisor.tla` | Модель описывала reload как «снять инструменты → подключиться», а код делает zero-downtime swap: старые инструменты остаются зарегистрированными, пока новый sidecar подключается, затем `replace_prefix` меняет их атомарно; при ошибке старый generation восстанавливается. Инвариант `RegisteredImpliesStarted` запрещал `registered` в `starting`, т.е. модель отвергала реальное (более безопасное) поведение. | **High (spec)** | Модель переписана: фаза `reloading`, действия `Retry`/`ConnectReload`/`FailReload`, инвариант `ReloadPreservesService`. TLC: 84 100 достижимых состояний, safety + liveness проходят. |
| **F3** | `formal/CordisSupervisor.tla` | `Call` и `FinishCall` одновременно присваивали `inflight'` и включали `inflight` в `UNCHANGED`. Оба действия были невыполнимы: `inflight` всегда пуст, а `InflightSound` — вакуумный. Модель «доказывала» свойство, которое не проверяло ни одного вызова. | **High (spec)** | `inflight` убран из `UNCHANGED`; `Call`/`FinishCall` satisfiable, TLC исследует 84 100 состояний. |
| **F4** | `formal/ClientAssets.tla` | Граница TTL: код принимает билет при `expires > now`, модель — при `now <= Expiry`; `LateNeverAllowed` ловила только `at > Expiry`. На границе `now == expires` модель разрешала то, что код запрещает. | **Medium (spec)** | Модель приведена к строгому `<`; добавлен комментарий о равенстве как «уже истёк». |
| **F5** | `docs/testing/test-cases.md` | AGT-08 («отмена при pending-approval очищает ожидания») был помечен ✅ без автоматического теста. | **Medium (docs)** | Добавлены два теста (F1), статус подтверждён. |
| **F6** | `formal/ApprovalGate.tla` | Политика `never` в модели разрешает всё, а `DangerFull` в коде всё ещё спрашивает для write вне workspace. Unknown/MCP-инструменты в `DangerFull` больше не спрашивают (R1, вариант A, 20.12.2026: `decide_code` превращает `OUTCOME_ASK_UNKNOWN` в `OUTCOME_ALLOW`; предохранители read-only/preset/path сохранены). Модель — нижняя граница «спрашиваний», а не точная трассировка. | Low | Задокументировано в разделе абстракций; safety-свойство `NoUnapprovedExecution` проверяется только для `Policy="ask"`, что и является контрактом. Расхождение для unknown/MCP закрыто. |
| **F7** | `crates/cordis` | Модель имеет явную фазу `failed`/`Crash`, а реализация замечает смерть sidecar лениво (по ошибке вызова) и не выставляет фазу. Это абстракция, а не нарушение safety: инструменты остаются зарегистрированными, вызовы падают, reload восстанавливает. | Low | Задокументировано; `Retry` моделирует восстановление после такого отказа. |
| **F8** | `formal/anneal` | Anneal alpha проверяет только `dshr-kernels::read_only_allowed_code` (Profile v1): safety/termination **и** его функциональное постусловие `read_only_guard`; полная политика `decide_code` остаётся вне scope. Функциональная часть политики покрыта TLA и матричным тестом эквивалентности. | Boundary | `Spec.lean`/README фиксируют границу; receipt (раунд 249) без `trivial_property`. |
| **F9** | `formal/anneal` | Попытка закрыть функциональный контракт (раунд 240) показала границу инструмента: `decide_code` не проходит `AutoProve` даже после inlining скалярного guard (`autoVerifyAcyclic` не равен `true`), а постусловие `read_only_allowed_code` требует ручного `Executes`-вывода. | Closed (раунд 249) | `Specs.property = read_only_guard` доказано (`evalStep_of_single_frame` + `Anneal.LoopInv.evalStatement_assign_binaryOp`); receipt без `trivial_property`. `decide_code` остаётся вне scope. |

| **F10** | `crates/agent/src/lib.rs:494-520` | Ошибка `maybe_compact` выходила из `run_turn_impl` без `assistant_attempt`/`turn_end`: turn навсегда оставался «принятым». Контрпример `formal/counterexamples/TurnDeliveryCompactionDropEnd.cfg` → `TerminalRecorded`. | **High** | Исправлено в I3/t4 (`end_with_attempt`, `lib.rs:518`); тесты `compaction_failure_closes_the_turn_with_attempt_and_turn_end`, `turn_delivery.rs`; `TurnDelivery.cfg` проходит. |
| **F11** | `crates/server/src/plugin_index.rs:41-43,617-625,634-665,2225` | Негативный fetch кэшировался 300 s, UI игнорировал `/indexes` error, install отвечал HTTP 200 `{ok:false}` при UI «Installed». Контрпримеры `MarketInstallStickyCache.cfg` → `ErrorNotSticky`, `MarketInstallFalseOk.cfg` → `NoFalseInstalled`. | **High** | Исправлено в I2/t3 (`NEGATIVE_CACHE_TTL=2 s`, refresh bypass, honest 500/504); тесты `plugin_index.rs:775,838,899`; `MarketInstall.cfg` проходит. |
| **F12** | `crates/server/src/settings_api.rs:47,85-100,166-193` | `config.yaml` и `config.revision` — два независимых rename'а: crash между ними оставляет новый конфиг со старым revision, stale writer проходит fence. Контрпример `SettingsWriteCrashWindow.cfg` → `ConfigRevisionAtomic`. | **High** | Исправлено в I4/t5: durable intent `config.revision.pending` + recovery в `read_config_revision` до обслуживания; регрессия `quality_settings.rs:366`. |
| **F13** | `crates/server/src/settings_api.rs:288-345,429-460,527-545,773-785` | `set_model_config`/`set_search_config` писали `config.yaml` без `settings_lock` и без bump revision → lost update с параллельным Quality/UI-save; GET `ui`/`quality` читали config+revision вне lock (torn snapshot). Найдено сверкой `SettingsWrite` с кодом. | **High** | Исправлено в I4/t5: lock + `save_user_config_fenced(None)`, GET под тем же lock, `revision` в ответах; регрессия `quality_settings.rs:430`. |
| **F14** | `formal/*` | Границы абстракции: cross-process writer'ы `config.yaml` вне in-process lock; liveness магазина требует стабильно здорового upstream; реальные секунды не выражаются TLA. | Boundary | Задокументировано в README/AUDIT и комментариях моделей; timed/process тесты покрывают соответствующие свойства. |

## 3. Что проверено формально

### TLA+ (TLC)

| Модель | Проверяет | Результат |
|---|---|---|
| `ApprovalGate.cfg` | `NoUnapprovedExecution`, `ExecutedNotDenied`, `ApprovalDecisionDisjoint`, `PendingUndecided`, `FinishedTurnClean` | ✅ |
| `ApprovalGateLive.cfg` | `PendingEventuallyDecided` | ✅ |
| `ClientAssets.cfg` | `ServedIssued`, `ServedConfined`, `ServedWithinTTL`, `OutsideNeverAllowed`, `UnissuedNeverAllowed`, `LateNeverAllowed`, `OneTicketPerCapability`, `IssuedExactness` | ✅ |
| `CordisSupervisor.cfg` | `RegisteredImpliesStarted`, `StoppedHasNoTools`, `RunningGenerationMatches`, `GenerationSound`, `InflightSound`, `ReloadPreservesService` | ✅ 84 100 состояний |
| `CordisSupervisorLiveness.cfg` | `<>[] enabled ~> <>[] running`, `<>[] disabled ~> <>[] stopped` | ✅ |
| `TurnDelivery.cfg` | `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | ✅ 1 891 состояние |
| `TurnDeliveryLive.cfg` | `AcceptedTurnTerminal`, `PendingQuestionResolved` (fairness) | ✅ |
| `MarketInstall.cfg` | `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `CapabilityBlockRequiresForce` (только capability-блок требует явного `force`; advisory/unknown ставятся без force), `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful`; witnesses `ReachAdvisoryRunning`/`ReachBlockedForced` | ✅ 18 720 состояний |
| `MarketInstallLive.cfg` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` | ✅ |
| `SettingsWrite.cfg` | `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes`; `PROPERTY RevisionNeverDecreases` | ✅ 4 127 состояний |

### Anneal (Lean 4)

- Цель: `crates/kernels/src/lib.rs`, `selected_unit` `read_only_allowed_code`.
- Профиль: MIR Profile v1, x86-64 Linux, без `unsafe`, без вызовов.
- Доказано: `BodyVerified` (нет fault'ов/UB), завершаемость предиката для всех
  валидных входов **и** функциональное постусловие `read_only_guard`
  (`true` ⇔ `decodeScalar(code) ≤ 5`). Полная `decide_code` по-прежнему
  проверяется матричным тестом и TLA.
- Receipt: `status = selected_unit_verified`, `scope.roots =
  ["read_only_allowed_code"]`, `axioms = [propext]`, `0 sorry`,
  2 037 replay'ed kernel declarations, `spec_warnings = []`. Это **не** «весь крейт»: 1 из 59
  required bodies проверен, 117 тел/владельцев остались unverified; receipt
  содержит anti-vacuity warning `trivial_property` (свойство `True`) и
  assumptions о pinned compiler/pointer-free MIR/Tier 2 containment. Сводка —
  [`formal/anneal/receipt-summary.json`](../../formal/anneal/receipt-summary.json).
- Ограничение: `cargo-anneal` и toolchain — alpha; на macOS lane
  пропускается, CI-джоба `formal.yml` запускает его на `ubuntu-24.04`.

### Rust-тесты

- `kernel_matches_the_original_policy_matrix` — 7 200 комбинаций
  (4 режима × 5 access × 5 пресетов × 18 имён × 4 формы `path`, включая
  `mcp__atlassian-internal__jira_search_jql`): вердикт и текст причины совпадают
  со старой реализацией.
- `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access` — R1 вариант A:
  `DangerFull` не запрашивает approval для unknown/MCP, остальные режимы
  продолжают спрашивать, а незарегистрированное имя возвращается как ошибка
  registry (`invalid arguments: unknown tool '<name>'`) без исполнения.
  Unit-тесты ядра `mode_matrix_for_unknown_and_mcp_tools`,
  `full_access_preserves_hard_guards_for_unknown_tools` и
  `orchestration_tools_are_allowed_in_full_access_without_approval` фиксируют
  матрицу режимов и сохранённые предохранители.
- `cancellation_clears_a_pending_approval` — отмена не исполняет инструмент,
  добавляет парный `ToolResult{cancelled}` и пишет `TurnEnd{Cancelled}`.
- `cancellation_clears_a_pending_question` — отмена во время `ask_user`
  освобождает turn и не оставляет вопрос. Тест сервера
  `cancel_clears_every_pending_question` очищает `questions`.
- `cancellation_wins_a_race_with_a_ready_approval` — готовый approval не
  обгоняет отмену: файл не создаётся.
- `dropping_a_pending_http_approval_removes_its_slot` — слот снимается при
  drop будущего approval.
- `cancel_denies_every_pending_approval` — сервер отклоняет все ожидающие
  approvals.
- Полный `cargo test --workspace` — 577 тестов, 0 падений (см. раздел 6).

## 4. Покрытие по крейтам

«Формальная модель» — TLA+ или Anneal; «тесты» — unit/integration/e2e.
Прочерк в формальной колонке означает «вне профиля текущих моделей», а не
«не проверено вообще».

| Группа | Крейты | Формальная модель | Тесты |
|---|---|---|---|
| Ядро политики | `kernels` | **Anneal**: safety/termination `read_only_allowed_code`; TLA `ApprovalGate` для протокола | эквивалентность + инварианты |
| Агент | `agent` | TLA `ApprovalGate` (approvals, cancel) | AGT-01…AGT-11 |
| Cordis/плагины | `cordis`, `npm` | TLA `CordisSupervisor` (reload, crash, generations) | SUP/REG + runtime/npm |
| Сервер/ассеты | `server` | TLA `ClientAssets` (scope/TTL/capability) | CLI/SRV + HTTP/SSE |
| Инструменты | `tools`, `search`, `jobs`, `schedule`, `team`, `workflow`, `skills`, `prompt`, `compaction` | — (I/O, async, внешние процессы) | unit/integration |
| LLM | `llm`, `llm-deepseek`, `llm-openai`, `llm-mock` | протокол попыток/retry/cancel — TLA `TurnDelivery`; сеть/SSE — — | wire/replay/mock, `crates/server/tests/turn_delivery.rs`, e2e I3-* |
| Сессии | `session`, `session-jsonl` | terminal record — TLA `TurnDelivery`; файлы/fsync — — | append/resume/fork, `reconcile`, e2e I3-10 |
| Настройки | `server` (`settings_api`, `host_settings`), `config` | TLA `SettingsWrite` (fence, crash-recovery, mirror); host `settings.json` — атомарный rename (частный случай) | `quality_settings.rs`, `ui_config.rs`, `provider_settings.rs`, `http.rs::host_settings_*` |
| Магазин плагинов | `server` (`plugin_index`) | TLA `MarketInstall` (cache/preview/confirm/install) | `plugin_index.rs`, `plugins_market.rs`, unit, e2e |
| Песочница/ОС | `sandbox` | — (`unsafe`/syscalls; вне Profile v1) | platform tests |
| MCP/ACP/SDK | `mcp`, `acp`, `sdk` | — (протоколы/сеть) | integration |
| Редактор/браузер/Office | `lsp`, `browser`, `office` | — (внешние процессы/форматы) | integration/e2e |
| WASM/подпись/сборка | `wasm`, `sign`, `perf`, `attachment`, `config`, `core`, `i18n` | — | unit |
| Интерфейсы | `tui`, `cli` | — | unit/e2e |
| Desktop | `crates/desktop` | — (Tauri/ОС) | 38 тестов |

## 5. Что не проверено (честно)

- **Не доказан функциональный контракт `decide_code`.** Anneal-лейн проверяет
  только скалярный предикат `read_only_allowed_code` (safety/termination);
  полная политика проверяется матричным тестом и TLA, а не Lean-теоремой о
  возвращаемом значении. Постусловие guard'а доказано в раунде 249
  (`true` ⇔ `decodeScalar(code) ≤ 5`), receipt `selected_unit_verified` без
  `trivial_property`. `decide_code` (call-free после inlining) не проходит
  `AutoProve`; попытка проверить саму `decide_code` через
  `AutoProve` возвращает `false` уже на block 1 (prefix-проверка
  `checkAllBlocksCert`; точную причину AutoProve не сообщает), поэтому в
  Anneal вынесен скалярный предикат; полная функция — зафиксированный долг,
  а не «доказано».
- **Anneal не покрывает 35 из 36 крейтов.** Причины: зависимости, ссылки,
  строки, heap, async, FFI, `unsafe`; Profile v1 их отвергает. Расширение —
  Profile v2 / поэтапные spec'и, а не «прогон всего workspace».
- **TLA-модели абстрактны.** `ClientAssets` не моделирует криптографию и
  коллизии UUID; `CordisSupervisor` — реальный Node-сайдкар и тайминги;
  `ApprovalGate` — строковые аргументы инструментов и UI. Модель проверяет
  протокол, а не байты.
- **Liveness TLC** проверена для стабильного конфига (`AllowReload=FALSE` в
  liveness-конфиге); reload-шторм и падения процессов не входят в liveness.
- **TurnDelivery** не моделирует реальные секунды (20 s попытка, 30 s idle,
  1 s heartbeat/cancel, 300 s `ask_user`, 600 s approval): это timed-тесты
  `crates/server/tests/turn_delivery.rs` и e2e I3-*. Liveness — «в конце
  концов при слабой справедливости», не «за N секунд».
- **MarketInstall** liveness предполагает стабильно здоровый upstream
  (`[] upstream[selected] = "ok"`); npm/git-сеть, 180 s timeout и HTTP-коды не
  моделируются; TTL — тики, не секунды.
- **SettingsWrite** моделирует in-process `settings_lock` и `settings_api`
  fence; запись `config.yaml` другим процессом — внешняя оговорка. Host
  `settings.json` — один атомарный rename (покрыт как частный случай).
- **Не TLA:** MCP startup/timeout (spawn/IO), workspace files (path
  confinement + I/O), slash-команды (диспетчер), agents/team/workflow/jobs,
  tools, LSP/browser/Office, desktop, i18n, web UI — перечислены с тестами в
  матрице [`README.md`](README.md).
- **Платформа Anneal.** Локально на macOS lane не запускается; результат
  получен на x86-64 Linux VM. CI-джоба `formal.yml` — scheduled/manual и push в `main` при изменениях
  formal/kernels, чтобы не качать 900 МБ на каждый PR.

## 6. Воспроизведение

```sh
# TLA+ (JDK 17+ и tla2tools.jar; путь можно задать TLA2TOOLS_JAR)
./formal/run_tlc.sh
./formal/run_negative.sh   # 16 негативных контролей + 22 witness-состояния

# Anneal: x86-64 Linux, cargo-anneal 0.2.0-alpha.16
cargo install cargo-anneal --version 0.2.0-alpha.16 --locked
cargo anneal setup
./scripts/formal-verify.sh --anneal --require-anneal

# Оба слоя; на macOS Anneal честно пропускается (если не --require-anneal)
./scripts/formal-verify.sh
```

Полный прогон Rust-проверок:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 7. История изменений моделей

Предыдущая версия `CordisSupervisor.tla` уже находила дефекты формализации
(`Start` без снятия stale-инструментов, `Stop`/`WF(Stop)`, `Cancel` без
очистки `pending`) — они исправлялись в модели, не в коде. Этот аудит добавил
F1–F5: один дефект кода (F1), три дефекта спецификации (F2–F4) и один дефект
каталога тестов (F5).

I4/t5 (22.12.2026) добавил модели `TurnDelivery`, `MarketInstall`,
`SettingsWrite`, негативные контроли и witness-состояния. Закрыты F10–F11
(исторические баги I3/I2, воспроизведены контрпримерами и уже исправлены),
найдены и исправлены F12 (crash-window `config.yaml`/`config.revision`) и
F13 (model/search writer вне lock/fence). Отчёт:
[`docs/plans/2026-12-22-tla-coverage.md`](../plans/2026-12-22-tla-coverage.md).
