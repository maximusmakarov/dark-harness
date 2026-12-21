[English](2026-12-22-verification.en.md) | Русский

# V1, раунд 3. Финальная независимая верификация I1–I4 после t14 (R0 → факт)

> **Исторический отчёт.** Он относится к бинарю `d281ad00…` до ремонтов
> t16/t18. Актуальный финальный вердикт для текущих bytes — в
> [V2 post-repair verification](2026-12-22-post-repair-verification.md).

- **Дата:** 22.12.2026 (Europe/Moscow); свежие команды выполнялись начиная с
  2026-12-21 14:44 UTC.
- **Задача:** t15 (verification-round-3), участник `verification-qa`, attempt id
  `9d80da12-eb95-4056-a02c-162dc09a72fb`. Только верификация; продуктовый код
  этим проходом не менялся.
- **Проверяемые bytes:** `git rev-parse HEAD` =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` + 103 изменённых/новых пути;
  `target/debug/dshr` mtime 2026-12-21 17:38:19 +03:00, sha256
  `d281ad000767c79043feac41dc6ef087efb34c4344aab3e9d89aa44a219cd6b1`
  (`--version` → `dshr 0.3.0`). Продуктовых исходников новее бинаря нет.
- **Вердикт: PASS.** Все findings V1 (V1-F1…V1-F7), оба findings раунда 2
  (V2-F1, V2-F2) и все командные гейты зелёные на свежих прогонах. I1 Settings
  теперь функционально в объёме R0: официальная оболочка Web + Desktop,
  условный Account, полный Remote QR/pairing/devices, реальный roster Agent
  presets с видимой Custom-группой и Creator, полный Desktop Update channel с
  Nightly unlock и подтверждением, Models reasoning/drag/third-party/protocols,
  attribution и документация. I2/I3/I4 подтверждены. Остаточные неблокирующие
  оговорки — в §7.

## 1. Команды и exit codes

Свежие логи: [round3/auto](../reports/2026-12-22-verification/round3/auto).

| # | Команда | Exit | Наблюдаемый результат | Лог |
|---|---|---:|---|---|
| 1 | `./formal/run_tlc.sh` | 0 | 10/10 пар ok; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127 distinct states; `all models checked` | [run_tlc.log](../reports/2026-12-22-verification/round3/auto/run_tlc.log) |
| 2 | `./formal/run_negative.sh` | 0 | 16 негативных контролей + 20 witnesses воспроизведены; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-verification/round3/auto/run_negative.log) |
| 3 | `cargo test -p dshr-server` | 0 | **234 passed, 0 failed, 0 ignored**; 21 тестовый бинарь, все ok | [cargo-test-server.log](../reports/2026-12-22-verification/round3/auto/cargo-test-server.log) |
| 4 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warning, 0 ошибок | [cargo-check-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-check-desktop.log) |
| 5 | `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed (включая `nightly_channel_requires_unlock_and_persists`) | [cargo-test-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-test-desktop.log) |
| 6 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **470/470 checks passed**, 0 FAIL | [web-e2e.log](../reports/2026-12-22-verification/round3/auto/web-e2e.log) |
| 7 | `python3 scripts/check-doc-pairs.py` | 0 | **156 pairs checked**, 0 problems | [check-doc-pairs.log](../reports/2026-12-22-verification/round3/auto/check-doc-pairs.log) |
| 8 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 из 74 reference ui), 35 owner decision, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-verification/round3/auto/check-vendor-inventory.log) |
| 9 | `python3 docs/reports/2026-12-22-verification/round3/settings_probe3.py` | 0 | независимый probe Nightly/unlock/confirm + Custom-group, JSON + скриншоты | [settings_probe3.stdout](../reports/2026-12-22-verification/round3/auto/settings_probe3.stdout), [settings_probe3.json](../reports/2026-12-22-verification/round3/auto/settings_probe3.json) |

Логи раундов 1 и 2 остаются в `docs/reports/2026-12-22-verification/auto/` и
`round2/`; они документируют прошлые findings и заменены этим вердиктом.

## 2. TLA+ (I4) — PASS

| Модель | Позитивные конфигурации | Distinct states | Safety-инварианты | Темпоральные свойства |
|---|---|---:|---|---|
| `TurnDelivery` | `.cfg`, `Live.cfg` | 1891 / 1891 | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | `AcceptedTurnTerminal`, `PendingQuestionResolved` при `Fairness` |
| `MarketInstall` | `.cfg`, `Live.cfg` | 7800 / 7800 | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` |
| `SettingsWrite` | `.cfg` | 4127 | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes` | `RevisionNeverDecreases` |

- Свежий `all models checked` (10 пар; старые счётчики 84100, 9216, 1369850,
  67, 67 не изменились). Свежий negative-прогон: 16/16 контролей нарушают
  названный инвариант/свойство, 20/20 witness достигают цели — невакуумность
  подтверждена.
- Утверждения модель↔код по-прежнему верны: F10 `end_with_attempt`
  (`crates/agent/src/lib.rs:518`), F11 `NEGATIVE_CACHE_TTL = 2 s`
  (`crates/server/src/plugin_index.rs:43`), F12 восстановление crash-window
  (`crates/server/src/settings_api.rs:47,106,181`), F13 lock+fence для
  model/search writer'ов (регрессии проходят в свежих 234; `http.rs` 60,
  `plugin_index.rs` 9, `quality_settings.rs` 6, `turn_delivery.rs` 2).
- `docs/formal/README{,.en}.md`, `AUDIT{,.en}.md`,
  `docs/testing/test-cases{,.en}.md` и `tla-coverage-audit{,.en}.md` по-прежнему
  ссылаются на модели; границы время/сеть/внешние процессы задокументированы.
  TLA-findings нет.

## 3. Settings (I1) — PASS

### 3.1. V2-F1 (Desktop Update channel) — закрыт

Независимый `round3/settings_probe3.py` открывает оболочку `desktop=1` на чистом
home и водит реальный DOM:

- начальный канал: `stable`, опции `["stable","beta"]` (locked — Nightly нет);
- пять кликов по заголовку Update channel открывают официальный warning-диалог
  "Switch to nightly updates? … Nightly builds contain changes that have not
  been fully tested… Cancel / Switch to nightly"; **Cancel** оставляет опции
  `["stable","beta"]` и не создаёт unlock-маркер;
- подтверждение warning даёт value `nightly`, опции
  `["stable","beta","nightly"]`, toast `Update channel changed`, пишет
  `<home>/desktop-update-nightly-unlocked` = `1` и
  `<home>/desktop-update-channel` = `nightly`;
- выбор Stable открывает "Switch update channel? Switch the update channel from
  Nightly to Stable? Cancel / Switch channel"; **Cancel** сохраняет value
  `nightly` и файл без изменений.
- Свежий e2e дополнительно наблюдает spinner через MutationObserver,
  confirm-cancel ничего не пишет, persistence после hard reload (`nightly` +
  unlocked после reload) и возврат на Stable при сохранённом unlock. Desktop
  тесты 73+3 проходят, включая `nightly_channel_requires_unlock_and_persists`;
  server-тесты включают
  `desktop_update_channel_nightly_requires_unlock_and_persists`.
- Код: `UpdateChannel::Nightly`, `nightly_unlocked`/`unlock_nightly`, отказ
  locked-канала и разбор nightly-релизов
  (`crates/desktop/src/updates.rs:48-146,374-381`); Tauri-команда
  `unlock_nightly_channel` и nightly-ветка в `save_update_channel_form`
  (`crates/desktop/src/main.rs:98-130`); server
  `/v1/desktop/update|channel|unlock-nightly` (`crates/server/src/lib.rs:743-746`,
  `settings_api.rs:613-690`); UI `channels.push("nightly")` только при unlocked,
  dialog/confirm/spinner/toast
  (`crates/server/assets/next/settings-panels.js:2061-2215`).

### 3.2. V2-F2 (группа Custom в Agent presets) — закрыт

Независимый probe в обеих оболочках:

- группы `["builtin","custom"]`; группа Custom видима, содержит empty-state
  "No custom presets yet. Use Creator to make the first one.", реальная кнопка
  `Creator` находится внутри Custom-группы (`creatorInsideCustom: true`,
  `creatorOutside: false`); ids пресетов включают `coding, plan, question,
  orchestration, ptc, minimal`;
- Web-группы тоже `["builtin","custom"]`, при этом Web nav остаётся
  `["General","Models","Agent presets","Remote connection"]`, Desktop nav —
  `["General","Models","Agent presets"]`;
- Свежий e2e проверяет builtin + custom группы,
  `data-agent-preset-group-empty="custom"`, Creator внутри Custom-группы и
  отсутствие Creator вне групп, плюс PTC/Minimal;
- Код: `settings-panels.js:1826-1830` сохраняет `custom` при пустой группе и
  рисует empty-state маркер; карточка Creator — часть Custom-группы; roster
  Host `agent_presets.rs:145-148` отдаёт группу.

### 3.3. Более ранние findings — по-прежнему закрыты

- **V1-F1:** Desktop tray/menu Settings идёт через `open_app_settings` →
  `open_settings_shell` → `settings_shell_url` (`?…&desktop=1#settings`) в
  основном webview официальной оболочки; legacy
  `crates/desktop/ui/settings.html` удалён; начальное окно использует
  `desktop_shell_url` (`app.rs:179`); desktop-тесты проверяют URL-хелперы.
- **V1-F2:** реального account-сервиса нет → регистрации
  `settings.section account` нет; Account отсутствует в обоих живых probe (в
  nav его нет).
- **V1-F3:** Remote connection — Web-only с реальными Host endpoints
  (`remote_connection.rs`) и QR/pairing/device UI; свежий e2e по-прежнему
  проходит одноразовый QR, отказ replay, Approve/Deny, sign-out, cancel,
  expiry, а Desktop-оболочка не регистрирует Remote.
- **V1-F4:** реальные endpoints `agent_presets.rs`
  (`list/read/composed/select/creator`), PTC/Minimal под гейтом Show coding
  view, настоящий read-only YAML, Creator создаёт реальную сессию; остаток про
  Custom-группу закрыт в §3.2.
- **V1-F5:** probe (раунд 2) и свежий e2e: редактор Reasoning levels,
  draggable-строки + move-кнопки, third-party вкладка и каталог, четыре варианта
  протокола; reasoning/порядок сохраняются в `models.yaml`, RouterAI
  profile+credential реально сохраняются; Responses/Gemini возвращают
  типизированную ошибку неподдерживаемого протокола.
- **V1-F6:** `THIRD_PARTY_NOTICES{,.en}.md` перечисляют MIT-пакет;
  `crates/server/assets/vendor/ui-settings-general/` содержит
  LICENSE/README/checksums; `decisions.json:255-260` имеет реальные tarball
  provenance; inventory clean.
- **V1-F7:** `check-doc-pairs` exit 0, 156 пар; пара этого отчёта включена.

### 3.4. Независимые probes и прочее свежее evidence

- Web-оболочка: официальный диалог 824×800, nav `General, Models, Agent presets,
  Remote connection` (без Account), Remote-страница с QR create/pairing/devices;
  representative General save/persist/reload, 409 conflict, типизированный 400;
  Plugins Installed/Discover + порядок четырёх страниц, Save→`tools.max_parallel`,
  reload, Reset, отказ невалидного числа — всё PASS в свежих 470 проверках e2e.
- Desktop `desktop=1`: официальный диалог 824×800, nav `General, Models,
  Agent presets`; строка Update channel есть; Remote/Account нет.
- Живой probe раунда 1 на восемь языков (en, zh, ja, es, fr, de, ru, pt меняли
  `<html lang>` и заголовки без reload) покрывал неизменённый с тех пор путь;
  свежий e2e снова проверяет ru/en live, отсутствие сырых ключей, reload и
  `html lang`.
- Скриншоты probe 3: [locked channel](../reports/2026-12-22-verification/round3/screens/settings3-desktop-update-channel-locked.png),
  [nightly channel](../reports/2026-12-22-verification/round3/screens/settings3-desktop-update-channel-nightly.png),
  [desktop custom group](../reports/2026-12-22-verification/round3/screens/settings3-desktop-agent-presets-custom.png),
  [web custom group](../reports/2026-12-22-verification/round3/screens/settings3-web-agent-presets-custom.png).
- Probe/скриншоты раунда 2 остаются в
  `docs/reports/2026-12-22-verification/round2/` для полного тура Settings
  (Models reasoning/drag/protocols, PTC/Minimal/Creator, Remote controls).

## 4. Магазин плагинов (I2) — PASS

Свежий e2e из 470 проверок по-прежнему проходит все market-проверки: сбойный
index показывает локализованную причину + URL + Retry; Retry обходит
кэшированную ошибку и после восстановления upstream отдаёт плагины; следующий
сбой логируется как `cache=hit` без upstream-попытки; строка 502 содержит
route, URL, reason, cache, duration и upstream attempt; два index переключаются
и сохраняются; preview — точный package/version; confirm создаёт реальную
зависимость в `home/cordis/packages/<pkg>/package.json`, плагин виден и enabled
в `/v1/plugins/installed` + `/v1/plugins/status`, Installed tab enabled,
переоткрытый Market помечает installed; сбойная установка показывает
локализованную ошибку + output и никогда не пишет Installed; default Market
preview на чистом home работает. Свежие server-тесты: `plugin_index` 9/9,
`plugins_market` 4/4. I2-findings нет.

## 5. Задержка ответа (I3) — PASS

Свежий e2e из 470 проверок содержит и проходит масштабированный
turn-delivery сценарий: прогресс ≤2 s, поля retry, terminal error по таймауту,
журнал `assistant_attempt`+`turn_end(error)`, summary failed/running=false,
следующий turn принимается; mid-stream idle timeout после частичного текста;
cancel в пределах 2 s CI-допуска с `turn_end(cancelled)`; persisted queue FIFO
ровно один раз; kill/restart закрывает interrupted turn; React показывает
официальный retry-текст и живой status pill. Свежие cargo-тесты проходят
`turn_delivery` 2/2 плюс agent/llm регрессии. Константы прежние: 25 s attempt,
60 s stream idle, 5 retries; default header-stall бюджет 6×25 + 17.05 =
167.05 s. Пути бесконечной тишины не найдено; остаточные оговорки — в §7.
I3-findings нет.

## 6. Матрица критериев R0 (раунд 3)

| Критерий | Вердикт | Evidence |
|---|---|---|
| I1-01 открытие, 824×800, nav 212, mobile, Esc/focus, Mod+/; вход Desktop | **PASS** | Web + desktop=1 probes 824×800 официальная модалка; код/тесты Desktop tray URL (`?…&desktop=1#settings`); legacy-шаблон удалён; свежий e2e mobile strip/open checks. |
| I1-02 порядок пяти секций, account скрыт без credential, Remote отсутствует на Desktop | **PASS** | Живые probes: Web nav 4 без Account, Desktop nav 3 без Account/Remote; условная регистрация в коде; свежая Desktop e2e-проверка. |
| I1-03 все строки/значения General, изменить/сохранить/reload | **PASS** | General строки/persist/reload PASS; Desktop Update channel теперь Stable/Development/Nightly с unlock warning, confirm/cancel, spinner, toast и reload persistence (probe 3 + e2e + desktop/server тесты). |
| I1-04 восемь языков live, html lang, persist, fallback en | **PASS** | Probe раунда 1: все 8 менялись вживую; путь не изменён; свежий e2e ru/en live/no raw keys/reload; в Language select 8 опций. |
| I1-05 полный редактор Models и retry policy | **PASS** | Probe: редактор reasoning, 2/2 draggable, move-кнопки, обе вкладки Add-provider, third-party каталог, четыре протокола; свежий e2e сохраняет `reasoning_efforts`, порядок, реальный RouterAI profile; Responses/Gemini — типизированная ошибка Host (неблокирующий остаток §7). |
| I1-06 условия Account | **PASS** | Account-сервиса нет → секция Account не зарегистрирована; живые probes показывают отсутствие Account/`[data-settings-section="account"]`; кастомная local-key страница удалена. |
| I1-07 Agent presets built-in/custom, default, YAML, Creator, gating | **PASS** | Probe: группы `builtin`+`custom`, видимый empty Custom state, Creator внутри Custom (не снаружи); PTC/Minimal, настоящий YAML, default persistence, gating, Creator реальная Session — всё PASS в свежем e2e. |
| I1-08 Remote connection Web-only QR/pairing/devices | **PASS** | Свежий e2e QR single-use/Approve/Deny/sign-out/cancel/expiry; probe контролов Web-страницы; Desktop секции нет. |
| I1-09 вкладки Plugins, 4 страницы по порядку, поля/Save/Reset, скрытие без namespace | **PASS** | Свежий e2e: Installed/Discover, четыре страницы по порядку, поля, Save→`tools.max_parallel`, reload, Reset, невалидное отклонено. |
| I1-10 нет JSON Quality/Web-search в Settings; Web search на Plugins | **PASS** | Свежий e2e legacy-панель исчезла, 0 `<pre>`; probe без JSON; поля Web search на Plugins. |
| I1-11 реальный configForms snapshot, единый документ, 409, SSE, writable=false | **PASS (API)** | Свежие 234 server-теста включают host_settings conflict/read-only/projections/config-forms fence; e2e 409/400; сохранение черновика UI при 409 — оговорка покрытия §7. |
| I1-12 8 официальных локалей включая ru live, без сырых ключей | **PASS** | Официальные 8 словарей оболочки + живой probe 8 из раунда 1; свежий ru/en e2e; кастомные DSH-страницы en/ru, fallback en (допустимо). |
| I1-13 MIT attribution в notices/registry | **PASS** | THIRD_PARTY_NOTICES{,.en}.md строки/provenance; decisions.json реальные tarball provenance; vendor-пакет с LICENSE; inventory clean 41/35/41. |
| I2-01…I2-07 магазин | **PASS** | Свежий e2e market-проверки все проходят; server-тесты `plugin_index` 9/9, `plugins_market` 4/4; детали §4. |
| I3-01…I3-10 задержки | **PASS** | Свежий e2e I3-сценарий + `turn_delivery` 2/2; детали §5; остаток §7. |
| I4-01…I4-06 TLA | **PASS** | Свежие `run_tlc` 10/10, `run_negative` 16+20; ссылки в docs/тестах на месте; детали §2. |

## 7. Остаточные риски и оговорки покрытия

- **Адаптеры Responses/Gemini не реализованы** (заявленный лимит): UI
  предлагает оба варианта, Host возвращает типизированную ошибку
  неподдерживаемого протокола. R0 I1-05 требует варианты/редактор;
  end-to-end поддержки этих двух протоколов нет. Для принятого здесь паритета
  Settings это не блокер.
- **i18n кастомных DSH-страниц:** только en/ru, остальные шесть языков
  откатываются в английский; официальная оболочка переключает все восемь
  вживую (probe раунда 1). I1-04 допускает fallback на английский для
  отсутствующих переводов.
- **I3 idle-tail:** default-бюджет 167.05 s на header-stall не включает
  последнюю попытку, которая получила заголовки и затем 60 s idle (угол ≈202 s).
  Heartbeat раз в 1 s продолжается, terminal ограничен.
- **Покрытие:** I3-09 всё ещё опирается на agent-тест прогресса после
  tool_result плюс e2e stall-путь, а не на replay 50+ tool_result; I1-11
  draft-retention при 409/reconnect покрыт только на уровне API; t15 не водил
  сам Tauri desktop UI (живой desktop=1 вариант оболочки + desktop-тесты +
  чтение кода/URL). Полный прогон 344 тестов других четырёх пакетов был в
  раунде 1; в этом раунде запускались контрактный `cargo test -p dshr-server`
  (234) и desktop-тесты.
- Продуктовый код, ассеты, formal-модели и скрипты этой верификацией не
  менялись; новые файлы — в `docs/plans/` и
  `docs/reports/2026-12-22-verification/round3/`.

## 8. Воспроизведение и артефакты

- Свежие логи и exit codes: [run_tlc.log](../reports/2026-12-22-verification/round3/auto/run_tlc.log),
  [run_negative.log](../reports/2026-12-22-verification/round3/auto/run_negative.log),
  [cargo-test-server.log](../reports/2026-12-22-verification/round3/auto/cargo-test-server.log),
  [cargo-check-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-check-desktop.log),
  [cargo-test-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-test-desktop.log),
  [web-e2e.log](../reports/2026-12-22-verification/round3/auto/web-e2e.log),
  [check-doc-pairs.log](../reports/2026-12-22-verification/round3/auto/check-doc-pairs.log),
  [check-vendor-inventory.log](../reports/2026-12-22-verification/round3/auto/check-vendor-inventory.log).
- Независимый probe 3: [settings_probe3.py](../reports/2026-12-22-verification/round3/settings_probe3.py),
  [settings_probe3.json](../reports/2026-12-22-verification/round3/auto/settings_probe3.json),
  [settings_probe3.stdout](../reports/2026-12-22-verification/round3/auto/settings_probe3.stdout),
  [screens/](../reports/2026-12-22-verification/round3/screens/).
- Вердикт: **PASS** для t15 — открытых findings нет; все критерии R0 выше
  проходят с остаточными оговорками §7.
