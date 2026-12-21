Русский | [English](2026-12-21-filelink-repro.en.md)

# R0. filelink repro — одиночный клик по файловой ссылке в React-shell на main 514b7eb

- **Дата:** 2026-12-21 (Europe/Moscow); прогоны 12:09–12:20 MSK.
- **Задача:** t1 (R0), роль `repro-analyst` (`link-analyst`), attempt 1
  `bfc06d14-51db-4ca6-95b4-e6fc16b6a5db`.
- **Вход:** жалоба пользователя от 10:10 MSK: «при клике ссылок файлов — файлы не
  открываются, сделай правки чтобы по одиночному клику открывались файлы в правой
  панели».
- **Итог:** на текущем `main` = `514b7eb` одиночный клик по файловой ссылке
  **работает**: 9/9 сценариев на `target/debug/dshr` и столько же на `dist/dshr`.
  Жалоба **воспроизводится 1:1** только на установленном
  `/Applications/Dark Harness.app/Contents/MacOS/dshr` — это старый бинарь **до**
  514b7eb. Root cause жалобы: старый `openFileResource` кладёт FileViewer в
  `rightbar`-колонку нулевой ширины и не вызывает `layout.openRightbar`. Текущий
  main это уже исправляет; нужны пересборка/установка dist/desktop и
  регрессионный e2e на клик по ссылке в чате.

## 1. Сводка

| Бинарь | mtime (MSK) | sha256 | 9 сценариев клика |
|---|---|---|---:|
| `target/debug/dshr` (main) | 2026-12-21 09:59:05 | `df8e722f6c15215c5b862ec1c194adcf426c8cb762e2430037275f81cd24ed35` | **9/9 PASS** |
| `dist/dshr` (пересобранный dist) | 2026-12-21 01:30:45 | `3fa26733feeb61beca0b518908f54db512e55bf87107d06c85d6f5c8205ef8db` | **9/9 PASS** |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` (установленный) | 2026-12-20 21:07:09 | `e2256f533fb9bc855520f267540da69e64eb58bbcc77de88b1a0682fea328e9f` | **0/8 PASS** — правая панель не появляется |

«9/9» — сценарии `relative`, `absolute`, `space-encoded`, `hash-question`,
`cyrillic`, `line-colon`, `line-hash`, `after-collapse-relative`,
`after-hard-reload-relative`. У старого бинаря `after-collapse-*` нет: в нём нет
нового `[data-sidebar-right]`/`[data-collapse-sidebar]`, поэтому 8 сценариев и все
— FAIL.

Дополнительно на main проверено: повторный клик по той же ссылке (без новой
вкладки, `openResource` возвращает id существующей вкладки), закрытие панели
кнопкой `[data-collapse-sidebar]` и повторный клик (панель раскрывается, 6
вкладок сохранились, активна `notes.md`), `Page.reload` с `ignoreCache` (вкладки
восстановились из `localStorage`, клик открывает `notes.md`). Во всех 9 сценариях
main `errors = []`, `consoleErrors = []`.

Evidence: [filelink-probe.json](../reports/2026-12-21-filelink-repro/filelink-probe.json)
(main), [filelink-probe-dist.json](../reports/2026-12-21-filelink-repro/filelink-probe-dist.json),
[filelink-probe-installed-old.json](../reports/2026-12-21-filelink-repro/filelink-probe-installed-old.json),
скриншоты — `screens/` (например
[click-relative.png](../reports/2026-12-21-filelink-repro/screens/click-relative.png):
после одного клика по `notes` панель справа открыта, активна вкладка `notes.md`,
renderer `Markdown`, виден заголовок «Notes»).

## 2. Что запускал пользователь

`~/.dshr/desktop.log` (read-only диагностика) на старте в 10:07:31 MSK:

```text
1797836851 start profile=default port=58048 bin=/Applications/Dark Harness.app/Contents/MacOS/dshr folder=-
```

`1797836851` = 2026-12-21T07:07:31Z; жалоба в журнале сессии — 10:10:23 MSK. То
есть пользователь запускал **установленный** `/Applications/Dark Harness.app`
(mtime 2026-12-20 21:07), а не свежий `dist/`. В установленном бинаре нет строки
текущего `file-sidebar.js` (`grep -c -F "Dark Harness right-side file sidebar (parity
with DSH 0.3.0-rc.4)"` → 0), тогда как в `target/debug/dshr`, `dist/dshr` и
`dist/dshr.app/Contents/MacOS/dshr` → 1. `dist/dshr` пересобран в 01:30, но в
`/Applications` не установлен.

## 3. Воспроизводимый прогон

Команды (из корня репозитория, exit code 0 у всех трёх):

```bash
export DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1
python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
  --binary target/debug/dshr --out docs/reports/2026-12-21-filelink-repro/filelink-probe.json
python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
  --binary dist/dshr --out docs/reports/2026-12-21-filelink-repro/filelink-probe-dist.json
python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
  --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" \
  --out docs/reports/2026-12-21-filelink-repro/filelink-probe-installed-old.json
```

Скрипт [filelink_probe.py](../reports/2026-12-21-filelink-repro/filelink_probe.py)
(только evidence, продуктовый код не меняет) делает:

1. Создаёт свежие `home` и `workspace` с фикстурами: `notes.md`, `sub/deep.md`,
   `sub/dir with space.md`, `sub/hash#q?.md`, `sub/файл.md`, `sub/lines.txt`
   (40 строк). Cassette: 8 детерминированных ответов-ассистента с markdown-ссылками
   (`MARKER-REL`, `MARKER-ABS`, `MARKER-SPACE`, `MARKER-HASH`, `MARKER-CYR`,
   `MARKER-LINE`, `MARKER-CLOSE`, `MARKER-REL2`).
2. Поднимает настоящий `dshr serve --home … --port … --token web-e2e-token
   --cassette … --profile default --model deepseek-flash` через helper из
   `scripts/web-e2e.py`.
3. Headless Chrome 1440×900: `Page.navigate` на `/?token=…`, ждёт
   `#next-official-shell[data-next-shell=ready]`, закрывает onboarding
   (`#dshr-onboarding-later`), вызывает `uiWorkspace.openSession(sid)`.
4. Ставит instrumentation (только в странице): обёртка
   `window.__nextShellContext.get('sidebarRight').openResource` (пишет address,
   options, result/exception), capture-слушатели `click`, `error`,
   `unhandledrejection`, `console.error`, а также `fetch` на
   `/v1/workspace/file` и `/v1/fs/`.
5. Печатает в `[data-composer-input]` (focus + `Input.insertText` + `Enter`),
   ждёт текст `MARKER-…`.
6. Находит **последнюю** `button`, у которой класс содержит `fileLink`, а
   `innerText` равен тексту ссылки; `scrollIntoView({block:'center'})`; берёт
   центр `getBoundingClientRect()` и шлёт **одиночный** CDP-клик мышью
   (`Input.dispatchMouseEvent` `mousePressed` + `mouseReleased`, `button:"left"`,
   `clickCount:1`). Через 0.9 s снимает DOM-снимок.
7. Для повторного клика шлёт такой же одиночный клик ещё раз по той же точке;
   для collapse нажимает `[data-collapse-sidebar]`; для reload делает
   `Page.reload({"ignoreCache":true})`, ждёт `ready` и инструментирует заново.

## 4. Матрица типов ссылок

Markdown в ответе ассистента (`MARKER-… [label](target)`), workspace = cwd сессии.

| id | ссылка | что проверяет | main (`target/debug`, `dist`) | установленный старый |
|---|---|---|---|---|
| relative | `[notes](notes.md)` | относительный путь | PASS: вкладка `notes.md`, `renderer=markdown` | FAIL: панели нет |
| absolute | `[absdeep](/var/…/workspace/sub/deep.md)` | абсолютный путь | PASS: `deep.md`, `markdown` | FAIL |
| space-encoded | `[spenc](sub/dir%20with%20space.md)` | пробел (`%20`) | PASS: `dir with space.md` | FAIL |
| hash-question | `[hq](sub/hash%23q%3F.md)` | `#` и `?` через `%23`/`%3F` | PASS: `hash#q?.md` | FAIL |
| cyrillic | `[файл](sub/файл.md)` | кириллица | PASS: `файл.md` | FAIL |
| line-colon | `[colon3](sub/lines.txt:3)` | `:line` | PASS: `renderer=text`, `params.line=3`, `[data-line="3"]` в анимации | FAIL |
| line-hash | `[hash5](sub/lines.txt#L5)` | `#Lline` | PASS: та же вкладка `file-6`, `params.line=5`, `[data-line="5"]` | FAIL |
| repeat | повторный одиночный клик по той же ссылке | без дубля вкладки | PASS: `openResource` вернул тот же `file-N` (например `file-2`), число вкладок не изменилось | FAIL |
| after-collapse-relative | закрыть панель, затем клик по `[closenotes](notes.md)` | закрытая панель | PASS: `[data-sidebar-right]` вернулся, 6 вкладок сохранены, активна `notes.md` | n/a (нет нового UI) |
| after-hard-reload-relative | `Page.reload`, затем `[notes2](notes.md)` | hard reload | PASS: 6 вкладок восстановлены, клик активировал `notes.md`, `expanded=true` | FAIL |

Замечания к матрице:

- `#` и `?` в сыром виде (не percent-encoded) upstream `parseFileLink` не считает
  файловой ссылкой: при `destination.includes('?')` → `undefined`, а `#L5` — это
  fragment строки (`#` без `L` — якорь). Поэтому проверялись именно
  percent-encoded формы, которые `parseFileLink` декодирует в имя файла; поведение
  совпадает с установленным DSH 0.3.0-rc.4 (`ui-primitives` `parseFileLink`
  побайтно одинаков).
- В самом первом сценарии (`relative`) повторный клик по старым координатам не
  засчитан: после первого клика панель открылась, колонка чата сузилась, и ссылка
  уехала. Повтор проверен в сценариях, где раскладка уже стабильна
  (`absolute`, `space-encoded`, …): `openResource` вызывается ещё раз и возвращает
  существующий id вкладки.
- Адрес для relative-ссылки: `dsh-resource://file/session/<sid>//private/var/…/workspace/notes.md`
  (cwd сессии канонизирован в `/private/var/…`, абсолютный путь даёт двойной `/`
  после `<sid>`); `openResource` → возвращает `file-1`.
- Для line-ссылок: `openResource(address, {params:{line:3}})` → та же вкладка
  (`file-6`), потом `#L5` → `openResource(address, {params:{line:5}})` → `file-6`;
  DOM-строки с inline-анимацией: после `:3` — `animatedLines:["3"]`, после `#L5`
  — `["5"]`.

## 5. DOM-селекторы и console

- Ссылка в ответе ассистента — `<button type="button">` с классами
  `G5Nw3G_fileMention G5Nw3G_fileLink` (в текущей сборке; хэши CSS-модулей
  меняются между сборками, поэтому в тесте — `button[class*="fileLink"]`),
  `title` = путь (для не-картинок), `innerText` = подпись ссылки.
- Правая панель: `[data-sidebar-right]`; вкладки `[data-tab-id][data-tab-kind="file"]`
  с `aria-selected="true"` у активной; текст вкладки = basename; служебные:
  `[data-collapse-sidebar]` (закрыть), `[data-rightbar-expand]` (раскрыть,
  появляется у закрытой панели), `[data-document-preview-root]` с
  `data-document-renderer="markdown" | "text"`, ошибка — `[data-document-error]`
  (`data-error-code` отсутствует, `errorCode=null`).
- Строка line-band: `[data-line="3"]` / `[data-line="5"]` с inline-стилем
  `animationName: dshr-line-band`.
- Debug-состояние: `window.__dshrSidebarDebug.expanded === true` после клика
  (`fullscreen:false`, `viewportWidth:1440`).
- Console: на main во всех 9 сценариях `errors=[]`, `consoleErrors=[]`
  (слушатели `error`, `unhandledrejection`, обёртка `console.error`). На старом
  бинаре тоже `errors=[]` — баг «тихий».
- Пример записи `runtime.calls` (main, relative):

```json
{"address":"dsh-resource://file/session/<sid>//private/var/.../workspace/notes.md","options":null,"result":"file-1"}
```

- Пример `after` (main, relative; см. скриншот):

```json
{"sidebarPresent":true,"activeText":"notes.md","renderer":"markdown","animatedLines":[]}
```

## 6. Цепочка вызовов и сравнение

Цепочка на текущем main:

1. `ui-chat` 0.3.0-rc.4, `MarkdownFileLink` из `ui-primitives`:
   `onClick: () => openFile(file.path, file.line === undefined ? undefined : {line: file.line})`
   (клик по `<button>`; `parseFileLink` разбирает `:line` и `#Lline`).
2. `ui-chat` `ChatView.requestOpenFile` → `openFile` из inject слота
   `conversation.view` (в установленном DSH — `src/client/apply.ts:293-299`):
   `url = fileAddressFor(sessionId, sessionDirectory(ctx.sessions, sessionId), path)`;
   `options?.line === undefined ? ctx.sidebarRight.openResource(url) :
   ctx.sidebarRight.openResource(url, {params:{line: options.line}})`; `await Promise.resolve()`.
3. `sessionDirectory` (`ui-chat` 0.3.0-rc.4): живое значение
   `sessions.binding(sessionId)?.session.projections.faceOf('workingDirectory').getSnapshot()`,
   иначе `selectSessionDirectory(sessions.list.getSnapshot(), sessionId)`
   (`projectionsBySession[sid].values.workingDirectory ?? byId[sid].projectionValues…
   ?? byId[sid].cwd`). В React-shell `createSessionEnvironment` даёт
   `projections.faceOf` (next.js 6978–6980) и `binding.session = controllerFor(id)`
   (7105–7117) — кто-то из них всегда возвращает cwd.
4. `fileAddressFor` (`ui-chat` и `file-sidebar.js:123-128`): тот же
   `sessionFileAddress` из `@deepseek-ai/dsh-util-workspace-path`:
   `dsh-resource://file/session/<encodeSegment(sid)>/<encodePath(absolute path)>`.
5. `ctx.sidebarRight` — реальный `fileSidebar.service`: `next.js:4673-4683`
   создаёт `fileSidebar`, `next.js:4950-4951` делает
   `ctx.provide("sidebarRight", fileSidebar.service)` и
   `ctx.provide("sidebarRightTabs", fileSidebar.tabs)`; `file-sidebar.js` грузится
   раньше `next.js`; `ui-chat` подключается позже (`next.js:6529`) и его `inject`
   содержит `sidebarRight` (установленный `apply.ts:84`). Ранний `ctx.provide(
   "sidebarRight", {openResource(){}})` в `next.js:260` — это отдельный probe-контекст
   (`window.__nextConversationContext`), к реальному `window.__nextShellContext`
   отношения не имеет: instrumentation на `__nextShellContext.get('sidebarRight')`
   фиксирует вызов и возврат `file-1`.
6. `file-sidebar.js` `openResource` (519–587): `parseFileAddress` (132–151) требует
   `type === "file"` и `scope === "session"`, берёт `parsed.sessionId` (не
   `currentSessionId`); `loadSurface(sessionId)` (403–447) читает
   `dsh.sidebar-right.v1.<sessionId>` из `localStorage`; существующая вкладка
   обновляет `params`/`revision` и активируется; новая — `{kind:"file", address,
   path, params}`; в обеих ветках `surface.expanded = true`, `persist(surface)`,
   `notify()` и возврат id.
7. `RightSidebar` (2323–2520) подписан на store через `useReactStoreSnapshot`;
   эффект (2371–2386) при `expanded` вызывает
   `layout.openRightbar(track, fullscreen)` (у `attachedLayout`/`ctx.get('layout')`),
   иначе `layout.closeRightbar()`. Затем рендерится `[data-sidebar-right]`,
   `DocumentPreview` грузит файл через `/v1/workspace/file?path=…` и ставит
   line-band по `tab.params.line`.

Сравнение с установленным DSH 0.3.0-rc.4 (`Info.plist` =
`CFBundleShortVersionString 0.3.0-rc.4`, app.asar от 2026-12-17): из app.asar
извлечены `@deepseek-ai/dsh-client-ui-chat/src/client/apply.ts` (285–300 —
`openFile` совпадает построчно с нашим vendored-кодом), `file-path.ts`,
`@deepseek-ai/dsh-client-ui-sidebar-right/src/client/service.ts:402` («Open a
resource: claim it, place it, reveal the column» — reference `openResource` тоже
раскрывает колонку), `@deepseek-ai/dsh-util-workspace-path/src/file-address.ts`
(`sessionFileAddress`/`parseFileAddress` — та же грамматика). `ui-chat/lib/client.js`
(sha256 `7051910a…`) отличается от vendored `client.js` (sha256 `b7b0e0…`) только
build-специфичными CSS-module хэшами; после их нормализации код совпадает.
`parseFileLink` и `MarkdownFileLink` в `ui-primitives` побайтно одинаковы с
установленным DSH. `service.ts` reference — «reveal the column», и текущий
file-sidebar это делает через `expanded=true` + `layout.openRightbar`; поведение
совпадает на всех проверенных сценариях.

## 7. Root cause

В состоянии **до 514b7eb** (d5a4813; он же — установленный
`/Applications/Dark Harness.app`):

- старый `openFileResource` (`next.js:4571-4605` в d5a4813) делал только
  `fileViewer.set({loading:true,path,…})` и `fetch('/v1/workspace/file?path=…')`;
- `ctx.provide("sidebarRight", { openResource: openFileResource, … })`
  (`next.js:4927`) и `rightbar`-слот с `FileViewer` (`next.js:6026`) — есть, а
  **вызова `layout.openRightbar` в старом `next.js` нет вообще** (grep = 0);
- поэтому клик отрабатывает: `openResource` вызван один раз с правильным адресом,
  `/v1/workspace/file` отвечает, `#next-file-viewer` даже отрисован с текстом
  файла, но его колонка `.pI_x6G_rightbarCol` имеет `width: 0` (ручка та же, что
  у закрытой правой панели по умолчанию), а сам viewer стоит на `x=1440` при
  viewport 1440 — за правым краем экрана. Пользователь видит «ничего не
  открылось»; ошибок в console нет.

Это ровно то, что воспроизвёл прогон на старом бинаре: у всех 8 сценариев
`after.sidebarPresent = false`, `runtime.calls.length = 1`, `fetches` содержит
`/v1/workspace/file?path=…notes.md`, `after.legacyFileViewerInfo.rect = {w:281,
h:900, x:1440, y:0}`, предок `rightbarCol.w = 0`.

На текущем main тот же клик даёт `surface.expanded=true` и `layout.openRightbar`
→ `[data-sidebar-right]` шириной больше нуля, вкладка и preview видны (скриншот
выше). То есть **регрессии в исходниках main нет**: у пользователя в момент
жалобы работал старый установленный бинарь; свежий `dist/` (01:30) в
`/Applications` не был установлен.

Почему это не поймал прежний e2e/verification: `scripts/web-e2e.py` в I1 нигде не
кликает файловую ссылку в чате — он вызывает
`window.__nextShellContext.get('sidebarRight').openResource(...)` напрямую
(30 вхождений `openResource`, 0 вхождений `fileLink`/`openFile(`). Ручной CUA
A-03 прежней верификации ([отчёт](2026-12-20-parity-verification.md) §1/§8)
шёл на том же установленном бандле `/Applications/Dark Harness.app` (там
`dshr-desktop` — только WebView), но с `DSHR_BIN=target/debug/dshr` — сервер
был пересобран в 23:53 с новым `file-sidebar.js`, т.е. HTML/JS приходили из
свежего бинаря. Пользовательский запуск в 10:07 был без `DSHR_BIN` → брался
bundle-бинарь `dshr` от 21:07 (старый shim).

## 8. Предлагаемый фикс

1. **Продуктовый код main не менять ради этой жалобы** — 514b7eb уже даёт
   одиночный клик (9/9 на `target/debug/dshr` и `dist/dshr`).
2. **Интеграция:** пересобрать `dist/desktop` из 514b7eb и заменить установленный
   `/Applications/Dark Harness.app` (сейчас там бинарь 2026-12-20 21:07,
   sha256 `e2256f…`, без `file-sidebar.js`). После установки повторить
   `filelink_probe.py --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr"`
   — ожидается 9/9 PASS вместо 0/8. Это и есть «фикс» пользовательского
   симптома.
3. **Регрессионный тест (I1 в `scripts/web-e2e.py`, официальный React-shell):**
   отправить в `[data-composer-input]` промпт, получить ответ ассистента с
   markdown-ссылкой (например `[notes](preview/notes.md)` и
   `[lines](preview/…/lines.txt:3)`), найти `button[class*="fileLink"]` по
   `innerText`, кликнуть **одиночным CDP-кликом** по центру и проверить:
   `[data-sidebar-right]` появился; активная вкладка
   `[data-tab-id][data-tab-kind="file"][aria-selected="true"]` = basename; у
   `[data-document-preview-root]` правильный `data-document-renderer`; повторный
   клик не плодит вкладки и возвращает тот же id; `:3` даёт `params.line`/строку
   с `dshr-line-band`; после `[data-collapse-sidebar]` + клик панель снова
   раскрыта; после `Page.reload` клик снова открывает файл. Ключевая защита от
   старого бага — утверждение про **наличие/видимость `[data-sidebar-right]`**
   после клика, а не только про state вкладок.
4. **Мелочь для стабильности теста:** селектор ссылки по `class*="fileLink"`
   (хэш CSS-модуля в классе `G5Nw3G_fileLink` меняется между сборками); ждать
   маркер ответа (markdown-ссылки доступны только в завершённом ответе — во время
   стриминга `MarkdownFileLink` не рендерится).

## 9. Поверхности, которых на main нет (не регрессия)

Отдельный [surface_probe.py](../reports/2026-12-21-filelink-repro/surface_probe.py)
([surface-probe.json](../reports/2026-12-21-filelink-repro/surface-probe.json)) на
main:

- **`@` file mentions:** в композер ввели `@` — `listboxes:0`, `options:[]`, в
  `[data-composer-overlay]` пусто; `ui-reference` не входит в `modulesToLoad`
  (`next.js:4134-4149`; это он в DSH регистрирует `@`-source). В подсказке
  композера текст «@ files or sessions» есть, но UI-поверхности нет.
- **Ссылки в tool results:** cassette с `tool-call` (`bash`, stdout содержит
  `[tool-link](tool-target.md)`) и `tool-result`; в DOM есть
  `[data-chat-flow-kind="tool-call"]`, но он рендерится fallback-кнопкой
  «Unknown surface event: tool-call» в скрытом узле нулевой высоты; текста
  `tool-link` в `document.body.innerText` нет, `fileLinkButtons=[]`; пакет
  `ui-tool` не подключён и не вендорен. То есть «ссылки на файлы в tool results»
  на main не отображаются вовсе — это пробел паритета, не связанный с 514b7eb
  (и не предмет «одиночного клика»: кликать не по чему). При этом обычная
markdown-ссылка в тексте ассистента, которая идёт в том же ходе **после**
tool-call, кликается штатно: `post_tool_link.found=true`, после клика
`sidebarPresent=true`, `activeText="notes.md"`, `renderer="markdown"`.

Обе поверхности отсутствовали и до 514b7eb (в списке загружаемых модулей те же
14 пакетов без `ui-reference`/`ui-tool`), поэтому в скоуп фикса R0 не входят.

## 10. Evidence и ограничения

- [filelink-probe.json](../reports/2026-12-21-filelink-repro/filelink-probe.json) — main `target/debug/dshr`, полный снимок 9 сценариев;
- [filelink-probe-dist.json](../reports/2026-12-21-filelink-repro/filelink-probe-dist.json) — `dist/dshr`;
- [filelink-probe-installed-old.json](../reports/2026-12-21-filelink-repro/filelink-probe-installed-old.json) — установленный старый бинарь (включая `legacyFileViewerInfo` с `rect.x=1440`, `rightbarCol.w=0`);
- [filelink_probe.py](../reports/2026-12-21-filelink-repro/filelink_probe.py), [surface_probe.py](../reports/2026-12-21-filelink-repro/surface_probe.py);
- `screens/click-*.png` — 9 скриншотов main после одиночного клика (1440×900).

Ограничения: Chrome (CDP), не WKWebView; headless 1440×900; одна свежая сессия
на прогон; сценарии — только markdown-ссылки ассистента (остальные поверхности
см. §9). Сравнение с DSH делалось по извлечённым из `app.asar` исходникам и
собранным `lib/client.js`; установленный DSH не запускался.
