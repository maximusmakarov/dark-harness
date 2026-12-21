Русский | [English](2026-12-20-dsh-parity-requirements.en.md)

# R1. Требования паритета Dark Harness с DeepSeek Harness 0.3.0-rc.4: правая панель файлов и «/»-меню

- **Дата:** 2026-12-20 (Europe/Moscow).
- **Задача:** t2 (R1), роль `parity-analyst`, attempt 1. Зависимость: D0 (t11) —
  `docs/plans/2026-12-20-donor-refresh.md` (акцептован капитаном).
- **Статус:** спецификация готова; продуктовый код (`crates/`, `scripts/`) не менялся.
- **Журнал изменений:**
  - **2026-12-21 — RV1 F1 (решение капитана):** Office Word/PowerPoint переведён с
    P0-конвертации в PDF на **best-effort структурированный просмотр P1**
    (`.docx` — абзацы/заголовки, `.pptx` — текст, `.xlsx/.xls` — листы);
    `.doc`/`.ppt` — guidance при отсутствии провайдера; PDF-конвертация через
    LibreOffice (`office-kit`) — **P2 deferred**: в dshr нет
    office-kit/LibreOffice-провайдера. Согласованное документированное отклонение
    от эталона 0.3.0-rc.4; «P0 готово»/PASS для конвертации снято.
- **Эталон:** установленный **DeepSeek Harness 0.3.0-rc.4** (последний релиз донора;
  D0 подтвердил, что новее ничего нет), tag `dsh-v0.3.0-rc.4`, commit
  `22a53e17f6b4c38096bfa655da76c46f2f9887b3`.

Обозначения путей в ссылках:

- `A` = `/Applications/DeepSeek Harness.app/Contents/Resources/app.asar/dsh/node_modules/@deepseek-ai`
  (установленные пакеты 0.3.0-rc.4; исходники и README читаются из `app.asar`).
- `H` = `crates/server/assets/next/next.js` (официальный React-shell Dark Harness по `/`).
- `W` = `crates/web` (легаси Leptos-shell `/legacy`).
- `D` = `crates/server/assets/vendor/decisions.json`.
- Приоритеты: **P0** — обязательный паритет, без него реализация не принимается;
  **P1** — важный паритет (приёмка желательна, фиксируется как дефект, если не сделан);
  **P2** — опционально/отложено (фиксируется в отчёте, не блокирует P0).
- `MUST` = P0; `SHOULD` = P1; `MAY` = P2.

## 0. Краткое резюме для реализаций

1. Эталон — установленный DSH 0.3.0-rc.4 (D0-R1-1). Пять ключевых пакетов
   (`ui-sidebar-right`, `ui-sidebar-files`, `ui-sidebar-documentpreview`,
   `ui-input-trigger`, `ui-commands`) есть в `A`, но **не вендорены** в Dark Harness и
   ошибочно помечены `equivalent-in-shell` (`D:272,321,441,449,457`).
2. В React-shell сейчас есть только `FileViewer` в слоте `rightbar` (`H:6026-6031`),
   который грузит `/v1/workspace/file?path=` и показывает `<pre>` (`H:4571-4600`,
   `H:4641`). Нет вкладок, дерева, Markdown, изображений, PDF, HTML, Office, таблиц,
   выбора рендерера, reload/wrap, состояний. Нет `remote.workspaceFiles`, `resources`,
   `sidebarRightTabs`, `documentPreviews`, `inputTriggers`, `commandUi` (`H:4550-4560`,
   `H:4927-4931`, `H:4134-4146`).
3. Сервер умеет только `/v1/workspace/file` (одиночное чтение, 64 KiB, UTF-8 lossy,
   привязка к `state.config.workspace`) и `/v1/fs/dirs` (только каталоги) —
   `crates/server/src/fs_api.rs:75-125`, `crates/server/src/lib.rs:694-695`.
   Нет `stat/read(paged)/readBytes/list/search/changes` по Session (`A/dsh-api-workspace-files/README.md:32-37`).
4. «/»-меню в React-shell отсутствует: `ui-input-trigger` и `ui-commands` не загружаются
   (`H:4134-4146`). В легаси `/legacy` `/` открывает фильтр **пресетов**
   (plan/coding/question/orchestration), а не команд (`crates/web/src/main.rs:116-124`,
   `crates/web/src/ui/modes.rs:11-30`) — это не эталон, а старый суррогат.
5. Целевое «/»-меню 0.3.0-rc.4: при пустом запросе секции **Add** (File, Goal, Plan,
   Feedback) и **Commands** (Compact, Permission, Model, Export) в порядке usage
   (`A/dsh-client-ui-commands/src/client/presentation.ts:19-21`), затем неlisted
   команды каталога; при вводе — fuzzy-поиск без заголовков секций; клавиатура
   ↑/↓/Enter/Tab/Esc/Shift+Tab; выбор выполняет действие, а не отправляет строку
   (`A/dsh-client-ui-input-trigger/README.md:28-34`,
   `A/dsh-client-ui-commands/README.md:12,28-38`).
6. Форматы: Markdown `.md/.markdown` — **семантический рендер, не plain text**; code —
   61 язык / 115 расширений (`A/dsh-util-code-language/src/index.ts:34-91`); plain text;
   изображения PNG/JPEG/GIF/WebP/BMP/ICO/SVG; PDF; HTML; таблицы `.csv/.tsv`;
   Office — отклонение RV1 F1 от 2026-12-21: best-effort структурированный просмотр
   P1 (`.docx` абзацы/заголовки, `.pptx` текст, `.xlsx/.xls` листы), `.doc/.ppt` —
   guidance, PDF-конвертация через LibreOffice — P2 deferred (в dshr нет
   office-kit/LibreOffice-провайдера); fallback для неизвестных и unsupported для
   известных бинарных контейнеров (см. §3.5–3.13).
7. **Full access + unknown/MCP: выбран вариант A** — в
   `crates/kernels/src/lib.rs::decide_code` исход `OUTCOME_ASK_UNKNOWN` при
   `mode == MODE_DANGER_FULL` заменяется на `OUTCOME_ALLOW`. Все остальные режимы и
   предохранители (read-only/preset/path) не меняются; незарегистрированное имя
   по-прежнему падает в `ToolRegistry::execute` ошибкой `unknown tool '<name>'`
   (`crates/tools/src/registry.rs:317-323`). Обоснование и точный объём — §5.

## 1. Эталон и метод

- **Источник истины UX:** установленные пакеты `A/dsh-client-ui-sidebar-right`,
  `A/dsh-client-ui-sidebar-files`, `A/dsh-client-ui-sidebar-documentpreview`,
  `A/dsh-client-ui-input-trigger`, `A/dsh-client-ui-commands` (src + README, 0.3.0-rc.4),
  а также их прямые зависимости из того же app.asar (`A/dsh-util-code-language`,
  `A/dsh-api-workspace-files`, `A/dsh-util-workspace-path`, `A/dsh-commands`,
  `A/dsh-client-ui-conversation`, `A/dsh-client-ui-chat` и др.).
- **Delta-требования D0 (обязательны):** §6 ниже и
  `docs/plans/2026-12-20-donor-refresh.md` §5–§7. В частности: `ui-sidebar-files`,
  `ui-input-trigger`, `ui-commands` **побайтно не изменились** относительно
  0.2.3-alpha.4 — «нового дизайна» этих поверхностей нет; `ui-sidebar-right` получил
  аддитивные fullscreen-методы; `ui-sidebar-documentpreview` — опциональный
  `newFilePreview` (по умолчанию `false`) и новый `scrollportRef`; `ui-layout` —
  persist ширин; `ui-primitives` — DropZone/иконки/HoverCard; `ui-theme` не менялся.
- **Вспомогательно:** sparse-клон `reference/dsh-desktop/deepseek-harness` теперь на
  `22a53e1` (0.3.0-rc.4), но содержит только 5 UI-пакетов R1 в sparse-наборе;
  `reference/dsh-desktop/upstream.json` к эталону не относится.
- **Запрещено как доказательство:** `D:272-278,321-327,441-465` (статус
  `equivalent-in-shell`), `crates/server/assets/vendor/reference-ui-packages.txt`
  (67 пакетов 0.2.3-alpha.4), `docs/PARITY.md:12`. Это устаревшие данные (D0-R1-10).
- D0 delta обязана попасть в объём: D0-R1-1…10 перечислены в §6 и учтены в §3–§5.

## 2. Текущее состояние Dark Harness (сверка на 2026-12-20)

### 2.1. React-shell `/` (`crates/server/assets/next/next.js`)

| Факт | Строки |
|---|---|
| Загружаются 12 shell-пакетов: slots, renderer, theme, shortcuts, responsive, session, layout, context-menu, sidebar, workspace, conversation, chat. `ui-sidebar-right`, `ui-sidebar-files`, `ui-sidebar-documentpreview`, `ui-input-trigger`, `ui-commands` в списке отсутствуют | `H:4134-4146` |
| `remote` = `{$host, directoryPicker, session:{}}`; `relay.session` пуст; нет `remote.workspaceFiles`, `remote.commands`, `remote.models` | `H:4550-4556` |
| `sidebarRight` — заглушка: `openContent: no-op`, `openResource: openFileResource`, `openTab: no-op`; нет `sidebarRightTabs`, `documentPreviews`, `inputTriggers`, `commandUi`, `resources` | `H:4927-4931` |
| `openFileResource(address)` принимает только `dsh-resource://file/session/<id>/<...>`, декодирует путь целиком и **игнорирует sessionId**; грузит `/v1/workspace/file?path=` | `H:4571-4600` |
| `FileViewer` — один глобальный `nextLive`, не per-session; рисует заголовок + кнопку × и один `<pre>`; состояния только loading/error/truncated; ни вкладок, ни wrap, ни рендереров | `H:4569`, `H:4602-4665` (в частности `H:4641`) |
| `FileViewer` зарегистрирован в корневой слот `rightbar` как `dshr-file-viewer` | `H:6026-6031` |
| В composer-слое регистрируются только `conversation.input.permission` (AccessControls), картинки и directory flow; `/`-меню/команд нет | `H:6057-6087` |
| В `crates/server/assets/runtime/vendor-ui-loader.js`+`crates/server/src/plugin_web.rs:517-557` shell-тир содержит 12 базовых + 24 «feature» пакета, но не пять R1-пакетов | `crates/server/src/plugin_web.rs:519-557` |

### 2.2. Сервер

| Факт | Строки |
|---|---|
| Маршруты файлов: только `GET /v1/workspace/file` и `GET /v1/fs/dirs` | `crates/server/src/lib.rs:694-695` |
| `/v1/workspace/file`: `authorize`; путь абсолютный или от `state.config.workspace`; canonicalize; require `starts_with(root)`; только файл; лимит **64 KiB**; `String::from_utf8_lossy` (битые байты → U+FFFD); ответ `{path, content, truncated}`; **нет sessionId, нет offset/limit, нет bytes, нет версии/stat** | `crates/server/src/fs_api.rs:75-125` |
| `/v1/fs/dirs`: immediate subdirectories, только loopback, до 500, каталоги только (файлы пропускаются) | `crates/server/src/fs_api.rs:17-72` |
| `cwd` сессии хранится в `session.header.cwd` и отдаётся в snapshot | `crates/server/src/sessions_api.rs:404`; `crates/server/src/sessions_api.rs:41-60` |
| Нет `remote.workspaceFiles`/эндпоинтов `stat/read/readBytes/list/search/changes` (поиск по `crates/server/src`, `H`, `W` не находит) | подтверждено grep (`workspaceFiles`, `workspace/files`) |

Эталонный контракт, которому нужно соответствовать (или эквивалентно реализовать),
описан в `A/dsh-api-workspace-files/README.md:32-37,41-70,89-97`:
`remote.workspaceFiles.read(sessionId, path, range, signal)`,
`stat(sessionId, path, signal)`, `readBytes(sessionId, path, options, signal)`,
`list(sessionId, path, signal)`, `search(sessionId, request, signal)`,
`changes(sessionId, path, signal)`; все — с Session identity; путь абсолютный или
относительный к workspace root этой сессии; `read` — страницы строк (по умолчанию
`maxLines=5000`, max page 2 MiB), `readBytes` без `range` — полный файл ≤32 MiB
(иначе `too-large`, не обрезка); `list` ≤2000 entries + `truncated`; ошибки
`workspace-file/not-found|not-text|too-large|not-regular-file|outside-workspace|
not-directory|search-failed|watch-unsupported|...` (`A/dsh-api-workspace-files/README.md:72-91`).

### 2.3. Легаси `/legacy` (`crates/web`)

- `openFile` owner-callback (из чата/плагина) → `panels::open_file` →
  `GET /v1/workspace/file?path=` → `<dialog open class="inspector"><pre class="file-content">`
  (`crates/web/src/panels.rs:27-96`, `crates/web/src/shell_overlays.rs:11-30`,
  `crates/web/src/main.rs:1022-1025`).
- Дерево workspace в легаси — это выбор каталогов через `/v1/fs/dirs`
  (`crates/web/src/workspace_tree.rs:31-150`), не файловый браузер.
- `/` в композере легаси показывает меню **пресетов** по `slash_query`:
  `strip_prefix('/')`, без пробела, фильтр `preset_options` по `plan|coding|question|orchestration`;
  ArrowUp/Down/Escape/Enter только выбирает preset и звонит `save_permission`
  (`crates/web/src/main.rs:116-131`, `crates/web/src/ui/modes.rs:11-30`,
  `crates/web/src/ui/composer.rs:250-290`, `crates/web/src/chat_area.rs:60`).
- Вывод: `/legacy` — не эталон паритета; требования ниже относятся к `/` (React-shell).
  Легаси ломать не требуется, но и считать его выполнение паритетом нельзя.

### 2.4. Реестр вендора

- `D` — 40 `vendored` (38 `ui-*` + `cordis` 4.2.0-alpha.3 + `zod`), 29 `missing`
  (28 `equivalent-in-shell`, 1 `external-boundary`); reference-блок всё ещё
  `0.2.3-alpha.4` (`D:3-8`).
- Пять поверхностей R1 — в `missing`:
  `commands` (`D:272-278`), `input-trigger` (`D:321-327`),
  `sidebar-documentpreview` (`D:441-447`), `sidebar-files` (`D:449-455`),
  `sidebar-right` (`D:457-463`) — все `status: equivalent-in-shell`.
  Это ложная эквивалентность: `ui-commands`/`ui-input-trigger` не загружены (H:4134-4146),
  а `FileViewer` в `rightbar` не реализует ни вкладки/дерево, ни рендереры
  (H:4602-4665).
- Вендорные версии — 0.2.3-alpha.4 (`D:20-...`; `A/dsh-client-ui-*` — 0.3.0-rc.4).

## 3. Область A — открытие файла в правой боковой панели и все форматы

### 3.1. Матрица A: оригинал → Dark Harness → разрыв → требование → критерий приёмки

| ID | Оригинал 0.3.0-rc.4 (файл:строка) | Dark Harness сейчас | Разрыв | Требование | Критерий приёмки |
|---|---|---|---|---|---|
| A-01 | File address: `dsh-resource://file/session/<sessionId>/<encoded path>`; `fileAddressFor`; сессионный scope; `absolute` не claim'ится text-типом | `H:4572` — regex только `session`, `decodeURIComponent` всего хвоста, sessionId игнорируется | адрес неполный, нет per-session | **P0.** Строить/разбирать адрес по `A/dsh-util-workspace-path/src/file-address.ts:42-110`: компонентное кодирование каждого сегмента ( `:` literal для диска), декодирование по сегментам, принимать только session-scope в text-типе; путь абсолютный/относительный, `/` и `\` нормализуются | e2e: файл с пробелом/`#`/`?`/кириллицей/`:` открывается; два файла с одинаковым именем в разных каталогах — две вкладки; `absolute` адрес не открывается text-типом; unit на `parseFileAddress`/`fileAddressFor` |
| A-02 | Клик по файлу в дереве: `FileNavigator` строит `fileAddressFor(sessionId, root, entry.path)` и вызывает `onOpen`; на странице files — `tab.actions.openResource(address,{paneId:panel.id})`; в навигаторе у preview — `openResource(...,{replaceTab:true})` | дерева файлов нет (легаси `/v1/fs/dirs` только каталоги, `crates/web/src/workspace_tree.rs:31-150`); в React-shell нет `sidebar.files.navigator`/`files` kind | нет входа из дерева | **P0.** Клик по файлу в дереве открывает его в правой панели (новая вкладка в активной docked-панели; рядом с preview — заменяет текущую вкладку preview, `replaceTab:true`); двойной/повторный клик фокусирует существующую вкладку | e2e: раскрытие каталога → клик по `.md`/`.png`/`.pdf`/`.xlsx` открывает вкладку справа, заголовок = basename, вкладка активна; повторный клик не плодит вкладки; из preview дерево заменяет preview-вкладку |
| A-03 | Клик по файловой ссылке из чата: `ui-chat` `openFile(path,{line})`: `fileAddressFor(sessionId, sessionDirectory, path)` → `openResource(url[,{params:{line}}])` (`A/dsh-client-ui-chat/src/client/apply.ts:285-300`); `ui-reference` — `@`-ссылки → `openResource` (`A/dsh-client-ui-reference/src/client/index.ts:86,191`) | shim `openResource` есть (`H:4927-4931`), но ведёт в одноразовый `<pre>` FileViewer; строка (`params.line`) игнорируется | ссылка открывается не там и не так | **P0.** Ссылки чата/`@`-упоминания/relative path открывают тот же ресурс в правой панели; `line` передаётся как `params.line` (не часть адреса); после открытия тот же таб при повторном открытии получает новый revision и показывает строку | e2e: клик по файловой ссылке в ответе чата открывает правую панель; ссылка с `:line` открывает Code/Plain text и подсвечивает строку (band 0.6s + fade 1.4s); повторный клик с другой строкой перемещает подсветку |
| A-04 | Правая панель: один правый Sidebar на сессию, два presentation (`push` default / `fullscreen`), auto-fullscreen <768px; без header-строки; tab-strip с крестиками, add-guide, split, panel controls | `FileViewer` — один глобальный view в слоте `rightbar` с собственной header-строкой и × (`H:4602-4665`), не на сессию | нет вкладок/панели/состояний | **P0.** Правая панель как в оригинале: одна колонка на сессию, expanded/collapsed, `push`/`fullscreen`, auto-fullscreen при узком окне (<768px), верхняя полоса вкладок с close-кнопками, add-guide; активная вкладка хранится per-session; скрытие/закрытие не теряет состояние других сессий | e2e/визуально: ≥2 вкладки, переключение, close чипа; закрытие последней обычной вкладки сворачивает колонку; guide — единственная docked-вкладка и не закрывается; <768px открытие уходит в fullscreen; повторное открытие окна не возвращает закрытую панель |
| A-05 | `ctx.sidebarRight`: `openResource/openTab/openContent`, дедуп по (kind, contentId), `revealIfOpened:false`, `preferNewPane`, `replaceTab`, `destination:'sidebar'\|'float'`, `close/hide/focus/split/float/dock`, `isExpanded/toggleExpanded`, fullscreen API `isFullscreen/enterFullscreen/exitFullscreen` (`A/dsh-client-ui-sidebar-right/README.md:95-107`, `src/client/service.ts:294-298,654-669,804-809`) | нет `ctx.sidebarRight` API: заглушка из трёх методов (`H:4927-4931`) | нет контроллера/API вкладок | **P0.** Реализовать минимум: `openResource`, `openTab`, `close`, `isExpanded`/`toggleExpanded` + fullscreen-методы; дедуп и reveal; закрытие/фокус/вкладки; аддитивно `isFullscreen/enterFullscreen/exitFullscreen`; `toggleFullscreen` делегирует им | unit/e2e: два открытия одного адреса фокусируют одну вкладку и шлют новый revision; закрытие вкладки очищает её состояние; fullscreen вкл/выкл (wide + narrow auto); `isFullscreen` false для collapsed/docked |
| A-06 | Состояние вкладок: `localStorage['dsh.sidebar-right.v1.<sessionId>']` — layout/tab ids/selection/ratios/floats/presentation (`A/dsh-client-ui-sidebar-right/README.md:76`); ширины колонок — `localStorage['dsh.layout.widths']` (`A/dsh-client-ui-layout/README.md:65`, `src/client/stores.ts:14,191-207`); fullscreen API — D0 | ничего не сохраняется; `fileViewer` один глобальный `nextLive` (`H:4569`) | нет персистентности/сессий | **P1.** Восстанавливать layout/вкладки per-session из storage (минимум: активные вкладки/выбор); ширины колонок сохранять в `dsh.layout.widths` с clamp (sidebar 264–420 default 280; rightbar min 300, ≤70%, первый дефолт 45% не сохраняется); drag без движения — no-op | reload страницы восстанавливает вкладки и ширины; переключение сессий независимо; unit на restore/clamp/no-op drag |
| A-07 | Реестр типов `ctx.sidebarRightTabs.register({id,kind,patterns,priority,canOpen,title,guide,keepMounted})`; определение text-типа: id `@deepseek-ai/dsh-client-ui-sidebar-documentpreview`, kind `text`, pattern `dsh-resource://file/[\s\S]+`, priority `fallback`, canOpen — только session (`A/dsh-client-ui-sidebar-documentpreview/src/client/definition.ts:7-50`) | реестра нет | нет типов вкладок | **P0.** Ввести реестр типов вкладок (или эквивалент): `text`-тип (documentpreview) claim'ит session file адреса в fallback-полосе; внешние типы (extension) и более длинные суффиксы имеют приоритет; kind `files` — отдельная страница (`A/dsh-client-ui-sidebar-files/src/client/definition.tsx:27-44`) | unit: `candidates(address)` возвращает extension > builtin > fallback, затем длинный суффикс, затем регистрация; `canOpen` отклоняет absolute; `files` kind открывается без адреса |
| A-08 | Документ-рендереры по расширению: Markdown `.md/.markdown` (builtin, text-pages, wrap=false); Code `CODE_HIGHLIGHT_EXTENSIONS` (builtin, text-pages, wrap=true, sourceLines=true); plain text (extensions=[], text-pages, wrap=true, sourceLines=true); Image PNG/JPG/JPEG/GIF/WebP/BMP/ICO/SVG (builtin, bytes-complete); PDF; HTML `.html/.htm`; Office — RV1 F1: `.docx/.pptx/.xlsx/.xls` best-effort structured P1, `.doc/.ppt` guidance, PDF-конвертация P2 deferred (см. §3.11/§3.12, изменение 2026-12-21); Excel `.csv/.tsv` (см. §3.5–3.13) | всё показывается как plain text в `<pre>` (`H:4641`); исключение — `truncated`-суффикс | нет рендереров | **P0** для Markdown/Code/Plain/Image/PDF/HTML/Excel `.csv/.tsv`; **P1** для Office best-effort structured (docx/pptx/xlsx/xls; официальная PDF-конвертация — **P2 deferred**, §3.11); выбор рендерера/кандидаты — по `A/dsh-client-ui-sidebar-documentpreview/src/client/document/registry.ts:13-78` и `TextPreview.tsx:92-110` | e2e/fixtures: каждый P0-формат открывается своим рендерером (не `<pre>`); Markdown визуально отрендерен; P1 Office: `.docx` абзацы/заголовки, `.pptx` текст, `.xlsx/.xls` листы; `.doc/.ppt` — guidance; таблица форматов из §3.5 подтверждена скриншотами/селектором `[data-document-preview]` |
| A-09 | Кандидаты и выбор: `matchingDocumentPreviews` сортирует (rank extension/builtin, длинный суффикс, регистрация); если есть binaryExtension-совпадение — только matched (plain-text не предлагается); если matched пусто и суффикс в unviewable — пусто; иначе matched + plain-text fallback (`TextPreview.tsx:92-110`, `document/registry.ts:44-58`, `document/unviewable.ts`) | нет | нет выбора/fallback | **P0.** Кандидаты и дефолт как в оригинале; `Plain text` добавляется только для text-compatible; dropdown показывается только при >1 кандидате; выбранный рендерер держится, пока доступен; при смене рендерера состояние чтения сбрасывается/перечитывается | unit/e2e: `.md` → [Markdown, Code, Plain text]; `.png` → только Image (без Plain text); `.svg` → Image, Code?, Plain text; `.csv` → Excel, Code, Plain text; `.xlsx` → Office (spreadsheet) без Plain text; `.unknown` → Plain text; `.zip` → unsupported; смена рендерера в меню работает и сохраняется на вкладке |
| A-10 | Кнопки шапки preview: viewer dropdown (`aria-label` Open with / title текущего), wrap (только при `selected.wrap===true`, `aria-pressed`, start on), document action slot, reload (manual, shortcut-bound), скрытый auto-refresh toggle (по умолчанию on) (`TextPreview.tsx:359-424`, `A/dsh-client-ui-sidebar-documentpreview/README.md:36,62,68,70`) | ни одной кнопки, кроме × (`H:4602-4630`) | нет управления | **P0.** Кнопки: выбор рендерера (если >1), wrap (если рендерер wrap), Reload; reload перечитывает только текущий preview, сохраняет scroll; автообновление по изменению файла включено по умолчанию (можно оставить скрытым); показ changed-banner + Reload now | e2e: кнопка Reload перечитывает изменённый файл; wrap переключает перенос (aria-pressed); dropdown меняет рендерер; для Markdown wrap-кнопки нет (wrap=false); для Code/Plain text есть |
| A-11 | `wrap`: по умолчанию включён; переключается per-tab; при смене wrap снимается line-mark; `aria-label`, `aria-pressed`; Code/plain text wrap, Markdown/PDF/HTML/Image/Office/Excel — нет (`TextPreview.tsx:377-397`, `markdown/index.ts:17`, `code/index.ts:21`, `text/index.ts:16`) | нет | — | **P0.** wrap только у Code/Plain text, стартует `on`; кнопка с aria-pressed; при переключении текст переносится; для остальных рендереров кнопки нет | e2e: длинная строка в .txt/.rs переносится при on и даёт горизонтальный скролл при off; у .md кнопки wrap нет |
| A-12 | Заголовок preview: absolute path (Host), иначе requested path; `PathLabel` — директории subdued, хвост с left-edge fade, hover показывает полный путь; title вкладки — декодированный basename (`A/dsh-client-ui-sidebar-documentpreview/README.md:36`, `A/dsh-client-ui-sidebar-documentpreview/src/client/definition.ts:30-50`) | заголовок = `title` (basename), без пути; `×` только | неполный заголовок | **P1.** Заголовок вкладки — basename; в header preview — путь (с fade/тултипом); кнопка Close в чипе вкладки (P0 — закрытие должно быть доступно) | e2e: вкладка подписана именем файла; header показывает путь; hover — полный путь; закрытие чипом |
| A-13 | Loading: первые чтения и подготовка рендерера (включая Office structured P1) — centered 28px `StateDot` + текст «Rendering document...» (локализуемый), reduced-motion; доп. страницы — компактный inline spinner; initial state text preview может показывать resource unavailable (`A/dsh-client-ui-sidebar-documentpreview/README.md:70`, `TextPreview.tsx:280-320`) | только текст «Loading…» в `<pre>` (`H:4650-4660`) | нет состояний | **P0.** До первого контента — индикатор загрузки (spinner/StateDot + локализованный текст), доступное имя; при подгрузке следующей страницы — inline spinner + Load more; ошибка метаданных при наличии контента — banner, не очищающий контент | e2e: медленный/большой файл → индикатор; «Load more» появляется, пока не EOF; контент не пропадает при последующей ошибке |
| A-14 | Ошибки чтения: `failureLine` коды `workspace-file/not-found`, `too-large` (с лимитом), `not-text`, `not-regular-file`, иначе `error.unavailable`; пустое состояние: icon + line + recourse (`open` → unpreviewable slot; `retry`; `none`); при уже загруженном контенте — строка ошибки + retry; клик по reload — повтор | `Failed: HTTP N` в `<pre>`; нет типизированных ошибок (`H:4588-4598`) | нет error UX | **P0.** Для каждой ошибки — понятная локализованная строка; Retry там, где возможен; для `not-text`/`too-large` — empty state с `unpreviewable` (кнопка Open in app/внешний open опционально); метаданные-ошибки не стирают загруженный контент; нерегулярный файл/каталог — explanation; каталог workspace — handoff на files-страницу (`README.md:36,60-62`, `failure-line.ts:20-80`) | e2e: отсутствующий файл → not-found; каталог → handoff/open; >maxFileBytes → too-large; NUL/неUTF8 → not-text с Open; retry после восстановления сервера |
| A-15 | Unsupported: известный бинарный контейнер без рендерера (список `document/unviewable.ts:8-30`: mp4…, zip…, odt/ods/odp, exe/dll/so/dylib/bin/o/class/pyc/wasm, ttf/otf/woff/woff2/eot, dmg/iso/img/sqlite/db, psd/ai/sketch/tiff/tif/heic/heif/avif) → **без чтения** файла: иконка типа, путь, сообщение unsupported, слот `sidebar.right.tab.document.unpreviewable`; нет viewer control; plain text не предлагается | для бинарных файлов делает UTF-8 lossy-чтение 64 KiB и показывает мусор | нет unsupported | **P0.** Список известных бинарных контейнеров → unsupported empty state без read; неизвестный суффикс → plain text с UTF-8/NUL-проверкой; `not-text` на текстовом рендерере → ошибка с Open; SVG не является бинарным и предлагает plain text (`document/unviewable.ts`, `TextPreview.tsx:286-300`, `README.md:152`); известные Office-форматы — по §3.11/§3.12 (P1 structured / guidance), не plain text и не безымянный unsupported | e2e: `.zip`, `.mp4`, `.woff2`, `.dmg` → unsupported, сеть не читает файл; `.bin` с NUL → not-text; `.foo` текстовый → plain text; `.svg` → image; `.key` текстовый → plain text (не в unviewable) |
| A-16 | Paged text: страницы по строкам через `remote.workspaceFiles.read(sessionId, path, {offset}, signal)`; scroll к концу или Load more → следующая; `eof`; новая версия > page1 перезапускает с начала; более поздняя ошибка сохраняет контент | один запрос `/v1/workspace/file`; обрезка 64 KiB без пагинации | нет paged-чтения | **P0.** Для text-pages рендереров (Markdown/Code/Plain text) — постраничное чтение; «Load more»/скролл до конца; ошибка после контента не стирает его; новая версия сбрасывает на начало; для bytes-complete — полный файл (лимит ≤32 MiB), превышение → too-large | e2e: файл > страницы → Load more/EOF; изменение файла → reload с начала; >32 MiB PDF/изображение → too-large (не обрезка) |
| A-17 | Byte-complete: PDF, HTML, изображения, таблицы `.csv/.tsv` и `.xlsx/.xls` (Office→spreadsheet, P1 structured) — `readBytes(sessionId,path,{baseFile?},signal)` полными байтами; ошибки carrier/неклассифицированные — Retry | нет | нет bytes API | **P0.** Сервер/адаптер отдаёт полные байты (Uint8Array) для этих форматов; лимит `maxFileBytes` (32 MiB) → too-large; baseFile (для HTML relative assets / Markdown images) — P1 | e2e: PDF/PNG/HTML/xlsx открываются; файл >32 MiB → too-large; HTML с относительным css/js (P1) подгружается |
| A-18 | `newFilePreview` (D0): конфиг `newFilePreview` default `false`; переключатель «Enable new file preview» в General settings (`settings.general.group.display.item`, id `new-file-preview`, order 35); при on — read-only CodeMirror 6 вместо Code body; Find in file primary+F (Cmd/Ctrl+F), поиск по загруженному префиксу, regex/case/word, панель, до 100000 совпадений; новый чанк `client.source-preview.js`, deps `@codemirror/*`, peer `dsh-client-ui-shortcuts` (`A/dsh-client-ui-sidebar-documentpreview/README.md:72-74,159-163`, `src/index.ts:11,23`, `src/client/source/index.ts`) | нет | нет | **P2 (opt-in, default off).** Не обязателен для базового паритета; если включать — только с default off и полным объёмом: CodeMirror 6 read-only, Mod+F поиск, настройка; при выкл. Code-рендер ведёт себя как штатный; не ломать базовый Code | unit/e2e: default-настройка выключена; при выкл. Code-тело — штатное; при вкл. — editor + поиск по Mod+F, Enter/Shift+Enter, Esc возвращает фокус; явно зафиксировать ограничения (reload сбрасывает поиск; regex может подвиснуть) |
| A-19 | `DocumentPreviewProps.scrollportRef: (el, navigation?: DocumentScrollNavigation) => void`, `DocumentScrollNavigation {revealLine, restoreScroll}` — для виртуализированных/CodeMirror рендереров; DOM-рендереры работают без второго аргумента (`A/dsh-client-ui-sidebar-documentpreview/src/client/document/contract.ts:43-58`, `TextPreview.tsx:131-160`) | нет | нет контракта | **P1.** Если рендерер сам управляет скроллом (CodeMirror/виртуализация) — поддержать необязательный второй аргумент; обычный DOM-скролл — как раньше | unit: line-navigation вызывает revealLine для owned-скролла и DOM-прокрутку для обычного; restoreScroll при remount |
| A-20 | Source line navigation: `openResource(address,{params:{line}})` (1-based) — текст-страницы грузятся до строки/EOF; plain/code объявляют `sourceLines:true`, Markdown — нет; Code прокручивает к строке и подсвечивает band (0.6s + 1.4s fade), wrap/смена размера снимает band; byte-рендеры игнорируют; тот же файл без `revealIfOpened:false` фокусирует вкладку и шлёт новый revision (`README.md:136`) | params игнорируются (`H:4572-4575`) | нет line-navigation | **P1.** Поддержать `params.line` для Code/Plain text: догрузить страницы, прокрутить, подсветить band; повторное открытие с новой строкой — новый revision; Markdown/bytes не двигаются | e2e: ссылка на строку 400 в .rs → прокрутка и band; на .md → без движения; повторный клик на другую строку — переезд |
| A-21 | Навигатор files: `sidebar.files.navigator` (Factory) рядом с preview; по умолчанию скрыт; toggle в header preview (`sidebar.files.navigator.toggle`); ширина 260px (clamp 180..row-336/120), в узком (<768px) — fill/overlay; Escape закрывает навигатор; файл-навигатор показывает дерево, текущий файл помечает `aria-current`, разворачивает предков и скроллит к нему (`A/dsh-client-ui-sidebar-files/README.md:44-54`, `FileNavigator.tsx`) | нет | нет навигатора | **P1.** Дерево рядом с preview: toggle в шапке, скрыто по умолчанию, ширина/переключение, текущий файл `aria-current`, авто-раскрытие; на узком — fill; Escape — закрыть (если не перехвачен рендерером) | e2e: открыть файл вне корня дерева → предки раскрыты, файл видим; toggle показывает/скрывает; список файлов обновляется |
| A-22 | Страница `files` (kind `files`): guide-карточка, дерево на всю страницу, header path, reload, поиск, `sidebar.right.tab.files.actions`; команда `workspace.files` (Desktop Mod+P; Linux Web по умолчанию не привязана) — фокус в поиск/открыть страницу (`sidebar-files/README.md:30-37,78-88`) | нет | нет files-страницы | **P2.** Полная страница files + поиск `workspaceFiles.search` (name/path, hidden, gitignore, excludedPaths) — можно отложить; минимум P1 — навигатор рядом с preview (A-21) | при реализации: e2e поиск, hidden-eye, настройки правил; при отказе — запись в отчёте «deferred P2» |
| A-23 | Автообновление/изменение файла: Resource watcher `changes` → при изменении файла версия меняется; `changed` banner + Reload now; autoRefresh default on; reload сохраняет scroll; «changed» не стирает контент (`README.md:59-62`, `TextPreview.tsx:325-360`) | нет | нет | **P1.** Реализовать проверку версии/оповещение об изменении (минимум при reload/по фокусу — `stat`+перечитывание; полноценный watch — P2); показывать changed banner/Reload now; reload сохраняет scroll | e2e: внешнее изменение открытого файла → banner/changed (или автообновление); Reload обновляет контент, scroll остаётся |

### 3.2. Адресация файла (обязательно к реализации)

1. **Формат:** `dsh-resource://file/session/<sessionId>/<path>`. `<path>` —
   абсолютный или относительный к workspace root сессии, `/`-разделённый; сегменты
   компонентно кодируются (`encodeURIComponent`, `:` остаётся как есть для `C:`),
   `#`, `?`, пробел кодируются; `sessionId` кодируется как сегмент
   (`A/dsh-util-workspace-path/src/file-address.ts:42-70`).
2. **Построение:** `fileAddressFor(sessionId, cwd, path)` — абсолютный путь
   сохраняется, относительный присоединяется к `cwd` (если известен) и
   нормализуется (`A/dsh-util-workspace-path/src/index.ts:130-143`). Для файлов из
   дерева `sidebar-files` использует `fileAddressFor(sessionId, tree.root, entry.path)`
   (`A/dsh-client-ui-sidebar-files/src/client/FileNavigator.tsx:382-383`).
3. **Разбор:** `parseFileAddress` возвращает `{scope:'session', sessionId, path}`;
   `absolute`-scope не принимается text-типом (`A/dsh-client-ui-sidebar-documentpreview/src/client/definition.ts:22-50`, `A/dsh-client-ui-sidebar-documentpreview/src/client/rpc.ts:67-72`).
   Декодировать **по сегментам**, не одним `decodeURIComponent` всего хвоста
   (иначе `%2F`/`%23` ломают границы).
4. **Чтение:** sessionId из адреса ведёт к workspace root конкретной сессии; путь
   передаётся в Host без изменений (Host сам резолвит, включая `.`/`..`) —
   `A/dsh-api-workspace-files/README.md:28,41-49,93-105`; `hostFileOf(address)`
   (`A/dsh-client-ui-sidebar-documentpreview/src/client/rpc.ts:67-72`).
5. **Identity вкладки:** весь адрес — contentId; два файла с одинаковым именем в
   разных каталогах/сессиях — разные вкладки; title — декодированный basename
   (`definition.ts:30-50`).

### 3.3. Источники открытия и контекст (клик, ссылки)

| Источник | Как вызывается в оригинале | Требование Dark Harness |
|---|---|---|
| Дерево файлов | `FileNavigator` → `onOpen(fileAddressFor(...))` → `FilesBody`/`TextPreview` → `tab.actions.openResource(address, …{replaceTab:true})` (`A/dsh-client-ui-sidebar-files/src/client/FileNavigator.tsx:382-383`, `FilesBody.tsx:49-50`, `README.md:50`) | **P0** (A-02): клик открывает вкладку в правой панели; рядом с preview — заменяет preview; на странице files — в текущую/указанную pane |
| Файловая ссылка в чате/ответе | `ui-chat.openFile(path,{line})` → `fileAddressFor(sessionId, sessionDirectory, path)` → `ctx.sidebarRight.openResource(url[,{params:{line}}])` (`A/dsh-client-ui-chat/src/client/apply.ts:285-300`) | **P0** (A-03): работает в React-shell через реальный `ctx.sidebarRight` (не no-op) |
| `@`-упоминание | `ui-reference`: `ctx.sidebarRight.openResource(fileAddressFor(sessionId, sessionDirectory, path))` (`A/dsh-client-ui-reference/src/client/index.ts:86,191`) | **P1**: клик по chip/@-ссылке открывает файл в правой панели |
| Tool row / line reference | `openResource(fileAddress, { params: { line } })` (`sidebar-right/README.md:95`) | **P1** (A-20) |
| Каталог из documentpreview | `tab.actions.openTab('files', { params: { path }, replaceTab: true })` (`documentpreview/README.md:36`) | **P1**: переход к files-странице с раскрытием папки; без files-страницы — объяснение |
| Команда `workspace.files` | Mod+P (Desktop default) / platform defaults; Linux Web unbound (`sidebar-files/README.md:30`) | **P2** (A-22) |

### 3.4. Правая панель, вкладки, закрытие (оригинал → требование)

- Один `rightbar` на сессию, presentations: `push` (default; панель занимает место,
  разговор сжимается) и `fullscreen` (покрывает viewport, сохраняя wide-screen
  колонки); `<768px` открытие автоматически fullscreen; расширение окна не
  переоткрывает закрытую панель (`sidebar-right/README.md:39-50`).
- Вкладки: полоса вкладок — вся верхняя кромка панели (нет отдельной header-строки);
  вкладка = чип с заголовком и (где можно) close-кнопкой; add-контрол (guide),
  split-контрол, в top-right pane — presentation switch и collapse
  (`README.md:52`). Закрытие: `close(tabId)`, `hide(tabId)`, middle-click;
  контекстное меню: Close/Close others/Close right (`README.md:118,138`).
- Единственная docked-вкладка guide не закрывается; любая другая одиночная вкладка
  закрывается вместе с колонкой; повторное раскрытие сеет default-страницу
  (`README.md:72-74`).
- Дедуп: openResource уже открытого (kind, contentId) фокусирует существующую вкладку
  и шлёт новый revision (если `revealIfOpened !== false`); glow ~600ms для уже
  видимой вкладки (`README.md:95,105`). `replaceTab` заменяет указанную вкладку
  (закрывает её, вызывает close-handler) (`README.md:101`).
- `keepMounted`, `tab.actions` (`openResource`, `openTab`, `close`, `bindCommands`),
  close-handlers, `tab.signal` abort при закрытии/выгрузке плагина
  (`README.md:112-118`).
- **P0:** вкладки/закрытие/дедуп/активный таб/правая панель + guide
  (или эквивалент), закрытие с клавиатуры/кнопки, восстановление фокуса;
  **P1:** split на 2 pane, floating panels, context menu Close others/right, glow.
- **P1 (D0):** `isFullscreen()/enterFullscreen()/exitFullscreen()` и `toggleFullscreen`
  (`README.md:105`, `service.ts:294-298,654-669,804-809`); полный D0-пункт — §6.

### 3.5. Все поддерживаемые форматы и рендереры (0.3.0-rc.4)

Метаданные рендереров — `A/dsh-client-ui-sidebar-documentpreview/src/client/*/index.ts`
(регистрация: `src/client/index.ts:139-147`). Параметры: `priority: builtin`;
`loading`: `text-pages` (постраничный UTF-8 текст), `bytes-complete` (полные байты),
`renderer` (собственная загрузка, Office). `wrap`/`sourceLines` — как в таблице.

| Формат | Расширения | Рендерер (id) | Loading | wrap | sourceLines | Обязательный объём паритета |
|---|---|---|---|---|---|---|
| Markdown | `md`, `markdown` | `…/markdown` (`markdown/index.ts:16-19`), builtin | text-pages | нет | нет | **P0:** семантический Markdown-рендер (не plain text): заголовки, абзацы, inline emphasis/strong/strike, списки, цитаты, ссылки, code spans, fenced code с подсветкой/кнопкой копирования, таблицы GFM, task lists, изображения (внешние). **P1:** локальные картинки через `/api/file`-эквивалент, footnotes. **P2:** YAML frontmatter как key/value список, TeX math (`A/dsh-client-ui-primitives/src/client/markdown/parse.ts:21-46`, `MarkdownBody.tsx:38-59`) |
| Code | 115 суффиксов / 61 язык `CODE_HIGHLIGHT_EXTENSIONS` (`A/dsh-util-code-language/src/index.ts:34-91`) — полный список ниже | `…/code` (`code/index.ts:12-23`), builtin | text-pages | да | да | **P0:** моноширинный code-view с нумерацией строк, язык-лейбл, кнопка copy (текст без номеров), подсветка синтаксиса для известных языков; неизвестный язык → plain source; **P2:** новая CodeMirror-реализация (A-18) |
| Plain text | `[]` (fallback-опция для text-compatible; default для неизвестных текстовых расширений) | `…/text` (`text/index.ts:10-25`), builtin | text-pages | да | да | **P0:** обычный текст с line numbers / line navigation, UTF-8/NUL-проверка; используется как fallback и как пункт viewer-меню для не-бинарных источников; **P1:** scroll/Load more |
| Изображения | `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `ico`, `svg` (`image/index.ts:16-21`); бинарные: все кроме `svg` (`image/index.ts:9-11`) | `…/image`, builtin | bytes-complete | нет | нет | **P0:** отображение в панели (fit width по умолчанию, без увеличения меньше панели; hover-zoom controls — P1): PNG/JPEG/GIF/WebP/BMP/ICO/SVG; SVG через Blob URL в `<img>`, **не** в DOM/iframe; для PNG…ICO plain-text не предлагать; для SVG — предлагать; alt/ошибка загрузки; **P1:** zoom 25–400% + pan, анимации |
| PDF | `pdf` (`pdf/index.ts:20-24`), binary | `…/pdf`, builtin | bytes-complete | нет | нет | **P0:** показ страниц PDF (ленивая загрузка рядом с viewport), fit width, страницы вертикально, скролл; **P1:** zoom 25–400% (Fit width, 25/50/100/150/200%), selectable text, lazy chunk `client.pdf.js`, page placeholders; **P2:** поиск/копирование всех деталей |
| HTML | `html`, `htm` (`html/index.ts:19-21`); plain-text fallback разрешён | `…/html`, builtin | bytes-complete | нет | нет | **P0:** статический безопасный рендер: DOMPurify-санитизация, iframe без sandbox-разрешений, CSP блокирует скрипты/сеть/формы/фреймы, удаление href/xlink:href/refresh/declarative shadow; inline styles/data-images видны; **P2:** интерактивный режим (Coding Tools): `sandbox="allow-scripts"` без allow-same-origin, относительные .js/.css c лимитами 4 MiB/32 MiB/64 файла; **P1:** верхнеуровневый sandbox + внешний вид |
| Word / PowerPoint | `doc`, `docx`, `ppt`, `pptx` (Office `extensions` включают также xlsx/xls — `office/index.ts:35-46`) | `…/office`, builtin, loading `renderer`; в dshr — best-effort structured view (RV1 F1) | renderer | нет | нет | **P1 (RV1 F1, 2026-12-21; согласованное отклонение):** best-effort структурированный просмотр без LibreOffice: `.docx` — абзацы/заголовки, `.pptx` — текст слайдов; `.doc`/`.ppt` — guidance при отсутствии провайдера (не plain text); PDF-конвертация через LibreOffice `office-kit` — **P2 deferred** (в dshr нет office-kit/LibreOffice-провайдера); missing-font warning/кэш — P2; нативный `office-frame-forwarding` — вне объёма |
| Excel / таблицы | `xlsx`, `xls` (Office, через `sidebar.right.tab.document.office.spreadsheet` → spreadsheet view); `csv`, `tsv` — рендерер `…/excel` (`excel/index.ts:17-22`) | office→spreadsheet / excel, builtin | renderer (xlsx/xls) / bytes-complete (csv/tsv) | нет | нет | **P0:** `.csv/.tsv` — таблица с разделителями (кавычки/экранирование/многострочные поля) и оффер Plain text; CSV также оффер Code; не-поддерживаемая кодировка/битые кавычки → ошибка; **P1 (RV1 F1, 2026-12-21):** `.xlsx/.xls` — best-effort структурированный просмотр листов (сетка значений, формулы как сохранённые значения) — часть согласованного Office-отклонения; **P1:** worksheet tabs, cell selection, copy как HTML table, read-only formula bar, лимиты `maxBytes=16 MiB, maxCells=250000, timeoutMs=15000`, Worker, notice о charts/images; **P2:** полный FortuneSheet-рендер/форматирование, PDF-конвертация Office (deferred) |
| Неизвестное текстовое | любой не заявленный суффикс, не в unviewable | `…/text` (fallback) | text-pages | да | да | **P0:** plain text; UTF-8 (BOM UTF-16), NUL → `not-text` empty state с Open/retry политикой; предупреждение/banner для не-UTF8 |
| Известный бинарный контейнер без рендерера | `document/unviewable.ts:8-30` (видео, аудио, архивы, odt/ods/odp/pages/numbers, exe/dll/so/dylib/bin/o/class/pyc/wasm, шрифты, dmg/iso/img/sqlite/db, psd/ai/sketch/tiff/tif/heic/heif/avif) | — | — | — | — | **P0:** unsupported state **без чтения**: file-type icon, путь, localized unsupported line, `sidebar.right.tab.document.unpreviewable`; нет viewer control и plain-text option (`TextPreview.tsx:286-300`, `document/unviewable.ts`, `README.md:152`) |
| Слишком большой / не текст / не файл | — | — | — | — | — | **P0:** `too-large` (лимит байт), `not-text`, `not-regular-file` (каталог → handoff на files; иначе explanation), `not-found` — каждая с понятным сообщением и retry/open по `failure-line.ts:20-80` |
| special | `dsh-resource://file/...` типа `compaction-summary` — Markdown из chat, не файл | — | — | — | — | **P2** (вне файлового паритета; только если требуется) |

**Полный список Code-расширений (61 язык, 115 суффиксов; `A/dsh-util-code-language/src/index.ts:34-91`):**
typescript `ts/tsx/mts/cts`; javascript `js/jsx/mjs/cjs`; shellscript `sh/bash/zsh`;
fish `fish`; json `json/jsonc/jsonl/ndjson/ipynb`; csv `csv`; python `py/pyw/pyi`;
ruby `rb/rake/gemspec`; go `go`; rust `rs`; java `java`; c `c/h`; cpp `cc/cpp/cxx/hh/hpp/hxx`;
csharp `cs`; kotlin `kt/kts`; swift `swift`; php `php`; yaml `yaml/yml`; toml `toml`;
ini `ini/conf/cfg/properties`; dotenv `env`; log `log`; diff `diff/patch`; http `http`;
markdown `md/markdown`; mdx `mdx`; rst `rst`; latex `tex/sty/cls`; bibtex `bib`;
asciidoc `adoc`; html `html/htm/xhtml`; css `css`; scss `scss`; less `less`; sql `sql`;
xml `xml/xsd/xsl/xslt/plist/svg`; lua `lua`; bat `bat/cmd`; powershell `ps1/psm1/psd1`;
r `r`; julia `jl`; dart `dart`; scala `scala`; clojure `clj/cljs/edn`; erlang `erl/hrl`;
elixir `ex/exs`; haskell `hs`; fsharp `fs/fsi/fsx`; vb `vb`; perl `pl/pm`; verilog `v`;
system-verilog `sv/svh`; graphql `graphql/gql`; proto `proto`; hcl `tf/tfvars/hcl`;
nix `nix`; vue `vue`; svelte `svelte`; make `makefile/mk`; cmake `cmake`; groovy `gradle/groovy`.

Примечание: `md/markdown` и `html/htm/xhtml`, `svg`, `csv` пересекаются с Code/
Image/Excel; сортировка кандидатов — по `document/registry.ts:44-58` и порядку
регистрации `src/client/index.ts:139-147` (text → markdown → html → image → pdf →
office → excel → code → source). Поэтому `.md` даёт [Markdown, Code, Plain text],
`.html` — [HTML, Code, Plain text], `.svg` — [Image, Code, Plain text], `.csv` —
[Excel, Code, Plain text], `.tsv` — [Excel, Plain text]. Это поведение
**проверить тестом** и не «упрощать» до одного рендерера.

### 3.6. Markdown — обязательные детали (P0)

- Markdown-рендер реализован через `MarkdownText` (`A/dsh-client-ui-sidebar-documentpreview/src/client/markdown/MarkdownBody.tsx:38-59`),
  парсер: GFM + `cjkFriendlyStrong` + `windowsPathDestinations`; settled — math
  (`A/dsh-client-ui-primitives/src/client/markdown/parse.ts:21-46`).
- Нельзя показывать `.md` как plain text по умолчанию: дефолтный рендерер — Markdown.
- Код-блоки: подсветка, кнопка copy, язык-лейбл, wrap-контрол внутри code block;
  ссылки — безопасные (без executable/embedded protocols), внешние —
  `target=_blank rel=noopener` (см. `render.tsx:344-470`, `MarkdownText.tsx`).
- Таблицы GFM, task-list, strikethrough (singleTilde=false),blockquote, списки.
- Изображения: `![alt](https://…)` работают; локальные — `/api/file`-эквивалент
  (P1). Alt показывается при ошибке.
- Markdown не поддерживает source-line navigation (`sourceLines` нет) — `params.line`
  для `.md` не двигает тело (A-20).
- **P0 критерий:** fixture `docs/plans/…`-подобный `.md` с heading, **bold**, списком,
  ссылкой, fenced rust/json code, таблицей и картинкой отображается как
  отформатированный документ, а не как исходник; переключение на Plain text
  доступно; Code доступен в viewer menu.

### 3.7. Code и Plain text (P0)

- Code-рендерер заявляет `sourceLines: true`, `wrap: true` (`code/index.ts:12-23`).
- Показывать: язык-лейбл (tertiary), copy-icon с тултипом, line numbers (не
  включаются в копируемый текст), моноширинный шрифт; на pane-фоне; banner
  прилегает к внутреннему scrollport (README.md:70).
- Для расширений из §3.5 — синтаксическая подсветка; для файла с неизвестным
  суффиксом — plain source (без падения).
- Plain text: line numbers/строки, wrap; используется как fallback и option для
  текстовых кандидатов; одинаковый font-size/line-height с code (README.md:70).
- Paged текст: Load more / скролл до конца; EOF; ошибка после контента — снизу +
  Retry (A-16).

### 3.8. Изображения (P0 базово)

- Все 8 расширений §3.5 — `<img>` (Blob URL), fit width по умолчанию, не
  увеличивать картинку меньше панели; при переполнении — left-drag pan (P1);
  Ctrl+wheel/pinch zoom (P1); 100% = intrinsic CSS-px; SVG не вставлять в DOM/
  iframe.
- P0: отображение, alt/ошибка, без plain-text для бинарных форматов; SVG может
  переключаться на Code/Plain text.
- P1: zoom control (Fit width, 25/50/100/150/200, 25–400%, incremental), pan,
  controls appear on hover bottom 72px.

### 3.9. PDF (P0 базово)

- Рендер страниц PDF.js; fit width; вертикальная последовательность страниц с
  12px gap/inset; ленивый `client.pdf.js` (P1); селектируемый текст (P1);
  ограничение bitmap 16 777 216 px (P1).
- P0: PDF открывается и листается/скроллится в правой панели; ошибки/retry;
  страницы не пустые.

### 3.10. HTML (P0 — статический безопасный; P2 — scripted)

- Static (default, Coding Tools off): DOMPurify + iframe без sandbox-разрешений;
  CSP блокирует scripts/external resources/connections/forms/nested frames; удалить
  `href`/`xlink:href`, refresh, declarative shadow roots; inline styles/data images
  остаются; связанные файлы не читаются (README.md:53).
- P2 scripted (Coding Tools on): Blob iframe `sandbox="allow-scripts"` (без
  allow-same-origin), подгрузка direct classic `.js`/`.css` с лимитами 4 MiB/32 MiB/64
  (`README.md:64`), initial iframe name `dsh-sidebar-html-<tab-id>`.
- P1: HTML показывается как rich document, не как исходник; viewer menu предлагает
  Code/Plain text.

### 3.11. Office `.doc/.docx/.ppt/.pptx` (RV1 F1: best-effort structured view P1; PDF conversion P2 deferred)

> **Изменение от 2026-12-21 (RV1 F1, решение капитана).** Принято как согласованное
> документированное отклонение от эталона 0.3.0-rc.4: в dshr нет
> office-kit/LibreOffice-провайдера, поэтому обязательная PDF-конвертация снята;
> «P0 готово»/PASS для неё не применяется. Вместо неё — best-effort
> структурированный просмотр P1.

- **P1 (обязательный объём по отклонению):** best-effort структурированный просмотр
  Office-файлов средствами dshr (без LibreOffice/PDF): `.docx` — абзацы и заголовки
  (текст документа), `.pptx` — текст слайдов, `.xlsx/.xls` — листы (см. §3.12);
  OOXML можно разбирать как zip/XML (в `crates/office` уже есть OOXML-ридер для
  `office_*`-инструментов); битый/неподдерживаемый файл — понятное сообщение об
  ошибке.
- **`.doc`/`.ppt`** (бинарные legacy-форматы) — **guidance**-состояние: сообщение,
  что для них нужен внешний провайдер/LibreOffice-конвертация (P2 deferred),
  предложить открыть во внешнем приложении; **не** plain text и не «unsupported без
  объяснения».
- **P2 deferred:** PDF-конвертация `.doc/.docx/.ppt/.pptx` через Host-провайдер
  (`dsh-office-kit` / LibreOffice) и показ через PDF-рендерер с loading/zoom/
  selectable text; причина — в dshr нет office-kit/LibreOffice-провайдера.
  При появлении провайдера — вернуться к паритету (missing-font warning, кэш
  8 entries/64 MiB, отмена и т.п.).
- **P2:** нативный Desktop-просмотр `ui-office-frame-forwarding` — вне объёма.

### 3.12. Таблицы `.xlsx/.xls/.csv/.tsv` (P0 — csv/tsv; P1 — xlsx/xls sheets по RV1 F1)

- `.xlsx`/`.xls` (**P1**, best-effort структурированный просмотр в рамках отклонения
  RV1 F1 от 2026-12-21): листы (worksheet tabs, если доступны), сетка значений,
  сохранённые формулы как значения, без пересчёта; `.xls` — значения/формулы/
  объединения/размеры; warning о неполных результатах; лимиты `maxBytes=16 MiB`,
  `maxCells=250000`, `timeoutMs=15000` (`README.md:81-99`); полный FortuneSheet/
  Office→PDF путь — P2 deferred.
- `.csv`/`.tsv`: `…/excel` builtin bytes-complete: разделители `,`/`\t`; кавычки,
  экранированные кавычки, многострочные поля, пустые поля, неравные длины строк;
  первая строка — данные (не заголовок); значения — literal strings (leading
  zeros/даты/булевы/формулы); UTF-8/BOM UTF-16; битые кавычки → ошибка; оффер
  Plain text; CSV дополнительно Code (`README.md:85`).
- Критерий P0: representative `.csv`/`.tsv` открываются таблицей, не выглядят как
  `<pre>`; CSV/TSV доступен Plain text; CSV доступен Code. Критерий P1 (RV1 F1):
  `.xlsx` (2 листа) и `.xls` открываются best-effort структурированным просмотром
  листов/сетки (не `<pre>`); официальный FortuneSheet/PDF-путь — P2 deferred.

### 3.13. Unsupported / fallback

- Known binary containers → unsupported, **без чтения** (список §3.5).
- Unknown extension → plain text; NUL/не-UTF8 → `not-text` (empty state + Open or
  Retry по `emptyFailureRecourse`).
- `too-large` — при превышении `maxFileBytes`/лимитов страницы/таблицы.
- `not-regular-file`: каталог своего workspace → handoff на `files`-страницу
  (`tab.actions.openTab('files',{params:{path},replaceTab:true})`); иначе —
  объяснение без Retry.
- Ошибки метаданных не стирают уже загруженный контент (баннер + reload now).

### 3.14–3.15. Loading / error / reload / wrap / выбор рендерера

Сводка в A-10…A-15, A-23; ключевые правила:

- `Reload` — кнопка header (и shortcut, привязанный через `tab.actions.bindCommands`)
  перечитывает только текущую вкладку, сохраняет scroll preference, отменяет
  прошлые запросы; устаревшие ответы игнорируются (`README.md:62,129`).
- Auto-refresh по умолчанию on; toggle может быть скрыт, но логика/состояние
  сохраняются; `changed` banner + Reload now (`TextPreview.tsx:325-360`,
  `README.md:36,62`).
- Wrap: только при `selected.wrap===true`, per-tab, по умолчанию on; кнопка
  `aria-pressed`, `aria-label`; при смене wrap снимается line-mark (`TextPreview.tsx:377-397`).
- Viewer dropdown: только если `candidates.length > 1`; aria-label `Open with`;
  title — текущий рендерер; пункты — `candidate.title()`; выбор — `selectViewer`
  (сбрасывает/перечитывает контент); выбранный рендерер сохраняется, пока доступен
  (`TextPreview.tsx:359-374`, `README.md:36,39`).
- Header: path label, viewer menu, wrap, document action slot, navigator toggle;
  reload в конце; порядок — как в `TextPreview.tsx:359-424`.

### 3.16. Навигатор/дерево/поиск (P1/P2)

- P1: `sidebar.files.navigator` рядом с preview, toggle, 260px clamp, `aria-current`,
  автораскрытие предков, reload дерева, скрытие `.`-файлов по умолчанию (eye — P2).
- P1: список файлов/каталогов через `list(sessionId, path)`; `kind: file|directory|other`;
  `other` серый; без открываемого типа файл серый; ошибки листинга `not-found/
  outside-workspace/not-directory` (`sidebar-files/README.md:59-67`).
- P2: search (name/path, excludedPaths, includeHidden, respectGitignore, лимиты),
  настройки поиска, страница files, `workspace.files` команда (A-22).
- P2: `DropZone`/новые иконки/HoverCard (D0); `sidebar.footer.action` и пр. —
  не часть R1.

### 3.17. Клавиатура и фокус (P0 — меню; P1 — панель)

- `/`-меню: см. §4.4 (клавиатура критична).
- Правая панель: `sidebarRightTabs`/shortcuts: toggle right sidebar, split, panel
  fullscreen, close tab, refresh; `workspace.files` — Mod+P на Desktop, platform
  defaults Web, Linux Web unbound (`sidebar-right/README.md:57`,
  `sidebar-files/README.md:30`). Focus после открытия/закрытия — на видимую панель/
  композер; Esc закрывает навигатор/меню; Find in file — primary+F только при
  `newFilePreview`.
- **P1:** поддержать базовые shortcut-и: `Mod+P`/`Cmd+P` открыть files, `Esc` закрыть
  preview-навигатор (если не поглощён), Close tab shortcut; фокус возвращается в
  композер после закрытия вкладки/меню.

### 3.18. Персистентность

- P1: `dsh.sidebar-right.v1.<sessionId>` (layout/tabs/selection/presentation) —
  см. A-06; `dsh.layout.widths` — ширины (D0); восстанавливать до рендера тел;
  повреждённый ключ чистит только свою сессию.
- P2: `dsh.sidebar-files.workspace-search.v1` настройки поиска.

### 3.19. D0 delta для I1 (взять в объём из D0 §6)

- **D0-I1-1:** вендорить только `@deepseek-ai/dsh-client-ui-*@0.3.0-rc.4` (npm `next`),
  каталоги/тарболлы и хэши зафиксировать в `docs/plans/2026-12-20-ui-implementation.md`.
- **D0-I1-2:** `ui-sidebar-right` 0.3.0-rc.4 с fullscreen API (`setFullscreen`).
- **D0-I1-3:** `ui-sidebar-documentpreview` 0.3.0-rc.4 (`newFilePreview` default false,
  `client.source-preview.js`, `@codemirror/*`, peer `dsh-client-ui-shortcuts`).
- **D0-I1-4:** `ui-layout` widths persist + no-op drag.
- **D0-I1-5:** `ui-primitives` 0.3.0-rc.4 exports (`DropZone`, 6 icon exports,
  HoverCard props); проверить удалённые CSS-переменные.
- **D0-I1-6:** все `dsh-client-ui-*` одной версии `0.3.0-rc.4`; cordis `4.2.1`.
- **D0-I1-7:** обновить `reference-ui-packages.txt` до 74 пакетов `0.3.0-rc.4`,
  `decisions.json.reference` → 22a53e1, снять ложные `equivalent-in-shell` — или
  явно передать INT (t10).
- **D0-I1-8:** `ui-office-frame-forwarding` и 6 остальных новых пакетов — вне объёма I1.

## 4. Область B — «/»-меню в композере

### 4.1. Матрица B: оригинал → Dark Harness → разрыв → требование → критерий приёмки

| ID | Оригинал 0.3.0-rc.4 (файл:строка) | Dark Harness сейчас | Разрыв | Требование | Критерий приёмки |
|---|---|---|---|---|---|
| B-01 | Триггер: `detectTrigger` сканирует назад от каретки до whitespace; `/` живёт только на boundary: начало драфта, после whitespace, после пунктуации; не после word-char; carve-outs: `//` и `:` после non-space (URL) не триггерят; `claimed` tier подавляет `/`; `frozen` — ничего; `query` = срез от `/` до каретки; `position: leading\|inline` (`A/dsh-client-ui-input-trigger/src/core/detect.ts:20-75`) | в React-shell `/` — обычный текст; `ui-input-trigger` не загружен (`H:4134-4146`); в legacy `/` — фильтр пресетов (`crates/web/src/main.rs:116-131`) | нет триггера | **P0.** Ввод `/` в композере на boundary открывает меню; `query` обновляется на каждый ввод; `/` в URL/после буквы не открывает; `claimed` подавляет; после `@`/обычного текста не мешает вводу | e2e/unit: `/` в начале → меню; `hello/world` → нет; `https://x` → нет; `/mod` фильтрует; Esc/выбор закрывают; повторный ввод того же токена после dismiss не открывает меню до новой query/токена |
| B-02 | Секции при пустом запросе: `SECTION_ROWS` add=[file,goal,plan,feedback], commands=[compact,permission,model,export] (usage order); Add-строки, затем Commands: сначала перечисленные, затем остальные строки каталога в catalog order; каждый ряд получает `section` = локализованные Add/Commands (`A/dsh-client-ui-commands/src/client/presentation.ts:19-86`) | меню нет | нет секций/строк | **P0.** Ровно две секции и порядок строк как в оригинале; неlisted команды — в Commands после перечисленных; если каталог не содержит какой-то строки — пропускается | e2e: `/` → секции Add (File, Goal, Plan, Feedback) и Commands (Compact, Permission, Model, Export) в этом порядке; при моке доп. host-команды — она после Export; снимок/скриншот |
| B-03 | Строки и их данные: label/description/icon/alias: File — label `File` (`A/dsh-client-ui-conversation/src/client/locales.ts:452`, `apply.ts:307-314`), icon paperclip; Goal/Plan/Feedback/Compact/Permission/Export — label+description+icon (`presentation.ts:41-50`, `locales.ts` en/ru), Model — `Model` / «Choose the model for this conversation» + `IconDataOutlineRegular` (`A/dsh-client-ui-model-selection/src/client/index.ts:132-137`, `locales.ts:44-45`); цель — `name` как trailing alias, если label ≠ name в другом регистре; описание справа; иконка слева; строка: icon/title/alias/description (`A/dsh-client-ui-input-trigger/README.md:28`) | нет | нет строк | **P0.** Строки содержат правильные локализованные title/description/icon (en/ru как в DSH; минимум en+ru), порядок секций — B-02; alias для ru названий (`goal`, `plan`, …); File-строка без описания (в оригинале его нет) | e2e: проверить тексты ru/en: Файл/Цель/План/…; Компактный/Разрешение/Модель/Экспорт; иконки видимы |
| B-04 | Фильтр: при непустом запросе — `TextSearchIndex(visible, row => ({fuzzy:[row.name,row.label]}))`; fuzzy по упорядоченным case-insensitive subsequences name/label, prefixes first; без заголовков секций; при `position: inline` строки с `hint` (input-команды) скрыты; query матчит name или label | нет | нет фильтра | **P0.** Ввод после `/` фильтрует строки fuzzy по name/label (prefix first), без секций; query по description не матчит; inline-позиция скрывает команды с hint; пустой результат — пустой список/сообщение | e2e: `/mod` → Model; `/per` → Permission; `/ex` → Export; `/zzz` → пусто; `/` в середине строки не показывает строки с hint; порядок prefix-first |
| B-05 | Клавиатура меню: `controller.arbitrate`: Up/Down двигают highlight; Enter выбирает highlighted (только если группа `ready`, иначе consumed no-op); Tab выбирает (drill → drill, иначе pick); Escape и Shift+Tab закрывают БЕЗ выбора; при отсутствии highlight Tab уходит браузеру; IME composing — pass; highlight default = первый item в menu order (после settle всех групп), двигается только клавиатурой/указателем (`controller.ts:265-318`, `README.md:32`) | нет | нет меню | **P0.** Реализовать ↑/↓/Enter/Tab/Esc/Shift+Tab ровно как оригинал; highlight default первый; pending — не выбирать; Esc/Shift+Tab не меняют draft; клик по строке — mousedown (фокус остаётся в композере), pointer outside menu+composer card — dismiss | e2e: клавиатурный сценарий каждого пункта; aria-activedescendant указывает на активную строку; фокус не уходит из composer; Esc/Shift+Tab не отправляют и не портят draft; клик вне закрывает |
| B-06 | ARIA/разметка: listbox на скролл-контейнере, `aria-activedescendant` = id активной option; опции `role=option`; заголовки секций — presentation; mousedown-выбор хранит фокус (`MenuView.tsx:37-38,95-170`, `README.md:32`) | нет | нет a11y | **P0.** listbox/option/aria-activedescendant, aria-label, section headings; фокус остаётся в contenteditable композера; клик на строку — mousedown | e2e/axe: роли, aria-activedescendant, фокус |
| B-07 | Space/Enter adjudication: `matchSpace` по источникам (первый non-undefined); host descriptor с `input` → `leadingClaim`; без input — `runDetached` (`/name`); декорация `popupSelect`/`action` — invoke; Enter сначала пробует `matchEnter` (асинхронно), иначе отправляет prompt; `matchClaim` для восстановленного draft только claim без выполнения (`commands/README.md:12,28-32`, `service.ts:281-366`) | нет | нет обработки | **P0 (частично; отклонение t16: `/goal` — явная ошибка, см. §4.6).** `/permission ` + пробел превращает токен в claim (не отправляет как prompt); `/compact`/`/export` при Enter выполняют host-команду; Decorated `/feedback` bare → action; typed `/feedback <text>` → host input; восстановленный claim не выполняет команду; Escape/выбор не создают prompt | e2e: ввод `/compact` + Enter → host execute (не user message); `/permission` + Enter/pick → popup; `/file` → file picker; `/feedback` → dialog; `/feedback text` → команда; в истории нет user-message с командной строкой |
| B-08 | `/model` — client contribution `popupSelect` (`A/dsh-client-ui-model-selection/src/client/index.ts:132-172`): label/description, options из modelDirectories, searchLabels, onSelect выбирает модель; текущее значение — активная строка; `/permission` — decoration `popupSelect` над host-командой (`A/dsh-client-ui-permission-presets/src/client/index.ts:186-210`): список пресетов, текущий активен, onSelect → `submit('/permission <preset>')`; `/file` — `action` `run: inputHub.pickFiles` (`conversation/apply.ts:305-314`); `/feedback` — decoration action → открыть feedback dialog (`ui-message-feedback/src/client/index.ts:136-143`) | нет | нет действий | **P0 (с отклонением t16: `/feedback` — JSONL feedback-store, см. §4.6).** `/model` и `/permission` открывают popupSelect в overlay композера; `/file` вызывает выбор файлов; `/feedback` bare открывает диалог; результат выбора /model меняет модель сессии; /permission применяет пресет и не оставляет мусор в draft | e2e: открыть `/model` → выбрать → модель изменилась; `/permission` → выбрать пресет → применился; `/file` → file input; `/feedback` → dialog; draft после выбора очищен/не отправлен |
| B-09 | PopupSelect keyboard: search input фокусируется автоматически (desktop; mobile — по тапу); `ArrowDown/Up` двигают highlight, `Enter`/`Tab` принимают, `Shift+Tab`/`Escape` закрывают с возвратом фокуса в composer; `ArrowLeft/Right` — курсор в search; search фильтрует локально; текущее значение — стартовый highlight; группы/заголовки сохраняют порядок; пустой результат/ошибка/загрузка — статусы; retry при failed (`PopupSelectView.tsx:92-200`, `commands/README.md:28-38`) | нет | нет | **P0.** Реализовать popupSelect с этими клавишами/фокусом/поиском; selecting отправляет/подтверждает; error/loading/empty состояния; при закрытии фокус в композер | e2e: `/model` → поиск фильтрует → ↑/↓/Enter; Esc возвращает фокус; текущий пункт активен; Shift+Tab из меню закрывает без выбора |
| B-10 | Popup overlay/draft: popup — в `conversation.input.overlay`, ширина как у slash-меню; выбор строки потребляет trigger span (не оставляет `/model` в draft); ошибка handler — draft/вложения сохраняются; attachment-submit refusal для команд без `input.attachments` (`commands/README.md:44-60`) | нет | нет интеграции | **P0.** После выбора popup/action draft не содержит командную строку; при ошибке draft/attachments остаются; команды, не поддерживающие attachments, отказывают с toast/сообщением и не отправляют | e2e: выбрать /model → draft очищен; ошибка загрузки модели → draft сохранён; вложение + /compact → отказ |
| B-11 | `+` кнопка композера открывает то же меню: `toggleCommandMenu` → `inputTriggers.toggleSource('command', {trigger:'/',query:'',position: 'leading'\|'inline'})` (`A/dsh-client-ui-conversation/src/client/apply.ts:561-575`); каталог команд: `remote.commands.list` → `CommandDirectory`; команда = `CommandDescriptor {name, description, input?}` (`A/dsh-commands/src/types.ts:57-75`) | нет | нет каталога/API | **P0.** `+` открывает тот же состав; каталог команд берётся из реального API (или эквивалента) с полями name/description/input.hint; список строк — data-driven | e2e: клик `+` → меню Add+Commands; каталог с сервера содержит нужные команды; изменение каталога отражается |
| B-12 | Dismiss: outside pointer press на menu/composer card закрывает; dismissed menu остаётся закрытым для того же токена/запроса (восстановление каретки/закрытие popup не переоткрывает); новая query/другой токен — re-arm; `openReference`/chips; выборка из меню закрывает popup (`README.md:32-34`, `controller.ts:645+`) | нет | нет | **P1.** Dismiss-семантика как в оригинале (без повторного авто-открытия), фокус в композере после закрытия | e2e: Esc → закрыто, каретка на месте; повторный ввод той же query после dismiss не открывает; изменение query открывает; клик вне закрывает |
| B-13 | RTL? Нет. Локализация/клавиши: `primary` modifier через `shortcuts` (для Find in file), буквенные клавиши `event.key`; на macOS/Windows/Linux одинаково; IME composition pass (`controller.ts:265`); команды ru/en spellings (`A/dsh-commands/src/builtin.ts:20-27`) | нет | нет | **P0.** Клавиатура не зависит от ОС; IME не ломает; ru/en labels и `builtinCommandTokens` (гол/цель/… — host) учитываются при вводе host-команд | unit: en+ru токены `/goal`/`/цель`? — см. `builtin.ts:20-27` (goal/plan/feedback/compact/permission/export + zh); e2e на macOS; те же тесты в CI Linux/Windows |
| B-14 | Набор команд/кандидатов data-driven: host catalog + client contributions; коллизия contribution с host name — throw (`service.ts:238-246`); неlisted команды добавляются в Commands после usage-списка (`presentation.ts:74-86`); строки с hint видны только в leading (`service.ts:250`) | нет | нет | **P1.** Не хардкодить только 8 строк: поддержать дополнительные host-команды/contributions; показывать их после usage-списка; не падать при неизвестной команде | unit: добавить mock-команду `foo` → она в Commands после Export; inline `/` её скрывает |

### 4.2. Секции, строки, тексты (эталон 0.3.0-rc.4)

Пустой запрос (порядок из `SECTION_ROWS`, `presentation.ts:19-21,74-86`):

1. **Add** (`section.add`; ru «Добавить»): `file` (File/Файл), `goal` (Goal/Цель),
   `plan` (Plan/План), `feedback` (Feedback/Обратная связь).
2. **Commands** (`section.commands`; ru «Команды»): `compact` (Compact/Компактный),
   `permission` (Permission/Разрешение), `model` (Model/Модель),
   `export` (Export/Экспорт), затем неlisted catалог-строки.

Тексты en (`A/dsh-client-ui-commands/src/client/locales.ts:47-60`):
`label.goal` Goal; `label.plan` Plan; `label.feedback` Feedback; `label.compact`
Compact; `label.permission` Permission; `label.export` Export; описания:
goal «Set or view the goal for a long-running task»; plan «Enter or leave plan
mode»; feedback «Record feedback about this session»; compact «Compact older
conversation history»; permission «Switch the permission preset (sandbox mode +
approval policy)»; export «Download this Session log as a ZIP archive».
`model`: «Model» / «Select the model for this conversation»
(`ui-model-selection/src/client/locales.ts:44-45`); `file`: «File» / «Файл»
(`ui-conversation/src/client/locales.ts:452,2570`), без description.
Ru-описания — `commands/locales.ts:206-220`; ru model — `model-selection/locales.ts:179-180`.

Иконки (`presentation.ts:41-47` и `ui-conversation/src/client/apply.ts:310`):
File — `IconPaperclipOutlineRegular`; Goal — `IconGoalOutlineRegular`; Plan —
`IconPlanOutlineRegular`; Feedback — `IconPaperPlaneOutlineRegular`; Compact —
`IconCompactOutlineRegular`; Permission — `PermissionIconFullAccessRegular`;
Model — `IconDataOutlineRegular`; Export — `IconDownloadOutlineRegular`.

Alias: `name` показывается справа от label, если label не совпадает с name без
учёта регистра (`input-trigger/README.md:28`) → в ru у Goal/Plan/… виден alias
`goal`, `plan`, …; в en — нет.

### 4.3. Действие выбора (dispatch)

`CommandUiRuntime.dispatch` (`service.ts:254-278`): приоритет — contribution →
decorated host → host `input` → host bare execute:

| Строка | Вид в 0.3.0-rc.4 | Что делает выбор |
|---|---|---|
| File (`file`) | client `action` (`ui-conversation/src/client/apply.ts:305-314`) | `inputHub.pickFiles(sessionId)` — открывает выбор файлов/вложений; строка не уходит в чат |
| Goal (`goal`) | host command с `input.hint='[<objective>\|clear\|edit <objective>\|pause\|resume]'`, `attachments:true` (`dsh-command-goal/src/index.ts:193-198`) | bare pick → `leadingClaim` (токен превращается в claim; пользователь дописывает аргумент); Enter без аргумента — host handler показывает цель/usage; команда не отправляется как prompt |
| Plan (`plan`) | host command `input.hint='[off\|message]'`, `attachments:true` (`dsh-plan-mode/src/index.ts:265-270`) | bare pick → leadingClaim; `/plan off`/`/plan <message>` исполняет host; `attachments` разрешены |
| Feedback (`feedback`) | decoration `action` (`ui-message-feedback/src/client/index.ts:136-143`) поверх host `/feedback <text>` | bare pick → `feedbackUi.openSession(sessionId)` — диалог обратной связи; typed `/feedback <text>` идёт в host (input `{hint:'<text>'}`) |
| Compact (`compact`) | host command без `input` (`dsh-command-compact/src/index.ts:102-108`) | pick → `runDetached('/compact')` — host выполняет компакцию, результат — notice; не prompt |
| Permission (`permission`) | decoration `popupSelect` (`ui-permission-presets/src/client/index.ts:186-210`) | открывает popup со списком пресетов; выбор → submit `/permission <preset>` host-команде |
| Model (`model`) | client contribution `popupSelect` (`ui-model-selection/src/client/index.ts:132-172`) | открывает popup моделей/усилий; выбор → выбор модели в сессии; текущая модель — стартовый highlight |
| Export (`export`) | host command без `input` (`A/dsh-session-log-export/src/index.ts:81-86`) | pick → host execute → скачивание ZIP-архива лога сессии |

- Для любого пункта выбор **не отправляет** строку как пользовательское сообщение;
  строка-команда не должна попадать в историю как `user/message` (commands README:28,
  44-46; `service.ts:254-278`).
- Если host вернул ошибку — draft/вложения сохраняются (commands README:46).
- Popup/меню закрываются при выборе; фокус возвращается в композер
  (`PopupSelectView.tsx:121-125`; `commands/README.md:28`).

### 4.4. Клавиатура и фокус — чек-лист (P0)

| Ситуация | Клавиша | Ожидание |
|---|---|---|
| Меню открыто | ↑ / ↓ | highlight по строкам меню (циклически? — как в reducer: move по order, границы — как в оригинале) |
| | Enter | выбрать highlighted, если группа ready; иначе no-op (не отправлять prompt) |
| | Tab | выбрать highlighted (drill → drill); без highlight — браузерный Tab |
| | Escape / Shift+Tab | закрыть меню, не менять draft, не выбирать; запомнить dismiss для того же токена |
| | IME composition | не перехватывать |
| | mouse | mousedown по строке выбирает и сохраняет фокус в композере; hover двигает highlight |
| | click outside menu+composer card | закрыть меню |
| PopupSelect открыт | ↓/↑, Enter/Tab, Esc/Shift+Tab | как в B-09; поиск фильтрует локально; Left/Right — курсор в поиске |
| Фокус после | — | остаётся/возвращается в композер (Lexical stored selection) — D0-R1-8: `draftEditor.focus()` (`A/dsh-client-ui-conversation/src/client/input/facade.ts:691-692`, `runtime.ts:172+`) |
| `+` button | click | открывает то же меню (`apply.ts:561-575`) |

### 4.5. Данные/API (что нужно для B)

- `remote.commands.list` (каталог `CommandDescriptor[]`) — `ui-commands` зовёт
  `commands.list`; в Dark Harness сейчас нет ни `remote.commands`, ни эндпоинта
  (grep по `H`, `crates/server/src` пуст). **P0:** дать клиенту каталог команд
  (name, description, input.hint) и исполнение host-команд (command.execute) —
  достаточно для 8 строк: `/compact`, `/export`, `/goal`, `/plan`, `/permission`,
  `/feedback` + `/model` (client popupSelect) + `/file` (client action).
- `remote.models`, `remote.session` для `/model` уже частично есть как пустые
  заглушки (`H:4550-4556`); для popup моделей нужен реальный каталог моделей
  (можно переиспользовать существующие `/v1/config/model` и модели-UI Dark Harness).
- `dsh-file-reference` (`@` trigger) — вне объёма «/»-меню, но `ui-input-trigger`
  обслуживает оба; не ломать.
- `commands/README.md:58-60`: fetch каталога требует retained Client Session и
  успешного initial history open; в Dark Harness можно адаптировать, но сохранить
  семантику: устаревшие ответы инвалидируются, ошибка каталога не открывает меню
  бесконечно.

### 4.6. D0 delta для I2 (взять в объём из D0 §7)

- **D0-I2-1:** `ui-input-trigger` и `ui-commands` не изменились (0.2.3-alpha.4 →
  0.3.0-rc.4) — нет нового дизайна; цитировать установленные README/src (91/105
  строк README), а команды/строки перечислять по установленному 0.3.0-rc.4 (R1).
- **D0-I2-2:** фокус/каретка — после выбора/отмены пункта меню фокус в композере,
  сохранённое Lexical-выделение восстановлено (D0-R1-8; `facade.ts:691-692`,
  `runtime.ts:172+`); Esc возвращает фокус; каретка не прыгает в начало.
- **D0-I2-3:** новых/переименованных слотов для input-trigger/commands нет; не
  выдумывать слоты из D0 §3.3 (session-panel activity, devtools, plugins.item.control,
  tool.view.cordis — не про «/»-меню).
- **D0-I2-4:** `ui-conversation` изменился точечно (focus/QueueDock) — сверить
  контракт композера с 0.3.0-rc.4 (`QueueDock.appendToDraft` не трогать).
- **D0-I2-5:** после I1 убедиться, что правый sidebar/layout не перехватывают
  Mod+F/фокус композера; Find in file — fixed shortcut `documentPreview.source.find`
  только при `newFilePreview`.

**Отклонение I2 (t16 / RV2 F1, 2026-12-21, согласовано с капитаном):**
- `/goal` в Dark Harness недоступен: host-команда возвращает явную ошибку
  `Goals are not supported in this build…` (нет durable goal-loop/поля в
  заголовке сессии); ложный `Goal set: …` удалён. Поэтому **B-07 — P0 частично**.
- `/plan` реально включает `TurnPreset::Plan` (`runtime.preset` + durable
  `store.set_permission(id, Some("plan"), current_access)`), `/plan off`
  возвращает предыдущий preset (process-local память; после рестарта fallback
  `Coding`), `/plan <message>` запускает обычный следующий turn через
  `turn_api::start_turn` под plan-пресетом. `/plan` с вложениями возвращает
  явную ошибку вместо проглатывания (в эталоне вложения идут в steer).
- `/feedback <text>` пишет remark в `<home>/feedback.jsonl` (`sync_data` до
  success; ошибка записи → `Feedback was not recorded: …`), это отдельный
  durable feedback-store, а не официальный `feedback/record` RPC; **B-08** —
  выполнено с этим отклонением.
- `/commands/execute` отклоняет непустые `attachments` для `compact`, `feedback`,
  `permission`, `export` (и `plan`), а клиентский menu-pick с вложениями
  показывает локализованный `attachmentsUnsupported`, сохраняя draft и
  вложения и не вызывая host.

## 5. Политика Full access для unknown/MCP-инструментов

### 5.1. Baseline (2026-12-20)

- `crates/kernels/src/lib.rs:56-73` — `ToolClass::from_name` знает только 14 имён
  (`read,glob,grep,todo,present,ask_user,apply_patch,write,edit,bash,subagent,
  workflow,team,schedule`), всё остальное — `ToolClass::Unknown` (`:71`).
  `mcp__atlassian-internal__jira_search_jql` → `Unknown`.
- `crates/kernels/src/lib.rs:221-285` — `decide_code`: после проверок
  `read_only_access && !read_only_allowed_code(tool)` → `OUTCOME_DENY_READ_ONLY`,
  `preset_denies` → `OUTCOME_DENY_PRESET`, path-правил и `TOOL_BASH`, для
  `TOOL_SUBAGENT..TOOL_SCHEDULE` при `preset_orchestration` → `OUTCOME_ALLOW`, иначе
  `OUTCOME_ASK_UNKNOWN` (`:274-283`); финальный `else` → `OUTCOME_ASK_UNKNOWN`
  (`:283`). Ветка `MODE_DANGER_FULL` есть только у `TOOL_BASH` (`:266-270`).
- `crates/agent/src/approval.rs:189-266` — `ApprovalPolicy::decide`: `full_access =
  access == Some(PermissionMode::DangerFull)` (`:198`), `mode` → `KernelMode::DangerFull`
  (`:199-214`), `preset_denies`/`preset_orchestration` обнуляются при full_access
  (`:236-239`), результат `decide` маппится `Reason::UnknownTool => Decision::Ask("unknown tool")`
  (`:266`).
- `crates/agent/src/tests.rs:801-811` — `unknown_tool_escalates`: `DangerFull` +
  `DenyApprover` + `"unknown"` → `Err(Denied)` (фиксирует текущее поведение).
- `crates/agent/src/tests.rs:184-265` — `reference_decide` (оракул для
  `kernel_matches_the_original_policy_matrix`, `:300-395`) содержит ветку
  `_ => Decision::Ask("unknown tool")`; тест сравнивает policy и kernels на всей
  матрице режимов/доступов/пресетов/инструментов.
- `docs/formal/AUDIT.md:41` (и `AUDIT.en.md:41`) — F6: «`DangerFull` в коде всё ещё
  спрашивает для unknown-инструментов…» — после исправления строку нужно обновить.
- `crates/tools/src/registry.rs:317-323` — `ToolRegistry::execute`: неизвестное имя →
  `ToolError::InvalidArgs(format!("unknown tool '{name}'"))`; `crates/agent/src/lib.rs:734-797`
  — `policy.check(...)` вызывается ДО `tools.execute(...)`, поэтому после Allow
  незарегистрированное имя всё равно не исполнится.

### 5.2. Варианты

- **A. `OUTCOME_ASK_UNKNOWN` → `OUTCOME_ALLOW` при `mode == MODE_DANGER_FULL`** в
  `decide_code` (или сразу после её вычисления). Full access = «не спрашивать» для
  всего, что не запрещено явными предохранителями (read-only access, preset deny,
  path-правила). Неизвестные и `mcp__*` имена проходят политику; исполняет или
  отвергает их только registry.
- **B. Отдельный `ToolClass::Mcp` для `mcp__*`**, разрешать его в `MODE_DANGER_FULL`,
  `Unknown` оставить как есть. Покрывает только MCP-имена с префиксом `mcp__`;
  остальные неизвестные/плагинные инструменты в Full access по-прежнему показывают
  approval-карточку.

### 5.3. Решение: вариант A (обосновано)

1. **Соответствует обещанию Full access.** В UI уже сказано: «Full access is active
   for this session: commands run without the sandbox and approvals are skipped»
   (`H:1616`) и «approvals are skipped» — вариант A убирает последний ложный ask для
   unknown/MCP; вариант B оставляет дыру для остальных неизвестных имён.
2. **Один источник истины.** Решение остаётся в чистом ядре `decide_code` (Anneal/
   TLA-модель не затрагивается, только матрица и AUDIT F6); `agent` меняет только
   оракул теста. Вариант B требует расширить enum `ToolClass` (новый код 15), новый
   `from_name`-паттерн, обновить `ALL_TOOLS`, все таблицы кодов и маппинги — больше
   поверхность изменений и риск для `read_only_allowed_code` (Anneal-юнит).
3. **Регистр — отдельный слой.** Разрешение политики не означает исполнение:
   неизвестное имя падает на `ToolRegistry::execute` (`crates/tools/src/registry.rs:317-323`);
   зарегистрированные плагинные/MCP-инструменты (то, ради чего Full access и нужен)
   получают нормальный Allow. «Неизвестное имя» в Full access — это разрешение
   попытки, а не привилегия.
4. **MCP — это не особый случай для политики.** MCP-имена динамические
   (`mcp__<server>__<tool>`), их классификация невозможна без runtime-каталога;
   привязываться к префиксу — хрупко. Option A не зависит от соглашения об именах.
5. **Область действия строго ограничена.** Все предохранители, которые выполняются
   ДО/вместе с этим исходом, сохраняются: `read_only_access && !allow` → DENY
   (`kernels:229-231`), `preset_denies` → DENY (`:232-233`), path-правила (read/glob/
   grep/write/edit, `:234-265`), `TOOL_BASH` (DangerFull allow / иначе ask), а также
   любая другая ветка, возвращающая не `ASK_UNKNOWN`. Влияние на режимы — §5.5.

### 5.4. Точный объём изменений (для I3 / t5)

**`crates/kernels/src/lib.rs`:**

- В `decide_code` (сигнатура `:221-229`) заменить два возврата
  `OUTCOME_ASK_UNKNOWN` (`:274-283`) так, чтобы при `mode == MODE_DANGER_FULL` они
  давали `OUTCOME_ALLOW`. Конкретно:
  - в ветке `TOOL_SUBAGENT..=TOOL_SCHEDULE` (`:274-281`) условие
    `if preset_orchestration || mode == MODE_DANGER_FULL { OUTCOME_ALLOW } else { OUTCOME_ASK_UNKNOWN }`;
  - финальный `else` (`:282-283`): `if mode == MODE_DANGER_FULL { OUTCOME_ALLOW } else { OUTCOME_ASK_UNKNOWN }`.
  - Альтернативная эквивалентная форма: вычислить `let outcome = ...; if outcome == OUTCOME_ASK_UNKNOWN && mode == MODE_DANGER_FULL { OUTCOME_ALLOW } else { outcome }`
    одним выражением (важно: `const fn`, без аллокаций/`unsafe`; не трогать
    `read_only_allowed_code` — Anneal-юнит).
- Никаких изменений в `OUTCOME_*`, `TOOL_*`, `Mode`, `ToolClass` (вариант B не
  выбран), `read_only_allowed_code`, `decide`-маппинге (`OUTCOME_ASK_UNKNOWN` маппинг
  остаётся для других режимов) — не нужно.
- Добавить unit-тесты в `crates/kernels/src/lib.rs` (`mod tests`, после `:345`):
  * `decide_code(MODE_DANGER_FULL, false, false, false, 14 /*Unknown*/, true, true) == OUTCOME_ALLOW`;
  * `decide_code(MODE_WORKSPACE_WRITE?..` — в ядре есть только константы
    `MODE_READ_ONLY=0` и `MODE_DANGER_FULL=2`; для остальных режимов передавать их
    числовые коды `1` (WorkspaceWrite) и `3` (AutoReview): `decide_code(1, false, false, false, 14, true,true) == OUTCOME_ASK_UNKNOWN`, `decide_code(3,...) == OUTCOME_ASK_UNKNOWN`;
  * для Unknown при `mode=DANGER_FULL` + `read_only_access=true` → `OUTCOME_DENY_READ_ONLY`
    (предохранитель сильнее), при `preset_denies=true` → `OUTCOME_DENY_PRESET`;
  * `MODE_DANGER_FULL` + `TOOL_SUBAGENT`/`TOOL_WORKFLOW`/`TOOL_TEAM`/`TOOL_SCHEDULE`
    без `preset_orchestration` → `OUTCOME_ALLOW` (раньше ASK_UNKNOWN).

**`crates/agent/src/approval.rs`:** изменений логики не требуется — при Option A
`ApprovalPolicy::decide` при `mode=DangerFull` получит `Reason::None` и вернёт
`Decision::Allow` (маппинг `:240-267` уже корректен). Проверить, что `full_access`
по-прежнему обнуляет `preset_denies`/`preset_orchestration` (`:236-239`).

**`crates/agent/src/tests.rs`:**

- `reference_decide` (`:184-265`): перед `_ => Decision::Ask("unknown tool")` добавить
  ветку, эквивалентную Option A:
  `_ if mode == PermissionMode::DangerFull => Decision::Allow` (после special-case
  `subagent..` для orchestration). Иначе `kernel_matches_the_original_policy_matrix`
  (`:300-395`) упадёт на DangerFull×unknown и будет ложно фиксировать старое
  поведение.
- `unknown_tool_escalates` (`:801-811`): либо переименовать в
  `unknown_tool_escalates_outside_full_access` с `PermissionMode::WorkspaceWrite`
  (ожидает `Err(Denied)`), либо оставить DangerFull и ожидать `Ok(())`. Обязательно
  иметь **оба** кейса:
  * DangerFull + `"unknown"` + `DenyApprover` → `.expect(...)` (approval не вызван);
  * WorkspaceWrite (и ReadOnly/AutoReview по возможности) + `"unknown"` →
    `Err(Denied(_))`;
  * DangerFull + `"mcp__atlassian-internal__jira_search_jql"` → `Ok(())`;
  * WorkspaceWrite + тот же MCP → `Err(Denied)` (политика не-full не изменилась).
- Проверка, что неизвестное имя *не исполняется*: отдельный integration-тест на
  `ToolRegistry::execute("nonexistent", …)` → `ToolError::InvalidArgs` с текстом
  `unknown tool 'nonexistent'` (`crates/tools/src/registry.rs:317-323`) — или
  assert этого в существующих тестах `crates/tools`; политика в `crates/agent`
  не обязана знать registry.
- При изменении сигнатур/добавлении констант — обновить матрицу
  `kernel_matches_the_original_policy_matrix` (она сама прогонит все комбинации).

**`docs/formal/AUDIT.md`, `AUDIT.en.md`:** обновить строку F6 (`AUDIT.md:41` и EN
зеркало): после Option A `DangerFull` больше не спрашивает unknown; остаётся
расхождение только для write вне workspace (и, при необходимости, описать, что
read-only/preset-предохранители сохраняются). Проверить `formal/ApprovalGate.tla:1-55`
— модель `Policy="never"` разрешает всё; после A она точнее соответствует DangerFull
для unknown; safety-свойство по-прежнему проверяется для `Policy="ask"`. Если
модель/док упоминают старое поведение — исправить комментарии, не выдумывать
формальные утверждения.

**Вне объёма:** UI approval-карточки (`crates/server`, `crates/web`) —
не меняются; unknown/MCP просто перестают до них доходить в Full access.

### 5.5. Влияние на режимы (матрица)

| Режим/вход | `decide`/`decide_code` для `unknown`/`mcp__*` | Изменение |
|---|---|---|
| `ReadOnly` (mode=0, access=ReadOnly) | `OUTCOME_DENY_READ_ONLY` (для не-allowlist тулов) до unknown-ветки | без изменений |
| `WorkspaceWrite` (mode=1) | `OUTCOME_ASK_UNKNOWN` → `Decision::Ask("unknown tool")` | без изменений |
| `AutoReview` (mode=3) | `OUTCOME_ASK_UNKNOWN` → Ask (reviewer) | без изменений |
| `DangerFull` (mode=2, access=DangerFull) | **`OUTCOME_ALLOW`** для unknown/mcp; `decide → Decision::Allow` | **новое**: approval-карточки нет |
| DangerFull + preset Plan/Question (read-only role) | `full_access` обнуляет preset_denies; mode=DangerFull → Allow | новое, согласуется с комментарием `approval.rs:193-197` |
| DangerFull + `read_only_access=true` (прямой вызов `decide_code`) | `OUTCOME_DENY_READ_ONLY` (сначала) | без изменений |
| `preset_denies=true` | `OUTCOME_DENY_PRESET` (сначала) | без изменений |
| `TOOL_BASH` в DangerFull | `OUTCOME_ALLOW` (как раньше) | без изменений |
| `TOOL_BASH` вне DangerFull | `OUTCOME_ASK_SHELL` | без изменений |
| `TOOL_SUBAGENT..SCHEDULE` в DangerFull | раньше `OUTCOME_ASK_UNKNOWN` → Ask unknown; теперь `OUTCOME_ALLOW` | **меняется** (следствие A: Full access не спрашивает unknown) — проверить тестом |
| `TOOL_SUBAGENT..SCHEDULE` в Orchestration preset (не full) | `OUTCOME_ALLOW` | без изменений |
| Неизвестное имя в любом режиме | политика Allow (только DangerFull) → `ToolRegistry::execute` → `ToolError::InvalidArgs("unknown tool '<name>'")` | исполнения нет |

### 5.6. Критерии приёмки для I3 (t5)

1. При `access = danger_full` (PermissionMode::DangerFull) вызовы
   `mcp__atlassian-internal__jira_search_jql` и `unknown` проходят
   `ApprovalPolicy::check` без `Decision::Ask`/approval-карточки (тест с
   `DenyApprover`/счётчиком вызовов approver'а → `Ok(())`).
2. В WorkspaceWrite/ReadOnly/AutoReview поведение для unknown/MCP не изменилось
   (`Decision::Ask("unknown tool")` там, где и раньше; read-only deny — как раньше).
3. Незарегистрированное имя не исполняется: `ToolRegistry::execute` → ошибка
   `unknown tool '<name>'` (`crates/tools/src/registry.rs:317-323`), тело
   инструмента не запускается.
4. `cargo test -p dshr-kernels -p dshr-agent` зелёный; добавлены тесты из §5.4
   (включая исправленный `reference_decide` и оба направления для unknown/MCP).
5. `docs/formal/AUDIT*.md` (F6) и, при необходимости, комментарии TLA обновлены без
   ложных утверждений; других изменений поведения нет.
6. Нет платформо-зависимого кода.

## 6. D0 delta-требования (обязательны в объёме R1/I1/I2)

Полный текст — `docs/plans/2026-12-20-donor-refresh.md` §5–§7; ниже — те же
D0-R1-1…10, которые R1 обязан включить (и которые получат I1/I2):

| ID | Требование (включено в объём) |
|---|---|
| **D0-R1-1** | Провенанс: эталон — установленный DSH 0.3.0-rc.4, tag `dsh-v0.3.0-rc.4`, commit `22a53e1…` (`app.asar/dsh/package.json:4` в app.asar); ссылки на `da0d984`/0.2.3-alpha.4 как эталон UX недопустимы |
| **D0-R1-2** | `ui-sidebar-files`, `ui-input-trigger`, `ui-commands` побайтно те же, что в 0.2.3-alpha.4 (только версии зависимостей); требования к ним — требования 0.3.0-rc.4 без «нового дизайна»; правый sidebar и «/»-меню — недостающая реализация существующих поверхностей донора, а не новинка 0.3.0 |
| **D0-R1-3** | `ui-sidebar-right`: `isFullscreen()`, `enterFullscreen()`, `exitFullscreen()`; `toggleFullscreen` делегирует им; auto-fullscreen на узком viewport; fullscreen скрывает width-handle (`README.md:105`, `service.ts:294-298,654-669,804-809`) → критерий I1: fullscreen переключается в обе стороны |
| **D0-R1-4** | `ui-sidebar-documentpreview`: `newFilePreview` — `z.boolean().default(false).volatile()`; «Enable new file preview» в General settings (`settings.general.group.display.item`, id `new-file-preview`, order 35); on = read-only CodeMirror 6 поверх Code + Find in file (primary+F; Enter/Shift+Enter, Esc, case/word/regex, ≤100000) + chunk `client.source-preview.js`; **P2 optional, default off**; ограничения (reload сбрасывает поиск, regex может подвиснуть, ~433 KiB gzip) зафиксировать |
| **D0-R1-5** | `DocumentPreviewProps.scrollportRef` принимает второй необязательный аргумент `DocumentScrollNavigation` (`revealLine(line)`, `restoreScroll(top)`) для виртуализированных/редакторных рендереров; DOM-рендереры — по-старому (`contract.ts:43-58`) |
| **D0-R1-6** | `ui-layout`: ширины sidebar/rightbar сохраняются в `localStorage['dsh.layout.widths']`, clamp (sidebar 264–420 default 280; rightbar ≥300 и ≤70%; первый default 45% не сохраняется); drag без движения не меняет ширину (`README.md:65`, `stores.ts:14,91-100,191-207`) |
| **D0-R1-7** | Новые иконки/компоненты: `IconTerminalOutline*`, `IconAgentsOutline*`, `IconQuoteOutline*` (6 экспортов), `DropZone`, `HoverCard.side/gap/surface` — учесть в матрице дизайна; P3/optional, если не участвуют в выбранных поверхностях |
| **D0-R1-8** | Focus/caret композера: после выбора/закрытия «/»-меню фокус и сохранённое Lexical-выделение возвращаются в композер; `draftEditor.focus()` восстанавливает selection (`ui-conversation/src/client/input/facade.ts:691-692`, `input/editor/runtime.ts:172+`); каретка не прыгает в начало |
| **D0-R1-9** | Новые слоты D0 §3.3 — вне объёма R1/I1/I2: `conversation.session.panel.activity.item.{status,details,content,actions}`, `devtools.bottom.tab`, `plugins.item.control`, `tool.view.cordis`, `connectors.actions`, `connectors.custom`; новые пакеты также внедряются в существующие слоты (`plugins.tab`, `conversation.hero.options`, `conversation.input.overlay`, `conversation.chat.assistant-actions`, `sidebar.footer.action`, `shell.overlay`, `tool.call.toolview`, `plugins.bundle.config`, `sidebar.right.tab.document.office.native*`) — не новые имена |
| **D0-R1-10** | Запрет на устаревшие доказательства: не цитировать `decisions.json` (`:272,321,441,449,457` — ложный `equivalent-in-shell`), `reference-ui-packages.txt` (67 пакетов 0.2.3-alpha.4), `docs/PARITY.md:12` как доказательство эквивалентности; обновить их — INT (t10) / I1 в in-scope |

Также в силе для I1/I2 D0-I1-1…8 и D0-I2-1…5 (они приведены в §3.19 и §4.6 выше;
полный текст — D0 §6–§7).

## 7. Кросс-платформенность и проверяемые команды

### 7.1. Требования (P0)

- **Адреса/пути:** использовать эквивалент `parseFileAddress`/`fileAddressFor` из
  `A/dsh-util-workspace-path`: `\` → `/`, `encodeURIComponent` по сегментам,
  `:` диска сохраняется, декодирование по сегментам; Windows drive (`C:/x`) и UNC
  (`//server/share/x`) поддерживаются; `documentFileName`/суффиксный матчинг
  регистронезависим (`A/dsh-client-ui-sidebar-documentpreview/src/client/document/suffix.ts:9-35`).
- **Containment:** для Windows drive/UNC корней — без учёта регистра и варианта
  разделителей; для POSIX — case-sensitive (`A/dsh-client-ui-sidebar-files/README.md:54`);
  canonicalize/resolve symlink'ов — как в `fs_api.rs`/`dsh-api-workspace-files`
  (refuse symlink на файл при чтении, list follows dir symlink).
- **Сервер:** `PathBuf::join`/`std::path`, не строковая склейка; `sessionId` →
  `session.header.cwd` per-session; не полагаться на `state.config.workspace`
  для всех сессий; `maxFileBytes`/`maxLines` учитывают платформу одинаково; путь с
  пробелами/юникодом/`#`/`?`/`%`; не использовать shell для листинга; поиск (P2)
  — кроссплатформенный процесс/рипгреп.
- **Клавиатура:** логические `event.key` (`ArrowUp`, `ArrowDown`, `Enter`, `Tab`,
  `Escape`), `primary` modifier через общий shortcuts-сервис (`Cmd` на macOS, `Ctrl`
  на Windows/Linux — `A/dsh-client-ui-sidebar-documentpreview/README.md:74`); не
  хардкодить `metaKey`; IME composition — pass.
- **Локализация:** строки en/ru (минимум) для меню, рендереров, ошибок; не
  вставлять русские строки в en-словари и наоборот.
- **Сборка:** никаких `#[cfg(unix)]`-only решений, ломающих Windows; для
  платформенных веток — `#[cfg]` и тесты.

### 7.2. Команды верификации

Локально (macOS, из корня репозитория):

```sh
cargo test -p dshr-server
cargo test -p dshr-kernels -p dshr-agent
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
python3 scripts/check-doc-pairs.py
```

Кросс-платформенная матрица: `.github/workflows/ci.yml:18-24` — `ubuntu-latest`,
`macos-15-intel`, `windows-2025` (для изменённых тестов — те же команды;
`cargo test --workspace --doc` — `ci.yml:277`). Windows GUI-смоук — job
`windows-gui` (`.github/workflows/ci.yml:294+`); Linux/Windows e2e — через
имеющиеся VM/CI (`.vm/`, `scripts/web-e2e.py`) с приложением/сервером из
`target/debug/dshr`. Для ручной приёмки desktop — см. R2
(`docs/plans/2026-12-20-desktop-tool-clickthrough.md`, после t1).

Новые авто-проверки, которые должны появиться у I1/I2/I3 (предложения):

- `crates/server` unit/integration: `fileAddressFor/parseFileAddress`-совместимый
  парсинг; session-scope адреса с Unicode/`#`/`?`/пробелом; `stat/read/readBytes/
  list` (лимиты, ошибки, paging, session cwd); отсутствие чтения для unviewable;
- web-e2e: сценарии A-01…A-18 (открыть из ссылки/дерева, все форматы fixtures,
  viewer menu, wrap, reload, unsupported, ошибки), B-01…B-11 (`/` меню, секции,
  фильтр, клавиатура, выбор, popup /model /permission, /file, /feedback);
- agent/kernels: §5.4.

### 7.3. Определение готовности (definition of done)

- Все P0-пункты матриц A (A-01…A-18 по применимости) и B (B-01…B-11) выполнены с
  e2e/юнит-доказательствами; P1/P2 явно отмечены в отчёте реализации.
- `cargo test -p dshr-server`, `cargo test -p dshr-kernels -p dshr-agent`,
  `cargo check --manifest-path crates/desktop/Cargo.toml --locked`,
  `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`,
  `python3 scripts/check-doc-pairs.py` — зелёные.
- Ни одного ложного `equivalent-in-shell` для пяти пакетов R1 в итоговом
  `decisions.json`; `reference-ui-packages.txt` соответствует 0.3.0-rc.4 (74 пакета)
  — INT/I1.
- Все ссылки на источники в этом документе указывают на существующие файлы/строки
  (проверяемо: пути `A/...` читаются из app.asar; `H`, `W`, `D`, `crates/...` — в
  репозитории).

## 8. Вне объёма / открытые решения

- **Вне объёма R1:** полный floating/split dockkit, guide «More tools», плагинные
  документ-рендереры, `sidebar.right.tab.document.office.native` (нативный Office),
  `office-frame-forwarding`, поиск по workspace (P2), все новые пакеты 0.3.0-rc.4
  кроме влияющих на пять поверхностей; изменения легаси `/legacy` (кроме
  недопущения регрессий); UI approval-карточек (только политика I3).
- **Решения, принятые R1:** Option A для Full access/unknown (§5); `newFilePreview`
  — P2 optional default off; HTML scripted — P2; workspace search — P2; нативный
  Office — P2; Office Word/PowerPoint — **RV1 F1 (2026-12-21):** best-effort
  структурированный просмотр P1 (`.docx` абзацы/заголовки, `.pptx` текст,
  `.xlsx/.xls` листы), `.doc/.ppt` — guidance; PDF-конвертация через LibreOffice
  (`office-kit`) — **P2 deferred** (в dshr нет office-kit/LibreOffice-провайдера).
- **Открыто (уточнить при реализации):** конкретный формат серверных эндпоинтов
  `workspaceFiles` для Dark Harness (можно REST `/v1/workspace-files/*` +
  adapter в `next.js`); выбор библиотек PDF/Office/Excel (можно официальные
  вендорные или эквиваленты — важно поведение, не библиотека); сроки P1.
