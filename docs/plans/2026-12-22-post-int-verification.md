[English](2026-12-22-post-int-verification.en.md) | Русский

# V3. Пост-INT финальная верификация — вердикты привязаны к текущим байтам артефактов

- **Дата:** 22.12.2026 (Europe/Moscow); свежие команды выполнялись 2026-12-21
  15:53–15:57 UTC.
- **Задача:** t21 (V3 post-INT final), участник `verification-qa`, attempt id
  `407c3203-6b8c-476e-89f0-256660049182`. Только верификация; продуктовый код
  этим проходом не менялся.
- **Git:** `HEAD` = `514b7ebcce281399f4612d7ebfb45a76170b42b2` + 116
  изменённых/новых путей. Ни один файл в `crates/`, `formal/` или `scripts/`
  не новее `target/debug/dshr`.
- **Вердикт: PASS на текущих bytes и на установленном приложении.** Все свежие
  гейты зелёные; свежий e2e из 490 проверок заново упражняет Settings, магазин
  и I3; debug, release, dist и установленный артефакты идентифицированы по
  sha256 ниже. Этот отчёт **перепривязывает** t8, t10, t15, t17, t19 и t20 (и
  интеграцию t11) к этим bytes и заменяет их прежние привязки. Открытых
  findings нет; неблокирующие остатки — в §5.

## 1. Идентичность артефактов (sha256) и установленное приложение

Все хэши посчитаны заново. Логи:
[artifact-sha256.log](../reports/2026-12-22-post-int-verification/auto/artifact-sha256.log),
[app-bundles.log](../reports/2026-12-22-post-int-verification/auto/app-bundles.log),
[bundle-versions.log](../reports/2026-12-22-post-int-verification/auto/bundle-versions.log).

| Артефакт | SHA256 | Версия / проверка |
|---|---|---|
| `target/debug/dshr` (262 894 552 bytes, mtime 2026-12-21 18:24:07 +03:00) | `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b` | `--version` → `dshr 0.3.0` (exit 0); те же bytes, что V2-проверенный debug-бинарь |
| `target/release/dshr` (70 332 560 bytes, mtime 18:47:39) | `a2980cb937e6457082462b5965996bc7650eeca2b3bea2ad14354461fd2c86f1` | `--version` → `dshr 0.3.0` (exit 0) |
| `dist/dshr` (70 332 560 bytes, mtime 18:47:57) | `a2980cb937e6457082462b5965996bc7650eeca2b3bea2ad14354461fd2c86f1` | идентичен `target/release/dshr` (`diff -q` exit 0); `--version` → `dshr 0.3.0` |
| `dist/dshr.app/Contents/MacOS/dshr` | `02dcf9b151ffdd3abb85c76c7057d0fd0fd8b426fc34bd7e94fc8066b9ef2b46` | встроенный CLI `--version` → `dshr 0.3.0` (exit 0) |
| `dist/dshr.app/Contents/MacOS/dshr-desktop` | `2ba61b762f73c2a8e11de3150380aeb5216140afd379b02049273b3849d5c1a6` | хэш GUI-исполняемого файла; t21 его не запускал |
| `dist/dshr.app/Contents/Info.plist` | `5a058b2be1bbe2aeab5726b1b87cf91f6202480a483a56fa86149295e44bfc45` | `CFBundleShortVersionString` остаётся `0.1.0` (прежнее; см. §5) |
| `dist/dshr.app/Contents/Resources/dshr.icns` | `4b67078e2eb86ed52b4cacd1ccd8139a515c39c2447928abcc3af3e0f2459668` | ресурс бандла |
| `dist/dshr.app/Contents/_CodeSignature/CodeResources` | `ae30f657c12509a10b37a2bc3f36c141bea6990b61695676c51351ce362004b9` | ресурс подписи бандла |
| `/Applications/Dark Harness.app` (все пять файлов выше) | те же пять хэшей, что у `dist/dshr.app` | `diff -qr dist/dshr.app "/Applications/Dark Harness.app"` → exit 0 (отличий нет); codesign валиден для обоих |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` | `02dcf9b151ffdd3abb85c76c7057d0fd0fd8b426fc34bd7e94fc8066b9ef2b46` | `--version` → `dshr 0.3.0` (exit 0) |

- `codesign --verify --deep --strict --verbose=2 dist/dshr.app` → exit 0
  ("valid on disk", "satisfies its Designated Requirement").
- `codesign --verify --deep --strict --verbose=2 "/Applications/Dark Harness.app"`
  → exit 0 (тот же результат).
- Установленный бандл и пересобранный dist побайтно и файл-в-файл идентичны
  (5 файлов, `diff -qr` exit 0). Установленный CLI-бинарь запускается и
  печатает `dshr 0.3.0`.
- `target/debug/dshr` — бинарь, на котором выполнялся полный e2e (490/490); его
  sha256 совпадает с проверенным V2 после t16/t18.

## 2. Команды и exit codes

Свежие логи: [docs/reports/2026-12-22-post-int-verification/auto](../reports/2026-12-22-post-int-verification/auto).

| # | Команда | Exit | Наблюдаемый результат | Лог |
|---|---|---:|---|---|
| 1 | `./formal/run_tlc.sh` | 0 | 10/10 пар ok; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127 distinct states; `all models checked` | [run_tlc.log](../reports/2026-12-22-post-int-verification/auto/run_tlc.log) |
| 2 | `./formal/run_negative.sh` | 0 | 16 негативных контролей + 20 witnesses воспроизведены; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-post-int-verification/auto/run_negative.log) |
| 3 | `cargo test -p dshr-server -p dshr-agent -p dshr-llm-deepseek -p dshr-kernels` | 0 | **318 passed, 0 failed, 1 ignored** (server 237, agent 51, deepseek 22 + 1 ignored, kernels 8) | [cargo-test-suite.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-suite.log) |
| 4 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warning, 0 ошибок | [cargo-check-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-check-desktop.log) |
| 5 | `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed | [cargo-test-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-desktop.log) |
| 6 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **490/490 checks passed**, 0 FAIL | [web-e2e.log](../reports/2026-12-22-post-int-verification/auto/web-e2e.log) |
| 7 | `python3 scripts/check-doc-pairs.py` | 0 | **159 pairs checked** (158 до добавления этой пары отчёта), 0 problems | [check-doc-pairs.log](../reports/2026-12-22-post-int-verification/auto/check-doc-pairs.log) |
| 8 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 из 74 reference ui), 35 owner decision, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-post-int-verification/auto/check-vendor-inventory.log) |

Примечание: свежий бинарь `plugins_live` занял 145,79 s, потому что его
временный home скачивал Node runtime с nodejs.org (тест прошёл 29/29). Свежий
web-e2e — 490/490, 0 FAIL; свежий cargo-набор по-прежнему включает
`turn_delivery` 3/3, `plugin_index` 9/9, `quality_settings` 6/6, `http` 64/64
и permission-регрессии (все прошли). Пропущенных команд нет.

## 3. Перепривязка прежних вердиктов

| Прежний вердикт | Прежняя привязка | Перепривязан к текущим bytes |
|---|---|---|
| **t8** RV2 market review PASS | более ранняя ревизия плагинов/настроек | **PASS re-bound**: свежий e2e 490 включает market Retry/cache=hit/честный install-failure/реальную установку до installed+enabled, а свежий набор — `plugin_index`/`plugins_market`. |
| **t10** RV4 TLA+ review PASS | более раннее дерево | **PASS re-bound**: свежие `run_tlc.sh` 10/10 и `run_negative.sh` 16+20; счётчики состояний те же. |
| **t15** V1 раунд 3 PASS | debug-бинарь `d281ad00…` (до t16/t18) | **PASS re-bound** к debug-бинарю `d990cbb7…` и свежим гейтам 318/490; отчёт/логи раунда 3 остаются историей. |
| **t17** RV1 round-2 Settings review PASS | дерево t16 | **PASS re-bound**: свежий e2e 490 включает закрытия RV1 (browser tab/link-opening, реальный ZIP import, workspace-write default, Subagent multi-select, max_parallel, 409 draft, Creator turn, discovery create). |
| **t19** RV3 round-2 I3 review PASS | дерево t18 | **PASS re-bound**: свежий набор запускает final-prose cancel-тесты, тест лога без failure text и тест idle-tail бюджета; свежий e2e включает 22 проверки I3. |
| **t20** V2 post-repair PASS | debug-бинарь `d990cbb7…` (без artifact identity других выходов) | **PASS re-bound и расширен**: тот же debug sha256 плюс свежие хэши release, dist, dist app и установленного app; все свежие гейты повторены здесь. |

Отчёт t11 INT (только docs-изменения, пересборка/установка артефактов)
подтверждён хэшами §1 и свежими гейтами §2. RV1-F1…F8, RV3-F1…F3 и более
ранние findings V1/V2 остаются закрытыми; **открытых findings нет**. Этот
отчёт заменяет старые привязки для финальной приёмки; предыдущие отчёты
остаются историей.

## 4. Функциональное evidence на текущих bytes

- **Settings/магазин/латентность:** свежий web-e2e 490/490 покрывает
  официальную оболочку Settings (Web и `desktop=1`), Custom-группу + Creator,
  гейтинг PTC/Minimal, Models reasoning/drag/third-party/протоколы, Desktop
  Nightly unlock и подтверждение, Remote QR/pairing/devices, Plugins
  Save/Reset, реальную установку из магазина и ветки сбоя, а также I3
  progress/retry/timeout/idle/cancel/queue/restart. Свежий набор из 318 тестов
  включает четыре permission-регрессии и
  `permission_default_preset_is_official_and_applies_to_new_sessions` (все ok),
  final-prose cancel-тесты, тест лога без failure text и тест header-stall +
  idle-tail бюджета.
- **TLA+:** свежие `run_tlc.sh` 10/10 пар и `run_negative.sh` 16 негативных +
  20 witness контролей; счётчики состояний не изменились (TurnDelivery
  1891/1891, MarketInstall 7800/7800, SettingsWrite 4127, старые модели без
  изменений).
- **Установка:** установленное приложение побайтно идентично dist (`diff` exit
  0), codesign валиден для обоих, установленный CLI `--version` печатает
  `dshr 0.3.0`, exit 0.
- Продуктовый код, ассеты, formal-модели и скрипты t21 не менял; добавлены
  только docs/reports.

## 5. Остаточные неблокирующие ограничения (не заявляются реализованными)

- **Нюанс discovery UX (RV1-F8):** Custom Add-provider picker — checkbox-список
  с Add selected/remove/empty/error; нет search, Select all/Deselect all и
  моноширинного original model id из R0 §2.4. Полный polish discovery не
  заявляется.
- **Нюанс логирования (RV3-F2):** `end_with_attempt` может логировать до 400
  символов классифицированного текста ошибки; учётные данные в него не
  компонуются, а observer retry-логи полностью опускают failure_message
  (покрыто unit-тестом).
- **Stored-only namespace'ы:** runtime-применение есть для
  `tools.max_parallel`, `permission.defaultPreset` и Subagent
  maxDepth/maxActive/enabled/allowedModels; остальные namespace'ы — stored
  settings без runtime-заявлений.
- **Адаптеры Responses/Gemini:** UI предлагает варианты; Host возвращает
  типизированную ошибку неподдерживаемого протокола; end-to-end поддержка не
  заявляется.
- **i18n:** кастомные страницы Dark Harness — en/ru с английским fallback;
  официальная оболочка переключает все восемь вживую.
- **Границы TLA+:** секунды, сеть, байты, SSE/HTTP-коды, npm/git-загрузки,
  JSON/YAML, fsync и сигналы процессов не моделируются; liveness — «в конце
  концов при fairness». 16 негативных контролей покрывают баг-релевантные
  инварианты, а не каждый структурный инвариант по одному.
- **Desktop/покрытие:** t21 не запускал и не водил Tauri GUI вручную;
  покрытие — живой `desktop=1` shell, desktop-тесты 73+3, `--version`
  встроенного CLI, codesign и сравнение бандла. Полный e2e из 490 проверок
  выполнялся на `target/debug/dshr` (`d990cbb7…`), не на release/установленном
  бинаре. Replay 50+ `tool_result` отсутствует; I3-09 опирается на agent-тест
  прогресса после tool_result плюс e2e stall-путь. Полный UI draft-retention
  при 409 заявляется только для Models (e2e).
- **Упаковочный ярлык:** `dist/dshr.app` и установленный
  `Contents/Info.plist` всё ещё декларируют
  `CFBundleShortVersionString = 0.1.0` (прежнее); CLI-бинари печатают
  `dshr 0.3.0`. Это зафиксировано, но не заявляется как изменение версии
  бандла до 0.3.0.
- **Коммит не делался:** изменения и отчёты t11/t20/t21 остаются в рабочем
  дереве; старая копия приложения лежит в
  `/tmp/DarkHarness-app-old-3eb759b28455.app`. Прежние принятые границы
  паритета (STATUS, filelink/parity-отчёты) не изменились.

## 6. Артефакты, воспроизведение и финальный вердикт

- Свежие логи: [run_tlc.log](../reports/2026-12-22-post-int-verification/auto/run_tlc.log),
  [run_negative.log](../reports/2026-12-22-post-int-verification/auto/run_negative.log),
  [cargo-test-suite.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-suite.log),
  [cargo-check-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-check-desktop.log),
  [cargo-test-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-desktop.log),
  [web-e2e.log](../reports/2026-12-22-post-int-verification/auto/web-e2e.log),
  [check-doc-pairs.log](../reports/2026-12-22-post-int-verification/auto/check-doc-pairs.log),
  [check-vendor-inventory.log](../reports/2026-12-22-post-int-verification/auto/check-vendor-inventory.log),
  [artifact-sha256.log](../reports/2026-12-22-post-int-verification/auto/artifact-sha256.log),
  [app-bundles.log](../reports/2026-12-22-post-int-verification/auto/app-bundles.log),
  [bundle-versions.log](../reports/2026-12-22-post-int-verification/auto/bundle-versions.log).
- Прежние отчёты: [V2 post-repair](2026-12-22-post-repair-verification.md),
  [V1 раунд 3](2026-12-22-verification.md),
  [финальная интеграция](2026-12-22-final-integration.md),
  [latency fix](2026-12-22-latency-fix.md),
  [settings parity](2026-12-22-settings-parity.md).
- **Финальный вердикт: PASS** для t21 — все свежие гейты зелёные на текущих
  bytes, установленное приложение идентично пересобранному dist и его CLI
  печатает `dshr 0.3.0`, все прежние вердикты перепривязаны здесь, открытых
  findings нет; §5 перечисляет, что не заявляется.
