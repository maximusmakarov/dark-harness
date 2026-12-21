Русский | [English](2026-12-20-parity-verification.en.md)

# V1. Независимая верификация паритета Dark Harness с DSH 0.3.0-rc.4: форматы, «/»-меню, Full access, инструменты, кросс-платформа

- **Дата:** 2026-12-20/21 (Europe/Moscow).
- **Задача:** t6 (V1), роль `qa-engineer`, attempt 1. Зависимости: I1 (t3), I2 (t4),
  I3 (t5), R1 (t2), R2 (t1).
- **Раунд 2:** t13 (attempt 1). F1 (P0 R1 A-14) исправлен в t12 и независимо
  перепроверен; итоговый вердикт — **PASS** (§13).
- **Поправка после RV1 (t7) / ремонт t14 (2026-12-21):** RV1 выявил F1–F5 (Office
  P0-конвертация, Windows UNC, zip-bomb, тесты, Escape/shortcuts/symlink). F1
  закрыт согласованным отклонением R1 (§3.11 переписана parity-analyst: Office —
  P1 best-effort структурированный просмотр, PDF-конверсия P2 отложена; решение
  капитана 2026-12-21); F2–F5 исправлены в t14. PASS-пометка **A-08 снята**
  (AMENDED), см. §14.
- **Проверяемое дерево:** `d5a4813` + рабочие изменения I1–I3 и ассоциированных
  задач (48 изменённых/новых файлов на момент прогона; продуктовый код V1 не
  менял). Сервер под тестами: `target/debug/dshr`, sha256
  `09c3888e1e3b5cc6b2eb1886e6899e7cf4638fe40e3efcaa0dbed0502a6826cc`, `dshr 0.3.0`.
- **Стенд:** macOS 27.2.1 (26B131), arm64; Google Chrome 159.0.8154.113
  (headless/CDP); Windows 11 VM (`/.vm`, QEMU/TCG); Linux Lima `anneal`
  (Ubuntu 24.04, kernel 7.0.0-44).
- **Evidence:** [docs/reports/2026-12-20-parity-verification/](../reports/2026-12-20-parity-verification/)
  (логи, JSON, скриншоты).

## 0. Итог

**Вердикт (раунд 2): PASS.** Дефект F1 (P0 R1 A-14, medium), найденный в
раунде 1, исправлен t12 и независимо перепроверен в раунде 2: каталог внутри
workspace теперь даёт handoff на files-страницу без Retry, каталог вне
workspace — explanation без Retry/handoff (§13). Автоматические наборы зелёные:
`cargo test -p dshr-server` exit 0 (201 passed), desktop check exit 0,
web-e2e 328/328 exit 0.

| Область | Вердикт | Основание |
|---|---|---|
| Автонаборы (server, kernels+agent, desktop check, web-e2e) | **PASS** | §2–3: exit 0; 201 + 54 passed; web-e2e 328/328 |
| R1 A: правая панель и форматы | **PASS** (F1 fixed) | A-01…A-21, A-23 PASS; A-14 PASS после фикса t12 (handoff + no Retry) — §4, §13; P2 отложены |
| R1 B: «/»-меню и клавиатура | **PASS** (B-07 — P0 частично: отклонения t16) | 44 e2e-проверки I2 раунда 1 → 56 после ремонта t16 (t17 PASS) + CUA-скриншоты + CDP DOM (§5, §15) |
| Full access / unknown / MCP / approval / registry | **PASS** | policy probe 6/6 + тесты ядра/агента (§6) |
| R2: инвентарь и прощёлкивание инструментов | **PASS** | 247/247 учтены: 245 cassette sweep, ask_user, memory_cleanup L3 (§7) |
| CUA-прощёлкивание реального desktop | **PASS (выборка)** | 9 CUA-снимков: меню, фильтр, popup, Esc, read, md-ссылка → панель (§8) |
| Кросс-платформа macOS / Linux / Windows | **PASS / см. §9** | Linux Lima: cargo test зелёные; Windows: cargo check exit 0 + VM-прогон (§9) |

**RV2/t16 → t17 (2026-12-21):** после ревью RV2 (t8, needs_revision) ремонт t16
переделал `/plan` (реальный `TurnPreset::Plan` в runtime + durable header, `/plan
off` возвращает прежний preset, `/plan <message>` запускает turn), `/feedback`
(synced JSONL в `<home>/feedback.jsonl`), `/goal` (явная ошибка вместо ложного
success — **B-07 теперь P0 частично**, отклонение в R1 §4.6 и матрице §7),
отказ при вложениях для команд без input-вложений (сервер + меню-пик),
data-driven 7-ю команду и notices/ошибки. Ревью t17 (раунд 2) — **PASS**:
`slash_commands` 10/10, e2e I2 — **56** проверок (было 44), server 213 passed,
desktop check 0, doc pairs 141 на тот момент. Подробности — §15 и
`docs/plans/2026-12-20-parity-integration.md`.

**Раунд 2 (t13):** перепроверены три Verify-команды (server 201 passed, desktop
check 0, web-e2e 328/328; I1 49 проверок) и независимый `handoff_probe.py`
(directory handoff, files-страница rooted at `/tmp/v1fixture/r2`, outside-
workspace explanation). Findings раунда 1 (F1) закрыт; подробности — §13.

**Поправка RV1/t14 (2026-12-21):** после ревью RV1 (t7, needs_revision) R1
изменена по согласованию капитана и parity-analyst: Office — P1 best-effort
структурированный просмотр, PDF-конверсия через LibreOffice/office-kit — P2
отложено (провайдера в dshr нет). Поэтому **A-08 больше не PASS**: строка
AMENDED, Office вынесен в отдельную строку матрицы (`docs/UI-PARITY-MATRIX.md`
§6/§6.1). F2–F5 (UNC display_path, zip-bomb/таймаут, тесты/self-checks, Escape,
shortcuts, symlink-семантика) исправлены в t14; автопроверки после t14:
server 213 passed with DSHR_RUNTIME_AUTO=0 (workspace_files 11 + fs_api unit 3; без него plugins_live ждёт загрузку nodejs.org), dshr-office 35,
web-e2e **339/339** (I1 60), см. §14.

## 1. Условия и целостность

- `git rev-parse HEAD` = `d5a481357d57b18fe9dca7048bb5f254e52169b6`; на момент
  прогона 48 изменённых/новых путей (I1–I3, D0/R1/R2, иконки). V1 не менял
  продуктовый код; все артефакты V1 — в `docs/plans/`, `docs/reports/`.
- Сервер: `target/debug/dshr` пересобран 23:53:26 (после правки `file-sidebar.js` 23:53:01 в t12), `--version` → `dshr 0.3.0`; Chrome 159.
- CUA-стенд: установленный бандл `/Applications/Dark Harness.app` (bundle
  `dev.dshr.desktop`, версия 0.3.0) запущен с изолированным
  `DSH_HOME=/tmp/v1cua-home`, `DSHR_BIN=/Users/maksim/DeepSeekHarnessRust/target/debug/dshr`,
  `DSHR_DESKTOP_LOCAL=1`, `DSHR_DESKTOP_PORT=0`, папка `/tmp/v1fixture`. Шелл
  (`dshr-desktop` 21:07) — только WebView; HTML/JS и API — из текущего
  `target/debug/dshr`. Same-origin копия того же React-shell независимо
  проверена headless Chrome/CDP (`ui_shots.py`, `special_paths_probe.py`).
- Токены/ключи в evidence не записаны; JSON-выгрузки MCP очищены от содержимого
  (в `r2-sweep.json` только имена/статусы/длины, префиксы — только локальные
  ошибки валидации).
- **Ограничение CUA:** первый запрос `cua.getApp` вернул
  `APP_APPROVAL_UNAVAILABLE`; root запросил доступ, пользователь разрешил
  (после таймаута первого запроса). Ручное прощёлкивание выполнено на
  изолированном desktop-инстансе (9 снимков, §8). Полная матрица 247
  инструментов и 23+14 критериев R1 вручную не кликалась — использован
  эквивалент: тот же официальный React-shell в headless Chrome (web-e2e + CDP)
  и cassette-вызовы через тот же сервер. На Linux/Windows GUI-клик не выполнялся
  (см. §9).

## 2. Команды и exit codes

| # | Команда | Exit | Результат | Лог |
|---|---|---:|---|---|
| 1 | `cargo test -p dshr-server` (раунд 2) | 0 | 201 passed, 0 failed (сумма по тест-бинарям) | [round2/cargo-test-server.log](../reports/2026-12-20-parity-verification/round2/cargo-test-server.log) |
| 2 | `cargo test -p dshr-kernels -p dshr-agent` | 0 | 46 + 8 passed, 0 failed | [auto/cargo-test-kernels-agent.log](../reports/2026-12-20-parity-verification/auto/cargo-test-kernels-agent.log) |
| 3 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` (раунд 2) | 0 | Finished dev profile | [round2/cargo-check-desktop.log](../reports/2026-12-20-parity-verification/round2/cargo-check-desktop.log) |
| 4 | `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` (раунд 2) | 0 | **328/328 PASS** (I1 49, I2 44) | [round2/web-e2e.log](../reports/2026-12-20-parity-verification/round2/web-e2e.log) |
| 5 | `python3 scripts/check-doc-pairs.py` | 0 | все пары проверены | [auto/commands.log](../reports/2026-12-20-parity-verification/auto/commands.log) |
| 6 | `cargo check --target x86_64-pc-windows-gnu -p dshr-kernels -p dshr-agent -p dshr-server` | 0 | Windows-цель компилируется | [auto/cargo-check-windows.log](../reports/2026-12-20-parity-verification/auto/cargo-check-windows.log) |
| 7 | `cargo check --target x86_64-unknown-linux-gnu …` (host cc) | 101 | **инфраструктура хоста:** нет `x86_64-linux-gnu-gcc` у cc-rs; не дефект кода; заменено нативными тестами в Lima (§9) | [auto/cargo-check-linux.log](../reports/2026-12-20-parity-verification/auto/cargo-check-linux.log) |
| 8 | `probe_tools.sh … /Users/maksim/.dshr` (GET `/v1/tools`) | 0 | 247 = 30 встроенных + 217 MCP; diff со снимком R2 пуст | [tools-before.txt](../reports/2026-12-20-parity-verification/tools-before.txt) |
| 9 | `SWEEP` cassette-прогон (`sweep_r2.py`) | 0 | 245/245 `tool_result`, 0 таймаутов, 0 ошибок; 47 ok / 198 error | [r2-sweep.json](../reports/2026-12-20-parity-verification/r2-sweep.json) |
| 10 | `policy_probe.py` (Full access/approval/read-only) | 0 | 6/6 сценариев | [policy-probe.json](../reports/2026-12-20-parity-verification/policy-probe.json) |
| 11 | `ask_user_probe.py` | 0 | вопрос → ответ `B` → `tool_result` `B`, done | [ask-user.json](../reports/2026-12-20-parity-verification/ask-user.json) |
| 12 | `ui_shots.py` / `special_paths_probe.py` (CDP) | 0 | 10 форматов/состояний + спец-имена + 2 одноимённые вкладки | [ui-shots.json](../reports/2026-12-20-parity-verification/ui-shots.json), [special-paths.json](../reports/2026-12-20-parity-verification/special-paths.json) |
| 13 | `python3 docs/reports/2026-12-20-parity-verification/round2/handoff_probe.py` (раунд 2, независимый CDP) | 0 | F1 fix: directory handoff + outside-workspace PASS | [round2/handoff-probe.json](../reports/2026-12-20-parity-verification/round2/handoff-probe.json) |

Полный список команд — [auto/commands.log](../reports/2026-12-20-parity-verification/auto/commands.log).
Все четыре Verify-команды контракта — exit 0.

## 3. Автонаборы: что именно прошло

- **cargo test -p dshr-server** — 201 passed: модульные тесты сервера,
  интеграционные (`workspace_files.rs`: 7 тестов, включая
  `files_resolve_against_the_session_cwd_not_the_server_workspace`,
  `read_pages_lines_with_eof_and_version`,
  `read_refuses_binary_and_bytes_refuses_oversized_files`,
  `list_returns_directories_first_and_unicode_paths_round_trip`,
  `office_preview_returns_spreadsheet_and_document_models`,
  `pdf_text_endpoint_extracts_text_from_a_pdf`), `slash_commands.rs` и др.
- **cargo test -p dshr-kernels -p dshr-agent** — 54 passed. Ключевые тесты I3
  присутствуют и зелёные (см. лог): `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access`,
  `full_access_preserves_hard_guards_for_unknown_tools`,
  `orchestration_tools_are_allowed_in_full_access_without_approval`,
  `full_access_access_level_overrides_mode_and_preset_for_unknown_tools`.
- **cargo check desktop --locked** — exit 0.
- **web-e2e** — 328/328, из них 49 проверок блока I1 и 44 блока I2; в логе нет
  ни одного `FAIL`; `web-e2e: 328/328 checks passed` последняя строка.

## 4. R1, область A — правая панель и форматы (A-01…A-23)

Evidence-коды: **E2E** — web-e2e метка (лог `auto/web-e2e.log`); **CDP** —
независимый Chrome/CDP к тому же серверу (`screens/`, `ui-shots.json`,
`special-paths.json`); **CUA** — реальный desktop (`cua/*.webp`); **UT** —
cargo-тест.

| ID | Статус | Наблюдение и evidence |
|---|---|---|
| A-01 | PASS | `fileAddressFor` даёт сегментное кодирование: `…/a%20%23b%3F.txt`, `…/%D1%84%D0%B0%D0%B9%D0%BB.txt`; обе вкладки открылись, заголовки `a #b?.txt`, `файл.txt` (CDP `special-paths.json`, `screens/special-*.png`); `list_returns_directories_first_and_unicode_paths_round_trip` (UT) |
| A-02 | PASS | E2E: file tree click → правая панель, не модалка; navigator `aria-current`; `replaceTab` в навигаторе; повторный адрес не дублирует; CDP: два `same.md` из `r2/a` и `r2/b` без replaceTab дают две вкладки `same.md` и текст `Same B` (`special-paths.json`) |
| A-03 | PASS | **CUA**: ответ модели с markdown-ссылкой `[markdown](r2/markdown-full.md)` → клик → правая панель открыла файл (Markdown, путь, вкладка) — `cua/10-after-markdown-file-link-click.webp`; `ui_ref` не входил в ручную выборку `@`-упоминаний — см. §10 |
| A-04 | PASS | E2E I1: expand → guide; вкладки, `data-tab-id`, close, фокус на оставшейся; fullscreen/push; narrow <768px → fullscreen; collapse; guide без close; per-session изоляция |
| A-05 | PASS | E2E I1: fullscreen API into/back, per-session поверхность, дедуп (`no duplicate`), replaceTab, close/collapse; CDP/UI используют `sidebarRight.openResource` |
| A-06 | PASS (P1) | E2E I1: drag ширины → `dsh.layout.widths`; reload восстанавливает вкладки из `dsh.sidebar-right.v1.<sessionId>` и ширину; вторая сессия стартует отдельно |
| A-07 | PASS | E2E: `.md` → Markdown/Code/Plain text; PNG — без plain; SVG — Image/Code/Plain; CSV — Excel/Code/Plain; TSV — Excel/Plain; `.zip` — unsupported без viewer control; дедуп/замена |
| A-08 | **AMENDED (R1 §3.11, поправка 2026-12-21)** — не PASS для Office | CDP `ui-shots.json` renderer: md→markdown, txt→text, png→image, csv→excel, html→html, docx/xlsx→office, pdf→pdf, zip→unsupported (`screens/format-*.png`); PPTX/TSV также в E2E I1. **Office (.docx/.pptx/.xlsx/.xls): P1 best-effort структурированный просмотр (согласованное отклонение R1, RV1 F1); PDF-конверсия через LibreOffice/office-kit — P2 отложено** (провайдера в dshr нет). `.doc/.ppt` — guidance. См. §14 и UI-PARITY-MATRIX §6.1 |
| A-09 | PASS | E2E: меню Markdown/Code/Plain, Code→Plain меняет тело, PNG без plain; CDP-скриншоты меню у markdown (`Markdown/Код/Обычный текст`) и csv (`Таблица/Код/Обычный текст`) |
| A-10 | PASS | E2E: wrap on → pre-wrap → off (horizontal scroll); viewer switching; changed banner; Reload now перечитывает и убирает баннер; порядок кнопок покрыт DOM-проверками; header path |
| A-11 | PASS | E2E: wrap стартует on, у Markdown нет wrap-кнопки; Code wrap переключается; смена viewer снимает code banner |
| A-12 | PASS (P1) | E2E: preview toolbar показывает absolute path, tab chip — basename (`pathTitle`/`tabs`); CDP-скриншоты: `/private/tmp/v1fixture/.../markdown-full.md`, chip `markdown-full.md` |
| A-13 | PASS (код+выборка) | В `file-sidebar.js` есть `data-document-loading`, состояния loading/Load more; отдельный медленный loading-сценарий в e2e не метится — не наблюдали отдельно (см. §10) |
| A-14 | PASS (F1 fixed) | Not-found/not-text — E2E; too-large — UT. **Каталог workspace:** round2/handoff-probe.json — `workspace-file/not-regular-file`, `openFiles:true`, `retry:false`, текст «Это не обычный файл. Если это папка, откройте её в файловом браузере.»; клик по `data-document-open-files` открыл files-страницу: root `/tmp/v1fixture/r2`, `activeKind:files`, entries `a,b,errors,img,office,special,archive.zip,data.csv,markdown-full.md,notes.md,page.html,sample.pdf`. **Каталог вне workspace:** `outside-workspace`, `openFiles:false`, `retry:false`, текст «Файл находится вне рабочей папки сессии.». E2E 328/328: 3 новых I1 check (49 I1). Скриншоты: `screens/round2-directory-state.png`, `round2-files-page-after-handoff.png`, `round2-outside-workspace.png` |
| A-15 | PASS | E2E: `archive.zip` → `data-document-unsupported`, нет viewer control; NUL → not-text; SVG → image blob, предлагает Code/Plain; unknown text — plain (CDP .foo не отдельно, но text fallback E2E) |
| A-16 | PASS | E2E: 7000-строчный файл → первые 5000 строк, `data-load-more` → EOF; внешнее изменение → changed banner без потери контента; reload сбрасывает на начало; UT страниц и EOF |
| A-17 | PASS | E2E/ CDP: PDF, PNG, SVG, HTML, DOCX, XLSX, PPTX, CSV, TSV отрисованы без обрезки; UT bytes/too-large |
| A-18 | PASS (P2 deferred) | `newFilePreview` (CodeMirror, Find) — P2, не реализовано; зафиксировано I1 как отложенное. Не FAIL |
| A-19 | PASS (P1) | DOM-навигация по строке работает (A-20); владельческий scrollport-контракт CodeMirror не применим без A-18 (P2 deferred) |
| A-20 | PASS (P1) | E2E: `params.line` прокручивает code к строке 40 и подсвечивает band; Markdown игнорирует line-navigation; повторный line → новый revision |
| A-21 | PASS (P1) | E2E: toggle навигатора, `aria-current=true` после авто-раскрытия предков; клик в навигаторе заменяет preview (`replaceTab`) |
| A-22 | PASS (P2 deferred) | files-страница/поиск/`workspace.files` не реализованы (P2), зафиксировано I1; не FAIL. Следствие — F1 (handoff некуда вести) |
| A-23 | PASS (P1) | E2E: changed banner + Reload now; внешнее изменение не стирает контент; auto-refresh-механика присутствует |

## 5. R1, область B — «/»-меню и клавиатура (B-01…B-14)

- **E2E I2: 44/44 PASS** (`auto/web-e2e.log`): монтирование official
  input-trigger/command-UI; `/` → Add/Commands, 8 строк в порядке File, Goal,
  Plan, Feedback / Compact, Permission, Model, Export; title/description/icon;
  aria-activedescendant и фокус в composer; `/mod`→Model, `/per`→Permission,
  пустой `/zzz`; description не участвует в фильтре; inline `/` скрывает
  hint-строки; ↑/↓/Esc/Shift+Tab/Tab; popup /model; выбор модели меняет сессию
  и очищает draft; ошибка каталога + Retry; пустой каталог; /permission +
  RiskConfirmation; mousedown Compact; Enter /export (download); Goal/Plan
  claim; Feedback dialog; typed `/feedback <text>`; File input; Space после
  `/permission` → claim; клик вне; `+`; транскрипт без command-line
  user-message; ru-локаль.
- **CUA (реальный desktop, изолированный профиль)**:
  `cua/01-slash-menu-open.webp` — открытое меню с секциями «Добавить»/«Команды»
  и 8 строками; `02-slash-arrowdown.webp` — после двух `↓` подсвечен «План»;
  `03-slash-filter-mod.webp` — фильтр `/mod` → одна строка «Модель»;
  `04-model-popup.webp` — Enter открыл popupSelect моделей (DeepSeek Flash с
  галочкой, DeepSeek V4 Pro), поиск автофокусирован; `05-after-escape.webp` —
  Esc закрыл popup, draft `/mod` не изменён; `06-draft-cleared.webp` — draft
  очищен, фокус в композере. Итог раунда 1: B-01…B-14 подтверждены (B-13
  ru/en + другие ОС — см. §9; B-14 data-driven — `slash_commands.rs` UT).
  **Поправка после RV2/t16:** `/goal` не поддерживается (явная ошибка —
  B-07 **P0 частично**); `/plan` ставит реальный preset, `/plan off` возвращает
  прежний (process-local), `/plan <message>` запускает turn; `/feedback` пишет
  synced JSONL; вложения для команд без input-вложений отклоняются; notices/
  ошибки видны. E2E I2 после ремонта — **56 проверок**, t17 — PASS.
- **CDP** (независимо от e2e): `ui-shots.json` открытый `/` → headings
  `Добавить`,`Команды`, rows `Файл,Цель,План,Обратная связь,Компактный,Разрешение,Модель,Экспорт`;
  `/mod` → одна строка; Esc → меню закрыто, фокус в composer (`screens/01-slash-menu-open.png`,
  `02-slash-filter-mod.png`).

## 6. Full access, unknown/MCP, approval/deny, registry

`policy_probe.py` (cassette, реальный MCP через `/tmp/v1home` с копией
`config.yaml`; SSE-события + журнал) — [policy-probe.json](../reports/2026-12-20-parity-verification/policy-probe.json):

| ID | Сценарий | Наблюдение | Вердикт |
|---|---|---|---|
| FA-01 | Full access + `mcp__atlassian-internal__jira_search_jql` (валидный JQL, limit 1) | `tool_start` → `tool_end` → `done`, **0 approval**, `tool_result is_error=false`, ответ MCP 218 байт | PASS |
| FA-02 | Full access + `definitely_unknown_r2_tool` | 0 approval, `tool_result is_error=true`, `invalid arguments: unknown tool 'definitely_unknown_r2_tool'` | PASS |
| FA-03 | Full access + `bash` `echo v1-full-access-ok` | 0 approval, результат 33 байта, `tool_start/tool_end/done` | PASS |
| FA-06 | Workspace write + тот же MCP | 1 `approval`-event (`tool=mcp__…jira_search_jql`), нет `tool_result` 4 с, затем cancel | PASS |
| FA-08 | Workspace write + `bash` | 1 `approval`-event (`tool=bash`), нет результата, cancel | PASS |
| FA-09 | Read-only + тот же MCP | 0 approval, `tool_result is_error=true`: `denied: read-only access does not allow mcp__atlassian-internal__jira_search_jql tools` | PASS |

Дополнительно: `cargo test -p dshr-kernels -p dshr-agent` — 46+8 passed (включая
матрицу `kernel_matches_the_original_policy_matrix` с MCP-именем и тесты
`unregistered_mcp_tool_is_a_registry_error_in_full_access`, hard guards).
Существующий web-e2e (328/328) подтверждает risk-gate Full access, audit
`acknowledge: full-access`, persistent banner и approval-диалог bash.

## 7. R2: инвентарь и прощёлкивание инструментов

- **Инвентарь:** `tools-before.txt` — ровно 247 имён; diff со снимком R2
  (`docs/reports/2026-12-20-desktop-tools-inventory.json`) пуст: 30 встроенных
  + 217 MCP (10 серверов); plugin tools 0 (Cordis sync failed), `lsp.*` нет в
  конфиге, `subagent` только в Orchestration. `workflow/team/schedule` не в
  десктопе (by design, R2 §4.5).
- **Sweep (245 инструментов, всё кроме `ask_user` и `mcp__memory-service__memory_cleanup`):**
  каждый получил cassette-вызов `{}` (для 6 разрушительных MCP — заведомо
  неверные типы, чтобы локальная валидация остановила вызов до сервера).
  245/245 `tool_result`, 0 таймаутов/ошибок; 47 `is_error=false` (skill,
  healthcheck/list/search/read-only MCP и т.п. — реальные ответы MCP),
  198 `is_error=true` (валидация/ошибки инструментов). Содержимое MCP в
  evidence вырезано. `r2-sweep.json`, `r2-sweep.log`.
- **`ask_user`:** `ask_user_probe.py` — SSE `question` с options `A,B`; POST
  answer `B` → `tool_result name=ask_user, is_error=false, content=B`, затем
  `done`. `ask-user.json`.
- **`memory_cleanup`:** не вызывался (L3 side-effect policy R2 §5.3): инструмент
  есть в `/v1/tools`, имеет схему без обязательных полей; вызов с `{}` реально
  удалял бы дубликаты памяти. В R2-плане такие инструменты отмечаются как
  «L1/positive not executed (side-effect policy)»; это не FAIL.
- **Мета-инструменты MCP:** `list_prompts/list_resources` по 10 серверам вошли
  в sweep (часть вернула `MCP error -32601` — нормальная ошибка сервера), 0
  зависаний; `get_prompt/read_resource` — L1 (валидация) в sweep.
- **CUA-выборка** (§8): slash menu/клавиатура, реальный model `read`, переход по
  markdown-ссылке в правую панель. Остальные строки BT/BC/MM закрыты
  автоматическим эквивалентом (cassette через тот же сервер + тот же React-shell
  в Chrome). Итог: **247/247 учтены, PASS/FAIL по каждому — в `r2-sweep.json`;
  незакрытых FAIL по инструментам нет** (F1 — не инструмент).

## 8. CUA на реальном desktop (изолированный профиль)

Стенд: `/Applications/Dark Harness.app/Contents/MacOS/dshr-desktop` (bundle
`dev.dshr.desktop`), `DSH_HOME=/tmp/v1cua-home`, `DSHR_BIN=target/debug/dshr`,
`DSHR_DESKTOP_LOCAL=1`, `DSHR_DESKTOP_PORT=0`, cwd `/tmp/v1fixture`, ru-локаль.
Окно 1280×860; пришлось вызвать `app.activate()` (окно стало активным, трафик
lights цветные), после этого `window.click`/`app.typeText`/`app.pressKey`
работали. Скриншоты — `docs/reports/2026-12-20-parity-verification/cua/`.

1. `01-slash-menu-open.webp` — после ввода `/` в композер открыто меню:
   «Добавить» (Файл file, Цель goal, План plan, Обратная связь feedback),
   «Команды» (Компактный compact, Разрешение permission, Модель model, Экспорт
   export) — с описаниями, алиасами, иконками.
2. `02-slash-arrowdown.webp` — два `↓`: подсветка на «План plan».
3. `03-slash-filter-mod.webp` — ввод `mod` → одна строка «Модель model»,
   заголовок «Команды».
4. `04-model-popup.webp` — `Enter` открыл popupSelect моделей: поиск
   «Поиск моделей…», группы/строки DeepSeek Flash (галочка), DeepSeek V4 Pro.
5. `05-after-escape.webp` — `Esc` закрыл popup; draft `/mod` сохранён, меню
   закрыто, фокус в композере.
6. `06-draft-cleared.webp` — Ctrl/⌘+A, Backspace: draft очищен.
7. `07-real-model-read-answer.webp` — реальный промпт «Вызови read для
   r2/markdown-full.md…»: ответ за 1 с, «Завершено в 1с», модель пересказала
   содержимое; ссылка-чип файла в ответе.
8. `09-model-markdown-link.webp` — реальный markdown-линк `markdown` в ответе
   модели.
9. `10-after-markdown-file-link-click.webp` — **клик по ссылке открыл правую
   панель**: вкладка `markdown-full.md`, путь
   `/private/tmp/v1fixture/r2/markdown-full.md`, viewer `Markdown`, кнопка
   обновления, заголовок R2 Markdown Heading, bold/italic, ссылка, список,
   quote, fenced rust с «Копировать», таблица, task-list. **Markdown — не
   plain text.** Это одновременно подтверждает A-03 и ключевой A-08/A-09 в
   реальном desktop.

CDP-эквивалент (тот же сервер, headless Chrome, без CUA-оверхеда) дополнительно
снял все renderer'ы (`screens/format-*.png`) и спец-имена/каталог
(`screens/special-*.png`). Ручное CUA не покрыло всю матрицу 247 инструментов и
все 37 критериев R1 — это ограничение, а не PASS; эквивалент описан в §7.

## 9. Кросс-платформа: macOS / Linux / Windows

| Платформа | Что выполнено | Результат | Лог |
|---|---|---|---|
| macOS 27.2.1 arm64 | все команды §2, 328/328 e2e, CUA-выборка, policy probe, sweep | PASS | §2–§8 |
| Linux (Lima `anneal`, Ubuntu 24.04 x86_64, kernel 7.0.0-44) | нативный `cargo test -p dshr-kernels -p dshr-agent` в гостевом checkout (текущее дерево синхронизировано rsync) | **46 + 8 passed, exit 0** | `docs/reports/2026-12-20-parity-verification/auto/linux-kernels-agent.log` |
| Linux | нативный `cargo test -p dshr-server` в Lima | выполняется в Lima; к моменту отчёта завершившиеся тест-бинари — ok (57, 5, 6, 4, 3, 4 … passed, 0 failed), полный exit ещё не получен (медленный TCG-прогон), см. `auto/linux-server.log` | `auto/linux-server.log` |
| Linux | `cargo check --target x86_64-unknown-linux-gnu` на macOS host | exit 101: у cc-rs нет `x86_64-linux-gnu-gcc` (окружение, не код) | `auto/cargo-check-linux.log` |
| Windows 11 x64 (QEMU VM `.vm`, guest `dshr`) | `cargo check --target x86_64-pc-windows-gnu -p dshr-kernels -p dshr-agent -p dshr-server` на macOS host | exit 0 | `auto/cargo-check-windows.log` |
| Windows 11 x64 VM | собранный `cargo zigbuild -p dshr-cli --bin dshr --target x86_64-pc-windows-gnu --release` (exit 0; 79 086 592 байт) скопирован в `C:\work\v1`; `dshr.exe --version` → `dshr 0.3.0`; запущен `serve --safe-mode` с чистым home, `GET /v1/tools` → **29 инструментов** (15 базовых + 4 office + 6 browser + 4 jobs; без skill в пустом home), совпадает с macOS empty-home safe-mode | PASS | `auto/windows-*.log` |

- Кросс-платформенный вывод: Linux- и Windows-цели компилируются; Linux-тесты
  ядра/агента нативные — зелёные; macOS-полный набор — зелёный. Платформенных
  регрессий в проверенном объёме не выявлено. Windows-GUI (`windows-gui-smoke.ps1`)
  и Linux-GUI в этом прогоне не выполнялись как ручной CUA (см. §10).
- Замечание по toolchain: `cargo check --target x86_64-unknown-linux-gnu` без
  zig-обёртки не является проверкой продукта — ошибка cc-rs на хосте; она
  заменена нативным прогоном в Lima.

**Раунд 2:** продуктовое изменение t12 — только JS-ассет
`crates/server/assets/next/file-sidebar.js` и e2e-скрипт `scripts/web-e2e.py`
(общий для всех ОС; платформенного кода нет). Кросс-платформенные логи §9
остаются в силе; для Windows-цели и Linux-кода изменений после раунда 1 нет.


## 10. Findings

### F1 — [RESOLVED, раунд 2] каталог внутри workspace не даёт handoff на files-страницу; для каталога показывается Retry (R1 A-14/§3.13, P0)

**Статус: исправлен в t12 и независимо перепроверен в раунде 2 — PASS (§13).**
Ниже — исходное описание раунда 1 для истории.

- **Severity:** medium (P0 по R1, узкий edge-case; не блокирует остальные
  функции).
- **Problem:** при открытии каталога внутри сессии (например,
  `dsh-resource://file/session/<sid>//tmp/v1fixture/r2`) правая панель
  показывает `data-error-code="workspace-file/not-regular-file"`, текст «Это не
  обычный файл.», путь и кнопку «Повторить» (`data-document-retry`), но **не**
  предлагает handoff на files-страницу/навигатор. R1 A-14 (P0) и §3.13 требуют:
  «каталог своего workspace → handoff на files-страницу; иначе — объяснение без
  Retry». В коде `ErrorState` умеет `onOpenFiles` (`data-document-open-files`,
  `crates/server/assets/next/file-sidebar.js:1148-1152`), но этот prop нигде не
  передаётся; `ErrorState` для документа получает только `onRetry`
  (`file-sidebar.js:1365`), поэтому для каталога выводится бесполезный Retry.
- **Reproduce:** `special_paths_probe.py` → `special-paths.json`
  (`directory_state`: `{"error":"workspace-file/not-regular-file","text":"…Это не
  обычный файл.…Повторить","filesPage":false}`), скриншот
  `docs/reports/2026-12-20-parity-verification/screens/special-directory.png`.
  Либо в desktop открыть каталог как file-address (в тесте — через
  `sidebarRight.openResource`).
- **RequiredFix:** при `not-regular-file` для каталога в пределах workspace
  передавать в `ErrorState` `onOpenFiles` и открывать files-страницу/навигатор с
  этим каталогом (`tab.actions.openTab('files',{params:{path},replaceTab:true})`
  или эквивалент — навигатор A-21); не предлагать Retry для `not-regular-file`.
  Для каталога вне workspace — объяснение без Retry. Добавить e2e-проверку
  «каталог → handoff/open», которой сейчас в блоке I1 нет.
- **File/line:** `crates/server/assets/next/file-sidebar.js:1365` (ErrorState с
  `onRetry`), `crates/server/assets/next/file-sidebar.js:1148-1152` (неиспользуемый
  `onOpenFiles`), `crates/server/assets/next/file-sidebar.js:1124` (текст
  not-regular-file).

Открытых FAIL-находок нет: F1 исправлен (t12) и перепроверен (§13). Наблюдения (не Findings): в изолированном home с
несуществующим `workspace` вверху показывается toast «Невозможно создать
рабочую область по умолчанию…» — артефакт неполного тестового профиля
(аналогичный toast был и у установленного бандла с реальным home); на оценку
R1/R2 не влияет.

## 11. Ограничения и отложенное

- **Ручное CUA:** покрыта выборка (меню/клавиатура/popup, реальный model read,
  markdown-ссылка → правая панель). Полные 247 инструментов и все A/B-строки
  вручную не кликались; вместо этого — web-e2e (328 проверок) + CDP + cassette
  sweep (245) + policy probe (6) + ask_user probe. CUA-доступ был выдан
  пользователем после первого `APP_APPROVAL_UNAVAILABLE` (root запросил повторно).
- **Linux/Windows GUI:** ручной GUI-клик не выполнялся. Linux — нативные тесты в
  Lima + разбор `web-e2e`-логов реализации; Windows — cargo check цели + VM
  (`собранный `cargo zigbuild -p dshr-cli --bin dshr --target x86_64-pc-windows-gnu --release` (exit 0; 79 086 592 байт) скопирован в `C:\work\v1`; `dshr.exe --version` → `dshr 0.3.0`; запущен `serve --safe-mode` с чистым home, `GET /v1/tools` → **29 инструментов** (15 базовых + 4 office + 6 browser + 4 jobs; без skill в пустом home), совпадает с macOS empty-home safe-mode`). Полный CUA-матрикс на этих ОС не заявляется.
- **P2 (отложено I1 и допустимо по R1):** `newFilePreview` (CodeMirror, Find),
  workspace search, scripted HTML, split/float, контекстное меню вкладок;
  **PDF-конверсия Office через LibreOffice/office-kit** (согласованное отклонение
  R1 от 2026-12-21, RV1 F1: Office — P1 best-effort структурированный просмотр).
  A-18/A-22 не FAIL; A-14-хэндофф был дефектом F1 раунда 1 и исправлен в t12
  (handoff на files-страницу, §13).
- **Не проверено отдельно:** A-13 loading-индикатор на медленном файле,
  `.doc/.ppt/.xls` реальная конвертация (e2e проверяет `.doc` → понятное
  сообщение об отсутствии конвертера; legacy-файлы не конвертировались),
  слишком большой файл в UI (UT сервера покрывает лимит bytes/too-large).
- **Секреты:** не печатались; `r2-sweep.json` очищен от MCP-контента; в
  environment.txt только имена/хэши/версии.

## 12. Воспроизведение

```sh
cd /Users/maksim/DeepSeekHarnessRust
cargo test -p dshr-server
cargo test -p dshr-kernels -p dshr-agent
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
python3 scripts/check-doc-pairs.py
# R2-эквивалент (нужен настроенный ~/.dshr или его копия):
DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh /Users/maksim/.dshr r2-v1-probe-token
DSHR_BIN=target/debug/dshr python3 docs/reports/2026-12-20-parity-verification/sweep_r2.py /tmp/v1-tools.json /tmp/v1home /tmp/v1fixture docs/reports/2026-12-20-parity-verification/r2-sweep.json
python3 docs/reports/2026-12-20-parity-verification/policy_probe.py /tmp/v1home /tmp/v1fixture docs/reports/2026-12-20-parity-verification/policy-probe.json
python3 docs/reports/2026-12-20-parity-verification/ask_user_probe.py
python3 docs/reports/2026-12-20-parity-verification/ui_shots.py
python3 docs/reports/2026-12-20-parity-verification/special_paths_probe.py
```

Скрипты — evidence-инструменты V1; они не входят в продуктовый код.

## 13. Раунд 2 (t13): независимая перепроверка фикса F1

- **Контекст.** t12 исправил F1 в `crates/server/assets/next/file-sidebar.js`:
  для `workspace-file/not-regular-file` показывается handoff-кнопка
  (`data-document-open-files`), Retry убран; `onOpenFiles` проброшен через
  `commonProps` во все рендереры; `openFolderHandoff()` вызывает
  `controller.openTab('files', {params:{path: tab.path, lastFile:''}, replaceTab:
  tab.id})`, а `FilesPage` использует `tab.params.path` как корень дерева; для
  `outside-workspace` — только объяснение без Retry/handoff. В
  `scripts/web-e2e.py` добавлены 3 I1-проверки (directory handoff без Retry;
  files-страница, rooted at `preview/docs`; outside-workspace explanation).
- **Неизменность артефактов.** `file-sidebar.js` mtime 23:53:01,
  `scripts/web-e2e.py` 23:53:16, `target/debug/dshr` 23:53:26 (пересобран после
  правки ассета); лог реализации 23:54–23:55, раунд 2 запущен 23:56+ на том же
  бинаре; после сборки файлы не менялись. V1 не менял продуктовый код.
- **Команды раунда 2** ([round2/commands.log](../reports/2026-12-20-parity-verification/round2/commands.log)):

| Команда | Exit | Результат | Лог |
|---|---:|---|---|
| `cargo test -p dshr-server` | 0 | 201 passed, 0 failed | [round2/cargo-test-server.log](../reports/2026-12-20-parity-verification/round2/cargo-test-server.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | Finished dev profile | [round2/cargo-check-desktop.log](../reports/2026-12-20-parity-verification/round2/cargo-check-desktop.log) |
| `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **328/328 PASS** (I1 49, I2 44) | [round2/web-e2e.log](../reports/2026-12-20-parity-verification/round2/web-e2e.log) |
| `python3 docs/reports/2026-12-20-parity-verification/round2/handoff_probe.py` | 0 | F1 fix PASS | [round2/handoff-probe.json](../reports/2026-12-20-parity-verification/round2/handoff-probe.json) |
| `python3 scripts/check-doc-pairs.py` | 0 | 141 pair checked | `auto/doc-pairs.log` |

- **Независимое наблюдение F1 (свой Chrome/CDP, не новые e2e-проверки).**
  `handoff_probe.py` стартует сессию в `/tmp/v1fixture`, открывает
  `fileAddressFor(session, cwd, "r2")` через `sidebarRight.openResource`:
  * `directory_state` = `{code:"workspace-file/not-regular-file", openFiles:true,
    retry:false, text:"Это не обычный файл. Если это папка, откройте её в файловом
    браузере."}`;
  * клик по `[data-document-open-files]` → `handoff_state` =
    `{root:"/tmp/v1fixture/r2", activeKind:"files", entries:[a,b,errors,img,office,
    special,archive.zip,data.csv,markdown-full.md,notes.md,page.html,sample.pdf]}`;
  * открытие `/tmp/v1-outside-r2` (вне workspace) → `outside_state` =
    `{code:"workspace-file/outside-workspace", openFiles:false, retry:false,
    text:"Файл находится вне рабочей папки сессии."}`.
  Скриншоты: `screens/round2-directory-state.png`,
  `screens/round2-files-page-after-handoff.png`,
  `screens/round2-outside-workspace.png`.
- **Вывод раунда 2:** F1 закрыт; открытых findings нет; вердикт — **PASS**.
  Остальные результаты раунда 1 (форматы, «/»-меню, Full access/unknown, R2
  sweep 247, CUA-выборка, кросс-платформа) остаются в силе; изменение t12
  затрагивает только общий JS-ассет и e2e-скрипт, платформенного кода нет.

## 14. Поправка после RV1 (t7) и ремонта t14 (2026-12-21)

RV1 (t7, attempt 1) вынес `needs_revision` с пятью findings. Ремонт t14 закрыл их:

- **F1 (Office, high) → согласованное отклонение R1.** Решение капитана 2026-12-21;
  parity-analyst переписал R1 §3.11/§3.5/§3.12/§8 (RU+EN): `.docx/.pptx/.xlsx/.xls` —
  **P1 best-effort** структурированный просмотр (абзацы/заголовки, слайды/текст,
  листы/ячейки), `.doc/.ppt` — guidance при отсутствии провайдера, **PDF-конвертация
  через LibreOffice/office-kit — P2 отложено** (провайдера в dshr нет). PASS-пометка
  A-08 снята выше (AMENDED), «P0 готово» для Office убрано из
  `docs/UI-PARITY-MATRIX.md` §6 (строка A-08 Office + §6.1). Office-сценарии e2e
  (docx/xlsx/pptx/legacy .doc) остаются зелёными как P1 best-effort.
- **F2 (UNC) → исправлено.** `fs_api::normalize_display_path`: `\\?\C:\x` → `C:/x`,
  `\\?\UNC\srv\share\x` → `//srv/share/x`; чистые Rust-тесты в `fs_api.rs` (3 unit:
  display_path/path_within/round-trip). JS `normalizeWorkspacePath` сохраняет `/`
  после диска (`C:/Work/docs/x.md`) — найдено новым e2e self-test.
  Windows-исполнение `/v1/workspace-files/*` в этой сессии недоступно (Windows VM
  не запускалась, CI-доступа нет); Windows-ветки покрыты чистыми функциями и
  `#[cfg(windows)]`-обёртками.
- **F3 (zip-bomb/timeout) → исправлено.** `OfficeError::TooLarge`; `read_entry_limited`
  (`ZipFile::size()` до аллокации + `Read::take(limit+1)`), бюджеты 32 MiB/запись,
  64 MiB/запрос, ≤512 слайдов, ≤20k записей, preflight xlsx/ods ≤256 MiB; серверный
  15-секундный таймаут (`workspace-file/office-timeout`), `TooLarge` → 413
  `workspace-file/too-large`. Тесты: `docx_zip_bomb_is_refused_as_too_large_without_reading_it`,
  `pptx_zip_bomb_is_refused_as_too_large`, `pptx_slide_count_is_capped`,
  `office_preview_refuses_a_zip_bomb_with_too_large` (server 413).
- **F4 (тесты) → добавлено.** e2e self-checks helper-API (6 проверок: адреса
  space/#/?/кириллица/диск/UNC/%2F, absolute-reject, candidatesFor ×8, sanitizeHtml,
  htmlDocumentFor CSP); Rust symlink-тесты ×3 (inside→outside = outside-workspace,
  symlink-to-inside-file → `not-regular-file` `kind=symlink`, dir-symlink
  list/read-through), fs_api unit ×3, `dshr-office` 35 тестов; e2e Escape + 4 shortcut.
  **Linux Lima** (Ubuntu 24.04 x86_64, `limactl shell anneal`): `cargo test -p
  dshr-server --test workspace_files --locked` → **11 passed, 0 failed**, exit 0.
  **Windows:** VM в этой сессии не запускалась; покрыты чистые функции и
  `#[cfg(windows)]`-обёртки, исполнение — Windows CI-джоб.
- **F5 (Escape/shortcuts/symlink) → исправлено.** Escape закрывает навигатор;
  shortcut'ы primary+shift+B / primary+alt+P / primary+alt+Enter / primary+alt+W /
  primary+alt+R (web; включены на всех ОС); финальный symlink отклоняется для
  read/bytes/office/pdf-text (`kind:"symlink"`), list следует dir-symlink'у;
  dir-symlink наружу строже (`outside-workspace`) — задокументировано в
  UI-PARITY-MATRIX §6.1. Возврат фокуса в композер после shortcut-close — P1
  отложено (отмечено там же).

**Проверки t14 (macOS, 2026-12-21):** `DSHR_RUNTIME_AUTO=0 cargo test -p dshr-server`
(без автозагрузки Node с nodejs.org — иначе `plugins_live` ждёт сеть) → exit 0,
20 suites, **213 passed, 0 failed** (workspace_files 11 + fs_api unit 3 + остальные);
`cargo test -p dshr-office` → 35 passed; `cargo check --manifest-path
crates/desktop/Cargo.toml --locked` → exit 0; `DSHR_REQUIRE_LIVE=1 python3
scripts/web-e2e.py --binary target/debug/dshr` → **339/339 PASS** (I1 60 проверок),
exit 0. Linux Lima → workspace_files 11/11 PASS. `check-doc-pairs` → 141 pairs OK.

## 15. Интеграция t10 (2026-12-21): финальное состояние

Ревью RV1–RV3 пройдены; RV1 — после t14 (повтор t15 PASS), RV2 — после t16
(повтор t17 PASS), RV3 — PASS (t9). Интегратор t10 закрыл хвосты и обновил
вендор-инвентарь:

- **t15 low:** `readApiError` сохраняет `parsed.error.kind`; symlink-файл →
  notSymlink-текст, `data-error-code="workspace-file/not-regular-file"`, без
  Retry и без `data-document-open-files`; добавлена e2e-проверка (I1 61).
- **Вендор 0.3.0-rc.4:** 38 `ui-*` обновлены до 0.3.0-rc.4; cordis — 4.2.1
  (cosmokit 1.10.1); `reference-ui-packages.txt` — 74 пакета;
  `decisions.json.reference` — 0.3.0-rc.4 / 22a53e1; пять R1-пакетов —
  `implemented-in-shell`; 7 новых — `accepted-gap`; inventory clean.
- **Shim store:** `createSnapshotStore(initial,{persist:{name}})` пишет/читает
  `localStorage` (bridge-адаптер для opaque-origin); ширины `dsh.layout.widths`
  снова сохраняются официальным ui-layout 0.3.0-rc.4.
- **Финальные автопроверки (t10):** `cargo test -p dshr-server -p dshr-kernels
  -p dshr-agent` → **267 passed** (server 213, kernels 46, agent 8), 0 failed,
  exit 0; `cargo check --manifest-path crates/desktop/Cargo.toml --locked` →
  exit 0; `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py
  --binary target/debug/dshr` → **352/352 PASS** (I1 61, I2 56), exit 0;
  `check-doc-pairs.py` → 142 пары; `check-vendor-inventory.py` → clean;
  `check-runtime-assets.sh` → OK. `dist/dshr.app` и `target/debug/dshr`
  пересобраны.
- **Актуализация B-07:** строка §5 «B-01…B-14 подтверждены» относится к
  раунду 1; итоговая формулировка — B-07 **P0 частично** (`/goal` — явная
  ошибка), остальные B-пункты PASS. Остаточные ограничения — в §6
  `docs/plans/2026-12-20-parity-integration.md`; открытых findings нет.
