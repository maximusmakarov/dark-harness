Русский | [English](2026-12-20-donor-refresh.en.md)

# D0. Актуализация данных донора DeepSeek Harness и delta дизайна 0.2.3-alpha.4 → 0.3.0-rc.4

- **Дата:** 2026-12-20 (Europe/Moscow).
- **Задача:** t11 (D0), роль `parity-analyst`, attempt 1.
- **Область изменений:** `reference/deepseek-harness.pin.json`,
  `reference/REFERENCE.md`, клон `reference/dsh-desktop/deepseek-harness` (git-ignored),
  этот документ. Продуктовый код (`crates/`, `scripts/`, `dist/`) не менялся.
- **Статус:** выполнено.

## 1. Вывод

**Отстаём — по справочным данным о доноре.** До D0 репозиторий был закреплён на
`deepseek-harness` `0.2.3-alpha.4` / `da0d9842537f4ce472691d53ad9467eaa5a0b0a8`
(бывшие `reference/deepseek-harness.pin.json:4-6`, `reference/REFERENCE.md:13-14`,
`crates/server/assets/vendor/decisions.json:3-8`,
`crates/server/assets/vendor/reference-ui-packages.txt:2-3`). Установленный
Desktop-эталон — **0.3.0-rc.4**, и это одновременно последний опубликованный
релиз донора.

| Параметр | Целевое значение |
|---|---|
| Версия | **0.3.0-rc.4** (`@deepseek-ai/dsh` dist-tags `latest` = `next` = `0.3.0-rc.4`) |
| Тег | `dsh-v0.3.0-rc.4` |
| Коммит | `22a53e17f6b4c38096bfa655da76c46f2f9887b3` (merge PR #10727, 2026-12-17 18:45:39 +0800) |
| Дата релиза | 2026-12-17T11:51:53Z (GitHub release), npm publish 2026-12-17T12:17:16Z |
| Установленный DSH | 0.3.0-rc.4 (`Info.plist`, `app.asar/dsh/package.json:4`) — **совпадает с целью** |
| UI-пакетов `dsh-client-ui-*` | **74** (в 0.2.3-alpha.4 — 67; +7 новых, −0) |

**Новее установленного 0.3.0-rc.4 ничего нет** (проверено 2026-12-20 21:40–21:45 MSK):
GitHub releases/tags — последний `dsh-v0.3.0-rc.4`; npm dist-tags — `latest`/`next`
`0.3.0-rc.4`; `alpha` = `0.3.0-alpha.1`. `master` HEAD
`9e7a0955611d0ce6ad198b8b750cbb90ee1d120b` (2026-12-17T11:31:37Z) на 258 коммитов
впереди тега, но его корневой `package.json` всё ещё `0.3.0-rc.4`, и это не
опубликованный релиз — целью остаётся тег `dsh-v0.3.0-rc.4`.

**Важно для объёма R1/I1–I2.** «Нового дизайна» правого файлового sidebar и
«/»-меню относительно 0.2.3-alpha.4 нет: `ui-sidebar-files`, `ui-input-trigger`,
`ui-commands` по исходникам и README **не изменились** (только версии зависимостей),
`ui-sidebar-right` получил аддитивные fullscreen-методы, а самый заметный
дизайн-дельт — `newFilePreview` в `ui-sidebar-documentpreview` (default `false`,
read-only CodeMirror 6 + поиск Mod+F) и сохранение ширин колонок в `ui-layout`
(`localStorage['dsh.layout.widths']`). Токены/темы/типографика (`ui-theme`) не
менялись. Настоящий разрыв Dark Harness — не в этой дельте, а в том, что
`decisions.json` помечает `ui-sidebar-right/-files/-documentpreview`,
`ui-input-trigger`, `ui-commands` статусом `equivalent-in-shell` и они не
вендорены (строки 272, 321, 441, 449, 457); это объём R1/I1–I2.

## 2. Сверка источников (2026-12-20)

| # | Что проверено | Факт | Источник |
|---|---|---|---|
| 1 | npm `@deepseek-ai/dsh` dist-tags | `latest=0.3.0-rc.4`, `next=0.3.0-rc.4`, `alpha=0.3.0-alpha.1`; 55 версий; `0.3.0-rc.4` опубликована 2026-12-17T12:17:16Z, `modified` 2026-12-18T08:51:46Z | `https://registry.npmjs.org/@deepseek-ai/dsh` |
| 2 | npm dist-tags UI-пакетов | `next=0.3.0-rc.4` у всех проверенных; **`latest` устаревший** у ряда пакетов (`ui-sidebar-right` 0.1.5-alpha.1, `ui-sidebar-documentpreview` 0.1.5-alpha.2, `ui-input-trigger`/`ui-commands` 0.0.1-rc.3, `ui-theme`/`ui-primitives`/`ui-slots`/`ui-layout`/`ui-sidebar` 0.0.1-rc.1) → брать `next` или точный пин рантайма | `https://registry.npmjs.org/-/package/@deepseek-ai%2Fdsh-client-ui-<name>/dist-tags` |
| 3 | GitHub releases | последний `dsh-v0.3.0-rc.4` (prerelease, published 2026-12-17T11:51:53Z); тело: Bash tool принимает вызов без `description` | `https://api.github.com/repos/deepseek-ai/deepseek-harness/releases?per_page=10` |
| 4 | GitHub tags (топ-5) | `dsh-v0.3.0-rc.4` 22a53e17…, `rc.3` 181d6850…, `rc.2` 3c8592f5…, `rc.1` bb6cdc38…, `alpha.1` 741a7ae1… | `https://api.github.com/repos/deepseek-ai/deepseek-harness/tags?per_page=12` |
| 5 | Тег `dsh-v0.3.0-rc.4` | `object.sha = 22a53e17f6b4c38096bfa655da76c46f2f9887b3`; `git log -1` = 2026-12-17 18:45:39 +0800 | `git/ref/tags/dsh-v0.3.0-rc.4`; локальный клон |
| 6 | master HEAD | `9e7a0955611d0ce6ad198b8b750cbb90ee1d120b`, 2026-12-17T11:31:37Z; ahead 258 / behind 0 к тегу; корневой `package.json` = `0.3.0-rc.4` | `commits?sha=master`; `compare/22a53e1...9e7a095`; `raw.githubusercontent.com/.../master/package.json` |
| 7 | Установленный бандл | `CFBundleShortVersionString` = `0.3.0-rc.4`, `CFBundleVersion` = `0.3.0-rc.4` | `/Applications/DeepSeek Harness.app/Contents/Info.plist` |
| 8 | Рантайм в app.asar | `@deepseek-ai/dsh-desktop-runtime` `version: "0.3.0-rc.4"`, зависимость `@deepseek-ai/dsh`: `0.3.0-rc.4` | `app.asar/dsh/package.json:4,13` |
| 9 | Установленные UI-пакеты | 74 каталога `dsh-client-ui-*`; у всех `package.json` версия `0.3.0-rc.4`; всего 392 пакета `@deepseek-ai/*` в `node_modules` | `app.asar/dsh/node_modules/@deepseek-ai/` |
| 10 | Установленное == npm | `src/` и `README.md` 4 ключевых пакетов (`ui-sidebar-right`, `ui-commands`, `ui-input-trigger`, `ui-sidebar-documentpreview`) побайтно совпали с тарболлами npm `0.3.0-rc.4` (кроме сгенерированных `*.d.ts`) | сверка tar-распаковок `/tmp/newtgz/*` |
| 11 | Бывший пин | `tag: dsh-v0.2.3-alpha.4`, `version: 0.2.3-alpha.4`, `commit: da0d984…`, `date: 2026-12-05T20:54:56+08:00` | старое содержимое `reference/deepseek-harness.pin.json:4-7` |
| 12 | Реестр вендора | 40 `vendored` (38 `ui-*` + `cordis` + `zod`), 29 `missing` (28 `equivalent-in-shell`, 1 `external-boundary`); reference-блок всё ещё `dsh-v0.2.3-alpha.4` | `crates/server/assets/vendor/decisions.json:3-8` |
| 13 | Список UI-пакетов вендора | 67 обязательных пакетов из `da0d984` (`git ls-tree HEAD:packages/client`) | `crates/server/assets/vendor/reference-ui-packages.txt:1-3` |

`app.asar` здесь и далее = `/Applications/DeepSeek Harness.app/Contents/Resources/app.asar`;
абсолютный путь пакета — `app.asar/dsh/node_modules/@deepseek-ai/<pkg>/…`.

### Что обновлено в `reference/`

| Артефакт | Было | Стало |
|---|---|---|
| `reference/deepseek-harness.pin.json` | `0.2.3-alpha.4` / `da0d984` / `2026-12-05…` | `tag=dsh-v0.3.0-rc.4`, `version=0.3.0-rc.4`, `commit=22a53e1…`, `date=2026-12-17T18:45:39+08:00`, `released_at=2026-12-17T11:51:53Z`; добавлены `npm_dist_tags`, `master_head(_date)`, `installed`, актуальный `sparse` (30 путей) |
| `reference/REFERENCE.md` | пин/установленный DSH — 0.2.3-alpha.4 / 0.2.2-rc.2; раздел «Что нового» только про 0.2.3-alpha.4 | таблица, раздел про upstream-клон, «Что нового в 0.3.0-rc.4 для UX-паритета», команды обновления по тегу |
| `reference/dsh-desktop/deepseek-harness` | detached HEAD `da0d984` (0.2.3-alpha.4) | detached HEAD `22a53e1` (`dsh-v0.3.0-rc.4`); в sparse-checkout добавлены `packages/client/ui-{sidebar-right,sidebar-files,sidebar-documentpreview,input-trigger,commands}`; каталог ~225 МБ, `git status` чист |
| `crates/server/assets/vendor/decisions.json`, `reference-ui-packages.txt` | 0.2.3-alpha.4, 67 пакетов, 29 `missing` | **не менялись** — `crates/` вне объёма D0; это задача интеграции (INT/t10) и/или I1 (t3) |

Примечание: `reference/dsh-desktop/upstream.json` — это каналы community-плагина
`dsh-plugin-desktop`, к пину официального upstream отношения не имеет, не трогался.

## 3. Матрица отличий 0.2.3-alpha.4 → 0.3.0-rc.4

### 3.1. Инвентарь пакетов

- `dsh-client-ui-*`: **67 → 74**, удалённых нет, **7 новых**:

| Новый пакет | Описание (`package.json:3`) | Отношение к R1/I1–I2 |
|---|---|---|
| `dsh-client-ui-connectors` | Plugins page tab: official connectors + custom MCP servers | вне объёма; MCP-управление, не approval |
| `dsh-client-ui-cordis` | Cordis dynamic-plugin definition card (`cordis_define` tool row, run/stop) | вне объёма; даёт слот `tool.view.cordis` |
| `dsh-client-ui-device-info` | On-demand browser device information from User-Agent/browser APIs | вне объёма (tool-контекст) |
| `dsh-client-ui-exec-host` | New Session option: execution host and directory for tool calls | вне объёма; влияет на создание сессии |
| `dsh-client-ui-office-frame-forwarding` | Experimental Desktop Office native read-only preview | опционально для I1 (нативный Office-превью), **не обязателен** для базового паритета |
| `dsh-client-ui-read-aloud` | Read assistant replies aloud from the message action row | вне объёма |
| `dsh-client-ui-slot-inspector` | Experimental Slot/Factory tree inspector tab in Developer tools | вне объёма; даёт слот `devtools.bottom.tab` |

- Общие изменения метаданных всех 67 старых пакетов: версии внутренних
  зависимостей подняты на `0.3.0-rc.4`; `cordis` `~4.2.0-alpha.3` → `~4.2.1`;
  `schemastery` `~3.20.0-alpha.3` → `~3.20.1`; из публикуемых `package.json` убран
  блок `scripts` (`bundle`/`watch`, `tsdown`) — на дизайн не влияет.
- **Исходники менялись у 24 из 67** пакетов: `agent-preset`, `agent-team`,
  `approval`, `attachment`, `chat`, `conversation`, `deliverables`, `jobs`,
  `layout`, `plugin-manager`, `primitives`, `reference`, `session-panel`,
  `session-status`, `settings`, `settings-general`, `settings-models`,
  `sidebar-documentpreview`, `sidebar-right`, `sidebar-terminal`, `subagent`,
  `tool`, `trajectory`, `user-questions`. Из них 12 сейчас вендорены
  (`agent-preset`, `agent-team`, `chat`, `conversation`, `deliverables`, `jobs`,
  `layout`, `primitives`, `reference`, `session-panel`, `subagent`, `trajectory`),
  12 — в `missing` (`approval`, `attachment`, `plugin-manager`, `session-status`,
  `settings`, `settings-general`, `settings-models`, `sidebar-documentpreview`,
  `sidebar-right`, `sidebar-terminal`, `tool`, `user-questions`).
- **Без изменений исходников `src/`** (у части из них обновился только README и/или
  `package.json`; 43 пакета): в том числе все три поверхности «/»-меню —
  `ui-sidebar-files`, `ui-input-trigger`, `ui-commands`, а также `ui-theme`,
  `ui-slots`, `ui-brand-official`, `ui-workspace`, `ui-session`, `ui-sidebar`,
  `ui-dockkit`, `ui-shortcuts`, `ui-renderer`, `ui-react` и др.
  Контрольные хэши (`src/` без `*.d.ts`, sha256, первые 16 hex):
  `ui-sidebar-files` `3c39fe3824eb3014` (old=new), `ui-input-trigger`
  `979a4161d01cd0a7` (old=new, и `lib/client.js` совпал: `afb3114bd869aaae`),
  `ui-commands` `4d5ede28c441c52d` (old=new, `lib/client.js` `9ec3e252edff9dd2`).
  README этих трёх пакетов также побайтно совпал.

### 3.2. Ключевые поверхности (то, что нужно R1/I1–I2)

| Пакет | Дельта 0.2.3-alpha.4 → 0.3.0-rc.4 | Доказательство |
|---|---|---|
| `ui-sidebar-files` | **Нет изменений** исходников/README | package.json:4 `0.3.0-rc.4`; хэш `src` совпал |
| `ui-input-trigger` | **Нет изменений** исходников/README | то же |
| `ui-commands` | **Нет изменений** исходников/README | то же |
| `ui-sidebar-right` | Аддитивно: `isFullscreen()`, `enterFullscreen()`, `exitFullscreen()` в `ctx.sidebarRight`; `toggleFullscreen(target)` теперь делегирует `exitFullscreen()`/`enterFullscreen()`; новое действие стора `setFullscreen(sessionId, fullscreen, autoFullscreen)` — один шаг истории (narrow auto-fullscreen учитывается) | README.md:105; `src/client/service.ts:294-298,654-669,804-809`; `src/client/stores.ts:284,346-358` |
| `ui-sidebar-documentpreview` | 1) Новый конфиг **`newFilePreview`** (`boolean`, default **`false`**, volatile) и переключатель «Enable new file preview» в General settings (id `new-file-preview`, order 35). При включении Code-рендерер получает read-only **CodeMirror 6**-тело (shadow priority −1, тот же key `@deepseek-ai/dsh-client-ui-sidebar-documentpreview/code`), поиск **Find in file** (primary+F, т.е. Cmd+F/Ctrl+F) через fixed shortcut `documentPreview.source.find`, панель поиска (case/word/regex, до 100 000 совпадений), новый чанк **`lib/client.source-preview.js`** (~433 KiB gzip), новые deps `@codemirror/*` и peer `dsh-client-ui-shortcuts`. 2) `DocumentPreviewProps.scrollportRef` теперь `(scrollport, navigation?: DocumentScrollNavigation)`; новый экспорт `DocumentScrollNavigation` (`revealLine`, `restoreScroll`) для виртуализированных рендереров. 3) `TextPreview` переведён с ref на state + owned navigation | README.md:72,74,133,159; `src/index.ts:11,23`; `src/client/index.ts:42,58,147`; `src/client/document/contract.ts:43-58`; `src/client/source/index.ts:17,29,33-40,71-98`; `src/client/source/SettingsRow.tsx`; `lib/client.source-preview.js` |
| `ui-layout` | Ширины sidebar/rightbar теперь **сохраняются** между перезагрузками: `createSnapshotStore(..., {persist:{name:'dsh.layout.widths'}})`, `saveLayoutWidths()`; при восстановлении валидируются/clamp (sidebar 264–420 → default 280; rightbar min 300, 70% ceiling на рендере; первый дефолтный 45% не сохраняется); нажатие на drag-handle без движения больше не перезаписывает ширину. Sidebar/rightbar размеры и fullscreen-механика — как раньше | README.md:65; `src/client/stores.ts:14,91-100,106-140,191-207`; `src/client/index.ts:184-188`; `src/client/AppFrame.tsx` (drag: moved-origin) |
| `ui-primitives` | Новый компонент **`DropZone`** (+ `DropZoneProps`, `DropZoneRect`) для drop-зон при внутреннем drag; **3 новые outline-иконки** (regular/medium): `IconTerminalOutline*`, `IconAgentsOutline*`, `IconQuoteOutline*`; `HoverCard` получил `side?: 'end'\|'start'`, `gap?`, `surface?: 'dark'\|'theme'`; правки CSS `Menu` (`--dsh-menu-above-inset`) и markdown-таблиц (`md-table-wide` hook, `:where`) | `src/client/index.ts:85-86`; `src/client/icons/index.tsx:696-710`; `src/client/icons/artwork.ts:146-148`; `src/client/HoverCard.tsx:70-90`; `src/client/HoverCard.module.css`; `DropZone.tsx` |
| `ui-conversation` | `draftEditor.focus()` восстанавливает сохранённое Lexical-выделение (иначе каретка падала в начало); `QueueDock.appendToDraft` (правка очереди возвращается в черновик, если composer отказал — busy/released); `submission-analytics` case `chat`; `QueueDock` правки edit-in-flight | `src/client/input/facade.ts:691-692`; `src/client/input/editor/runtime.ts:172+`; `src/client/queue/QueueDock.tsx:40,112,149` |
| `ui-chat` | 10 файлов: `AssistantMarkdown`, `ChatView`, `MessageItem`, `TurnNavigator`, `TurnTriggerNodeView`, `text-interaction`, `tool` node | `src/client/chat/*` (хэши файлов изменились) |
| `ui-approval` | `ApprovalCard.tsx`, `ApprovalPanel.module.css`, `contract/slots.ts`, locales | 4 файла |
| `ui-session-panel` | Новая «activity»-лента: `ActivitySection`, `ActivityStatusIcon`, `island.ts`; 4 новых слота (см. 3.3); удалён `section-head-cursor` CSS-хук | `src/client/slots.ts:30,41,50,64`; `ActivitySection.tsx` |
| `ui-settings-general` / `ui-settings-models` | 1 файл `SettingsRoot.tsx` (хост для строк вроде new-file-preview); `ModelsGuideLink` | — |
| `ui-theme` | **Исходники `src/` не изменились** → токены, темы (light/dark), шрифты (Montserrat), размеры/типографика — те же; в README лишь удалена ссылка на `.agents`-заметку | `src/` идентичен; README diff — 1 удалённая строка-ссылка |
| `ui-workspace`, `ui-session`, `ui-slots` | Исходники не изменились | хэши совпали |
| остальные `ui-*` | Мелкие правки см. §3.4 | — |

Детали, которые полезны R1/I1 (текст README установленного пакета):

- `ui-sidebar-right`: `isFullscreen()` возвращает `true` только для expanded+fullscreen
  (вкл. auto-fullscreen на узком viewport); `enterFullscreen()` расширяет колонку
  (если свёрнута) и включает fullscreen; `exitFullscreen()` выходит из fullscreen,
  не трогая collapsed/docked. `toggleFullscreen(target)` проверяет
  `isTargetCurrent`/`host!=='float'`/`isExpanded()` и затем вызывает
  `exitFullscreen()` либо `enterFullscreen()` (README.md:105; service.ts:804-809).
- `ui-sidebar-documentpreview`: `newFilePreview` **не меняет** имя, типы файлов и
  место Code-рендерера в меню viewer'а; при выключении возвращается штатное тело.
  Это **opt-in**, baseline-паритет (Markdown/code/text/изображения/PDF/HTML/Office/
  таблицы) от него не зависит. Find in file работает только при включённой опции;
  reload сбрасывает поиск; regex может подвесить страницу; при сбое чанка/редактора
  Code-тело откатывается до штатного до перезагрузки страницы.

### 3.3. Слоты: дельта

Сравнение всех строковых литералов-имён слотов/ключей в `src/` старых 67 и новых
74 пакетов: **новых слотов 9, удалённых/переименованных — 0.**

| Новый слот | Регистрант | Объявление |
|---|---|---|
| `conversation.session.panel.activity.item.status` | `ui-session-panel` | `src/client/slots.ts:30` |
| `conversation.session.panel.activity.item.details` | `ui-session-panel` | `src/client/slots.ts:41` |
| `conversation.session.panel.activity.item.content` | `ui-session-panel` | `src/client/slots.ts:50` |
| `conversation.session.panel.activity.item.actions` | `ui-session-panel` | `src/client/slots.ts:64` |
| `devtools.bottom.tab` | `ui-slot-inspector` | `src/client/index.ts:24-25` |
| `plugins.item.control` | `ui-plugin-manager` | `src/client/slot-contract.ts:168` |
| `tool.view.cordis` | `ui-cordis` | `src/client/slots.ts:31` |
| `connectors.actions` | `ui-connectors` | `src/client/mount.ts:53,64-65` |
| `connectors.custom` | `ui-connectors` | `src/client/mount.ts:53,61-62` |

Слоты, на которые опираются R1/I1/I2, **не менялись**: `sidebar.right.*`,
`sidebar.files.*`, `sidebar.right.tab.document*`, `sidebar.files.navigator*`,
`conversation.*` (input-trigger/conversation подключаются через существующие слоты),
`input-trigger`/`commands` своих слотов не добавляли. Состав слотов пяти R1-пакетов
в 0.3.0-rc.4 == 0.2.3-alpha.4.

### 3.4. Токены / темы / иконки / типографика / разметка

- **Токены и темы:** `dsh-client-ui-theme` не менялся (ни `src/`, ни стили);
  семантические алиасы `--dsw-*` и `@property`-хуки те же. Изменений дизайн-системы
  в токенах нет.
- **Типографика/шрифты:** без изменений (`ui-theme`, `ui-brand-official` src не
  менялись). `--dsw-font-*`/Montserrat те же.
- **CSS-переменные:** добавлено 15, удалено 3 — все компонентно-локальные:
  + `--dsh-font-mono` (`ui-cordis`), `--dsh-hover-card-gap`,
  `--dsh-hover-card-low-start`, `--dsh-menu-above-inset` (`ui-primitives`),
  `--dsh-composer-notice-edge` (`ui-agent-preset`), `--office-content-scale`
  (`ui-office-frame-forwarding`), `--section-fold-opacity`,
  `--section-grip-cursor`, `--section-grip-pointer-events` (`ui-session-panel`),
  `--slot-inspector-*`, `--tree-depth` (`ui-slot-inspector`);
  − `--dsh-table-spare`, `--dsl-virtual-list-width` (`ui-chat`),
  `--section-head-cursor` (`ui-session-panel`). В `crates/server/assets/next/next.js`
  удалённые переменные не используются; они есть только в старых вендорных
  `ui-chat/client.js` и `ui-session-panel/client.js`. При обновлении этих
  вендорных пакетов до 0.3.0-rc.4 перепроверить кастомный CSS.
- **Иконки:** +6 экспортов (`IconTerminalOutlineRegular/Medium`,
  `IconAgentsOutlineRegular/Medium`, `IconQuoteOutlineRegular/Medium`) из трёх
  artwork-ключей `terminal-outline`, `agents-outline`, `quote-outline`.
- **Разметка/структура:** `DropZone` (портал, `data-drop-zone`), правки `HoverCard`
  и `Menu`, markdown-таблицы: широкие таблицы (≥4 колонок) сохраняют natural width
  через `.md-table-wide`, но политика ширины отдана хосту; `CodeMirror`-превью
  (`SourceBody`) + `SettingsRow`; правый sidebar — без изменений разметки, кроме
  fullscreen API; layout — сохранение ширин.
- **Прочие изменённые пакеты (сводка):**
  `agent-preset` — новый composer-seat/preset picker и notice (7 новых файлов);
  `agent-team`/`subagent`/`jobs` — activity-представления (`SubagentRowActions`,
  `JobActivityViews`, удалены встроенные секции в пользу activity-слотов);
  `plugin-manager` — `plugins.item.control` (удалён `PluginsSettingsLink`);
  `reference` — `SessionDrop`/`session-drop` (drag сессии);
  `sidebar-terminal` — `TerminalHandBack.tsx`;
  `user-questions` — `QuestionComposer`/`question-reply`;
  `tool`, `trajectory`, `approval`, `attachment`, `chat`, `deliverables`,
  `session-status`, `settings`, `settings-models` — точечные правки без новых
  контрактов для R1/I1–I2.

## 4. Несовместимые контракты и риски

| # | Контракт/риск | Тип | Что делать |
|---|---|---|---|
| C1 | `@deepseek-ai/cordis` `~4.2.1` (в `decisions.json:15` вендорён `4.2.0-alpha.3`) | несовместимость окружения при смешивании версий | Не смешивать пакеты 0.2.3-alpha.4 и 0.3.0-rc.4: все `dsh-client-ui-*` строго `0.3.0-rc.4`, cordis `4.2.1` (как в установленном рантайме) |
| C2 | `ui-sidebar-documentpreview`: `scrollportRef: (el, navigation?) => void` вместо `RefCallback<HTMLElement>` | аддитивное расширение (старые обработчики с 1 аргументом совместимы) | При копировании контракта 0.3.0-rc.4 обновить тип; для обычного DOM-рендерера второй аргумент не передаётся |
| C3 | `ui-sidebar-documentpreview`: `newFilePreview` default `false`; новые deps `@codemirror/{commands,language,language-data,search,state,view}`; peer `dsh-client-ui-shortcuts`; чанк `client.source-preview.js` | аддитивно/опционально | Baseline-паритет без фичи; если включать — тянуть весь набор или не включать вовсе |
| C4 | `ui-layout`: новый persist-ключ `dsh.layout.widths` и поведение drag | изменение поведения (не API) | Учесть в тестах/приёмке I1: ширины переживают reload; клик без движения — no-op |
| C5 | `ui-primitives`: удалены CSS-хуки `--dsh-table-spare`, `--dsl-virtual-list-width`, `--section-head-cursor`; добавлены новые экспорты | аддитивно для импорта, потенциально ломающе для переопределений CSS | Проверить кастомный CSS Dark Harness; новых ссылок в `next.js` нет |
| C6 | `ui-sidebar-right`: новые методы сервиса | аддитивно | I1: реализовать/пробросить fullscreen API, не ломая `toggleFullscreen` |
| C7 | `master` впереди тега на 258 коммитов, но версия та же | процессный риск | Ориентир — тег `dsh-v0.3.0-rc.4`/`22a53e1` и установленный 0.3.0-rc.4, не `master` |
| C8 | `decisions.json:3-8` и `reference-ui-packages.txt:1-3` устарели (0.2.3-alpha.4, 67 пакетов; 29 `missing`); `docs/PARITY.md:12` упоминает `da0d984` | документационный долг | D0 их не менял (crates/, docs/ вне разрешённых путей кроме docs/plans): обновить в INT (t10) и/или I1 в своих in-scope файлах |

## 5. Delta-требования для R1 (t2) — что добавить в объём

Источник истины — установленный DSH 0.3.0-rc.4; `reference/dsh-desktop/deepseek-harness`
теперь тоже на `22a53e1` (0.3.0-rc.4), но в его sparse-наборе только 5 UI-пакетов R1.
Добавить в `docs/plans/2026-12-20-dsh-parity-requirements.md`:

- **D0-R1-1 (провенанс).** В шапке и в каждой таблице требований указать эталон:
  установленный DSH **0.3.0-rc.4**, tag `dsh-v0.3.0-rc.4`, commit `22a53e1…`
  (`app.asar/dsh/package.json:4`). Ссылки на `da0d984`/0.2.3-alpha.4 как эталон UX
  недопустимы (только как «до»).
- **D0-R1-2 (неизменившиеся поверхности).** Зафиксировать, что
  `ui-sidebar-files`, `ui-input-trigger`, `ui-commands` в 0.3.0-rc.4 побайтно те же,
  что в 0.2.3-alpha.4, поэтому их требования/строки — это требования 0.3.0-rc.4
  без «нового дизайна»; правый файловый sidebar и «/»-меню надо описывать как
  **недостающую в Dark Harness реализацию существующих поверхностей донора**, а не
  как новинку 0.3.0.
- **D0-R1-3 (sidebar-right fullscreen).** Добавить в раздел правого sidebar:
  `isFullscreen()`, `enterFullscreen()`, `exitFullscreen()` и поведение
  `toggleFullscreen` (README.md:105; service.ts:294-298,654-669,804-809), состояние
  fullscreen на узком viewport (auto), что fullscreen скрывает width-handle.
  Критерий приёмки I1: кнопка/шорткат fullscreen переключает полноэкранный режим
  правой панели в обе стороны.
- **D0-R1-4 (documentpreview `newFilePreview`).** Явно перечислить: базовые
  рендереры и их приоритеты не изменились; «Enable new file preview» в General
  settings (`settings.general.group.display.item`, id `new-file-preview`, order 35),
  `newFilePreview: z.boolean().default(false).volatile()`; включённый режим =
  read-only CodeMirror 6 поверх штатного Code-рендерера + Find in file
  (primary+F; Enter/Shift+Enter, Esc, case/word/regex, до 100 000 совпадений) +
  чанк `client.source-preview.js`. Рекомендация: включить в R1 как **P2
  опциональный** пункт с критерием «по умолчанию выключено, базовый Code-рендер
  не деградирует»; ограничения (поиск сбрасывается на reload, regex может
  подвиснуть, ~433 KiB gzip) зафиксировать.
- **D0-R1-5 (documentpreview scrollport contract).** Указать, что
  `DocumentPreviewProps.scrollportRef` принимает второй необязательный аргумент
  `DocumentScrollNavigation` (`revealLine(line)`, `restoreScroll(top)`), нужный
  виртуализированным/редакторным рендерерам; DOM-рендереры работают по-старому
  (`src/client/document/contract.ts:43-58`).
- **D0-R1-6 (ui-layout widths).** Требование: ширины sidebar/rightbar сохраняются
  в `localStorage['dsh.layout.widths']`, диапазоны 264–420 (default 280) и ≥300 /
  ≤70% (первый дефолт 45%, не сохраняется), drag без движения не меняет ширину
  (README.md:65; stores.ts:14,91-100,191-207).
- **D0-R1-7 (иконки/компоненты дизайн-системы).** Учесть в матрице дизайна
  новые `IconTerminalOutline*`, `IconAgentsOutline*`, `IconQuoteOutline*`,
  `DropZone`, `HoverCard.side/gap/surface` — пометить как P3/optional, если они не
  участвуют в выбранных поверхностях R1.
- **D0-R1-8 (focus/caret композера).** В требованиях «/»-меню и клавиатуры указать:
  после выбора строки/закрытия меню фокус и сохранённая каретка возвращаются в
  композер (в 0.3.0-rc.4 `draftEditor.focus()` восстанавливает Lexical selection —
  `ui-conversation/src/client/input/facade.ts:691-692`,
  `input/editor/runtime.ts:172+`). Критерий: каретка не прыгает в начало.
- **D0-R1-9 (слоты вне объёма).** Перечислить новые слоты §3.3 как «вне объёма
  R1/I1/I2» (session-panel activity, devtools.bottom.tab, plugins.item.control,
  tool.view.cordis, connectors.actions, connectors.custom), чтобы их не приняли за
  пропущенные требования. Новые пакеты также внедряются в существующие слоты
  (`plugins.tab`, `conversation.hero.options`, `conversation.input.overlay`,
  `conversation.chat.assistant-actions`, `sidebar.footer.action`, `shell.overlay`,
  `tool.call.toolview`, `plugins.bundle.config`, `sidebar.right.tab.document.office.native*`)
  — это не новые имена слотов, а новые регистранты.
- **D0-R1-10 (запрет на устаревшие доказательства).** Не цитировать
  `decisions.json`/`reference-ui-packages.txt`/`docs/PARITY.md:12` как
  доказательство эквивалентности: они описывают 0.2.3-alpha.4 и помечают пять
  R1-пакетов `equivalent-in-shell` (строки 272, 321, 441, 449, 457) — это и есть
  не закрытый разрыв.

## 6. Delta-требования для I1 (t3) — что добавить в объём

- **D0-I1-1 (провенанс вендоринга).** Брать исходники/тарболлы
  `@deepseek-ai/dsh-client-ui-*@0.3.0-rc.4` (npm `next`), а не 0.2.3-alpha.4 из
  `decisions.json`/`reference-ui-packages.txt`; записать в
  `docs/plans/2026-12-20-ui-implementation.md` точные tarball URL/хэши. Не брать
  `latest` у UI-пакетов (он устарел).
- **D0-I1-2 (ui-sidebar-right 0.3.0-rc.4).** Если вендорить/копировать пакет —
  только версию с `isFullscreen/enterFullscreen/exitFullscreen` и новым
  `setFullscreen` (`service.ts:294-298,654-669`; `stores.ts:346-358`). Тест:
  fullscreen toggle (вкл/выкл, narrow auto-fullscreen) не ломает вкладки/закрытие.
- **D0-I1-3 (ui-sidebar-documentpreview 0.3.0-rc.4).** Baseline-рендереры
  (Markdown/code/text/PNG-JPEG-GIF-WebP-BMP-ICO-SVG/PDF/HTML/Office/xlsx-xls-csv-tsv)
  — как в R1; новые файлы `src/client/source/*`, настройка `newFilePreview`
  (default false) и чанк `client.source-preview.js`, deps `@codemirror/*` и peer
  `dsh-client-ui-shortcuts`, обновлённый тип `scrollportRef`. Если по R1
  `newFilePreview` обязателен — реализовать целиком (с Mod+F, overlay-панелью,
  состояниями); если нет — не включать по умолчанию и зафиксировать отложенность.
  Критерий: при выключенной опции Code-рендер работает как раньше.
- **D0-I1-4 (ui-layout widths).** Реализовать/проверить persist ширин в
  `localStorage['dsh.layout.widths']`, диапазоны/defaults и no-op drag
  (README.md:65; stores.ts:14,191-207). Добавить unit/e2e-проверку «reload
  сохраняет ширину правой панели», «клик по ручке без движения не меняет ширину».
- **D0-I1-5 (ui-primitives).** Если обновлять вендорный `ui-primitives` до
  0.3.0-rc.4 — синхронизировать экспорты (`DropZone`, 6 icon-экспортов,
  `HoverCard` props) и проверить, что кастомный CSS не зависит от удалённых
  `--dsh-table-spare`/`--dsl-virtual-list-width`/`--section-head-cursor`.
  Иначе оставить старые версии пакетов (они внутренне согласованы) и не смешивать.
- **D0-I1-6 (версии/зависимости).** Все `dsh-client-ui-*` — одной версии
  `0.3.0-rc.4`; при вендоринге cordis — `4.2.1` (в `decisions.json:15` сейчас
  `4.2.0-alpha.3`). Проверка: `scripts/check-vendor-inventory.py` проходит после
  обновления `reference-ui-packages.txt` (в in-scope I1 `crates/server/`).
- **D0-I1-7 (реестр вендора).** В рамках in-scope `crates/server/assets/vendor`
  обновить `reference-ui-packages.txt` на 74 пакета `0.3.0-rc.4` и
  `decisions.json.reference` (tag/version/commit `22a53e1`) + статусы пяти
  R1-пакетов (снять `equivalent-in-shell`, отметить реализованный путь) — либо
  явно передать это INT (t10); не оставлять ложное `equivalent-in-shell`.
- **D0-I1-8 (вне объёма).** `ui-office-frame-forwarding` (экспериментальный
  нативный Desktop Office preview) и остальные 6 новых пакетов в объём I1 не
  входят; зафиксировать как отложенное/optional.

## 7. Delta-требования для I2 (t4) — что добавить в объём

- **D0-I2-1 (источник).** `ui-input-trigger` и `ui-commands` в 0.3.0-rc.4
  идентичны 0.2.3-alpha.4 по исходникам/README → нового UX-дизайна «/»-меню нет;
  цитировать установленные `README.md`/`src/` 0.3.0-rc.4 (91 и 105 строк README
  соответственно), а не пересказ. В отчёте отметить, что набор кандидатов
  data-driven, поэтому перечислять команды/строки надо по установленному
  приложению 0.3.0-rc.4 (R1), а не по старому пину.
- **D0-I2-2 (фокус и каретка).** После выбора/отмены пункта меню фокус остаётся в
  композере, а каретка/выделение восстанавливаются (см. D0-R1-8; `facade.ts:691-692`,
  `runtime.ts:172+`). Добавить проверку: выбор строки через Enter/Tab/клик не
  теряет фокус и не ставит каретку в начало; Esc возвращает фокус в композер.
- **D0-I2-3 (слоты/контракты).** Новых/переименованных слотов для
  input-trigger/commands в 0.3.0-rc.4 нет; не выдумывать слоты из §3.3
  (session-panel activity, devtools, plugins.item.control, tool.view.cordis — не
  про «/»-меню).
- **D0-I2-4 (совместимость conversation).** `ui-conversation` изменился точечно
  (focus/QueueDock) — если I2 опирается на его контракт композера, сверить с
  0.3.0-rc.4 (`QueueDock.appendToDraft` не относится к меню; трогать не нужно).
- **D0-I2-5 (проверка после I1).** Так как I2 идёт после I1, убедиться, что
  правый sidebar/layout-изменения I1 не перехватывают Mod+F/фокус композера:
  «/»-меню и find-in-file не конфликтуют по клавишам (Find in file — fixed shortcut
  `documentPreview.source.find` только когда включён `newFilePreview`).

## 8. Проверки и evidence (воспроизводимо)

Внешние:
```sh
curl -sS https://registry.npmjs.org/@deepseek-ai/dsh            # dist-tags: latest/next/alpha
curl -sS 'https://registry.npmjs.org/-/package/@deepseek-ai%2Fdsh-client-ui-sidebar-right/dist-tags'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/releases?per_page=10'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/tags?per_page=12'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/git/ref/tags/dsh-v0.3.0-rc.4'
curl -sS 'https://api.github.com/repos/deepseek-ai/deepseek-harness/commits?sha=master&per_page=3'
```
Локально:
```sh
git -C reference/dsh-desktop/deepseek-harness log -1 --format='%H %ci %s'   # 22a53e17… 2026-12-17 18:45:39 +0800
git -C reference/dsh-desktop/deepseek-harness sparse-checkout list
/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' '/Applications/DeepSeek Harness.app/Contents/Info.plist'
# app.asar: чтение заголовка pickle + files; 392 пакета @deepseek-ai, 74 dsh-client-ui-*, все 0.3.0-rc.4
# сверка старого 67-пакетного набора (npm 0.2.3-alpha.4) с установленным: 24 пакета с изменёнными src, 7 новых
# побайтовая сверка src/README 4 ключевых пакетов с npm-тарболлами 0.3.0-rc.4 — совпадение
```
Ключевые результаты curl на 2026-12-20: `@deepseek-ai/dsh` dist-tags =
`{"alpha":"0.3.0-alpha.1","latest":"0.3.0-rc.4","next":"0.3.0-rc.4"}`;
GitHub release `dsh-v0.3.0-rc.4` published `2026-12-17T11:51:53Z`, `target_commitish=master`;
tag ref sha = `22a53e17f6b4c38096bfa655da76c46f2f9887b3`.

## 9. Что осталось другим задачам

- **INT (t10):** обновить `crates/server/assets/vendor/decisions.json`
  (`reference.tag/version/commit` → 0.3.0-rc.4/22a53e1; снять ложные
  `equivalent-in-shell` для sidebar-right/files/documentpreview, input-trigger,
  commands после реализации I1–I2), `reference-ui-packages.txt` (67 → 74),
  `docs/PARITY.md:12` и связанные упоминания старого пина; при вендоринге новых
  пакетов — cordis `4.2.1`.
- **R1 (t2):** применить §5 при составлении `2026-12-20-dsh-parity-requirements.md`.
- **I1 (t3):** применить §6; **I2 (t4):** применить §7.
- **QA (t6) / ревью (t7–t9):** проверять эталон 0.3.0-rc.4 и новые критерии
  (Fullscreen API, layout width persistence, newFilePreview default off, focus/caret).

## 10. Выполнение INT (t10, 2026-12-21)

Переданный долг D0-I1-6/D0-I1-7 выполнен в t10: `reference-ui-packages.txt` —
74 пакета 0.3.0-rc.4, `decisions.json.reference` — 0.3.0-rc.4 / 22a53e1,
38 вендоренных `ui-*` обновлены до 0.3.0-rc.4, cordis — 4.2.1 (cosmokit
1.10.1), пять R1-пакетов — `implemented-in-shell` с путями реализации,
7 новых — `accepted-gap`; `check-vendor-inventory.py` clean. Подробности и
финальные проверки — [2026-12-20-parity-integration.md](2026-12-20-parity-integration.md).
