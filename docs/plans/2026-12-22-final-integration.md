Русский | [English](2026-12-22-final-integration.en.md)

# INT. Финальная интеграция: TLA-покрытие, Settings как в DSH, магазин плагинов, стабильность ответа

- **Дата:** 2026-12-22 (Europe/Moscow); пересборка и установка — 2026-12-21
  18:46–18:48 MSK (машинное время; именование отчётов — по дате задачи).
- **Задача:** t11 (INT), роль `release-integrator`, attempt id
  `0e57abdf-d63c-403c-b41e-91d14ddc531b`.
- **Статус:** завершено; открытых findings/блокеров нет.
- **Вход:** R0 [gap-requirements](2026-12-22-gap-requirements.md), I1
  [settings-parity](2026-12-22-settings-parity.md) +
  [settings-implementation](2026-12-22-settings-implementation.md), I2
  [market-fix](2026-12-22-market-fix.md), I3
  [latency-fix](2026-12-22-latency-fix.md), I4
  [tla-coverage](2026-12-22-tla-coverage.md), V1/V2
  [post-repair-verification](2026-12-22-post-repair-verification.md), ревью
  RV1–RV4 (t7–t10, t19). HEAD =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` (`514b7eb`); коммит не делался.

## 1. Итог

Комплексный запрос собран в релизоспособное состояние. Все четыре потока
интегрированы, все замечания RV1–RV4 закрыты, открытых findings/блокеров нет:

- **TLA+ (I4):** добавлены `TurnDelivery`, `MarketInstall`, `SettingsWrite`
  (5 положительных конфигураций, 10 пар всего) + 16 негативных контролей и
  20 witness. Модели нашли и закрепили фиксы F10–F13 (turn_end на ошибках
  компакции/policy, negative cache/ложный Installed магазина, crash-window
  `config.revision`, writers вне lock/fence). `./formal/run_tlc.sh` —
  `all models checked`, 10/10 пар; `./formal/run_negative.sh` — 16+20.
- **Settings как DSH 0.3.0-rc.4 (I1):** официальная оболочка
  `ui-settings-general` (вендорена без изменений, MIT), все вкладки/разделы/
  функции: General, Models, Agent presets, Account (условная), Remote
  connection (Web), Plugins page (Installed/Discover + Subagent, Web search and
  fetch, Agent loop, Shell); официальные строки, слоты, 409-черновики,
  permission default.
- **Магазин плагинов (I2):** negative TTL 2 s + `refresh=true`, preview/install
  не берут ошибку из кэша, честный HTTP 500/504 при установке, локализованные
  error+Retry в UI, структурные `market_failure_line`-логи.
- **Задержки и пропуски ответа (I3):** per-attempt header 20 s / idle 30 s,
  worst-case 167.05 s ≤ 180 s, cancel гоняется с send/backoff/stream,
  SSE attempt/retry/retry_started/heartbeat, `turn_end` на всех путях,
  restart reconciliation, FIFO-дренаж persisted queue.
- **t11 ничего не менял в продуктовом коде, тестах, `formal/` и `scripts/`:**
  финальное дерево по этим путям совпадает с проверенным V2 (t20). t11 добавил
  только `CHANGELOG{,.en}.md`, `docs/STATUS{,.en}.md`, этот отчёт (+ EN) и
  свежие логи `docs/reports/2026-12-22-final-integration/`.
- **Артефакты пересобраны и установлены:** `target/debug/dshr` (up-to-date по
  cargo, без изменений исходников), `target/release/dshr`, `dist/dshr`,
  `dist/dshr.app`; `/Applications/Dark Harness.app` заменён из
  `dist/dshr.app` (bundle byte-identical, `codesign --verify --deep --strict`
  OK). Детали — §4.
- **Финальные гейты (свежие, на текущем дереве):** `./formal/run_tlc.sh` exit
  0 (10/10), `./formal/run_negative.sh` exit 0 (16+20), `cargo test -p
  dshr-server -p dshr-agent -p dshr-kernels -p dshr-llm-deepseek` exit 0 —
  **318 passed / 0 failed / 1 ignored**, `cargo check --manifest-path
  crates/desktop/Cargo.toml --locked` exit 0, `DSHR_RUNTIME_AUTO=0
  DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`
  exit 0 — **490/490 checks passed**, `python3 scripts/check-doc-pairs.py`
  exit 0 — **158 pairs checked**, `python3 scripts/check-vendor-inventory.py`
  exit 0 — clean 41/35/41. Детали — §5.

## 2. Закрытие замечаний RV1–RV4

| Ревью / Finding | Статус в финальном дереве | Evidence |
|---|---|---|
| **RV1-F1** link-opening строка отсутствует | **Закрыто** (t16) | `file-sidebar.js` регистрирует официальный тип вкладки `browser` (URL bar + sandboxed iframe); e2e PASS «official ui-chat link-opening row registers because the browser sidebar tab type exists» и «…keeps both In-App Sidebar and Default Browser values across reloads». |
| **RV1-F2** deepseek-chat-import отсутствует | **Закрыто** (t16) | `crates/server/src/chat_import.rs`, маршруты `/v1/deepseek-chat-import/{limits,upload,account}`, строка/диалог General→Data; e2e — реальный deepseek_data ZIP импортируется в workspace. |
| **RV1-F3** permission default несовпадает/инертен | **Закрыто** (t16) | `host_settings.rs` default `workspace-write` применяется при создании сессии; свежий server-тест `permission_default_preset_is_official_and_applies_to_new_sessions ... ok`; e2e «permission.defaultPreset=read-only becomes the access of a newly created session». |
| **RV1-F4** Subagent allowed-models — свободный текст | **Закрыто** (t16) | Catalog-backed multi-select из `/v1/config/providers` (`settings-panels.js`), loading/retry/unavailable/валидация; 3 e2e PASS (catalog, save через namespace, unavailable persists removed). |
| **RV1-F5** runtime-проекции инертны | **Закрыто** (t16) | `AgentConfig.max_parallel_tools` режет read-only батчи → `tools.max_parallel`; Subagent maxDepth/maxActive/enabled/allowedModels применяются в `ServerSubagentRunner`; e2e «Agent loop Save … drives tools.max_parallel». Остальные namespace'ы — stored-only (§6). |
| **RV1-F6** черновик Models теряется при 409 | **Закрыто** (t16) | `ProviderEditor` ключуется по `provider.id`; грязный черновик выживает 409 и применяется после refresh; 2 e2e PASS. |
| **RV1-F7** Creator не стартует задачу | **Закрыто** (t16) | `/v1/agent-presets/creator` вызывает `start_turn` (orchestration preset) после создания сессии; e2e PASS «Creator starts a real new Session task…». |
| **RV1-F8** нет discovery в Custom-provider | **Закрыто** (t16) | Custom AddProviderForm вызывает `/v1/config/providers/discover` (checkbox picker, Add selected, empty/error) и создаёт real custom provider; e2e PASS. Остаточный UX-нюанс — §6. |
| **RV3-F1** cancel в final-prose / commit fence | **Закрыто** (t18; RV3 round-2 PASS, t19) | `Err(LlmError::Cancelled)` → `end_turn(Cancelled)` + `AgentError::Cancelled`; `cancel.is_cancelled()` перепроверяется перед обоими Completed-коммитами. Тесты: agent `cancel_during_the_final_prose_request_commits_cancelled`, `a_cancel_before_the_completed_commit_records_cancelled_not_completed`; server `final_prose_cancel_emits_cancelled_and_turn_end_cancelled`; `turn_delivery` 3/3. |
| **RV3-F2** нет структурированного логирования attempt/retry/terminal | **Закрыто** (t18) | `BroadcastObserver` несёт session_id и логирует attempt/retry/retry_started/streaming/failed (session/attempt/max/code/delay/retry_after/idle_timeout), но никогда failure_message; `start_turn` логирует terminal outcome/code/message_key. Тест `turn_runtime::log_tests::attempt_progress_logs_carry_session_attempt_code_and_no_failure_text ... ok`. Остаточная оговорка — §6. |
| **RV3-F3** idle-хвост вне default-бюджета | **Закрыто** (t18) | Defaults 20 s header / 30 s idle; `worst_case_terminal_budget` = 167.05 s ≤ 180 s (6×20 + 15.5×1.1 + 30), `max_retries=0` → 50 s, always → ∞; тест `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget ... ok`; UI-формулы/подписи и formal-документы обновлены. |
| **RV4** TLA+/I4 review | **PASS** (t10) | 10/10 пар и 16+20 контролей; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127; Bug=-режимы и witnesses невакуумны; F10–F14 dispositions проверены в коде; `quality_settings` 6/6. Неблокирующие заметки — §6. |
| **V1/V2 Settings findings** | **Закрыты** (t15/t17/t20) | Официальный диалог/nav, все вкладки, Remote flow, Plugins pages, гейтинг PTC/Minimal; свежий e2e 490 заново упражняет закрытия. |
| **RV1 verdict / RV3 round-2 verdict** | **PASS**, перепривязаны к текущим байтам V2 (t20) | V2 проверил `target/debug/dshr` sha256 `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b`; t11 пересобрал release-артефакты из того же HEAD + рабочего дерева (revision-контроль ниже). |

Открытых findings после RV1–RV4 нет. Неблокирующие остатки явно перечислены в §6
и не заявляются как реализованные.

## 3. Финальное дерево

`git status --short` — 116 записей после t11 (до t11 — 113; коммит не делался,
всё в рабочем дереве). Продуктовые пути — те же, что проверены V2/t20. t11
добавил только документацию и логи (дельта t11):

```text
 M CHANGELOG.en.md
 M CHANGELOG.md
 M docs/STATUS.en.md
 M docs/STATUS.md
?? docs/plans/2026-12-22-final-integration.en.md
?? docs/plans/2026-12-22-final-integration.md
?? docs/reports/2026-12-22-final-integration/
```

Остальные изменённые/новые пути рабочего дерева (HEAD `514b7eb` + рабочее
дерево, 116 записей `git status --short`):
`crates/` (agent, server, llm, llm-deepseek, llm-openai, desktop, cli, tui, acp,
web, vendor-ассеты, новые `attempt.rs`, `agent_presets.rs`, `chat_import.rs`,
`host_settings.rs`, `reconcile.rs`, `remote_connection.rs`,
`settings-panels.js`, `ui-settings-general/`, `tests/turn_delivery.rs`),
`formal/` (`TurnDelivery`, `MarketInstall`, `SettingsWrite` + cfg,
`run_negative.sh`, `counterexamples/`, `witnesses/`, `tlc-env.sh`),
`scripts/web-e2e.py`, `CHANGELOG{,.en}.md`, `THIRD_PARTY_NOTICES{,.en}.md`,
`Cargo.lock`, `docs/` (formal, testing, STATUS, ATTRIBUTION, планы и отчёты
2026-12-21/22). Полный список — `git status --short`; коммит не создавался.

Документация, обновлённая в t11:

- `CHANGELOG.md` / `CHANGELOG.en.md` — пять новых подразделов Unreleased:
  TLA+ покрытие, Settings-паритет, магазин, задержки/пропуски ответа, финальная
  интеграция.
- `docs/STATUS.md` / `docs/STATUS.en.md` — снимок на 22.12.2026, строка
  сводки и запись в «Свежие приёмки» со ссылкой на этот отчёт.
- `docs/plans/2026-12-22-final-integration.md` (+ `.en.md`) — этот отчёт.

## 4. Артефакты и установка

Хеши до/после —
[pre-state-sha256.txt](../reports/2026-12-22-final-integration/pre-state-sha256.txt),
[post-state-sha256.txt](../reports/2026-12-22-final-integration/post-state-sha256.txt).

| Артефакт | До (sha256) | После (sha256) | mtime (MSK) |
|---|---|---|---|
| `target/debug/dshr` | `d990cbb7…` | `d990cbb7…` (без изменений; `cargo build -p dshr-cli` — Finished 0.74 s, исходники не новее бинаря) | 2026-12-21 18:24:07 |
| `target/release/dshr` | `e0f3e3f7…` | `a2980cb9…` | 18:47:39 |
| `target/release/dshr-desktop` | `8321753f…` | `487d04ba…` | 18:47:50 |
| `dist/dshr` | `e0f3e3f7…` | `a2980cb9…` (= `target/release/dshr`) | 18:47:57 |
| `dist/dshr.app/Contents/MacOS/dshr` | `3eb759b2…` | `02dcf9b1…` (ad-hoc signed) | 18:47:51 |
| `dist/dshr.app/Contents/MacOS/dshr-desktop` | `3e844387…` | `2ba61b76…` (ad-hoc signed) | 18:47:51 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` | `3eb759b2…` | `02dcf9b1…` | 18:47 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr-desktop` | `3e844387…` | `2ba61b76…` | 18:47 |

- `cargo build -p dshr-cli` (debug) — `Finished dev profile … in 0.74s`, exit
  0: `target/debug/dshr` (18:24:07, sha `d990cbb7…`) уже содержал все
  t16/t18-фиксы и совпадает с V2-проверенным; после сборки
  `find crates -type f … -newer target/debug/dshr` пуст
  ([cargo-build-debug.log](../reports/2026-12-22-final-integration/cargo-build-debug.log)).
- `./scripts/package-desktop.sh 0.1.0` — exit 0: release `dshr-cli` 57.97 s,
  release `dshr-desktop` 11.17 s, `dist/dshr.app` пересобран (`Info.plist` —
  Dark Harness, `CFBundleIdentifier=dev.dshr.desktop`), ad-hoc
  `codesign --force --deep --sign -`, `codesign --verify --deep --strict` OK
  ([package-desktop.log](../reports/2026-12-22-final-integration/package-desktop.log)).
  Скрипт обновляет только `dist/dshr.app`; `dist/dshr` скопирован из
  `target/release/dshr` (sha совпадает: `a2980cb9…`).
- Установка: старая `/Applications/Dark Harness.app` (sha `3eb759b2…`)
  сохранена в `/tmp/DarkHarness-app-old-3eb759b28455.app` (rollback), на её
  место через `ditto` положен `dist/dshr.app`. `diff -rq dist/dshr.app
  "/Applications/Dark Harness.app"` — идентичны; `codesign --verify --deep
  --strict` — OK; desktop-процесс приложения во время замены не был запущен.
- Свежесть: `find crates … -newer target/release/dshr` и `… -newer
  dist/dshr.app/Contents/MacOS/dshr-desktop` пусты (продуктовые исходники и
  ассеты не новее пересобранных бинарей).
- Маркеры (число вхождений в `target/debug/dshr` / `dist/dshr` /
  установленном бинаре): `dshr-official-toolbar-inset` 2/2/2,
  `ui-settings-general` 8/8/8, `settings-panels.js` 2/2/2,
  `config.revision.pending` 1/1/1, `deepseek-chat-import` 9/8/8 (различие
  debug/release — границы строк в `strings`, не состав функций).
- `--version` у `target/debug/dshr`, `target/release/dshr`, `dist/dshr` и
  установленного бинаря — `dshr 0.3.0`.

## 5. Финальные проверки

Все прогоны — на текущем дереве (HEAD `514b7eb` + рабочая копия) и
пересобранных артефактах, 2026-12-21 18:46–18:52 MSK. Логи — в
[docs/reports/2026-12-22-final-integration](../reports/2026-12-22-final-integration/).

| Команда | Exit | Результат | Лог |
|---|---:|---|---|
| `./formal/run_tlc.sh` | 0 | `all models checked`, 10/10 пар; TurnDelivery 1891/1891, MarketInstall 7800/7800, SettingsWrite 4127; старые счётчики 84100/9216/1369850/67/67 не изменились | [run_tlc.log](../reports/2026-12-22-final-integration/run_tlc.log) |
| `./formal/run_negative.sh` | 0 | 16 негативных контролей + 20 witnesses; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-final-integration/run_negative.log) |
| `cargo test -p dshr-server -p dshr-agent -p dshr-kernels -p dshr-llm-deepseek` | 0 | **318 passed, 0 failed, 1 ignored** (server 237, agent 51, kernels 8, deepseek 22 + 1 ignored) | [cargo-test-suite.log](../reports/2026-12-22-final-integration/cargo-test-suite.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warning, 0 ошибок | [desktop-check.log](../reports/2026-12-22-final-integration/desktop-check.log) |
| `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed (дополнительно к контрактному desktop check) | [cargo-test-desktop.log](../reports/2026-12-22-final-integration/cargo-test-desktop.log) |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **490/490 checks passed** | [web-e2e.log](../reports/2026-12-22-final-integration/web-e2e.log) |
| `python3 scripts/check-doc-pairs.py` | 0 | **158 pairs checked**, 0 problems | [check-doc-pairs.log](../reports/2026-12-22-final-integration/check-doc-pairs.log) |
| `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 из 74 reference ui), 35 owner decision, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-final-integration/check-vendor-inventory.log) |
| `codesign --verify --deep --strict "/Applications/Dark Harness.app"`; `diff -rq dist/dshr.app "/Applications/Dark Harness.app"` | 0 | OK; bundle-identical | [post-state-sha256.txt](../reports/2026-12-22-final-integration/post-state-sha256.txt) |

`cargo test` выполнялся с `DSHR_NODE=$(command -v node)` (Node v26.13.0): без
этого `plugins_live.rs` ищет/скачивает pinned Node (известное ограничение
среды из предыдущих отчётов, не кода). Свежий прогон t11 — 318 passed, что
совпадает с V2 (t20).

## 6. Остаточные ограничения (не блокеры)

- **Нюанс discovery UX (RV1-F8):** Custom Add-provider picker — checkbox-список
  с Add selected/remove/empty/error; нет search, Select all/Deselect all и
  моноширинного original model id из R0 §2.4. Полный polish discovery не
  заявляется.
- **Нюанс логирования (RV3-F2):** `end_with_attempt` логирует до 400 символов
  классифицированного текста ошибки (`LlmError::Http` Display может содержать
  усечённое тело провайдера). Учётные данные не компонуются; observer
  retry-логи полностью опускают failure_message (unit-тест это утверждает).
- **Stored-only namespace'ы:** runtime-применение добавлено для
  `tools.max_parallel`, `permission.defaultPreset` и Subagent
  maxDepth/maxActive/enabled/allowedModels. Остальные settings-namespace'ы —
  stored settings без runtime-заявлений (см.
  [settings-parity](2026-12-22-settings-parity.md)).
- **Адаптеры Responses/Gemini:** UI предлагает варианты; Host возвращает
  типизированную ошибку неподдерживаемого протокола. End-to-end поддержка этих
  двух протоколов не реализована и не заявляется.
- **i18n:** кастомные страницы Dark Harness — en/ru с английским fallback для
  остальных шести языков; официальная оболочка переключает все восемь вживую.
- **Границы TLA+ (I4/F14):** время (20 s/30 s/1 s/180 s и т.п.), сеть, байты,
  SSE-транспорт, HTTP-коды, npm/git-загрузка, JSON/YAML, fsync и сигналы
  процессов не моделируются — покрыты timed-тестами и e2e; liveness — «в конце
  концов при fairness», не «за N секунд». Негативные контроли покрывают
  bug-relevant инварианты (16), а не каждый структурный инвариант по одному.
- **Покрытие desktop:** t11 не водил Tauri-окно Desktop вручную — его
  покрывают живой `desktop=1` shell, desktop-тесты (свежий прогон t11: 73+3
  passed, exit 0) и e2e. Полный UI draft-retention при 409 покрыт e2e для
  Models; для остальных namespace'ов не заявляется. Replay 50+ `tool_result` отсутствует (I3-09 опирается на
  agent-тест прогресса после `tool_result` + e2e stall-путь).
- **Метод проверки installed:** установленный бандл проверен побайтовым
  сравнением с `dist/dshr.app`, codesign и `--version`; отдельный e2e на
  установленном бинаре в t11 не запускался (полный e2e — на
  `target/debug/dshr`, байты которого совпадают с V2-проверенными).
- **Коммит не делался** по условию задачи: изменения и новые отчёты — в
  рабочем дереве. Старая установленная сборка лежит в
  `/tmp/DarkHarness-app-old-3eb759b28455.app` (временный rollback-бэкап).
- Прежние принятые границы паритета/лимиты не менялись — см.
  [STATUS](../STATUS.md) и
  прежние отчёты (в частности
  [filelink-integration](2026-12-21-filelink-integration.md),
  [parity-integration](2026-12-20-parity-integration.md)).

## 7. Evidence

Всё в
[docs/reports/2026-12-22-final-integration](../reports/2026-12-22-final-integration/):

- `pre-state-sha256.txt`, `post-state-sha256.txt` — sha256/mtime/размер
  артефактов до и после, проверка свежести исходников, codesign, bundle diff.
- `cargo-build-debug.log`, `package-desktop.log`, `desktop-check.log`,
  `cargo-test-desktop.log` — логи сборки/упаковки, desktop check и desktop
  тестов (73+3).
- `cargo-test-suite.log` — `cargo test` четырёх пакетов (318 passed /
  0 failed / 1 ignored).
- `run_tlc.log`, `run_negative.log` — TLC 10/10 и 16+20 контролей.
- `web-e2e.log` — полный прогон 490/490 на `target/debug/dshr`.
- `check-doc-pairs.log` — 158 пар; `check-vendor-inventory.log` — clean.

Связанные отчёты:
[R0 gap-requirements](2026-12-22-gap-requirements.md),
[I1 settings-parity](2026-12-22-settings-parity.md),
[I1 settings-implementation](2026-12-22-settings-implementation.md),
[I2 market-fix](2026-12-22-market-fix.md),
[I3 latency-fix](2026-12-22-latency-fix.md),
[I4 tla-coverage](2026-12-22-tla-coverage.md),
[V1/V2 post-repair-verification](2026-12-22-post-repair-verification.md).
