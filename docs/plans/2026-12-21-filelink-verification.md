Русский | [English](2026-12-21-filelink-verification.en.md)

# V1. Верификация: одиночный клик по файловым ссылкам открывает правую панель

- **Дата:** 2026-12-21 (Europe/Moscow); прогоны 12:52–13:17 MSK; раунд 2 (t7) — 13:30–13:47 MSK.
- **Задача:** t3 (V1), роль `verification-engineer` (`link-qa`), attempt 1
  `97042d28-1181-487b-98ea-6b58ab8891a2`.
- **Вход:** R0 ([2026-12-21-filelink-repro.md](2026-12-21-filelink-repro.md)),
  I1 ([2026-12-21-filelink-e2e.md](2026-12-21-filelink-e2e.md)); HEAD =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` (`514b7eb`).
- **Повторная верификация (раунд 2, t7, после repair t6):** **PASSED** — F1 и
  F2 исправлены: независимая V1-проба на пересобранном `target/debug/dshr`
  (`7f9f7459…`) — **87/87**, exit 0; полный web-e2e — **392/392**;
  `--only-filelink` — **40/40**; pre-fix `dist/dshr` (`3fa267…`) — red: 36/40 и
  V1-проба 87/88; старый установленный `e2256f` — 10/40. Детали — §8; §1–§7 —
  история раунда 1 (t3).
- **Вердикт раунда 1 (t3):** **FAILED** — основная регрессия подтверждена независимо
  (одиночный клик по файловой ссылке открывает файл в видимой правой панели на
  `target/debug/dshr` и `dist/dshr`), но критерий «закрытие панели» **не
  выполнен**: настоящий клик мышью по кнопке закрытия правой панели
  `[data-collapse-sidebar]` попадает в закреплённую панель
  `#dshr-official-toolbar` (кнопка **Market**, `#dshr-open-market`) и открывает
  модалку Market; панель остаётся открытой. Причина — fixed-панель с
  `z-index: 2147483640` перекрывает правый край полосы вкладок новой правой
  панели. Тест I1 этого не ловит, потому что закрывает панель через JS
  `.click()` (`scripts/web-e2e.py:1220`). Findings: **F1** и **F2** (§3).

## 1. Бинари и свежесть сборки

| Бинарь | mtime (MSK) | sha256 | маркер `file-sidebar`¹ | V1-проба | I1 e2e |
|---|---|---|---:|---|---|
| `target/debug/dshr` | 2026-12-21 09:59:05 | `df8e722f6c15215c5b862ec1c194adcf426c8cb762e2430037275f81cd24ed35` | 1 | **87/88** (FAIL F1) | **37/37**, full 389/389 |
| `dist/dshr` | 2026-12-21 01:30:45 | `3fa26733feeb61beca0b518908f54db512e55bf87107d06c85d6f5c8205ef8db` | 1 | **87/88** (FAIL F1) | **37/37** |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` (установленный, до 514b7eb) | 2026-12-20 21:07:09 | `e2256f533fb9bc855520f267540da69e64eb58bbcc77de88b1a0682fea328e9f` | 0 | — (R0: 0/8) | **10/37** (red, exit 1) |

¹ `grep -c -a -F "Dark Harness right-side file sidebar (parity with DSH 0.3.0-rc.4)" <binary>`: 1 у
`target/debug` и `dist`, 0 у установленного.

Свежесть `target/debug/dshr`: `find crates -name '*.rs' -newer target/debug/dshr`
и `find crates/server/assets -newer target/debug/dshr -type f` пусты — бинарь
собран после последнего изменения исходников (HEAD 514b7eb закоммичен 09:01:22).
На момент V1 установленный `/Applications/Dark Harness.app` всё ещё старый
(`e2256f`, без file-sidebar); его замену делает t5 (INT). Все проверки «после» —
на свежих бинарях из 514b7eb: `target/debug/dshr` и `dist/dshr`.

## 2. Независимая проверка клика (не по тесту I1)

Скрипт V1:
[filelink_verify_probe.py](../reports/2026-12-21-filelink-verification/filelink_verify_probe.py).
Он написан для этой верификации: **не вызывает** `run_filelink_click_e2e` из I1 и
`filelink_probe.py` из R0, переиспользует только общие stdlib-CDP хелперы
`scripts/web-e2e.py` (`load_smoke`, `start_serve_with_retry`, `evaluate`).
Собственный одноразовый `dshr serve`, свой home/workspace/кассета/порт, свои
фикстуры `verify/…` со своими body-маркерами (`V1-…-BODY`), своя логика
утверждений.

Метод: промпт в `[data-composer-input]` (`Input.insertText` + Enter) → ответ
ассистента с markdown-ссылкой → поиск `button[class*=fileLink]` по `innerText` →
`scrollIntoView({block:'center'})` → `document.elementFromPoint(центр)` указывает
на саму кнопку → **одиночный** CDP-клик
`Input.dispatchMouseEvent mousePressed+mouseReleased, button:"left", clickCount:1`.
Никаких JS `.click()` по ссылкам.

На каждый сценарий (8–9 проверок): ровно одно доверенное click-событие
(`detail=1`, `isTrusted=true`) по fileLink-кнопке; `[data-sidebar-right]` есть,
rect `x=792, w=648, h=900` внутри viewport 1440×900, `display:flex`,
`visibility:visible`, `opacity:1`; `[data-document-preview-root]` виден в
viewport (`x=792, w=648, h=855`); активная вкладка `kind=file` с basename;
renderer `markdown|text|code`; `[data-document-error]` пуст; текст preview
содержит body-маркер именно этого файла; `sidebarRight.openResource` вызван
ровно один раз с адресом, **независимо вычисленным в Python**
(`dsh-resource://file/session/<sid>/<quote(realpath)>`), и вернул id активной
вкладки; `error`/`unhandledrejection`/`console.error` пусты; для line —
`options.params.line=N`, `[data-line=N]` с `animationName=dshr-line-band` и
текстом строки; повторный одиночный клик — тот же `activeId`, те же
`tabCount`/`fileTabCount`, снова один вызов `openResource`.

| id | ссылка | `target/debug` | `dist` |
|---|---|---|---|
| relative | `verify/readme.md` | PASS: `readme.md`, markdown | PASS |
| absolute | абсолютный путь к `verify/nested/abs.md` | PASS: `abs.md`, markdown | PASS |
| space-encoded | `verify/nested/with%20space.md` | PASS: `with space.md`, markdown | PASS |
| hash-question | `verify/nested/hash%23q%3F.md` | PASS: `hash#q?.md`, markdown | PASS |
| cyrillic | `verify/nested/кириллица.md` | PASS: `кириллица.md`, markdown | PASS |
| line-colon | `verify/nested/lines.txt:4` | PASS: `lines.txt`, text, строка 4 (`dshr-line-band`) | PASS |
| line-hash | `verify/nested/lines.txt#L9` | PASS: `lines.txt`, text, строка 9 | PASS |
| line-code | `verify/nested/code.py:7` | PASS: `code.py`, code, строка 7 | PASS |
| after-collapse-relative | после закрытия панели → `verify/readme.md` | PASS: панель снова видима, `readme.md`, 7 вкладок сохранены | PASS |
| after-hard-reload-relative | `Page.reload({ignoreCache:true})` → `verify/readme.md` | PASS: 7 вкладок восстановлены, клик открывает `readme.md` | PASS |

Повторный одиночный клик (в каждом сценарии) — PASS на обоих бинарях.
Итог: **87/88** проверок пройдено на `target/debug/dshr` и **87/88** на
`dist/dshr`; единственная FAIL — «a real mouse click on
`[data-collapse-sidebar]` closes the visible right sidebar» (F1, §3). Логи:
[verify-probe-main.log](../reports/2026-12-21-filelink-verification/verify-probe-main.log),
[verify-probe-dist.log](../reports/2026-12-21-filelink-verification/verify-probe-dist.log);
JSON:
[verify-probe-main.json](../reports/2026-12-21-filelink-verification/verify-probe-main.json),
[verify-probe-dist.json](../reports/2026-12-21-filelink-verification/verify-probe-dist.json);
скриншоты после клика: `screens/click-*.png` и `screens-dist/click-*.png`.

### 2.1. Закрытие панели — реальный клик не работает

Замеры из прогона на `target/debug/dshr` (на `dist/dshr` — те же числа):

- `[data-collapse-sidebar]` (aria-label «Collapse right sidebar»): rect
  `[1410, 10, 24, 24]`, центр `(1422, 22)`.
- `#dshr-official-toolbar` (fixed, `top:10px; right:12px`): rect
  `[1231, 10, 197, 24]`: Settings `[1231..1296]`, Plugins `[1302..1363]`,
  **Market `[1369..1428]`**; `#dshr-official-panels-root` — `position:fixed`,
  `z-index: 2147483640`.
- `document.elementFromPoint(1422, 22)` → `BUTTON#dshr-open-market` («Market»).
  `collapseIsTopAtCenter=false`. Кнопка закрытия перекрыта на 18 из 24 px
  (центр — в Market); `[data-fullscreen-toggle]` `[1383, 10, 24, 24]` перекрыт
  полностью.
- Реальный одиночный клик (`clickCount:1`): доставлен `isTrusted=true,
  detail=1` в `BUTTON` «Market» → открылась модалка Market
  (`#dshr-panel-close` присутствует, label `Close`), `[data-sidebar-right]`
  остался `x=792, w=648, h=900` (`shown=true`). Скриншот:
  [screens/collapsed.png](../reports/2026-12-21-filelink-verification/screens/collapsed.png)
  — модалка Market поверх открытой панели.
- Прямой вызов штатного обработчика
  `document.querySelector('[data-collapse-sidebar]').click()` панель закрывает
  (`sidebarRect` отсутствует) — логика `controller.collapse()` исправна, дело в
  перекрытии/hit-testing. После этого одиночный клик по `vclosenotes` снова
  раскрывает панель (`readme.md`, markdown, `fileTabCount=7`,
  `activeId` тот же), ошибок нет. Значит сценарий «панель закрыта → клик по
  ссылке открывает её» сам по себе работает; не работает именно закрытие
  пользовательским кликом по кнопке.

## 3. Findings

### F1 — medium — кнопка закрытия правой панели перекрыта fixed-панелью `#dshr-official-toolbar`

- **file:** `crates/server/assets/next/next.js:1181` (панель
  `#dshr-official-toolbar`; корень `#dshr-official-panels-root` с
  `z-index:2147483640` — там же, строки 1173–1192) и
  `crates/server/assets/next/file-sidebar.js:2306` (кнопка
  `[data-collapse-sidebar]`; `[data-fullscreen-toggle]` — строка 2298).
- **problem:** В сборке 514b7eb правая панель занимает всю высоту окна, и её
  полоса вкладок (`data-sidebar-right-tabstrip`, y=0..45) правым краем уходит
  под закреплённую панель кнопок Settings/Plugins/Market (`#dshr-official-toolbar`,
  z-index 2147483640, `top:10px; right:12px`, ширина 197 px). В результате
  `[data-collapse-sidebar]` (rect 1410..1434) и `[data-fullscreen-toggle]`
  (1383..1407) в центре перекрыты кнопкой Market (1369..1428): настоящий клик
  мышью по кнопке закрытия срабатывает по Market, открывает модалку Market и
  **не закрывает правую панель**. Воспроизводится на `target/debug/dshr`
  (`df8e72…`) и `dist/dshr` (`3fa267…`) одинаково, 87/88 в независимой пробе;
  не зависит от числа вкладок (достаточно одной — на скриншоте
  `click-relative.png` кнопок закрытия/полноэкранного режима не видно за
  Settings/Plugins/Market). Обработчик `collapse()` при прямом вызове работает,
  т.е. дефект — перекрытие/hit-testing. Панель `#dshr-official-toolbar` появилась
  в `dae1a2a`, полоса вкладок новой правой панели — в 514b7eb; вместе они
  дают регресс «закрытие панели».
- **requiredFix:** развести перекрытие: зарезервировать в полосе вкладок правой
  панели место под fixed-панель (например `padding-right` у
  `[data-sidebar-right-tabstrip]` ≥ ширины toolbar + зазора, вычисляемый из
  `#dshr-official-toolbar`), либо скрывать/сдвигать `#dshr-official-toolbar`,
  пока правая панель раскрыта, либо вынести её кнопки в общий верхний ряд.
  После фикса `document.elementFromPoint(центр)` для
  `[data-collapse-sidebar]` и `[data-fullscreen-toggle]` должен возвращать эти
  кнопки, а реальный одиночный клик — закрывать панель. Затем пересобрать
  `dist/desktop` (t5).

### F2 — medium — регрессионный тест I1 закрывает панель JS `.click()`, а не реальным кликом

- **file:** `scripts/web-e2e.py:1220`.
- **problem:** В `run_filelink_click_e2e` шаг «collapse» вызывает
  `document.querySelector('[data-collapse-sidebar]')?.click()` из JavaScript.
  Проверка «I1: chat file-link setup collapses [data-sidebar-right] via the close
  control» поэтому PASS'ит на сборке, где настоящий клик мышью в центр этой
  кнопки попадает в Market и панель не закрывается (F1). Фактически критерий
  «закрытие панели» реальным пользовательским кликом не покрыт; тест создаёт
  ложную уверенность. Аналогично JS-клик используется в других местах
  (`scripts/web-e2e.py:9966`, `10251`), но для V1 важен шаг 1220.
- **requiredFix:** в collapse-шаге использовать тот же настоящий одиночный
  CDP-клик (`Input.dispatchMouseEvent mousePressed+mouseReleased,
  clickCount:1`), что и для ссылок: перед кликом убедиться, что
  `elementFromPoint(центр)` внутри `[data-collapse-sidebar]`, после клика —
  `[data-sidebar-right]` отсутствует/не видим. Такой тест на текущем билде
  должен падать (red) до исправления F1 и проходить после.

## 4. Red/green регрессионного теста

```bash
# red — установленный бинарь ДО 514b7eb (e2256f…, file-sidebar отсутствует)
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink
# filelink-e2e: 10/37 checks passed ; exit 1
# PASS только 10 проверок адреса openResource; все проверки видимой панели/
# строки/повтора FAIL (sidebarPresent=false, sidebarVisible=false)

# green — свежий 514b7eb
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary target/debug/dshr --only-filelink      # 37/37, exit 0
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary dist/dshr --only-filelink              # 37/37, exit 0
```

Логи:
[filelink-only-old.log](../reports/2026-12-21-filelink-verification/filelink-only-old.log)
(10 PASS, 27 FAIL, `EXIT:1`),
[filelink-only-debug.log](../reports/2026-12-21-filelink-verification/filelink-only-debug.log),
[filelink-only-dist.log](../reports/2026-12-21-filelink-verification/filelink-only-dist.log).

Про «падает на 514b7eb (pre-fix)»: по R0 §7 свежий исходник 514b7eb уже
исправен (в нём новый `file-sidebar.js` с `layout.openRightbar`), поэтому
ребилд 514b7eb проходит тест (green), а «pre-fix» — это установленная сборка
до 514b7eb (`e2256f`, маркер file-sidebar = 0), на которой тест падает
(10/37). Red/green подтверждён как `e2256f` → 514b7eb: падение до фикса,
прохождение после. Иного «514b7eb без фикса» не существует.

## 5. Гейты и команды

| Команда | exit | Результат | Лог |
|---|---:|---|---|
| `cargo test -p dshr-server` (точно как в verify, без `DSHR_NODE`) | — | не завершён за 21 мин: `plugins_live.rs` 26/29 ok, остальные ждут ~600-секундный curl за pinned Node; остановлен вручную (не FAIL) | [cargo-test-dshr-server-no-dshr-node.log](../reports/2026-12-21-filelink-verification/cargo-test-dshr-server-no-dshr-node.log) |
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server` | 0 | 213 passed, 0 failed | [cargo-test-dshr-server.log](../reports/2026-12-21-filelink-verification/cargo-test-dshr-server.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile … in 0.80s` | [desktop-check.log](../reports/2026-12-21-filelink-verification/desktop-check.log) |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **389/389 checks passed** (352 прежних + 37 I1) | [web-e2e-full.log](../reports/2026-12-21-filelink-verification/web-e2e-full.log) |
| `… --binary target/debug/dshr --only-filelink` | 0 | 37/37 | [filelink-only-debug.log](../reports/2026-12-21-filelink-verification/filelink-only-debug.log) |
| `… --binary dist/dshr --only-filelink` | 0 | 37/37 | [filelink-only-dist.log](../reports/2026-12-21-filelink-verification/filelink-only-dist.log) |
| `… --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink` | 1 | 10/37 (red, пре-фикс) | [filelink-only-old.log](../reports/2026-12-21-filelink-verification/filelink-only-old.log) |
| `python3 docs/reports/2026-12-21-filelink-verification/filelink_verify_probe.py --binary target/debug/dshr --out …/verify-probe-main.json --screens …/screens` | 1 | **87/88** (F1) | [verify-probe-main.log](../reports/2026-12-21-filelink-verification/verify-probe-main.log) |
| `… filelink_verify_probe.py --binary dist/dshr --out …/verify-probe-dist.json --screens …/screens-dist` | 1 | **87/88** (F1) | [verify-probe-dist.log](../reports/2026-12-21-filelink-verification/verify-probe-dist.log) |
| `python3 docs/reports/2026-12-21-filelink-repro/surface_probe.py --binary target/debug/dshr --out …/surface-probe-fresh.json` | 0 | поверхности @-mentions/tool results отсутствуют (§6) | [surface-probe-fresh.log](../reports/2026-12-21-filelink-verification/surface-probe-fresh.log) |
| `python3 scripts/check-doc-pairs.py` | 0 | 146 pairs checked | — |

`cargo test -p dshr-server` без `DSHR_NODE` в этом окружении не укладывается в
разумное время: `plugins_live.rs` (29 тестов) поднимает Cordis-менеджер, который
ищет Node (`DSHR_NODE` → установленный node pack → скачивание pinned Node с
nodejs.org); при недоступном nodejs.org каждый такой тест ждёт ~600 с. За 21 мин
прогона: 154 ok по всем крейтам, 26/29 `plugins_live` ok, 3 теста всё ещё
«running for over 60 seconds» — прогон остановлен вручную (это не FAIL).
Тот же прогон с `DSHR_NODE=$(command -v node)` (как в I1) прошёл полностью:
**213 passed, 0 failed, 0 ignored**, exit 0 (20 suites + doc-tests). Причина
задержки — окружение (сеть), не код; совпадает с примечанием I1. Поэтому
зелёный результат cargo tests подтверждён с `DSHR_NODE`, а не с пустым
окружением.

`web-e2e` — 389/389 ≥ 352/352: включает прежние 352 проверки и 37 новых I1
(`filelink-e2e: 37/37` в логе полного прогона). `DSHR_RUNTIME_AUTO=0` нужен
web-e2e, `DSHR_REQUIRE_LIVE=1` — чтобы live-сценарии не скипались.

## 6. Поверхности `@`-mentions и ссылок в tool results

Свежий прогон surface probe (12:57 MSK, тот же `target/debug/dshr`) повторяет
вывод R0 §9:

- **`@` file mentions:** в композер ввели `@` → `listboxes:0`, `options:[]`,
  `popupText:""`, `loadedHasReference:false` → UI-поверхности нет
  (`ui-reference` не загружен).
- **ссылки в tool results:** cassette с `tool-call`/`tool-result`; в DOM
  `flowKinds: user, turn-process, tool-call, assistant-step, turn-tail`;
  `bodyHasToolLinkText:false`; `fileLinkButtons: ["toolanswer"]` — это только
  markdown-ссылка ассистента после tool-call. Текста `tool-link` в теле нет —
  поверхность ссылок внутри tool results на этом билде не отображается
  (`ui-tool` не подключён), кликать не по чему. Это не регрессия I1 и не
  regression от 514b7eb (R0 §9), вне объёма «одиночного клика».
- **markdown-ссылка в ходе после tool-call** («toolanswer»/`notes.md`) —
  `post_tool_link.found=true`, после клика `sidebarPresent=true`,
  `activeText="notes.md"`, `renderer="markdown"`.

Итого из «поверхностей ссылок» на текущем билде кликабельны только
markdown-ссылки ассистента (включая ссылки после tool-call); они и проверены
независимо в §2 на всех формах пути/line/повторе/закрытии/reload.

## 7. Evidence, ограничения

- Проба V1: [filelink_verify_probe.py](../reports/2026-12-21-filelink-verification/filelink_verify_probe.py),
  [debug_collapse.py](../reports/2026-12-21-filelink-verification/debug_collapse.py),
  [debug-collapse.log](../reports/2026-12-21-filelink-verification/debug-collapse.log)
  (диагностика перекрытия: strip scrollWidth=clientWidth=648, controls
  fullscreen `[1383,10,24,24]`/collapse `[1410,10,24,24]`, hit в центре —
  BUTTON «Market»).
- JSON/логи прогонов — таблицы §2 и §5; скриншоты — `screens/` (main:
  `click-relative.png`, `click-absolute.png`, `click-space-encoded.png`,
  `click-hash-question.png`, `click-cyrillic.png`, `click-line-colon.png`,
  `click-line-hash.png`, `click-line-code.png`, `click-after-collapse-relative.png`,
  `click-after-hard-reload-relative.png`, `collapsed.png`) и `screens-dist/`.
- Продуктовый код V1 не менял; изменены только `docs/plans/` и `docs/reports/`
  (scope V1). `scripts/web-e2e.py` (изменение I1) не трогал.
- Ограничения: headless Chrome (CDP 1440×900), не WKWebView десктопа;
  установленный `/Applications/Dark Harness.app` до t5 остаётся старым
  (`e2256f`, red) — окончательная проверка после установки и пересборки
  `dist/desktop` за t5 (INT). Вывод F1 снят на web-шелле `/`; этот же HTML/JS
  отдаёт и десктоп (desktop = WebView над тем же `dshr serve`), поэтому
  перекрытие должно воспроизводиться и там.

## 8. Раунд 2 (t7, после repair t6): F1/F2 исправлены — PASSED

- **Задача:** t7 (verification round 2), attempt 1
  `42a20117-2b7d-4f1f-83bb-bcdae095aa75`; вход — t6
  ([2026-12-21-filelink-r2.md](2026-12-21-filelink-r2.md)).
- **Что изменил t6:** `crates/server/assets/next/next.js` (`OfficialPanels`) —
  `useEffect` монтирует `<style id="dshr-official-toolbar-inset">`, `measure()`
  считает пересечение `[data-sidebar-right-tabstrip]` с
  `#dshr-official-toolbar` и ставит `padding-right: ceil(overlap) + 8px
  !important` (правило пустое без пересечения); `scripts/web-e2e.py` —
  collapse-шаг теперь проверяет `elementFromPoint(центр)` для
  `[data-collapse-sidebar]`/`[data-fullscreen-toggle]`, делает real-click
  round-trip fullscreen и реальный одиночный CDP-клик по collapse (40 проверок
  в I1-блоке вместо 37). `file-sidebar.js` не менялся.
- **Бинарь:** `target/debug/dshr`, sha256
  `7f9f745993c454331a4ac123dfa58823dfdfdcef0daee7c136470e32bcc880c3`,
  mtime 2026-12-21 13:25:08. `find crates -name '*.rs' -newer target/debug/dshr`
  и `find crates/server/assets -newer target/debug/dshr` пусты — бинарь свежее
  исходников. Строка `dshr-official-toolbar-inset` в бинаре: `target/debug` — 2
  вхождения, `dist` — 0 (dist ещё pre-fix, его пересборка — t5).
- **Независимая V1-проба (та же, 10 сценариев, свои фикстуры): 87/87, exit 0** —
  [r2/verify-probe-main.json](../reports/2026-12-21-filelink-verification/r2/verify-probe-main.json),
  [r2/verify-probe-main.log](../reports/2026-12-21-filelink-verification/r2/verify-probe-main.log).
  (В раунде 1 было 88 проверок: 88-я — диагностическая fallback-проверка, она
  добавлялась только при провале реального клика по collapse; теперь её нет.)
  Все проверки ссылок — PASS (relative/absolute/%20/%23%3F/кириллица, line
  `:4`/`#L9`/code `:7`, повторный клик, reopen, hard reload; видимая панель
  648×900 в 1440×900). Закрытие панели теперь: `#dshr-official-toolbar`
  `[1231,10,197,24]` (не менялся), `[data-collapse-sidebar]` `[1198,10,24,24]`
  (центр 1210,22), `[data-fullscreen-toggle]` `[1171,10,24,24]`;
  `elementFromPoint(1210,22)` — `svg` внутри кнопки,
  `collapseIsTopAtCenter=true`; реальный клик (`isTrusted=true, detail=1`)
  закрывает панель: `[data-sidebar-right]` отсутствует (`sidebarPresent=false`),
  модалки нет; fallback-ветка не понадобилась. После этого один клик по
  `vclosenotes` снова открывает панель (`readme.md`, 7 вкладок сохранены);
  hard reload → `vnotes2` работает. Скриншоты — `r2/screens/`:
  `collapsed.png` (панель закрыта, Market modal не открыт),
  `click-line-code.png` (кнопки `+`/fullscreen/collapse видны слева от toolbar).
- **Red/green (обновлённый тест):** pre-fix `dist/dshr` (`3fa267…`, 514b7eb без
  t6) — **36/40, exit 1**, 4 FAIL: hit-test collapse и fullscreen
  (`hitId: dshr-open-market`), fullscreen round-trip, real collapse click;
  V1-проба на нём же — **87/88** (collapse FAIL, rect `[1410,10,24,24]`,
  hit = `#dshr-open-market`). Старый установленный `e2256f` (до 514b7eb) —
  **10/40, exit 1**. Green: `--only-filelink` на новом `target/debug` —
  **40/40, exit 0**; полный web-e2e — **392/392, exit 0**.
- **Гейты:** `DSHR_NODE=$(command -v node) cargo test -p dshr-server` — 213
  passed, 0 failed, 0 ignored, exit 0
  ([r2/cargo-test-dshr-server.log](../reports/2026-12-21-filelink-verification/r2/cargo-test-dshr-server.log));
  `cargo check --manifest-path crates/desktop/Cargo.toml --locked` — exit 0,
  `Finished dev profile … in 0.15s`
  ([r2/desktop-check.log](../reports/2026-12-21-filelink-verification/r2/desktop-check.log)).
  Без `DSHR_NODE` точный `cargo test -p dshr-server`, как и в раунде 1, ждёт
  ~600 с на pinned Node в `plugins_live.rs` (окружение, не код) — прогон
  выполнялся с `DSHR_NODE`, как в I1/t6.
- **Наблюдение (low, не блокирует):** зарезервированный `padding-right` (217 px
  при 1440) сжимает 7 файловых вкладок до однобуквенных подписей (`r...`,
  `a...`, …; `r2/screens/click-line-code.png`); при одной вкладке подпись
  `readme.md` видна полностью (`r2/screens/click-relative.png`). Кнопки
  `+`/fullscreen/collapse видимы и кликабельны. Если важно — отдельной задачей
  можно развести toolbar и полосу вкладок иначе.
- **Ограничения:** проверка на web-шелле `/` (Chrome/CDP 1440×900). Установленный
  `/Applications/Dark Harness.app` по-прежнему старый (`e2256f`), `dist/dshr` —
  ещё pre-fix (`3fa267…`); пересборка/установка `dist/desktop` и финальная
  проверка установленного приложения — t5 (INT).
