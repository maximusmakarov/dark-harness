Русский | [English](2026-12-21-filelink-integration.en.md)

# INT. Интеграция: одиночный клик по файловым ссылкам открывает файл в правой панели

- **Дата:** 2026-12-21 (Europe/Moscow); пересборка и установка — 13:38–13:42 MSK.
- **Задача:** t5 (INT), роль `link-integrator`, attempt 1
  `2a741237-bfb1-4d3a-ac29-38200dd47248`.
- **Статус:** завершено; открытых findings/блокеров нет.
- **Вход:** R0 ([2026-12-21-filelink-repro.md](2026-12-21-filelink-repro.md)),
  I1 ([2026-12-21-filelink-e2e.md](2026-12-21-filelink-e2e.md)), repair r2
  ([2026-12-21-filelink-r2.md](2026-12-21-filelink-r2.md)), V1 round 2
  ([2026-12-21-filelink-verification.md](2026-12-21-filelink-verification.md)),
  RV1 PASS (t4). HEAD = `514b7ebcce281399f4612d7ebfb45a76170b42b2` (`514b7eb`);
  коммит не делался.

## 1. Итог

Регрессия закрыта и интегрирована в релизоспособное состояние:

- **Root cause (R0):** жалоба воспроизводилась только на устаревшей
  установленной `/Applications/Dark Harness.app` (бинарь от 2026-12-20 21:07,
  sha256 `e2256f53…`, собран до 514b7eb). Старый `next.js` не вызывал
  `layout.openRightbar`: колонка `.pI_x6G_rightbarCol` имела ширину 0, viewer
  рисовался при `x=1440` за краем окна 1440 px. Свежие сборки из 514b7eb
  открывают ссылку в правой панели (9/9 сценариев R0). Фикс — пересобрать
  `dist/` и заменить установленное приложение; это сделано в t5 (§4).
- **Закрыты замечания V1 round 1 / repair r2 (F1, F2), подтверждённые RV1:**
  fixed-панель `#dshr-official-toolbar` больше не перекрывает
  `[data-collapse-sidebar]`/`[data-fullscreen-toggle]` (`OfficialPanels` в
  `crates/server/assets/next/next.js` резервирует `padding-right` полосы
  вкладок по фактическому пересечению); e2e закрывает панель и переключает
  fullscreen настоящим CDP-кликом, а не JS `.click()`. Оба исправления
  перепроверены V1 round 2 (t7) и приняты RV1 (t4).
- **Продуктовый код в t5 не менялся:** финальное дерево совпадает с
  отревьюенным RV1 (`crates/server/assets/next/next.js` +56,
  `scripts/web-e2e.py` +709). t5 добавил документацию (§3) и артефакты (§4).
- **Установленное приложение обновлено:** `/Applications/Dark Harness.app`
  заменён на пересобранный `dist/dshr.app` (bundle byte-identical, codesign
  verify OK). R0 probe на установленном бинаре — **9/9**, V1 probe — **87/87**,
  `--only-filelink` — **40/40** (§5).
- **Финальные гейты на текущем дереве:** web-e2e **392/392**, `cargo test -p
  dshr-server` **213 passed / 0 failed**, desktop check exit 0, check-doc-pairs
  **148 pairs** (§5). Открытых findings/блокеров нет; ограничения — §6.

## 2. Закрытие замечаний RV1

RV1 (t4) — **verdict=pass**, формальных findings нет. Ненулевые наблюдения
рецензента и их судьба:

| # | Наблюдение RV1 (non-blocking) | Статус в t5 |
|---|---|---|
| 1 | Имя отчёта I1 — `2026-12-21-filelink-e2e.md` вместо `…-filelink-fix.md` из текста t2 | Принято как эквивалентное ещё в RV1; имена не менялись, все ссылки согласованы. |
| 2 | `padding-right` (217 px при 1440) сжимает 7 файловых вкладок до однобуквенных подписей | Low, косметика; контролы видны и кликабельны, одна вкладка показывает имя полностью. В t5 не менялось (после RV1 продуктовый код не трогаем); зафиксировано в §6 как follow-up. |
| 3 | `useEffect` держит `MutationObserver` на body + 400 ms interval; cleanup снимает observers/interval, но не удаляет `<style id="dshr-official-toolbar-inset">` при unmount | Low hygiene; влияния на поведение/утечек не наблюдалось. В t5 не менялось, чтобы финальное дерево совпадало с отревьюенным; зафиксировано в §6. |
| 4 | `dist/dshr` (`3fa267…`) и установленный `e2256f…` — pre-fix; t5 должен пересобрать/установить и перепроверить installed | **Закрыто:** `dist/dshr`, `dist/dshr.app`, `target/debug/dshr`, `target/release/dshr` пересобраны/свежие, `/Applications/Dark Harness.app` заменён; probe installed 9/9 и 87/87, e2e installed 40/40 (§4, §5). |

Ранее найденные V1 round 1 замечания **F1** (toolbar перекрывал кнопки
закрытия/fullscreen) и **F2** (e2e закрывал панель JS `.click()`) исправлены в
t6, перепроверены V1 round 2 (87/87, `--only-filelink` 40/40, полный e2e
392/392) и подтверждены RV1 — в финальном дереве они закрыты.

## 3. Финальное дерево

`git status --short` (коммит не делался; всё в рабочем дереве):

```text
 M CHANGELOG.en.md
 M CHANGELOG.md
 M crates/server/assets/next/next.js
 M docs/STATUS.en.md
 M docs/STATUS.md
 M scripts/web-e2e.py
?? docs/plans/2026-12-21-filelink-e2e.en.md
?? docs/plans/2026-12-21-filelink-e2e.md
?? docs/plans/2026-12-21-filelink-integration.en.md
?? docs/plans/2026-12-21-filelink-integration.md
?? docs/plans/2026-12-21-filelink-r2.en.md
?? docs/plans/2026-12-21-filelink-r2.md
?? docs/plans/2026-12-21-filelink-repro.en.md
?? docs/plans/2026-12-21-filelink-repro.md
?? docs/plans/2026-12-21-filelink-verification.en.md
?? docs/plans/2026-12-21-filelink-verification.md
?? docs/reports/2026-12-21-filelink-e2e/
?? docs/reports/2026-12-21-filelink-integration/
?? docs/reports/2026-12-21-filelink-r2/
?? docs/reports/2026-12-21-filelink-repro/
?? docs/reports/2026-12-21-filelink-verification/
```

Изменения продуктового кода (те же, что отревьюены RV1):

- `crates/server/assets/next/next.js` (+56): `OfficialPanels` монтирует
  `<style id="dshr-official-toolbar-inset">`; `measure()` по rect'ам
  `[data-sidebar-right-tabstrip]` и `#dshr-official-toolbar` выставляет
  `padding-right: ceil(strip.right - toolbar.left) + 8px !important`, только
  пока toolbar пересекает полосу по вертикали; пересчёт на `resize`,
  `ResizeObserver(toolbar)`, `MutationObserver(body, childList/subtree)` и
  400 ms poll. `file-sidebar.js` не менялся.
- `scripts/web-e2e.py` (+709): `run_filelink_click_e2e` и флаг
  `--only-filelink` — настоящий CDP-клик `Input.dispatchMouseEvent
  clickCount:1` по `button[class*=fileLink]` в markdown-ответе ассистента;
  проверки видимой `[data-sidebar-right]` и viewer внутри viewport, активной
  file-вкладки/renderer/line-band, независимо вычисленного адреса
  `openResource`, повторного клика, реальных кликов fullscreen/collapse
  (`elementFromPoint` hit-test) и hard reload; 40 проверок.

Документация, обновлённая в t5:

- `CHANGELOG.md` / `CHANGELOG.en.md` — новый подраздел Unreleased «Файловые
  ссылки в чате (2026-12-21)»: root cause, toolbar inset для закрытия панели,
  регрессионный e2e, результаты проверок.
- `docs/STATUS.md` / `docs/STATUS.en.md` — строка сводки и запись в «Свежие
  приёмки» со ссылкой на этот отчёт.
- `docs/plans/2026-12-21-filelink-integration.md` (+ `.en.md`) — этот отчёт.

## 4. Артефакты и установка

Хеши до/после — [pre-state-sha256.txt](../reports/2026-12-21-filelink-integration/pre-state-sha256.txt),
[post-state-sha256.txt](../reports/2026-12-21-filelink-integration/post-state-sha256.txt).

| Артефакт | До (sha256) | После (sha256) | mtime (MSK) |
|---|---|---|---|
| `target/debug/dshr` | `7f9f7459…` | `7f9f7459…` (без изменений; `cargo build` up-to-date) | 2026-12-21 13:25 |
| `target/release/dshr` | `3fa26733…` | `2289aaec…` | 13:39 |
| `dist/dshr` | `3fa26733…` | `2289aaec…` | 13:39 |
| `dist/dshr.app/Contents/MacOS/dshr` | `0edeb55c…` | `5919e013…` | 13:39 |
| `dist/dshr.app/Contents/MacOS/dshr-desktop` | `86080f1d…` | `c321fa02…` | 13:39 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` | `e2256f53…` | `5919e013…` | 13:39 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr-desktop` | `9f4ac3a0…` | `c321fa02…` | 13:39 |

- `cargo build -p dshr-cli` (debug) — `Finished dev profile … in 0.54s`, exit 0:
  `target/debug/dshr` (собран после t6 в 13:25, sha `7f9f7459…`) уже содержал
  фикс и остался без изменений; `find crates -name '*.rs' -newer target/debug/dshr`
  и `find crates/server/assets -newer target/debug/dshr` пусты.
- `./scripts/package-desktop.sh 0.1.0` — exit 0: release `dshr-cli` 41.28 s +
  `dshr-desktop` 0.31 s, `dist/dshr.app` пересобран (`Info.plist` — Dark
  Harness 0.1.0, `CFBundleIdentifier=dev.dshr.desktop`), ad-hoc `codesign
  --force --deep --sign -`, `codesign --verify --deep --strict` OK
  ([package-desktop.log](../reports/2026-12-21-filelink-integration/package-desktop.log)).
  Подписанные ad-hoc копии внутри `.app` имеют другой sha, чем
  `target/release/*` (это нормально); сам `target/release/dshr` скопирован в
  `dist/dshr` без переподписи (`2289aaec…`).
- Установка: старая `/Applications/Dark Harness.app` сохранена в
  `/tmp/DarkHarness-app-old-e2256f.app` (rollback), на её место через `ditto`
  положен `dist/dshr.app`. `diff -rq dist/dshr.app "/Applications/Dark
  Harness.app"` — идентичны; `codesign --verify --deep --strict` — OK;
  приложение не было запущено во время замены.
- Маркеры: `dshr-official-toolbar-inset` — 2 вхождения в `target/debug/dshr`,
  `target/release/dshr`, `dist/dshr`, `dist/dshr.app/.../dshr` и установленном
  бинаре (до t5: 0 в `dist/dshr` и installed); маркер file-sidebar
  (`Dark Harness right-side file sidebar (parity with DSH 0.3.0-rc.4)`) — 1
  во всех перечисленных бинарях.

## 5. Финальные проверки

Все прогоны — на текущем дереве (HEAD `514b7eb` + рабочая копия), 2026-12-21
13:39–13:47 MSK. Логи — в
[docs/reports/2026-12-21-filelink-integration](../reports/2026-12-21-filelink-integration/).

| Команда | Exit | Результат | Лог |
|---|---|---|---|
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server` | 0 | **213 passed, 0 failed, 0 ignored** (20 test result строк, включая doc-tests) | [cargo-test-dshr-server.log](../reports/2026-12-21-filelink-integration/cargo-test-dshr-server.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile … in 0.39s` | [desktop-check.log](../reports/2026-12-21-filelink-integration/desktop-check.log) |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **web-e2e: 392/392 checks passed** (≥ 352) | [web-e2e-full.log](../reports/2026-12-21-filelink-integration/web-e2e-full.log) |
| `… scripts/web-e2e.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink` | 0 | **40/40** | [filelink-only-installed.log](../reports/2026-12-21-filelink-integration/filelink-only-installed.log) |
| `… --binary dist/dshr --only-filelink` | 0 | **40/40** | [filelink-only-dist.log](../reports/2026-12-21-filelink-integration/filelink-only-dist.log) |
| `… --binary dist/dshr.app/Contents/MacOS/dshr --only-filelink` | 0 | **40/40** | [filelink-only-distapp.log](../reports/2026-12-21-filelink-integration/filelink-only-distapp.log) |
| `python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --out …/filelink-probe-installed-new.json` | 0 | **9/9** сценариев R0, `sidebarPresent=true`; JSON: `binary_sha256=5919e013…` | [filelink-probe-installed-new.log](../reports/2026-12-21-filelink-integration/filelink-probe-installed-new.log) |
| `python3 docs/reports/2026-12-21-filelink-verification/filelink_verify_probe.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --out …/verify-probe-installed.json --screens …/screens-installed` | 0 | **87/87**, `ok=true` | [verify-probe-installed.log](../reports/2026-12-21-filelink-integration/verify-probe-installed.log) |
| `python3 scripts/check-doc-pairs.py` | 0 | **148 pairs checked** | [check-doc-pairs.log](../reports/2026-12-21-filelink-integration/check-doc-pairs.log) |
| `codesign --verify --deep --strict "/Applications/Dark Harness.app"`; `diff -rq dist/dshr.app "/Applications/Dark Harness.app"` | 0 | OK; bundle-identical | [post-state-sha256.txt](../reports/2026-12-21-filelink-integration/post-state-sha256.txt) |

Примечание по окружению: `cargo test -p dshr-server` без `DSHR_NODE` в этой
среде не завершается за разумное время — `plugins_live.rs` ищет Node
(`DSHR_NODE` → node pack → скачивание pinned Node с nodejs.org, ~600 с на
тест). Зелёный прогон выполнен с `DSHR_NODE=$(command -v node)` (Node v26.13.0),
как в I1/t6/t7; это ограничение среды, не кода.

## 6. Ограничения (не блокеры)

- **Поверхность ссылок:** проверены и кликабельны markdown-ссылки в ответах
  ассистента (включая ссылки после tool-call). `@`-mentions и ссылки внутри
  tool results на этом билде не отрисовываются (`ui-reference`/`ui-tool` не
  загружены) — не регрессия 514b7eb, вне скоупа (R0 §9, V1 §6).
- **Low, косметика (RV1 п.2):** зарезервированный `padding-right` (217 px при
  1440) сжимает 7 файловых вкладок до однобуквенных подписей; контролы
  `+`/fullscreen/collapse видны и кликабельны, при одной вкладке имя
  `readme.md` отображается полностью. Кандидат на отдельную задачу по вёрстке.
- **Low hygiene (RV1 п.3):** injected `<style>` не удаляется при unmount
  `OfficialPanels`; observers и interval в cleanup снимаются. Наблюдаемого
  влияния нет; после RV1 продуктовый код не менялся, чтобы финальное дерево
  совпадало с отревьюенным.
- **Метод проверки installed:** probe/e2e гоняются на установленном бинаре
  (`/Applications/Dark Harness.app/Contents/MacOS/dshr`) как на headless
  `dshr serve` + CDP 1440×900, а не через интерактивный WKWebView/CUA. Desktop
  — webview над тем же `dshr serve`; установленный bundle побайтово равен
  `dist/dshr.app` и проходит codesign. Интерактивная CUA-проверка desktop в
  этом раунде не повторялась (её границы — как в `docs/STATUS.md`).
- **Коммит не делался** по условию задачи: изменения и новые отчёты — в
  рабочем дереве. Старая установленная сборка лежит в
  `/tmp/DarkHarness-app-old-e2256f.app` (временный rollback-бэкап).
- Прежние принятые ограничения паритета (R1/Office/`@`-mentions и т.п.) не
  менялись — см. [2026-12-20-parity-integration.md](2026-12-20-parity-integration.md).

## 7. Evidence

Всё в [docs/reports/2026-12-21-filelink-integration](../reports/2026-12-21-filelink-integration/):

- `pre-state-sha256.txt`, `post-state-sha256.txt` — хеши/mtime/маркеры
  артефактов до и после, проверка свежести исходников, codesign, bundle diff.
- `package-desktop.log`, `cargo-build-debug.log`, `desktop-check.log` — логи
  сборки/упаковки и desktop check.
- `cargo-test-dshr-server.log` — `cargo test -p dshr-server` (213 passed).
- `web-e2e-full.log` — полный прогон (392/392); `filelink-only-installed.log`,
  `filelink-only-dist.log`, `filelink-only-distapp.log` — `--only-filelink`
  40/40 на установленном/`dist`/bundle-бинарях.
- `filelink-probe-installed-new.json` + `.log` — R0 probe (9/9) на
  установленном бинаре; `verify-probe-installed.json` + `.log` — V1 probe
  (87/87) на установленном бинаре; `screens-installed/` — 11 скриншотов V1
  (10 `click-*.png` + `collapsed.png`).
- `check-doc-pairs.log` — финальный прогон пар документации.

Связанные отчёты: [R0](2026-12-21-filelink-repro.md),
[I1 e2e](2026-12-21-filelink-e2e.md),
[repair r2](2026-12-21-filelink-r2.md),
[V1](2026-12-21-filelink-verification.md),
[t10 parity integration](2026-12-20-parity-integration.md).
