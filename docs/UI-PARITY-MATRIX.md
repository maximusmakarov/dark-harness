Русский | [English](UI-PARITY-MATRIX.en.md)

# UI-паритет с DSH: матрица экранов и компонентов

**Этап:** 0 плана [UI-PARITY-PLAN](history/UI-PARITY-PLAN.md); финальная
интеграция паритета 0.3.0-rc.4 — [2026-12-20-parity-integration.md](plans/2026-12-20-parity-integration.md).
**Визуальный эталон:** установленный DeepSeek Harness `0.3.0-rc.4`
(пакеты клиентского UI лицензированы MIT).
**Важно:** upstream-пин parity в репозитории — `dsh-v0.3.0-rc.4` / `22a53e1`
(`reference/deepseek-harness.pin.json`) — совпадает с установленным `0.3.0-rc.4`;
для внешнего вида используем установленный UI, для семантики — reference-исходники.

## 1. Базовые геометрия и токены

| Параметр | Значение DSH | Где |
|---|---|---|
| Sidebar default / min / max | 280 / 264 / 420 px | `dsh-client-ui-layout/src/client/columns.ts` |
| Sidebar collapsed | 56 px | там же |
| Sidebar auto-collapse | < 1024 px | там же |
| Sidebar drawer | < 768 px | там же |
| Center min | 400 px | там же |
| Chat content width | `min(100% − 32px, 920px)` | `ConversationRoot.module.css` |
| Composer max width | `chat + 32px` | там же |
| Composer side clearance | 16 px (8 px narrow) | там же |
| Radius scale | 4 / 8 / 12 / 16 / 20 / 28 px | `dsh-client-ui-theme/src/styles/base.css` |
| Dark theme hook | `body[data-ds-dark-theme]` | `design-platform.css` |
| Fonts | system sans + code stack; Montserrat только brand | `base.css` / `brand-font.css` |

Токены: официальные `--dsw-static-*` и `--dsw-alias-*`; shell использует их
напрямую, переходный слой `--dshr-*` — только для старых классов.

## 2. Матрица экранов

| Область | DSH reference | Текущий dshr | Главный разрыв | Этап |
|---|---|---|---|---|
| App frame | `dsh-client-ui-layout/AppFrame` (grid sidebar/center/rightbar, drag handles) | `header` + `main` + `aside#sessions` + `section#chat` | нет grid-треков, rightbar, drag/collapse | 2 |
| Sidebar | `dsh-client-ui-sidebar/SidebarRoot` (brand, new session, sessions, footer) | `aside#sessions` со списком кнопок | нет бренда, группировки, active, collapse | 2 |
| Header | `conversation/ConversationHeader` (title/actions) | глобальный `header` с token/connect/theme | неверная структура; controls не на месте | 2 |
| Status bar | `ConversationHeader`/footer status | `#status` в header | нет отдельного статуса | 2 |
| Empty hero | `conversation/skeleton/EmptyHero` | пустой `#messages` + composer | нет hero | 3 |
| Chat scroller | `chat/ChatView` (`scroll`, column 920, auto-follow) | `#messages` | нет auto-follow, column width, turn nav | 3 |
| User message | `chat/MessageItem` + `conversation/UserText` | `.chat-node.message.user > .bubble` | plain text, нет actions/layout | 3 |
| Assistant markdown | `chat/AssistantMarkdown` | `.assistant-text` (plain) | нет markdown/code/math | 3 |
| Reasoning | `chat/ReasoningRow` | `.reasoning` details | стили/поведение близки, нужен официальный вид | 3 |
| Tool process | `chat/TurnProcessNodeView`, `ui-tool` | `.tool-card` с summary/result | нет официальной карточки/diff/статусов | 3 |
| Stats/usage | `chat/StatsPills`, `TurnUsagePanel`, `TurnNavigator` | нет | нет компонентов | 3 |
| Turn tail | `chat/TurnTailNodeView` | `.turn-tail` + слоты | близко, нужна стилизация | 3 |
| Composer | `conversation/InputBar`, `ContextMeter`, editor | `textarea` + row кнопок | нет карточки, toolbar, model picker, auto-resize | 4 |
| Queue dock | `conversation/QueueDock` (`conversation.input.dock`) | `.queue-dock` над composer'ом (раунд 192) | нет переупорядочивания/редактирования очереди; очередь локальная, не durable | 7 |
| Plan dock | `conversation/TodoPanel` (`conversation.input.dock`) | `.todo-dock` по последнему `todo`-вызову (раунд 192) | нет отдельного plan-mode preview | 7 |
| Approval | `ui-approval` | модалка/строка в текущем shell | стиль/фокус/keyboard | 4 |
| Question | `ui-user-questions` | текущий question UI | стиль/фокус | 4 |
| Settings shell | `ui-settings`/`settings-shell` | `dialog.settings-dialog` | нет официального overlay/nav/cards | 5 |
| Account | `settings-account` (cloud balance/sign-in) | секция Account с локальной идентичностью: home/workspace/profile/version/license/permission (раунд 193) | облачного аккаунта у dshr нет — отличие задокументировано, не долг | 7 |
| General | `settings-general` (`ui-theme`) | тема + `ui.language` + credential-onboarding (193) + `ui.enter_to_send` (198) | desktop-канал появится вместе с updater (P0.1) | 7 |
| Agent presets | `ui-agent-preset/AgentPresetSection` (rosters, default, composition) | карточки четырёх ролей + `ui.default_preset` (раунд 194) | нет пользовательских preset'ов и редактора prompt'ов | 7 |
| Connection | `settings-general`/`settings-account` | текст статуса | нет формы server/token/status | 5 |
| Appearance | `ui-theme` | theme переехал в General (раунд 193) | — | 7 |
| Models | `ui-settings-models` | [models.rs](../crates/web/src/models/mod.rs) | функционально близко, нужен новый shell | 5 |
| Web search | `ui-settings-web-search` | простая форма | стилизация | 5 |
| Plugins | `ui-plugin-manager`/`ui-plugin-market` | Installed: версия из манифеста, on-demand проверка обновлений через npm info, Update через `plugin npm update` (раунд 195) | нет рыночного каталога обновлений и авто-проверки | 7 |
| Onboarding | `ui-settings-account`/welcome | [onboarding.rs](../crates/web/src/onboarding.rs) | стилизация под shell | 5 |
| Theme | `ui-theme` | `data-theme` + localStorage | перейти на `data-ds-dark-theme` + совместимость | 1 |
| Icons | `ui-primitives` (204 `Icon*`) | текст/эмодзи | нужен Leptos `Icon` с SVG-путями | 1 |
| Markdown | upstream `MarkdownText` в plugin-кадрах | plain text в shell | нужен Rust-рендер в shell | 3 |
| Plugin slots | `slot-region`/`slot-frame` | уже есть | сохранить DOM-контракты | все |

## 3. Эталонные скриншоты (ручной чек-лист)

Снять в установленном DSH (или в его `dsh web` с валидным токеном) при
1440×900 и 1280×800, light/dark:

- [ ] пустой экран / hero, sidebar expanded;
- [ ] sidebar collapsed (rail 56 px);
- [ ] активный чат с user + assistant + tool card;
- [ ] streaming assistant (курсор/статус);
- [ ] reasoning row открыт/закрыт;
- [ ] tool card collapsed/expanded + diff;
- [ ] approval dialog;
- [ ] question card;
- [ ] turn usage/stats;
- [ ] settings: Connection / Appearance / Models / Web search / Plugins;
- [ ] onboarding welcome + credential;
- [ ] узкое окно 900 px и 700 px (auto-collapse/drawer).

Скриншоты кладутся в `docs/screenshots/ui/` (не в `dist`). В CI они не
сравниваются пиксельно с DSH; для dshr после каждого этапа фиксируются свои
baseline-скриншоты и проверяются геометрия/токены в web-e2e.

## 4. Контракты, которые нельзя ломать

- `data-region` у всех `SlotRegion` (плагины и e2e).
- `data-provider` у строк/редакторов Models.
- `data-turn`, `data-chat-flow-key`, `data-renderer-state/token`.
- `.models-row`, `.models-editor-card`, `.models-*`, `.onboarding-modal`,
  `.settings-nav`, `.tool-card`, `.message`.
- `SlotRegion` для `settings.models.provider-card` keyed по route.
- Порядок `shell.leading`/`sidebar.*`/`conversation.header`/`chat.*`/
  `composer.*`/`settings.*`.
- API `dshr`: не меняется.

## 5. Источники в установленном DSH

Пути внутри `app.asar` (для чтения, не для копирования брендинга):

- `dsh/node_modules/@deepseek-ai/dsh-client-ui-theme/src/styles/*.css`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-layout/src/client/AppFrame.*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-sidebar/src/client/SidebarRoot.*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-chat/src/client/chat/*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-conversation/src/client/skeleton/*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-settings-*`

CSS-модули официального клиента не копируются как есть: они завязаны на
React-разметку и хэшированные классы. Переносим токены и семантику.

## 6. Паритет с DSH 0.3.0-rc.4: правая панель файлов (I1)

**Дата:** 2026-12-20. **Эталон:** установленный DSH 0.3.0-rc.4 (tag
`dsh-v0.3.0-rc.4`, commit `22a53e17…`). **Требования:**
[2026-12-20-dsh-parity-requirements.md](plans/2026-12-20-dsh-parity-requirements.md)
(§3, A-01…A-23); delta — [2026-12-20-donor-refresh.md](plans/2026-12-20-donor-refresh.md) §6.

Реализация — официальный React-shell (`/`): `crates/server/assets/next/file-sidebar.js`
(контроллер `ctx.sidebarRight`, реестр `ctx.sidebarRightTabs`, вкладки, дерево,
рендереры) + регистрация в `crates/server/assets/next/next.js` (слот `rightbar`,
кнопка раскрытия в `conversation.session.header.corner`). Серверные маршруты —
`crates/server/src/fs_api.rs`: `/v1/workspace-files/{stat,read,bytes,list,changes,office,pdf-text}`;
они разрешают путь относительно `session.header.cwd` и удерживают canonicalized
цель внутри корня сессии (POSIX — с учётом регистра, Windows — без).

| Пункт R1 | Статус | Где / чем подтверждено |
|---|---|---|
| A-01 адресация файлов | P0 готово | `parseFileAddress`/`fileAddressFor` в `file-sidebar.js` (компонентное кодирование, `:` диска literal, Unicode/`#`/`?`/пробел, `\`→`/`); e2e `I1: file tree click…`, `workspace_files` cargo-тесты |
| A-02 клик из дерева | P0 готово | guide → files page → дерево; навигатор у preview заменяет вкладку (`replaceTab`), файловая страница открывает новую; повторный клик дедуплицирует |
| A-03 файловая ссылка из чата | P0 готово | `ui-chat` вызывает `ctx.sidebarRight.openResource(fileAddressFor(...))` — сервис наш; `params.line` поддерживается; e2e `params.line` |
| A-04/A-05 правая панель, вкладки, fullscreen API | P0 готово (+D0) | полоса вкладок с close, add-guide, collapse, `isFullscreen/enterFullscreen/exitFullscreen/toggleFullscreen`; auto-fullscreen <768px; `openResource/openTab/openContent/close/hide/active/isExpanded/toggleExpanded/focus` |
| A-06 персистентность | P1 готово | `localStorage['dsh.sidebar-right.v1.<sessionId>']` (вкладки, активная, expanded, presentation, navigator); переключение сессий изолировано; `dsh.layout.widths` — патч `ui-layout` (clamp, no-op drag) |
| A-07 реестр типов | P0 готово | `ctx.sidebarRightTabs.register/entries/candidates/claim/get`; builtin `guide`, `files`, fallback `text` (canOpen только session) |
| A-08 рендереры (Markdown, Code, Plain text, Image, PDF, HTML, Excel) | P0 готово | Markdown (семантический `ui.MarkdownText`), Code (Shiki через `ui.useCodeHighlighter`, номера строк, язык, copy), Plain text, Image (8 расширений, SVG через Blob URL в `<img>`), PDF (нативный page viewer + текст через `pdf-extract`), HTML (статический sandbox + CSP), Excel csv/tsv — e2e I1 по каждому формату. **Office — отдельной строкой ниже: согласованное отклонение R1.** |
| A-09 кандидаты/выбор | P0 готово | `.md` → Markdown/Code/Plain text; `.png` → только Image; `.svg` → Image/Code/Plain text; `.csv` → Excel/Code/Plain text; `.tsv` → Excel/Plain text; `.xlsx` → Office; `.zip` → unsupported; `.dat` → Plain text→not-text |
| A-10/A-11 reload, wrap, viewer menu | P0 готово | Reload перечитывает с сохранением scroll; wrap только у Code/Plain text, стартует on, `aria-pressed`; viewer select только при >1 кандидате; смена рендерера перечитывает документ |
| A-12 заголовок | P1 готово | чип = basename; toolbar = путь (title полный путь), директория subdued |
| A-13/A-14 loading/error | P0 готово | `StateDot`-спиннер + «Рендеринг документа…», Load more/`data-load-more`, типизированные коды `not-found/too-large/not-text/not-regular-file/outside-workspace`, Retry; ошибка после контента не стирает контент |
| A-15 unsupported | P0 готово | список `document/unviewable.ts` (включая zip/mp4/woff2/dmg/bin/office-без-рендерера), без чтения файла; `not-text` для NUL/не-UTF8 неизвестного суффикса |
| A-16/A-17 paged/bytes | P0 готово | сервер: страницы строк 5000/2 MiB, `eof`, `totalLines`, `version`; `bytes` без обрезки, >32 MiB → `too-large`; e2e 7000 строк → Load more → EOF |
| A-18 `newFilePreview` | P2 не реализовано | опциональный CodeMirror 6 / Find in file (default off) отложен; базовый Code не зависит от настройки |
| A-19 scrollport contract | P1 эквивалент | `revealLine/restoreScroll` navigation объект внутри preview; DOM-скролл по умолчанию |
| A-20 line navigation | P1 готово | Code/Plain text догружают страницы до строки, прокручивают и подсвечивают band; Markdown игнорирует (`sourceLines:false`) |
| A-21 навигатор | P1 готово | toggle в toolbar, ширина 260px, `aria-current`, авто-раскрытие предков, скролл к файлу, скрытие `.`-файлов; **Escape закрывает навигатор** (e2e) |
| A-22 files page/search/Mod+P | P2 частично | страница files с деревом есть; **primary+alt+P** (web; в dshr включено на всех ОС) открывает files-вкладку (e2e); workspace search и команда `workspace.files` в палитре отложены (P2) |
| A-23 changed banner | P1 готово | опрос `changes` (2.5s), баннер «Файл изменён на диске» + Reload now; Reload сохраняет scroll |
| A-08 Office `.doc/.docx/.ppt/.pptx/.xlsx/.xls` | **P1 best-effort — согласованное отклонение R1 (2026-12-21, RV1 F1); PDF-конверсия P2 отложена** | R1 §3.11 после поправки parity-analyst: `.docx` — абзацы/заголовки, `.pptx` — слайды/текст, `.xlsx/.xls` — листы/ячейки (calamine, сохранённые значения); `.doc/.ppt` — guidance `workspace-file/office-provider-unavailable` (LibreOffice/office-kit провайдера в dshr нет). Zip-бомбы отсекаются до чтения: `ZipFile::size()` ≤32 MiB/запись, ≤64 MiB суммарно, ≤512 слайдов, ≤20k записей, workbook preflight 256 MiB; таймаут 15 c → `workspace-file/office-timeout`; превышение → `workspace-file/too-large` (413). Тесты: office crate docx/pptx zip-bomb + slide cap, server 413, e2e Office-форматы. |

Delta D0 для I1: fullscreen API — готово; `ui-sidebar-documentpreview`-эквивалент
(`newFilePreview` default off / scrollport) — база готова, P2-опция отложена;
`ui-layout` persist ширин — закрыто в t10: официальный 0.3.0-rc.4 пишет
`dsh.layout.widths`, локальный патч 0.2.3-alpha.4 снят, shim store в
`crates/server/assets/runtime/bootstrap.js` поддерживает `persist:{name}` и
хранит снимок в `localStorage`; глобальный вендор-инвентарь 74 пакета
0.3.0-rc.4 — **выполнено в INT (t10)**: 38 вендоренных `ui-*` обновлены до
0.3.0-rc.4, cordis пересобран из 4.2.1 (cosmokit 1.10.1),
`reference-ui-packages.txt` = 74, `decisions.json.reference` = 0.3.0-rc.4 /
22a53e1, пять R1-пакетов — `implemented-in-shell` с путями реализации, 7 новых
пакетов — `accepted-gap`; `check-vendor-inventory.py` clean (40 / 36 / 40).

Автопроверки: `crates/server/tests/workspace_files.rs` (11 тестов: session cwd,
paging, лимиты, Unicode/разделители, Office-модель, PDF text, symlink-семантика ×3,
office zip-bomb → 413), unit-тесты `fs_api.rs` ×3 (display_path/path_within/round-trip),
`crates/office` 35 тестов (включая zip-bomb docx/pptx и slide cap) и блок `I1:` в
`scripts/web-e2e.py` (61 проверка: форматы, дерево, вкладки, wrap, viewer, reload,
changed, line, fullscreen, persist, per-session, address/candidates/sanitizer
self-tests, Escape и shortcuts). Живой прогон — `DSHR_REQUIRE_LIVE=1
python3 scripts/web-e2e.py --binary target/debug/dshr` → **352/352 PASS** (I1 61, I2 56; t10).


### 6.1. Ремонт после RV1 (t7), 2026-12-21 (t14)

- **F1 (Office, high) — согласованное отклонение R1.** Установленного LibreOffice/office-kit
  провайдера в dshr нет; капитанское решение 2026-12-21 и поправка R1 (parity-analyst,
  `2026-12-20-dsh-parity-requirements` §3.11/§8): Office `.docx/.pptx/.xlsx/.xls` —
  **P1 best-effort** структурированный просмотр (не PDF), `.doc/.ppt` — guidance,
  PDF-конвертация — **P2 отложено**. «P0 готово» для Office снято; PASS-пометка A-08
  в verification report заменена на AMENDED (см. §14 отчёта верификации).
- **F2 (Windows UNC) — исправлено.** `fs_api::normalize_display_path`:
  `\\?\C:\x` → `C:/x`, `\\?\UNC\srv\share\x` → `//srv/share/x` (раньше терялся `//`
  и путь становился относительным); `display_path` использует его. Чистые Rust-тесты в
  `fs_api.rs` (drive, UNC, обычные пути, `path_within_with` case-sensitive/insensitive,
  round-trip list→address). JS `normalizeWorkspacePath` больше не теряет `/` после диска
  (`C:/Work/docs/x.md`) — выявил новый e2e self-test `fileAddressFor`. Windows-исполнение
  `/v1/workspace-files/*` в этой сессии недоступно (нет Windows VM/CI-доступа): покрыты
  чистые функции, `#[cfg(windows)]`-обёртки и platform-neutral тесты; исполнение —
  в Windows CI-джобе.
- **F3 (zip-bomb/timeout) — исправлено.** `crates/office`: `OfficeError::TooLarge`;
  `read_entry_limited` проверяет `ZipFile::size()` до аллокации и читает через
  `Read::take(limit+1)`; бюджет 32 MiB/запись и 64 MiB/запрос, ≤512 слайдов, ≤20 000
  записей, preflight xlsx/ods ≤256 MiB; сервер: 15-секундный таймаут preview
  (`workspace-file/office-timeout`), `TooLarge` → HTTP 413 `workspace-file/too-large`.
  Тесты: docx/pptx с `document.xml`/`slide1.xml` из 40 MiB повторов (ratio >1000) →
  `TooLarge` без раскрытия; лимит слайдов; серверный 413.
- **F4 (тесты) — добавлено.** e2e self-checks helper-API: `parseFileAddress`/`fileAddressFor`
  (пробел/`#`/`?`/кириллица/`:` диска/UNC/`%2F`, absolute → не claim'ится и не
  открывается), `candidatesFor` для `.md/.png/.svg/.csv/.tsv/.xlsx/.zip/.dat`,
  `sanitizeHtml` + `htmlDocumentFor` (CSP). Rust: `workspace_files.rs` 11 тестов
  (symlink внутри→наружу = `outside-workspace`; symlink на файл внутри — read/bytes →
  `not-regular-file` `kind:"symlink"`; dir-symlink следует list/read-through; office
  zip-bomb 413), `fs_api.rs` unit ×3, `crates/office` 35 тестов. Linux: `cargo test
  -p dshr-server --test workspace_files` нативно в Lima (Ubuntu 24.04 x86_64) — 11/11 PASS;
  Windows VM в этой сессии недоступна.
- **F5 (Escape/shortcuts/symlink) — исправлено и задокументировано.** Escape закрывает
  навигатор (если не поглощён renderer'ом/полем ввода). Shortcut'ы (web-раскладка,
  primary = Meta на macOS / Ctrl иначе): primary+shift+B — toggle правой панели;
  primary+alt+P — files-страница; primary+alt+Enter — fullscreen; primary+alt+W —
  закрыть активную вкладку правой панели (фокус внутри неё); primary+alt+R — reload
  активного preview. В отличие от эталона (web:macos/windows) включены и на Linux web.
  Symlink-семантика: read/bytes/office/pdf-text отказывают на финальный symlink
  (`workspace-file/not-regular-file`, `kind:"symlink"`, даже если цель внутри);
  symlink, ведущий наружу, → `outside-workspace`; list следует dir-symlink'у внутри
  workspace; dir-symlink наружу у dshr строже — `outside-workspace` (эталон допускает
  листинг по child names) — сознательное более строгое поведение. Фокус-возврат в
  композер после закрытия вкладки shortcut'ом не реализован (P1, отложено).
- Автопроверки после t14: `workspace_files.rs` 11 + `fs_api` unit 3 + `dshr-office` 35;
  web-e2e блок I1 — 61 проверка (включая 3 handoff-проверки t12 и symlink-проверку t10), всего 352 (I1 61 + I2 56 + остальные).

## 7. Паритет с DSH 0.3.0-rc.4: «/»-меню команд (I2)

**Дата:** 2026-12-20. **Эталон:** установленный DSH 0.3.0-rc.4 (tag
`dsh-v0.3.0-rc.4`, commit `22a53e17…`). **Требования:**
[2026-12-20-dsh-parity-requirements.md](plans/2026-12-20-dsh-parity-requirements.md)
(§4, B-01…B-14); delta — [2026-12-20-donor-refresh.md](plans/2026-12-20-donor-refresh.md) §7.

Реализация — официальные клиентские пакеты DSH 0.3.0-rc.4
`@deepseek-ai/dsh-client-ui-input-trigger` и `@deepseek-ai/dsh-client-ui-commands`,
извлечённые байт-в-байт из установленного `app.asar` и лежащие в
`crates/server/assets/next/input-trigger.js` и `commands.js` (включаются в
shell-runtime в `crates/server/src/plugin_web.rs`; `LICENSE.dsh-client-ui-*`
рядом). `next.js` материализует оба пакета через официальный `__DSHR_VENDOR_UI__`,
устанавливает их CSS-модули и применяет плагины к root-контексту. Официальные
`ui-input-trigger` (MenuView) и `ui-commands` (PopupSelectView) сами
регистрируются в `conversation.input.overlay`; новые слоты не выдумывались
(D0-I2-3).

Адаптеры shell к контрактам 0.3.0-rc.4: `sessions.scope(id)` возвращает
сессионный Cordis-контекст (`ctx.extend()`), `sessions.sessionOf/scopeOf/using`
связывают его с binding и `input.for(actx)`; `remote.commands` реализует
`list`/`execute`, `remote.$on` — подписку; `binding.ctx` теперь сессионный
(очередь/композер не тронуты, D0-I2-4). Клиентские вклады поверх официального
`commandUi`: `/model` — `popupSelect` по каталогу провайдеров
(`/v1/config/providers` → `/v1/config/model`, активная модель — стартовый
highlight); `/permission` — `popupSelect`-декорация поверх host-команды
(текущий уровень активен, Full access/Auto review требуют RiskConfirmation);
`/feedback` — `action`-декорация, открывающая диалог (bare), а typed
`/feedback <text>` уходит в host-команду. `/file` регистрирует сам официальный
`ui-conversation` при появлении `commandUi`.

Сервер: `crates/server/src/slash_commands.rs` —
`GET /v1/sessions/{id}/commands` (каталог шести host-команд с точными
`definitionId`, `description`, `input.hint`/`attachments` из 0.3.0-rc.4) и
`POST /v1/sessions/{id}/commands/execute` (разбор строки, `/permission <preset>`
через session access/audit, `/compact` через `dshr-compaction::maybe_compact`,
`/export` — resultado + ZIP-скачивание существующего session log через
`/v1/sessions/{id}/export?format=zip`; `/plan` — реальный `TurnPreset::Plan` в
runtime + durable header, `/plan off` возвращает прежний preset, `/plan <message>`
запускает следующий turn через `turn_api::start_turn`; `/feedback` пишет
remark в `<home>/feedback.jsonl` до success; `/goal` — явная ошибка «Goals are
not supported…» вместо ложного success; непустые `attachments` для
`compact/feedback/permission/export` отклоняются ошибкой). Старый markdown-
экспорт без `format=zip` сохранён.

| Пункт R1 | Статус | Где / чем подтверждено |
|---|---|---|
| B-01 триггер/boundary/carve-outs | P0 готово | официальный `detect.ts` в `input-trigger.js`; e2e `I2: typing / opens…`, `I2: / inside a word/URL…`, inline-тест |
| B-02 секции и порядок | P0 готово | официальный `presentation.ts` (`SECTION_ROWS`); e2e `Add`/`Commands` и 8 строк в порядке File, Goal, Plan, Feedback, Compact, Permission, Model, Export |
| B-03 строки, тексты, иконки, alias ru/en | P0 готово | официальные `locales.ts`/`builtinRowFace` + наши model/permission локали; e2e en+ru (Файл/Цель/…, Файл без описания, alias `goal`…, все иконки) |
| B-04 fuzzy-фильтр | P0 готово | официальный `TextSearchIndex`; e2e `/mod`→Model, `/per`→Permission, `/zzz`→пусто, `history` не матчит описание, inline скрывает hint-команды |
| B-05 клавиатура/highlight | P0 готово | официальный `controller.arbitrate`; e2e ↑/↓, Esc, Shift+Tab, Tab→popup, Enter→popup/исполнение; focus остаётся в композере |
| B-06 ARIA/разметка | P0 готово | `role=listbox`/`option`, заголовки `role=presentation`, `aria-activedescendant`, `aria-selected`; e2e снимки меню |
| B-07 Space/Enter/claim | P0 частично (отклонение t16: `/goal` — явная ошибка) | официальный `ui-commands` dispatch; e2e `/permission `+Space → claimed, `/goal`→claim→host error «not supported» + видимый role=alert, `/plan`→claim, `/plan` эффект (Plan preset, `off` возвращает прежний, `<message>` запускает turn) — cargo-тесты; `/compact`/`/export`→host; typed `/feedback`→host + `feedback.jsonl`; `/goal` — явная ошибка вместо false success (R1 §4.6) |
| B-08 popupSelect/action | P0 готово (отклонение t16: feedback → JSONL store) | `/model`, `/permission` (popup + RiskConfirmation), `/file` (file input), `/feedback` dialog; e2e выбор модели меняет session model, пресет применяется, draft очищается; feedback пишется в `<home>/feedback.jsonl` |
| B-09 клавиатура popupSelect | P0 готово | официальный `PopupSelectView`; e2e поиск фильтрует, Enter выбирает, Esc/Shift+Tab закрывают, текущий пункт активен |
| B-10 overlay/draft/refusal | P0 готово | popup в `conversation.input.overlay`, токен потребляется, ошибка каталога сохраняет draft; e2e error/retry, empty, draft после выбора; e2e вложения + `/compact`/`/export` → локализованный `attachmentsUnsupported` (en+ru), draft и 2 вложения сохранены, host не вызван; cargo-тест отказа execute с непустыми attachments |
| B-11 `+` открывает то же меню | P0 готово | официальный `toggleCommandMenu` (`apply.ts:561-575`); e2e `+` → Add/Commands 8 строк, фокус в композере |
| B-12 dismiss | P1 готово | официальный controller; e2e Esc не меняет draft/focus, новый query re-arm, pointerdown вне меню закрывает |
| B-13 локализация/IME/клавиши | P0 готово | без OS-specific кода (event.key, IME pass в официальном controller); e2e ru-словарь, платформенный select-all modifier только в тесте |
| B-14 data-driven каталог | P1 готово | каталог с сервера + contributions; e2e подмена `remote.commands.list`: 7-й descriptor `foo` с input появляется в Commands после Export, inline `/` его скрывает, выбор → claim → `/foo bar` через тот же execute; неизвестная строка `/unknown` → `matched:false`; host catalog в cargo-тесте |

Delta D0 для I2: **D0-I2-1** источник — установленный 0.3.0-rc.4 (README/src
91/105 строк, bundle из app.asar); **D0-I2-2** фокус/каретка восстанавливаются
официальными `focusComposer`/`draftEditor.focus` (e2e Esc/выбор/диалог);
**D0-I2-3** новых слотов нет (только официальные `conversation.input.overlay`);
**D0-I2-4** контракт `ui-conversation` сверен: session-scope адаптер + `remote.commands`,
QueueDock не менялся; **D0-I2-5** конфликта с правым sidebar/Find in file нет:
`input-trigger` слушает только композер, `newFilePreview`/Mod+F из I1 P2 не
включены, фокус правой панели меню не перехватывает.

Отклонения и ограничения (t16, 2026-12-21):
- **`/goal` не поддерживается**: host возвращает явную ошибку `Goals are not
  supported in this build…` (в Dark Harness нет durable goal-loop); ложный
  success удалён, **B-07 — P0 частично**, отклонение зафиксировано в R1 §4.6.
- **`/plan` реализован**: `TurnPreset::Plan` в `runtime.preset` и durable header;
  `/plan off` возвращает previous preset (память процесса; после рестарта
  fallback `Coding`); `/plan <message>` запускает следующий turn через
  `turn_api::start_turn` под plan-пресетом; вложения с `/plan` дают явную
  ошибку (в эталоне они идут в steer). Чип пресета обновляется после команды.
- **`/feedback`**: remark пишется в `<home>/feedback.jsonl` с `sync_data` до
  success; ошибка записи → `Feedback was not recorded: …`; это отдельный
  durable feedback-store, не официальный `feedback/record` RPC.
- Уведомления: success-текст host-команды показывается как notice `role=status`
  в композере, ошибка — как видимый toast `role=alert`; e2e проверяет
  `/compact` на пустой сессии и `/permission nope`.
- `/model` использует существующий серверный выбор модели и обновляет снимок
  сессии/каталог, без per-session проекции reasoning effort; вендор-инвентарь
  74 пакетов 0.3.0-rc.4 выполнен в INT (t10), а два официальных bundle I2 лежат
  в `assets/next/`, не в `vendor/` (`decisions.json`: `implemented-in-shell`).

Автопроверки: `crates/server/tests/slash_commands.rs` (10 тестов: каталог,
auth/404, export/ZIP+compact без user-message, permission-пресет и audit,
`/plan` preset/`off`/`<message>` turn-эффект, `feedback.jsonl` запись и ошибка,
`/goal` explicit error, attachments-отказ для compact/feedback/permission/
export, unknown/unmatched) и блок `I2:` в `scripts/web-e2e.py` (включая
вложения en+ru, data-driven 7-ю команду, notices/ошибки, feedback store).
Живой прогон — `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`.

## 8. Итоговая интеграция (t10 INT, 2026-12-21)

Полный отчёт — [2026-12-20-parity-integration.md](plans/2026-12-20-parity-integration.md).

- **I1/I2/I3 интегрированы.** Ревью RV1–RV3 пройдены (RV1 — после ремонта t14,
  повтор t15; RV2 — после ремонта t16, повтор t17; RV3 — PASS); V1 — PASS
  (раунд 2, t13). F1–F5 RV1 и F1–F4 RV2 закрыты; low-замечание t15
  (`readApiError` сохраняет `kind`; symlink → notSymlink-текст, без handoff)
  закрыто в t10.
- **Вендор 0.3.0-rc.4:** 38 вендоренных `ui-*` обновлены до 0.3.0-rc.4; cordis
  пересобран из 4.2.1 (cosmokit 1.10.1); `reference-ui-packages.txt` — 74
  пакета; `decisions.json.reference` — 0.3.0-rc.4 / 22a53e1; пять R1-пакетов —
  `implemented-in-shell` с путями реализации; 7 новых пакетов — `accepted-gap`;
  `check-vendor-inventory.py` clean (40 / 36 / 40).
- **Shim store:** `createSnapshotStore(initial, {persist:{name}})` в
  `crates/server/assets/runtime/bootstrap.js` пишет/читает `localStorage` (или
  bridge-адаптер); ширины `dsh.layout.widths` приходят из официального
  ui-layout 0.3.0-rc.4 без локального патча.
- **Финальные проверки (t10):** `cargo test -p dshr-server -p dshr-kernels -p
  dshr-agent` → 213 + 46 + 8 = 267 passed, 0 failed, exit 0; desktop check
  `--locked` → exit 0; `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 web-e2e` →
  352/352 PASS (I1 61, I2 56), exit 0; `check-doc-pairs.py` — 142 пары;
  `check-runtime-assets.sh` — OK. `dist/dshr.app` и `target/debug/dshr`
  пересобраны.
- **Остаточные ограничения:** §6 отчёта t10 (Office P1 best-effort / PDF P2;
  `newFilePreview`, workspace search — P2; `/goal` — явная ошибка; `/plan off`
  process-local; 36 невендоренных пакетов; Windows VM не перезапускалась в t14).
