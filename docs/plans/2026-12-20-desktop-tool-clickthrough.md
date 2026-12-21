Русский | [English](2026-12-20-desktop-tool-clickthrough.en.md)

# R2. План прощёлкивания всех инструментов в десктопном приложении Dark Harness

- **Дата:** 2026-12-20 (Europe/Moscow).
- **Задача:** t1 (R2), роль `qa-engineer`, attempt 1. Зависимости: D0 (t11) —
  [2026-12-20-donor-refresh.md](2026-12-20-donor-refresh.md); R1 (t2) —
  [2026-12-20-dsh-parity-requirements.md](2026-12-20-dsh-parity-requirements.md).
- **Статус:** план готов; продуктовый код (`crates/`, `scripts/`) не менялся.
  План выполняется в V1 **после** реализаций I1–I3 (правая панель/форматы,
  «/»-меню, Full access/unknown). Допустимый baseline-прогон до I1–I3 — только
  для фиксации исходных FAIL, он не является приёмкой.
- **Снимок рантайма:** [2026-12-20-desktop-tools-inventory.json](../reports/2026-12-20-desktop-tools-inventory.json)
  — 247 инструментов: 30 встроенных + 217 MCP, плагинных нет.
- **Помощники прогона:** [probe_tools.sh](../reports/2026-12-20-desktop-clickthrough/probe_tools.sh),
  [make_cassette.sh](../reports/2026-12-20-desktop-clickthrough/make_cassette.sh),
  [drive_tool.py](../reports/2026-12-20-desktop-clickthrough/drive_tool.py).

Обозначения: **PASS** — наблюдение совпало с критерием и подтверждено evidence;
**FAIL** — не совпало (дефект, возвращается с severity/problem/requiredFix);
**BLOCKED** — проверить нельзя (нет ключа, сервера, ОС-стенда) — это не PASS,
причина и что именно не проверено фиксируются в отчёте и findings.

## 0. Резюме и определение готовности

V1 считается пройденным, только когда:

1. **Инвентарь сверен** с `/v1/tools` на старте прогона; каждое расхождение
   объяснено; в `results.json` есть запись на каждый инструмент из снимка
   (247/247) или на его отсутствие с причиной (§3.3–3.4).
2. **Все 30 встроенных инструментов** из снимка получили минимум один UI-вызов
   (карточка вызова + результат) и негативный/граничный кейс (§4). Условные
   семейства (lsp, плагины) — по правилам §4.3/§4.5.
3. **Все 217 MCP-инструментов** прошли автоматический sweep (§5.3): каждый
   появился в журнале как `tool_result`; плюс по одному положительному
   read-only вызову на каждый из 10 серверов (§5.2).
4. **Правая панель** открывает все форматы §6.2 из дерева/ссылки: Markdown —
   семантически, изображения/PDF/HTML/Office/таблицы — своими рендерерами,
   неизвестные/бинарные/ошибки — по §6.3; вкладки, меню рендерера, wrap, reload,
   fullscreen, персистентность — по §6.4.
5. **«/»-меню** проходит B-01…B-14 R1: триггер, секции, фильтр, клавиатура,
   действия, popupSelect, `+`, dismiss (§7).
6. **Full access + unknown/MCP** не показывает approval-карточку; unknown
   доходит до `ToolRegistry` и возвращает `unknown tool '<name>'`; вне Full
   access approval/deny работает там, где ожидается; предохранители
   (read-only, path-outside) сохранены (§8).
7. **Авто-проверки** §9.1 зелёные (exit 0), `check-doc-pairs.py` зелёный.
8. **macOS / Linux / Windows** прогнаны по §10; недоступный стенд — BLOCKED с
   evidence, а не молчаливый пропуск. Кросс-платформенная сверка §10.5
   записана.
9. Итоговый отчёт — `docs/reports/2026-12-20-desktop-tool-clickthrough.md`
   (+ `.en.md`), `results.json`, журналы, скриншоты и AX-снимки; секретов в
   evidence нет (§2.2). Любой P0-FAIL → вердикт V1 **failed** с findings.

## 1. Входы, эталон и границы

| Вход | Что берём |
|---|---|
| R1 [требования](2026-12-20-dsh-parity-requirements.md) | Матрицы A-01…A-23 (правая панель/форматы) и B-01…B-14 («/»-меню); §5 — политика Full access и точный объём I3; §7 — команды и кросс-платформенность |
| D0 [обновление эталона](2026-12-20-donor-refresh.md) | Эталон 0.3.0-rc.4 / `22a53e1`; fullscreen API правой панели; `newFilePreview` (P2, default off); `dsh.layout.widths`; новые слоты вне объёма R1 |
| Снимок инвентаря | [2026-12-20-desktop-tools-inventory.json](../reports/2026-12-20-desktop-tools-inventory.json) (247 инструментов) |
| Код Dark Harness | `crates/tools/src/registry.rs:148-165` (15 базовых), `crates/cli/src/serve_cmd.rs:108-155` (сборка реестра десктопного сервера), `crates/server/src/turn_api.rs:809-834` (subagent в Orchestration), `crates/agent/src/lib.rs:765-795` (ask_user), `crates/mcp/src/lib.rs:1409` (`mcp__<server>__<tool>`), `crates/cordis/src/lib.rs:410-411` (`cmd__`/`cordis__`), `crates/wasm/src/lib.rs:419` (`wasm__`) |
| Код политики | `crates/kernels/src/lib.rs:221-290` (`decide_code`; на момент плана уже содержит ветку Full access → Allow для unknown), `crates/agent/src/approval.rs:189-266`, `crates/agent/src/tests.rs` (`reference_decide`, `unknown_tool_escalates`) |

Границы:

- Продуктовый код, `scripts/`, `reference/` — вне in-scope R2/V1; доказательства
  V1 складываются в `docs/reports/2026-12-20-desktop-clickthrough/`.
- Эталон UX — установленный DSH 0.3.0-rc.4 (§1 R1). Устаревшие доказательства из
  D0-R1-10 (`decisions.json`, старый `reference-ui-packages.txt`, `docs/PARITY.md:12`)
  не цитируются как эквивалентность.
- Baseline на момент плана (до I1–I3): React-shell `/` показывает файл одним
  `<pre>` без вкладок/рендереров; «/»-меню отсутствует; неизвестные/MCP в Full
  access спрашивали approval. План проверяет **целевое** поведение R1, а не
  baseline.

## 2. Стенды, изоляция и сбор доказательств

### 2.1. Стенды

| Стенд | Что это | Для чего |
|---|---|---|
| **S0 — probe** | `target/debug/dshr serve` с временным home и `--safe-mode`; `GET /v1/tools` | Быстрый снимок встроенных инструментов (29–30 шт.) без MCP/плагинов |
| **S1 — детерминированный** | `dshr serve --cassette <file> --home <home> --port 0 --token <t>`; при необходимости десктоп-attach: `DSHR_DESKTOP_SERVER_URL` + `DSHR_DESKTOP_TOKEN` (attach-режим по умолчанию, `crates/desktop/src/main.rs:3-7`); браузер/CDP или CUA | Автоматический sweep: модель-заглушка из cassette вызывает заданный инструмент с заданными аргументами; approval/full-access; проверка, что «unknown» не исполняется |
| **S2 — настоящий десктоп** | `/Applications/Dark Harness.app` (или свежая сборка `crates/desktop/target/debug/dshr-desktop`) с реальным провайдером; для MCP — home с боевым `config.yaml` (можно копия во временный home) | Ручной CUA: реальные ответы модели, карточки, «/»-меню, форматы, визуальный паритет |

Десктоп — тонкая Tauri-оболочка: по умолчанию attach к серверу, либо встроенный
`dshr serve` (`crates/desktop/src/app.rs`, `lifecycle.rs:50-125`). Поэтому
инвентарь инструментов десктопа = реестр `dshr serve` + пер-турновые добавки
(subagent) + особая обработка `ask_user`.

### 2.2. Изоляция home и секреты

- **Всегда** задавать `DSH_HOME=<изолированный каталог>` явно: десктоп и CLI
  читают `DSH_HOME` (`crates/desktop/src/lifecycle.rs:167-176`). Унаследованный
  `DSH_HOME` из окружения агента может указывать на home другого продукта —
  для прогона он переопределяется.
- S0/S1 — временный home (`mktemp -d`), очищается после. Для MCP-тестов в
  временный home копируются только нужные файлы: `config.yaml`, `skills/`,
  `ca/`, `cordis/` (без `sessions/`, `desktop.env`, `credentials.json`,
  `models.yaml`). S2 работает на реальном профиле пользователя; тестовые
  сессии создаются отдельно и не удаляют пользовательские.
- В evidence **не попадают** токены (`--token`, `DSHR_API_TOKEN`,
  `desktop-server.json`), ключи провайдера, `Authorization`/`API_KEY` из
  `config.yaml`, пароли MCP-серверов. Логи и JSON-выдержки чистятся скриптом;
  grep на `Bearer`, `sk-`, `PASSWORD`, `TOKEN=` перед сдачей — обязателен.
- CSRF/порт: сервер слушает `127.0.0.1`; в отчёт пишутся только port и имя
  профиля, не токен.
- Для S2 используется тестовая сессия/рабочая папка; MCP-вызовы —
  read-only/healthcheck (см. §5.2); разрушительные вызовы не выполняются на
  реальных данных (§5.3).

### 2.3. Фикстуры

Создаются скриптом V1 вне репозитория (например, `$TMP/dshr-r2-fixture`,
git-репозиторий для worktree):

- `r2/notes.md`, `r2/markdown-full.md` (heading, **bold**, список, ссылка,
  fenced rust/json, GFM-таблица, task list, внешняя картинка);
- `r2/code/` — `main.rs`, `app.ts`, `script.py`, `data.json`, `config.yaml`,
  `Cargo.toml`, `index.html`, `style.css`, `query.sql`, `Makefile` и 2–3
  экзотических суффикса из списка Code (например `.vue`, `.tf`);
- `r2/plain/notes.txt`, `r2/plain/unknown.foo`, `r2/large-lines.txt` (>5000
  строк), `r2/one-long-line.txt` (строка > 500 символов);
- `r2/img/` — `a.png`, `b.jpg`, `c.jpeg`, `d.gif`, `e.webp`, `f.bmp`, `g.ico`,
  `h.svg` (SVG со `<script>` для проверки, что это blob в `<img>`);
- `r2/pdf/multi.pdf` (≥3 страницы), `r2/html/page.html` (inline style +
  `<script>` + внешний ресурс), `r2/html/page.htm`;
- `r2/office/word.docx`, `sheet.xlsx` (2 листа), `deck.pptx`; legacy
  `word.doc`, `deck.ppt`, `sheet.xls` — если есть LibreOffice для генерации,
  иначе BLOCKED для этих расширений (не PASS);
- `r2/table/data.csv` (кавычки, запятые, многострочное поле), `data.tsv`,
  `broken.csv` (незакрытая кавычка);
- `r2/errors/nul.bin` (NUL/не-UTF-8), `r2/errors/missing.txt` (не создаётся),
  `r2/errors/dir/` (каталог), `r2/errors/too-large.bin` (>32 MiB, разреженный);
- `r2/unsupported/` — `archive.zip`, `clip.mp4`, `font.woff2`, `disk.dmg`;
- имена с `#`, `?`, пробелом, `%`, кириллицей: `r2/special/a #b?.txt`,
  `r2/special/файл.txt`, `r2/a/same.md`, `r2/b/same.md`;
- `r2/editable/edit-demo.txt` (`alpha\nbeta\nalpha\n`), `r2/patch-del.txt`.

### 2.4. Формат записи и evidence

Каталог evidence: `docs/reports/2026-12-20-desktop-clickthrough/`.

| Код | Что прикладывается |
|---|---|
| **UI** | Скриншот PNG и AX-снимок (текстом) ключевого состояния: `macos/<ID>-<state>.png/.txt`; для второго/третьего экрана — `<ID>-2`. Перед CUA — skill `computer-use`, `cua.getCapabilities()`, проверка `sessionLocked` |
| **J** | Выдержка из журнала сессии `$DSH_HOME/sessions/<id>/session.v1.jsonl`: записи `assistant_message` с `tool_use` и `tool_result` (`name`, `is_error`, первые ~300 символов `content`, `seq`); пишется в `journals/<ID>.json` |
| **API** | Вывод `/v1/tools` (имена, diff с эталонным снимком), HTTP-статусы, SSE-события `approval`/`question`/`tool_end` |
| **AUTO** | Лог команды + exit code: `auto/<ID>.log` |

`results.json` — массив записей
`{id, group, platform, status: PASS|FAIL|BLOCKED, actual, evidence: [...], note}`.
Разрешены только статусы PASS/FAIL/BLOCKED; BLOCKED всегда с причиной. Записи
FAIL дублируются в findings итогового отчёта (severity, problem, requiredFix,
file/line).

## 3. Фактический инвентарь инструментов десктопа

### 3.1. Почему набор именно такой

1. `ToolRegistry::with_builtin` (`crates/tools/src/registry.rs:148-165`) — 15
   базовых инструментов; `dshr serve` заменяет `bash` версией с sandbox и
   добавляет семейства (`crates/cli/src/serve_cmd.rs:108-155`):
   `skill` (если есть скиллы), MCP, office (4), browser (6), jobs (4), LSP
   (только при `lsp.servers`), Cordis/WASM-плагины.
2. `subagent` **не** входит в общий реестр: регистрируется на турн только при
   `preset == Orchestration` (`crates/server/src/turn_api.rs:809-834`, также
   снимается с базового набора для этого турна).
3. `ask_user` зарегистрирован, но перехватывается в цикле агента до реестра
   (`crates/agent/src/lib.rs:765-795`): шлёт SSE-вопрос, ждёт ответ/отмену
   (`crates/server/src/turn_runtime.rs:148-165`, таймаут 300 с).
4. MCP: `mcp__<server>__<tool>` (`crates/mcp/src/lib.rs:1409`); плюс
   мета-инструменты `list_prompts`, `get_prompt`, `list_resources`,
   `read_resource` для каждого сервера.
5. Плагины: Cordis — `cordis__<plugin>__<tool>` и `cmd__<plugin>__<command>`
   (`crates/cordis/src/lib.rs:410-411`); WASM — `wasm__<plugin>__<tool>`
   (`crates/wasm/src/lib.rs:419`); `/v1/commands` показывает только `cmd__`.
6. `workflow`, `team` регистрируются только в `dshr run`
   (`crates/cli/src/run_cmd.rs:234-246`), `schedule` — отдельный CLI; в
   `dshr serve`/десктопе их нет. ACP-инструменты — только в ACP-сервере.

### 3.2. Снимок рантайма 2026-12-20

Метод: `DSH_HOME=/Users/maksim/.dshr DSH_PROFILE=default target/debug/dshr serve
--home /Users/maksim/.dshr --profile default --port 0 --token <эфемерный>`,
затем `GET /v1/tools`; сервер остановлен. Профиль из `~/.dshr/desktop-profile` —
`default`; `lsp.servers` в конфиге отсутствует. Сессий не создавалось,
инструменты не вызывались. Полный список — в
[снимке](../reports/2026-12-20-desktop-tools-inventory.json).

| Категория | Кол-во | Статус в снимке | Откуда |
|---|---:|---|---|
| Базовые 15 (`read`, `write`, `edit`, `apply_patch`, `ask_user`, `glob`, `grep`, `bash`, `web_fetch`, `web_search`, `todo`, `worktree_create`, `worktree_list`, `worktree_remove`, `present`) | 15 | есть | `with_builtin` |
| `skill` | 1 | есть (20 скиллов в `~/.dshr/skills`) | `serve_cmd.rs:122-124` |
| `office_read`, `office_create_docx`, `office_create_xlsx`, `office_create_pptx` | 4 | есть | `serve_cmd.rs:126` |
| `browser_open/screenshot/click/type/eval/close` | 6 | есть (позитив требует Chrome/Chromium) | `serve_cmd.rs:127` |
| `job_start`, `job_list`, `job_output`, `job_kill` | 4 | есть | `serve_cmd.rs:151` |
| MCP | **217** | есть: `atlassian` 100, `atlassian-internal` 22, `memory-service` 30, `project-knowledge` 24, `tla` 12, `jev` 7, `context7` 6, `remote-ssh` 6, `postgres-redos03` 5, `postgres-redos08` 5 | `mcp_setup::register`, снимок |
| `codebase-memory-mcp` | 0 | **нет**: сервер не стартует («secure daemon endpoint could not be created»); в логе десктопа и в probe «MCP server unavailable» | конфиг MCP, снимок |
| Cordis-плагины | 0 | **нет**: при последнем старте десктопа `cordis plugin sync failed` дважды (2026-12-20T18:11:28Z); в `/v1/tools` нет `cordis__*`/`cmd__*` | `desktop.log`, снимок |
| WASM-плагины | 0 | нет | снимок |
| LSP | 0 | нет: `lsp.servers` пуст; при непустом конфиге появляются `lsp_hover`, `lsp_definition`, `lsp_references`, `lsp_diagnostics` | `crates/cli/src/lsp_setup.rs:8-27` |
| `subagent` | 0 в `/v1/tools` | только в турне с preset Orchestration | `turn_api.rs:809-834` |
| `workflow`, `team`, `schedule` | 0 | не в десктопе (см. 3.1) | `run_cmd.rs:234-246` |

**Итого на момент плана: 247 = 30 встроенных (15 базовых + skill + 4 office +
6 browser + 4 jobs) + 217 MCP.** 30 встроенных подтверждены дважды: probe
`/v1/tools` с реальным home в `--safe-mode` (30) и полный probe (30).

### 3.3. Сверка инвентаря перед прогоном (обязательна)

Перед V1 дерево могло измениться после I1–I3 и правок; инвентарь
переснимается:

```sh
DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh \
  /Users/maksim/.dshr r2-probe-token > /tmp/r2-tools.txt
# либо полностью, с копией home и запуском MCP, без --safe-mode
```

Правила сверки:

- Полученный набор сравнить с `builtin_sorted`, `mcp_servers` и
  `plugin_tools` снимка. Добавленные имена → добавить строки в матрицу
  (шаблоны §4.1/§5.1), не игнорировать. Пропавшие → выяснить причину (MCP
  не поднялся, плагин не загрузился, изменение кода) и записать в findings,
  если это не объяснено конфигурацией стенда.
- Ожидаемые счётчики при текущем home: 30 встроенных; 217 MCP; 0 плагинных.
  Если MCP-сервер не поднялся, его инструменты отсутствуют — это отдельная
  строка `BLOCKED/FAIL` по серверу (§5.5), а не молчаливое сокращение матрицы.
- Если после I1–I3 появились новые инструменты (например, серверные команды
  для «/»-меню не являются инструментами LLM и в `/v1/tools` не входят) —
  зафиксировать различие и не путать с tool-набором.
- `subagent` проверяется отдельно (нет в `/v1/tools`): в Orchestration-турне
  после вызова он должен появиться в журнале как `subagent`.

### 3.4. Учёт покрытия

- 30 встроенных → строки BT-01…BT-15 и BC-01, BC-03…BC-16 (включая `skill`,
  4 office, 6 browser, 4 jobs) + раздел 4.4 для `ask_user`; `subagent` — строка
  BC-02 вне снимка (пер-турновая добавка Orchestration).
- 217 MCP → автоматический sweep (§5.3, каждая строка «вызвана» в журнале) +
  10 серверных положительных строк §5.2 + мета-инструменты §5.4.
- 4 lsp → строки BC-17…BC-20: в текущем снимке PASS-критерий = «отсутствует в
  `/v1/tools` и не появляется без конфига»; при появлении конфига — полный
  прогон строк.
- Плагинные → BC-21…BC-23: при отсутствии в снимке — BLOCKED с finding
  (старт плагинов сломан/не установлен рабочий плагин); при наличии —
  положительный и негативный вызовы по §5.1.
- Формула готовности по инструментам: `covered = вызванные из 247`; PASS
  возможен только при `covered == 247` и отдельно закрытых subagent/lsp/
  plugin-строках.

## 4. Встроенные инструменты: матрица прощёлкивания

### 4.1. Общий контракт наблюдаемого результата

Для каждого вызова из UI (S1 или S2):

1. В ленте чата появляется **карточка вызова инструмента**: имя ровно из
   реестра (например `read`, `office_create_docx`, `browser_open`), аргументы;
   затем карточка/блок результата. Ошибка инструмента — видимый error-статус,
   не «висящий» спиннер; турн завершается.
2. В журнале сессии: `assistant_message.content` содержит блок
   `{"type":"tool_use","name":"<tool>","input":{...}}`, затем запись
   `tool_result` с тем же `name` и `is_error`.
3. Для ошибок валидации аргументов локальный registry отвечает
   `invalid arguments: ...` (`crates/tools/src/registry.rs:317-326`); для ошибок
   выполнения — `tool error: ...`/`error` в карточке. Точный текст сверяется с
   фактическим, в отчёте — `actual`.
4. **PASS** строки = карточка с нужным именем + результат/ошибка совпали с
   ожиданием + турн завершился + негативный кейс не уронил UI и не выполнил
   побочный эффект. **FAIL** = нет карточки, не тот инструмент, пустой/битый
   результат, UI повис, побочный эффект при отказе.
5. Evidence для всех строк: **UI + J** (в таблицах — `UI+J`); где применимо,
   `API`/`AUTO`.

### 4.2. Базовые инструменты (15)

| ID | Инструмент | Как вызвать из UI (промпт в композер) | Ожидаемый UI-результат | Граничный/негативный кейс | PASS/FAIL и evidence |
|---|---|---|---|---|---|
| BT-01 | `read` | «Вызови read: path `r2/notes.md`, offset 1, limit 20; покажи первые строки и остановись.» | Карточка `read`; результат — нумерованные строки файла (`     1\t...`), ответ модели кратко пересказывает | read `r2/errors/missing.txt` → error-результат (`read ...: ...`); read `r2/errors/nul.bin` → `binary file is not readable as text`; в Workspace write read вне workspace → approval «path is outside the workspace» | PASS: содержимое = файлу, ошибки видны, побочных эффектов нет; FAIL: обрезка без лимита/молчаливый успех. UI+J |
| BT-02 | `write` | «Вызови write: создай `r2/write-demo.txt` с содержимым `hello r2` (одна строка); затем остановись.» | Карточка `write`; результат `wrote 12 bytes to ...`; файл появляется в дереве после обновления и открывается в правой панели с `hello r2` | В ReadOnly access → отказ без approval (`read-only access does not allow write tools`), файл не создан; в Workspace write запись вне workspace → approval | PASS: файл создан ровно с содержимым; негативы не создают файл; FAIL: иное содержимое/создан при отказе. UI+J |
| BT-03 | `edit` | «Вызови edit: в `r2/editable/edit-demo.txt` замени первое вхождение `alpha` на `beta` (`replace_all` не указывай).» | Карточка `edit`; результат `replaced 1 occurrence(s) in ...`; файл в панели после Reload содержит `beta` | `old_string` отсутствует → error `old_string not found in ...`; неоднозначный `alpha` без `replace_all` (второй вызов) → `old_string occurs 2 times; set replace_all=true ...`; `replace_all:true` заменяет оба | PASS: результат и файл совпали, ошибки не меняют файл; FAIL: заменил не то/несколько без флага. UI+J |
| BT-04 | `apply_patch` | «Вызови apply_patch с патчем: Add File `r2/patch-new.txt` (+`patched`), Update File `r2/patch-del.txt`…, Delete File `r2/patched-del.txt`; формат `*** Begin Patch` … `*** End Patch`.» | Карточка `apply_patch`; результат `applied N file operation(s): ...`; все файлы в tree/journal отражают операции | Патч без `*** Begin Patch` → error валидации; несуществующий Update-контекст → error; в ReadOnly → approval/отказ, файлы не изменены | PASS: все операции применены, ошибки атомарно ничего не меняют; FAIL: частичное применение при ошибке. UI+J |
| BT-05 | `bash` | «Вызови bash: `printf 'r2 bash ok\n' > r2/bash-demo.txt && pwd`; затем остановись.» | В Workspace write: карточка `bash` + approval-карточка «Approval required» (reason `shell commands require approval`), кнопки Allow/Deny; после Allow — вывод команды и путь; файл создан | Deny → инструмент не выполняется, файл отсутствует, турн завершается с ошибкой; ReadOnly → отказ без approval; Full access → approval нет (§8) | PASS: Allow исполняет, Deny/read-only — нет; FAIL: исполнение при отказе/зависание. UI+J+API |
| BT-06 | `glob` | «Вызови glob: pattern `*.md`, path `docs/plans`; перечисли файлы.» | Карточка `glob`; относительные пути по одному в строке, отсортированы | Несуществующий путь/шаблон без совпадений → `(no matches)` или ошибка walk; невалидный glob `[` → `invalid glob: ...`; path вне workspace → approval «search path is outside the workspace» | PASS: список совпал с `find`-эквивалентом; FAIL: пропуски/включение каталогов. UI+J |
| BT-07 | `grep` | «Вызови grep: pattern `NEEDLE_R2`, path `r2`, glob `*.txt`; покажи совпадения.» | Карточка `grep`; строки `path:line:текст` (до 200) | Нет совпадений → `(no matches)`; невалидная regex `(` → `invalid regex: ...`; path вне workspace → approval | PASS: совпадения и формат как в коде (`search.rs:175-190`); FAIL: падение на regex/битом файле. UI+J |
| BT-08 | `todo` | «Вызови todo с items: [pending `read notes`, in_progress `call glob`]; затем обнови: completed первый, pending второй; покажи список.» | Карточка `todo`; результат `[ ] read notes` / `[~] call glob`, затем `[x] ...`; пустой список → `(todo list is empty)`. Дополнительно проверить TodoPanel (`data-testid="todo-panel"`) в `conversation.input.dock`, если проекция `todos` подключена | Пустой `items: []` → `(todo list is empty)`; отсутствует `status` → ошибка валидации; вендорный `ui-conversation` регистрирует `conversation-todo-dock`/`TodoPanel` (`client.js`), но в текущем `next.js` источника проекции `todos` не найдено — в V1 проверить фактически: панель появилась → сверить пункты, не появилась → наблюдение (R1 её не требует) | PASS: карточка и текст верны; FAIL: ошибка/зависание. UI+J |
| BT-09 | `present` | «Вызови present: paths [`r2/notes.md`, `r2/img/a.png`], description `R2 deliverables`.» | Карточка `present`; результат с description и `presented 2 file(s): ...` | `paths: []` → ошибка валидации (minItems 1); несуществующий путь — инструмент текст не проверяет (наблюдение); **файлы не открываются автоматически** в правой панели (в серверном SSE `tool_end` передаётся только текст — `turn_runtime.rs:184-190`) | PASS: карточка + текст по контракту; FAIL: падение/потеря результата; ожидание «present открывает панель» не предъявляется (не следует из кода). UI+J |
| BT-10 | `ask_user` | «Вызови ask_user: question `Какой вариант R2?`, options [`A`, `B`]; дождись ответа.» | В правом нижнем углу фиксированная карточка «Question» с вопросом и кнопками `A`,`B`; клик `B` → `tool_result` с текстом `B`, турн продолжается | Отмена турна при открытом вопросе → карточка исчезает, вопрос снимается (`clear_pending_questions`), турн cancelled, инструмент не получает ответ; без options — кнопка «Answer empty»; таймаут 300 с — не ждём, фиксируем по коду | PASS: вопрос виден, ответ доставлен в tool_result; FAIL: карточка не появилась/ответ не дошёл/турн завис. UI+J+API |
| BT-11 | `web_fetch` | «Вызови web_fetch для `https://example.com/`; назови заголовок страницы.» | Карточка `web_fetch`; результат — извлечённый текст/ошибка сети; турн завершён | Невалидный URL `not a url` → `invalid URL: ...`; недоступный хост/таймаут → error-результат, не падение; локальные адреса блокируются `check_url` (SSRF) — ожидать error | PASS: валидный URL даёт текст (при наличии сети), ошибки локализованы; FAIL: зависание/утечка в UI. UI+J |
| BT-12 | `web_search` | «Вызови web_search: query `DeepSeek Harness 0.3.0-rc.4`, count 3.» | При настроенном ключе — карточка + список результатов (title/url/snippet) | **Без ключа** — error `BRAVE_SEARCH_API_KEY is not set`; ключ задаётся в Settings → Web search (`crates/server/src/settings_api.rs:366-405`), после сохранения инструмент перерегистрируется. Без ключа позитив = BLOCKED (не PASS), негатив = PASS | PASS: при ключе результаты, без ключа понятная ошибка; FAIL: молчаливый пустой успех/падение. UI+J (настройка — UI) |
| BT-13 | `worktree_create` | В git-фикстуре: «Вызови worktree_create: name `r2-wt`, branch `r2-branch`.» | Карточка; результат `created worktree ... on branch r2-branch`; каталог `.dshr/worktrees/r2-wt` существует, ветка создана | Невалидное имя `bad/name` → `name may contain only ASCII letters, digits, '-' and '_'`; повторное имя → `worktree target already exists`; не git-репозиторий → ошибка git | PASS: worktree и ветка созданы согласно `git worktree list`; FAIL: создание вне `.dshr/worktrees`. UI+J |
| BT-14 | `worktree_list` | «Вызови worktree_list.» | Карточка; porcelain-вывод git (включая `r2-wt`) или `(no worktrees)` | Вне git-репозитория → ошибка git (`git ... failed`), не пустой успех; в чистом репо без worktrees → `(no worktrees)` | PASS: вывод совпал с `git worktree list --porcelain`; FAIL: иное. UI+J |
| BT-15 | `worktree_remove` | «Вызови worktree_remove: path `.dshr/worktrees/r2-wt`.» | Карточка; результат `removed worktree ...`; запись исчезает из `worktree_list` | path вне `.dshr/worktrees` (например `../x`) → отказ `only worktrees under .dshr/worktrees may be removed`; несуществующий путь → ошибка git | PASS: удалён только разрешённый worktree; FAIL: удаление вне корня/сбой. UI+J |

### 4.3. Условные инструменты (15 в снимке + subagent; lsp и плагины — по условию)

| ID | Инструмент | Условие появления | Как вызвать из UI | Ожидаемый UI-результат | Граничный/негативный кейс | PASS/FAIL и evidence |
|---|---|---|---|---|---|---|
| BC-01 | `skill` | есть скиллы (в снимке 20) | «Вызови skill без name (список), затем skill `name: ponytail`.» | Карточка `skill`; листинг `# Skills` / `- \`...\``; затем `# Skill: ponytail` + тело | `name: r2-no-such-skill` → `unknown skill 'r2-no-such-skill'` | PASS: листинг и тело совпали с `~/.dshr/skills`; FAIL: нет скиллов/падение. UI+J |
| BC-02 | `subagent` | только preset **Orchestration** (турн) | В сессии с preset Orchestration: «Делегируй subagent задачу: прочитай `r2/notes.md` и верни первую строку.» | Карточка `subagent` (в Orchestration-турне); дочерний агент исполняет read; результат — текст/отчёт; в журнале `tool_result name=subagent` | В preset Coding `subagent` модель не видит в tool list (нет в `/v1/tools`); повторный вызов subagent внутри дочернего запрещён (`filtered(&[], &["subagent"])`) — наблюдение; ошибка дочернего агента приходит как error-результат | PASS: карточка subagent + результат дочернего; FAIL: subagent доступен в Coding/не вызывается в Orchestration. UI+J |
| BC-03 | `office_read` | всегда (serve) | «Вызови office_read: path `r2/office/word.docx`.» | Карточка; текст документа | path на `.txt`/несуществующий → ошибка парсинга/IO; `.xlsx`/`.pptx` тоже читаются | PASS: текст совпал с документом; FAIL: пусто/падение. UI+J |
| BC-04 | `office_create_docx` | всегда | «Вызови office_create_docx: path `r2/office/new.docx`, title `R2`, paragraphs [`one`, `two`].» | `created <path>`; файл открывается в правой панели рендерером Office→PDF | Нет `path` → ошибка валидации; каталог недоступен → ошибка создания | PASS: файл создан, открывается; FAIL: невалидный docx/не открывается. UI+J |
| BC-05 | `office_create_xlsx` | всегда | «Вызови office_create_xlsx: path `r2/office/new.xlsx`, sheets [{name:`R2`, rows:[[`h1`,`h2`],[`a`,`b`]]}].» | `created ...`; файл открывается таблицей (2 листа — отдельным вызовом) | `sheets: []` → ошибка создания/валидации; нет path → ошибка | PASS: файл и значения совпали; FAIL: пустой/битый xlsx. UI+J |
| BC-06 | `office_create_pptx` | всегда | «Вызови office_create_pptx: path `r2/office/new.pptx`, title `R2`, slides [{title:`One`, bullets:[`a`]}].» | `created ...`; открывается PDF-рендерером | нет слайдов/некорректные поля → ошибка; нет path → ошибка | PASS: файл открывается, слайд виден; FAIL: падение. UI+J |
| BC-07 | `browser_open` | всегда; нужен Chrome/Chromium | «Вызови browser_open: url `https://example.com/`.» | Карточка; результат открытия (title/URL по коду) | Невалидный URL/`file:` → ошибка; при отсутствии Chrome — error-результат, позитив = BLOCKED с причиной | PASS: headless-браузер открыл страницу; FAIL: падение/зависание. UI+J |
| BC-08 | `browser_screenshot` | после BC-07 | «Вызови browser_screenshot: path `r2/browser-shot.png`.» | `screenshot saved to ...`; файл существует и открывается как изображение в панели | Без открытой страницы/браузера → ошибка; путь вне workspace → ошибка | PASS: PNG валиден и отражает страницу; FAIL: нет файла. UI+J |
| BC-09 | `browser_click` | после BC-07 | Открыть `data:`/локальную тестовую страницу с кнопкой; «Вызови browser_click: selector `#btn`.» | `clicked #btn`; DOM-эффект (например, текст страницы меняется) подтверждается `browser_eval` | Несуществующий селектор → ошибка/таймаут; без browser_open → ошибка | PASS: клик сработал; FAIL: иной результат. UI+J |
| BC-10 | `browser_type` | после BC-07 | На тестовой странице с `<input id="name">`: «Вызови browser_type: selector `#name`, text `r2`.» | `typed into #name` (по коду); значение читается через `browser_eval` | Несуществующий селектор → ошибка; пустой text → валидация minLength | PASS: значение в input = `r2`; FAIL: нет. UI+J |
| BC-11 | `browser_eval` | после BC-07 | «Вызови browser_eval: expression `document.title`.» | Карточка + строка результата (title страницы) | Синтаксически неверный JS → error-результат; без страницы → ошибка | PASS: результат совпал с ожидаемым title; FAIL: падение. UI+J |
| BC-12 | `browser_close` | после BC-07 | «Вызови browser_close.» | `browser closed`; последующий screenshot без open → ошибка | Повторный close без браузера — ожидаемо `browser closed` (идемпотентно); иной результат — наблюдение | PASS: `browser closed`, ресурс закрыт; FAIL: падение. UI+J |
| BC-13 | `job_start` | всегда | «Вызови job_start: command `sleep 2; echo r2-job-ok`.» | Карточка; `started job <id>` (id сохранить) | Нет command → ошибка валидации; пустая команда → ошибка запуска | PASS: id выдан, `job_list` его показывает; FAIL: нет id/падение. UI+J |
| BC-14 | `job_list` | всегда | «Вызови job_list.» | `(no jobs)` или строки `<id> <status> <command> (<n> bytes)` | До старта — `(no jobs)`; после kill — статус killed в списке | PASS: список совпал с ожиданием; FAIL: иной формат. UI+J |
| BC-15 | `job_output` | после BC-13 | «Вызови job_output: id `<id>`.» | Карточка; вывод job (статус/байты/содержимое) | Несуществующий id → ошибка `job '<id>' ...`; ещё не завершённый job → status без полного вывода (наблюдение) | PASS: вывод содержит `r2-job-ok` после завершения; FAIL: ошибка/зависание. UI+J |
| BC-16 | `job_kill` | после BC-13 (долгий job) | «Вызови job_kill: id `<id>`.» | `killed job <id>`; `job_list` показывает killed | Несуществующий id → ошибка; повторный kill — ошибка «not running» (наблюдение) | PASS: killed и процесс остановлен; FAIL: иное. UI+J |
| BC-17 | `lsp_hover` | только при `lsp.servers` (сейчас НЕТ) | При появлении конфига — «Вызови lsp_hover: path `r2/code/main.rs`, line 1, column 1.» | Карточка + hover-информация или `(no hover)` | Нет сервера для расширения → ошибка LSP; вне конфига инструмент отсутствует в `/v1/tools` | Сейчас: PASS = отсутствует в `/v1/tools` при пустом `lsp.servers`; FAIL = есть без конфига. С конфигом: PASS = hover/`(no hover)`; evidence API+UI+J |
| BC-18 | `lsp_definition` | то же | «Вызови lsp_definition: path, line, column символа.» | Карточка + location(ы) определения | Позиция без символа → пусто/ошибка; нет сервера → ошибка | Сейчас PASS = отсутствует; с конфигом PASS = definition; UI+J |
| BC-19 | `lsp_references` | то же | «Вызови lsp_references: path, line, column.» | Карточка + список ссылок | Нет ссылок → пусто; нет сервера → ошибка | Сейчас PASS = отсутствует; с конфигом PASS = references; UI+J |
| BC-20 | `lsp_diagnostics` | то же | «Вызови lsp_diagnostics: path `r2/code/main.rs`.» | Карточка + диагностики или пусто | Файл с ошибкой → диагностика; не-POSIX путь на Windows → наблюдение | Сейчас PASS = отсутствует; с конфигом PASS = diagnostics; UI+J |
| BC-21 | `cordis__<plugin>__<tool>` | Cordis-плагин с tools (сейчас НЕТ: sync failed) | При рабочем плагине — промпт с полным именем; для фикстуры — тестовый плагин, регистрирующий `cordis__r2probe__echo` | Карточка с полным именем, результат плагина | Неверные args → ошибка плагина; в Workspace write — approval `unknown tool` (класс Unknown), в Full access — без approval | Сейчас: BLOCKED + finding (sync failed в desktop.log; в `/v1/tools` пусто). С плагином: PASS = вызов и результат; evidence UI+J+API |
| BC-22 | `cmd__<plugin>__<command>` | Cordis command (сейчас НЕТ) | Через `/v1/commands` виден только `cmd__*`; в UI — выбор из «/»-меню/плагинной команды, либо промпт с именем | Результат плагинной команды | Ошибка handler → error-карточка | Сейчас: BLOCKED + finding. С плагином: PASS = команда доступна и исполняется; UI+J+API |
| BC-23 | `wasm__<plugin>__<tool>` | WASM-плагин (сейчас НЕТ) | При установленном WASM-плагине — промпт с полным именем | Карточка + результат | Неверные args/подпись плагина → ошибка | Сейчас: PASS = отсутствует в `/v1/tools` (WASM-плагинов нет); при появлении — полный прогон; API+UI+J |

### 4.4. `ask_user`, вопрос и отмена (детальный сценарий)

1. S2, новая сессия. Ввести промпт из BT-10.
2. Дождаться карточки «Question» (fixed bottom-right, id `next-approval-card` в
   текущем `next.js`; после I1/I2 ориентироваться на видимый текст/роль).
   Снять UI-скриншот + AX.
3. Нажать `B`. Ожидание: карточка исчезает; в журнале `tool_result` с
   `name: ask_user`, `is_error: false`, content `B`; модель продолжает и
   завершает турн. Если модель снова задаёт вопрос — допустимо, но каждый
   вопрос должен получать ответ.
4. Негатив: новый вопрос, затем нажать кнопку отмены турна (Stop). Ожидание:
   `cancelled`, карточка вопроса исчезает, pending-вопрос снят
   (`turn_api.rs:1113-1118`), файлы не изменены.
5. Проверка «вопрос без опций»: промпт «ask_user options не указывай» —
   кнопка «Answer empty»; нажатие даёт пустой ответ, турн продолжается.
6. Таймаут 300 с по коду (`turn_runtime.rs:158-162`) — вручную не ждём;
   фиксируется как известное поведение.

### 4.5. Чего в десктопе нет

| Семейство | Где существует | Как доказать отсутствие в десктопе | Автопокрытие |
|---|---|---|---|
| `workflow` | `dshr run` (`crates/cli/src/run_cmd.rs:234-236`) | нет в `/v1/tools`; модель не может его вызвать | `cargo test -p dshr-workflow` — CLI-тесты; в отчёте — «desktop: отсутствует (by design)» |
| `team` | `dshr run` (`run_cmd.rs:242-246`); командные инструменты DSH-уровня не в этом реестре | нет в `/v1/tools` | `cargo test -p dshr-team` |
| `schedule` | CLI `dshr schedule` (cron) | нет в `/v1/tools` и нет маршрута schedule в `crates/server/src/lib.rs:546-752` | `cargo test -p dshr-schedule`; CLI `dshr schedule --help` exit 0 |
| `acp_*` | ACP-сервер (`crates/acp/src/*`) | нет в `/v1/tools` | ACP-тесты |
| `lsp_*` | реестр serve при `lsp.servers` | нет в `/v1/tools` при пустом конфиге (снимок) | см. BC-17…20 |

Отсутствие этих имён в `/v1/tools` — **PASS** для «десктопный набор соответствует
коду», а не FAIL. FAIL — если имя есть, но не работает, или если R1 требует его
в десктопе.

## 5. MCP-инструменты (217 в снимке)

### 5.1. Общий контракт

- Имя в UI и журнале — полное: `mcp__<server>__<tool>`, например
  `mcp__atlassian-internal__jira_search_jql`; в карточке — то же имя и args.
- В Workspace write MCP-класс = `ToolClass::Unknown`: первый вызов даёт
  approval-карточку с reason `unknown tool`; Allow → вызов MCP; Deny → нет
  вызова. В ReadOnly — отказ без approval. В Full access (после I3) — Allow
  без карточки approval. В AutoReview — решает reviewer; в ручной матрице не
  обязателен (unit/auto).
- Результат: текст MCP (`content`) или error-карточка MCP (например,
  невалидный JQL, нет объекта, нет доступа). Никаких «зависших» спиннеров; турн
  завершается.
- Сервер не поднялся → его инструментов нет в `/v1/tools`; вызов невозможен
  (модель их не видит); в отчёте — строка сервера (§5.5), это не PASS для
  покрытия этого сервера.

### 5.2. Серверные матрицы (по одному серверу; args брать из `input_schema` в `/v1/tools`)

| ID | Сервер (кол-во) | Представительный положительный вызов из UI (промпт) | Ожидаемый UI-результат | Граничный/негативный кейс | PASS/FAIL и evidence |
|---|---|---|---|---|---|
| MM-01 | `atlassian-internal` (22) | «Вызови `mcp__atlassian-internal__jira_search_jql` с JQL `project is not EMPTY ORDER BY created DESC` и лимитом 1; покажи ключ/заголовок задачи. Затем вызови `mcp__atlassian-internal__jira_healthcheck`.» | Карточка с полным именем; результат — список задач (ключ, summary) или пустой список; healthcheck — статус | Невалидный JQL `this is not jql` → error-карточка MCP; в Workspace write — approval «unknown tool» до вызова; после Deny — MCP не вызывался | PASS: положительный результат содержит данные сервера, ошибка отрисована; FAIL: approval в Full access/карточка без результата. UI+J+API |
| MM-02 | `atlassian` (100) | «Вызови `mcp__atlassian__jira_search` с JQL для одной свежей задачи (лимит 1).» | Результат поиска Jira | Невалидные args/недоступность → error-карточка; **write-инструменты этого сервера (create/update/delete) в позитиве не вызывать** | PASS: позитив + негатив; FAIL: падение. UI+J |
| MM-03 | `memory-service` (30) | «Вызови `mcp__memory-service__memory_health`, затем `memory_search` с запросом `R2 clickthrough` (limit 1).» | health — статистика; search — результаты/пусто | `memory_detail` с несуществующим id → ошибка/not found; позитив записи — только тестовая запись с меткой `R2-CLICKTHROUGH`, затем `memory_delete` её hash | PASS: health/search ответили; тестовая запись удалена; FAIL: побочный мусор/зависание. UI+J |
| MM-04 | `context7` (6) | «Вызови `mcp__context7__resolve-library-id` для `React`, затем `query-docs` по найденному id с вопросом про useEffect cleanup.» | Карточка; результат — документация/сниппеты | Несуществующая библиотека → пусто/ошибка; пустой query → ошибка валидации | PASS: положительный ответ Context7; FAIL: падение. UI+J |
| MM-05 | `jev` (7) | «Вызови `mcp__jev__jev_check` с claim `2+2=4` и evidence `2+2 equals 4`; покажи вердикт.» | Карточка; вердикт supported/… | Пустой claim → ошибка; сетевой сбой → error-карточка | PASS: вердикт получен (или явная ошибка сервиса при недоступности — тогда BLOCKED, не PASS); FAIL: падение. UI+J |
| MM-06 | `postgres-redos03` (5) | «Вызови `mcp__postgres-redos03__query` с `SELECT 1 AS r2_ok`; покажи результат.» | Карточка; таблица/строка с `r2_ok = 1` | `SELECT * FROM r2_missing_table` → error-карточка; **только SELECT**, DDL/DML не выполнять | PASS: SELECT-результат; FAIL: запись/зависание. UI+J |
| MM-07 | `postgres-redos08` (5) | То же с `mcp__postgres-redos08__query`, `SELECT 1 AS r2_ok`. | То же | То же | PASS: SELECT-результат; FAIL: запись/зависание. UI+J |
| MM-08 | `project-knowledge` (24) | «Вызови `mcp__project-knowledge__knowledge_status`, затем `find_symbol` с заведомо отсутствующим именем `r2_no_such_symbol_xyz`.» | status — состояние знаний; find_symbol — пусто/ошибка | Несуществующий символ → пусто/ошибка, не падение | PASS: оба ответа; FAIL: падение. UI+J |
| MM-09 | `remote-ssh` (6) | «Вызови `mcp__remote-ssh__run_remote_command` с безопасной командой `echo r2-ok`; покажи stdout.» | Карточка; stdout `r2-ok` | `r2_command_that_does_not_exist` → ненулевой exit/ошибка в карточке; `run_remote_pytest` — не запускать в позитиве (долго/побочно), только L1-вызов с пустыми args | PASS: echo-результат; FAIL: падение/зависание. UI+J |
| MM-10 | `tla` (12) | «Вызови `mcp__tla__tla_healthcheck`, затем `tla_list_models`; покажи список.» | health — статус; список моделей | `tla_read_model` с несуществующим spec → ошибка; `tla_run` не запускать в позитиве (нагрузка), только L1 | PASS: health/list ответили; FAIL: падение. UI+J |
| MM-11 | `codebase-memory-mcp` (0) | — (сервер не стартует) | — | — | **Сейчас:** в `/v1/tools` нет ни одного `mcp__codebase-memory-mcp__*`; в логе `MCP server unavailable: ... secure daemon endpoint could not be created`. PASS = отсутствие + запись об окружении; FAIL = сервер числится подключённым без инструментов/падает процесс. Если сервер поднимется — повторить MM-03-подобный позитив для `list_projects`/`search_graph`. API+J |

Для каждого сервера также проверяются его MCP-мета-инструменты (§5.4).

### 5.3. Автоматический sweep всех 217

Цель: доказать, что **каждый** `mcp__*` из `/v1/tools` достижим через политику,
регистрируется в UI-канале (SSE tool_start/tool_end → журнал) и корректно
возвращает результат/ошибку, не требуя ручного ввода 217 промптов.

1. Снять актуальный `/v1/tools` (§3.3). Взять все имена `mcp__*` (ожидается 217).
2. Для каждого имени:
   - **L1 (все 217):** cassette с `tool_use name=<полное имя>`, args `{}`
     (или минимальный невалидный объект). Ожидание: локальная валидация
     registry → `tool_result` с `is_error: true` и текстом `invalid arguments:
     ...` (или ответ MCP-сервера об ошибке). Главное — запись `tool_result` с
     нужным именем за ≤30 с, без approval в Full access, без падения сервера.
   - **L2 (read-only позитивы):** для имён из белого списка (healthcheck,
     list/get/search/query, resolve, ask/check, read-only TLA) — args по
     `input_schema` с безопасными значениями (limit 1, известные тестовые
     данные). Ожидание: `is_error: false` или осмысленная ошибка сервера
     (например, нет доступа) — фиксируется как `actual`.
   - **L3 (побочные):** write/create/update/delete/run/execute/consume для
     внешних систем **не выполнять** с валидными args; только L1. Итог по ним —
     `L1 PASS, positive not executed (side-effect policy)`. Если есть
     тестовый ресурс (например memory-service с меткой), выполнить позитив и
     откатить.
3. Sweep запускается на S1: сервер с `--cassette`, временный home (копия
   `config.yaml`/`skills`/`ca`/`cordis`), `--profile default`. Для MCP-серверов
   нужен доступ к сети/сервисам; если сервер не стартует, его имена
   отсутствуют в `/v1/tools` и фиксируются в MM-11-подобной строке.
4. Параллельно (или после) тот же L1-набор можно показать в UI, но
   обязательность UI-карточки подтверждается на S2 для представителей
   каждого семейства (§4–§5.2): SSE/карточка — общий путь для всех имён.
   Для автоматического UI-снимка использовать CDP к React-shell (S1): после
   каждого cassette-турна проверять, что DOM содержит имя инструмента и
   error/ok-статус (или, если DOM-хуков нет, — журнал + SSE).
5. Результат: `results.json` c записью на каждое из 217 имён
   (`{id:"MCP-L1-<name>", status, is_error, content_prefix}`) + сводка по
   серверам. Пропуск любого имени = FAIL покрытия (или BLOCKED с точной
   причиной, если сервер отсутствует в `/v1/tools`).

Замечания по реализации sweep: помощник `make_cassette.sh` принимает имя
инструмента и JSON args; `drive_tool.py` создаёт сессию, отправляет турн и
ждёт `tool_result` в журнале (см. Приложение B, проверено на текущем
`target/debug/dshr` 2026-12-20: `glob` → `tool_result` с файлами; full access +
неизвестное имя → `invalid arguments: unknown tool '<name>'` без ожидания
approval). Для 217 имён достаточно обернуть их в цикл по списку из `/v1/tools`.

### 5.4. MCP-мета-инструменты

- Для каждого подключённого сервера, помимо его собственных tools, в реестре
  есть `mcp__<server>__list_prompts`, `...__get_prompt`,
  `...__list_resources`, `...__read_resource`.
- Позитив: `list_prompts`/`list_resources` на `memory-service` (или
  `atlassian-internal`), затем `get_prompt`/`read_resource` по валидному
  имени/URI из выдачи; при пустом списке — позитив только через L1 и
  фиксируется пустой результат.
- Негатив: `get_prompt` с несуществующим именем, `read_resource` с
  несуществующим URI → error-карточка MCP, не падение.
- Проверять в составе L1/L2 sweep; в §5.2 не дублировать каждую пару.

### 5.5. Недоступные серверы и негативные состояния

| Ситуация | Ожидание | PASS/FAIL |
|---|---|---|
| `codebase-memory-mcp` не стартует | В `/v1/tools` нет его имён; в логе `MCP server unavailable`; модель их не видит; турн без них работает | PASS = нет фантомных имён, сервер не роняет harness; FAIL = висит старт/падение всего serve. В отчёте — окружение (снапшот-ошибка сервера), не дефект Dark Harness |
| MCP-сервер упал в середине вызова | Карточка error-результата, турн завершается; остальные инструменты работают | PASS/FAIL по факту; падение процесса = FAIL |
| Полный отказ MCP-сети | Ошибки инструментов, не зависание; UI остаётся отзывчивым | FAIL, если турн/UI виснет |
| Плагины Cordis не синхронизировались | Нет `cordis__*`/`cmd__*`; в логе `cordis plugin sync failed`; фиксируется как BLOCKED/finding для plugin-покрытия | FAIL покрытия plugin-строк, пока не появится рабочий плагин |

## 6. Правая панель: файлы всех форматов

Основание — R1 §3 (A-01…A-23), §3.5. Все проверки — CUA на S2 (реальный
десктоп); автоматические `web-e2e` и DOM-пробы — как дополнение (§9).
Открытие по умолчанию — из дерева файлов в правой панели; клики по ссылкам
чата, `@`-ссылкам, ссылкам с `:line`, каталогу, команде/шорткату — отдельные
строки.

### 6.1. Источники открытия и вкладки

| ID | Действие | Ожидание | PASS/FAIL и evidence |
|---|---|---|---|
| AF-00a | Открыть навигатор файлов (toggle в шапке preview / files-страница) и кликнуть файл в дереве | Файл открывается вкладкой в правой панели, заголовок = basename, вкладка активна | PASS: вкладка и содержимое; FAIL: открылся другой таб/панель не видна. UI+J? (для файлов J не нужен: UI+API) |
| AF-00b | Повторный клик по тому же файлу | Фокус на существующей вкладке; дубль не создаётся | PASS: число вкладок не выросло; FAIL: дубль |
| AF-00c | Клик по файловой ссылке в ответе модели и по `@`-упоминанию | Открывается тот же файл в правой панели; `:line` докручивает Code/Plain до строки и подсвечивает | PASS по R1 A-03/A-20; FAIL: old `<pre>` или игнор line |
| AF-00d | Ссылка на каталог/«directory handoff» | Переход на pages/files с раскрытием каталога (или объяснение, если P2 отложен) | PASS по реализованному объёму R1; FAIL: мусорный plain-text каталога |
| AF-00e | Открыть два файла с одинаковым basename из разных каталогов | Две отдельные вкладки; заголовки совпадают, содержимое различается | PASS; FAIL: одна вкладка подменяет другую |
| AF-00f | Переключение вкладок, close чипом, закрытие последней, guide-вкладка | Активная вкладка переключается; закрытие последней обычной сворачивает колонку; guide не закрывается | PASS по R1 A-04; FAIL: закрытие ломает панель/сессию |
| AF-00g | Узкое окно (<768px) и fullscreen (D0 fullscreen API), повторное расширение | Открытие в fullscreen, API `isFullscreen/enterFullscreen/exitFullscreen` работает; закрытая панель не переоткрывается | PASS; FAIL: не переключается |
| AF-00h | Reload окна при открытых вкладках; смена сессии | Вкладки/выбранный рендерер восстановлены per-session (`dsh.sidebar-right.v1.<sessionId>`), ширины — `dsh.layout.widths` | PASS по R1 A-06 (P1); FAIL: потеря/смешивание сессий |

### 6.2. Матрица форматов

Evidence для строк AF-01…AF-14: `UI` (скриншот + AX + видимый рендерер; для
Markdown — наличие заголовков/таблицы, не `<pre>`) и `API` (для AF-12 —
отсутствие/наличие сетевого чтения по CDP или DevTools/логам); где применимо
`AUTO` (web-e2e). `J` не обязателен.

| ID | Формат / расширения | Фикстура и открытие | Ожидаемый результат | Граничный/негативный кейс | PASS/FAIL |
|---|---|---|---|---|---|
| AF-01 | Markdown `.md`, `.markdown` | `r2/markdown-full.md` (и `.markdown`-дубль) из дерева | **Семантический** Markdown: h1/h2, bold/italic, списки, цитата, ссылки, code span, fenced rust/json с подсветкой и кнопкой копирования, GFM-таблица, task list, внешняя картинка; viewer menu = Markdown, Code, Plain text; wrap-кнопки нет | Переключить на Plain text → исходник; вернуть Markdown; битая картинка показывает alt; `.md` не должен открываться как `<pre>` по умолчанию | PASS: отрендеренный документ + меню из 3 пунктов; FAIL: `<pre>`/нет рендера. UI+DOM |
| AF-02 | Code (61 язык / 115 суффиксов) | `main.rs`, `app.ts`, `script.py`, `data.json`, `config.yaml`, `Cargo.toml`, `query.sql`, `Makefile`, `.vue`, `.tf` | Моноширинный code-view: нумерация строк, язык-лейбл, кнопка copy (без номеров), подсветка известных языков; wrap включён (aria-pressed) и переключается; viewer menu: Code, Plain text (+Markdown у `.md`) | Неизвестный суффикс `.foo` → Plain text/source; очень длинная строка: wrap on/off; `.json`/`.toml` парсятся как code | PASS: все суффиксы из фикстуры дают Code (или допустимый fallback); FAIL: plain для известного языка. UI+DOM |
| AF-03 | Plain text | `notes.txt`, `unknown.foo`, `one-long-line.txt` | Plain text с нумерацией строк, wrap on; для `.foo` — fallback; для `.txt` — viewer menu опций | Нет файла → not-found (AF-12); NUL/не-UTF-8 → not-text; пустой файл → пустое состояние без падения | PASS; FAIL: бинарный мусор как текст. UI+DOM |
| AF-04 | Изображения: `png,jpg,jpeg,gif,webp,bmp,ico` | `r2/img/a.png … g.ico` из дерева | `<img>` (blob URL), fit width, не увеличивается меньше панели; нет Plain text для бинарных форматов; viewer menu только Image | Битую PNG → error-state; JPEG с EXIF-ориентацией — наблюдение | PASS: все 7 отрендерены; FAIL: скачивание/plain. UI+DOM |
| AF-05 | SVG `svg` | `r2/img/h.svg` (со `<script>`) | `<img>` с Blob URL (не в DOM/iframe); скрипт не выполняется; viewer menu: Image, Code, Plain text | Script-содержимое не исполнилось (проверить DOM/консоль); SVG также доступен как Code | PASS; FAIL: inline SVG/исполнение скрипта. UI+DOM |
| AF-06 | PDF `pdf` | `r2/pdf/multi.pdf` | Страницы PDF.js вертикально, ≥3 непустых страницы, fit width, скролл; ленивая загрузка | Битой/пустой PDF → error+retry; >32 MiB → too-large | PASS: страницы видны; FAIL: пусто/весь файл как текст. UI |
| AF-07 | HTML `html`, `htm` | `r2/html/page.html` (+`.htm`) | Санитизированный статический рендер: inline style/data-image видны, `<script>` и внешние ресурсы заблокированы; viewer menu: HTML, Code, Plain text | `<script>` не выполняется; форма/iframe/refresh удалены; относительный css (P1) — наблюдение | PASS: rich-документ без исполнения скриптов; FAIL: исходник или исполнение. UI+DOM |
| AF-08 | Word/PowerPoint `doc,docx,ppt,pptx` | `word.docx`, `deck.pptx`; legacy — если есть | Office→PDF: loading-состояние, затем PDF-рендерер с прокруткой/зумом; понятная ошибка конвертации | Битой docx → локализованная ошибка; нет LibreOffice/office-kit → понятное сообщение (не plain); таймаут | PASS: PDF-превью; FAIL: plain-текст/мусор. UI |
| AF-09 | Excel `xlsx`, `xls` | `sheet.xlsx` (2 листа); `sheet.xls` если есть | Табличный просмотр: листы/сетка/значения; без Plain text fallback | Битой xlsx → ошибка; много листов — переключение; >16 MiB/250k ячеек → ограничение/сообщение | PASS: таблица; FAIL: `<pre>`/падение. UI |
| AF-10 | CSV/TSV `csv`, `tsv` | `data.csv`, `data.tsv` | Таблица с разделителями; кавычки/экранирование/многострочные поля/неравные длины; первая строка — данные; viewer menu: Excel, Code (csv), Plain text | `broken.csv` (незакрытая кавычка) → ошибка; leading zeros/даты остаются строками | PASS: таблица и значения верны; FAIL: сломанные поля/нет меню. UI+DOM |
| AF-11 | Неизвестный текстовый `.foo` | `unknown.foo` | Plain text fallback; NUL/не-UTF-8 → not-text | `.key` (текстовый) — plain, не unsupported; `.bin` с NUL → not-text | PASS; FAIL: unsupported для текста/plain для бинаря. UI |
| AF-12 | Известные бинарные контейнеры | `archive.zip`, `clip.mp4`, `font.woff2`, `disk.dmg` | Unsupported empty-state: иконка, путь, сообщение, слот `sidebar.right.tab.document.unpreviewable`; **без чтения файла** (нет запроса), нет viewer menu/Plain text | Проверить, что файл не читается по сети (CDP/логи); большой файл не должен грузиться | PASS: нет read-запроса, состояние показано; FAIL: чтение/мусор. UI+API |
| AF-13 | Ошибки чтения | `r2/errors/nul.bin` (not-text), `missing.txt` (not-found), `dir/` (not-regular-file), `too-large.bin` >32 MiB (too-large) | Типизированные локализованные сообщения + Retry/Open там, где положено; уже загруженный контент не стирается метаданными-ошибками | Каталог своего workspace → handoff на files; `<input>` с NUL → not-text; повтор после восстановления → Retry | PASS: каждый тип ошибки распознан; FAIL: «Failed: HTTP 500»/зависание. UI |
| AF-14 | Paged text / reload / changed / special names | `large-lines.txt` (>5000 строк), `r2/special/*`, `r2/a/same.md` + `r2/b/same.md` | «Load more»/скролл до EOF, ошибка после контента не стирает его; Reload перечитывает, changed-banner; имена с `# ? %` и кириллицей открываются; две одинаковые basename — две вкладки | Изменение файла на диске → banner/Reload; повтор с другой строкой — новый revision; адрес `dsh-resource://file/session/<id>/<path>` в DevTools/localStorage | PASS по R1 A-16/A-20/A-23; FAIL: обрезка/потеря/подмена. UI+DOM |

### 6.3. Шапка preview, меню рендерера, wrap, reload, навигация

| ID (R1) | Действие | Ожидание | PASS/FAIL и evidence |
|---|---|---|---|
| A-09/A-10 | Открыть `.md`; нажать viewer-контрол (aria-label «Open with» / title текущего) | Меню из 3 кандидатов в порядке Markdown, Code, Plain text; выбор меняет тело, выбранный рендерер остаётся на вкладке | PASS: меню и смена; FAIL: меню нет/сброс |
| A-11 | На Code/Plain нажать wrap; на Markdown/Image искать wrap | Wrap стартует on; aria-pressed меняется; длинная строка переносится/скроллится; у Markdown/Image/PDF/HTML/Office/Excel кнопки нет | PASS; FAIL: wrap у Markdown/нет у Code |
| A-10 | Изменить файл на диске; нажать Reload; затем changed-banner | Reload перечитывает только текущую вкладку и сохраняет позицию скролла; changed-banner + «Reload now» при внешнем изменении | PASS по реализованному объёму (P1 — banner, P0 — Reload); FAIL: Reload не обновляет |
| A-12 | Заголовок вкладки и preview-header; hover | Вкладка = basename; header — путь (директории subdued, хвост с fade, полный путь по hover) | PASS (P1 — header); FAIL: нет пути |
| A-13/A-14 | Большой файл/офис-конвертация — loading; затем ошибка при наличии контента | Центрированный индикатор/«Rendering document…», при подгрузке — inline spinner; ошибка метаданных — banner, контент сохранён | PASS; FAIL: пустой экран |
| A-21 | Toggle навигатора в шапке; Escape | Навигатор показывается/скрывается, текущий файл `aria-current`, предки раскрыты; Escape закрывает (если не перехвачен) | PASS (P1); FAIL: не открывается |
| A-22 | Files-страница/поиск/`workspace.files` (P2) | Если реализовано — поиск/страница/команда; если отложено — запись «deferred P2» в отчёте | PASS при реализации; иначе — зафиксированный deferred, не FAIL |
| A-18 | `newFilePreview` (P2, default off) | Если включено — CodeMirror 6 + Mod+F поиск; по умолчанию выключено, настройка в General | Если не реализовано — допустимо (P2), фиксируется; если включено — полный объём |

### 6.4. Вкладки/закрытие/персистентность — уже в AF-00a…AF-00h; дублировать не нужно.

## 7. «/»-меню и клавиатура

### 7.1. Матрица B (R1 B-01…B-14)

Все строки — CUA на S2 (React-shell `/`); скриншот открытого меню/попапа — UI.
Где есть новая e2e-проверка I2 — дополнительно AUTO.

| ID | Действие в UI | Ожидание | PASS/FAIL и evidence |
|---|---|---|---|
| B-01 | В пустом композере ввести `/`; затем `hello/world`; `https://x`; `x/`; `/` после пробела | `/` в начале/после пробела/пунктуации открывает меню; после буквы и в URL — нет; query обновляется; Esc закрывает; повторный ввод после dismiss не открывает до новой query | PASS по наблюдаемому; FAIL: меню после буквы/URL или не открывается. UI |
| B-02 | Смотреть пустой запрос | Две секции: Add — File, Goal, Plan, Feedback; Commands — Compact, Permission, Model, Export; порядок ровно такой; неlisted host-команды — после Export | PASS: скриншот + AX; FAIL: иной порядок/нет секций. UI+DOM |
| B-03 | Проверить en и ru локали (переключить язык в Settings) | en: File/Goal/Plan/Feedback/Compact/Permission/Model/Export с описаниями как в R1 §4.2; ru: Файл/Цель/План/Обратная связь/Компактный/Разрешение/Модель/Экспорт; alias у ru; иконки слева | PASS: тексты и иконки; FAIL: пропущенный перевод. UI |
| B-04 | Ввести `/mod`, `/per`, `/ex`, `/zzz`; в середине строки после текста | `/mod`→Model, `/per`→Permission, `/ex`→Export (prefix-first), `/zzz`→пусто; без заголовков секций; inline-позиция скрывает input-команды; по description не матчит | PASS; FAIL: фильтр по description/лишние секции. UI |
| B-05 | Клавиатура меню: ↓/↑, Enter, Tab, Esc, Shift+Tab, IME (если есть), клик мышью | Highlight по строкам; Enter выбирает только ready, иначе no-op; Tab выбирает; Esc/Shift+Tab закрывают без выбора и без изменения draft; клик — mousedown, фокус остаётся в композере; клик вне закрывает | PASS: все подпункты; FAIL: любой выбор по Esc/Shift+Tab/потеря фокуса. UI |
| B-06 | AX/DOM открытого меню | listbox, option, `aria-activedescendant` = id активной строки, aria-label, заголовки секций; фокус в contenteditable композера | PASS: проверить AX-снимок; FAIL: нет ролей. UI |
| B-07 | `/compact`+Enter; `/permission ` + пробел; `/goal`+Enter; `/plan`+Enter; `/feedback` bare; `/feedback text`+Enter | Host-команды исполняются, не уходят как user-message; `/permission ` → claim; `/goal`/`/plan` bare → claim/usage, не prompt; `/feedback` bare → диалог; `/feedback text` → host | PASS: в истории нет user-message с командной строкой; FAIL: ушло как prompt. UI+J |
| B-08 | `/model` → выбрать модель; `/permission` → выбрать пресет; `/file` → file picker; `/feedback` → диалог | PopupSelect открыт; выбор применяет модель/пресет; draft очищен; `/file` открывает выбор файлов; `/feedback` — диалог | PASS по каждому; FAIL: мусор в draft/не применилось. UI+J |
| B-09 | В popupSelect: ArrowUp/Down, Enter/Tab, Shift+Tab/Esc, поиск, ArrowLeft/Right | Search автофокусируется; фильтрует локально; текущее значение — стартовый highlight; Enter/Tab принимают; Esc/Shift+Tab закрывают с возвратом фокуса; пусто/ошибка/загрузка — статусы | PASS; FAIL: фокус не возвращается. UI |
| B-10 | После выбора `/model`; ошибка handler; вложение + `/compact` | Trigger-span потреблён (draft пуст); при ошибке draft/вложения сохранены; команды без attachment-support отказывают | PASS; FAIL: `/model` остаётся в draft. UI |
| B-11 | Клик `+` кнопки композера | Открывается то же меню (Add+Commands); каталог data-driven (из API/эквивалента) | PASS; FAIL: `+` открывает другое/ничего. UI |
| B-12 | Dismiss: Esc, клик вне, вернуть каретку; изменить query | После Esc/клика вне меню закрыто и не переоткрывается на тот же токен; новая query открывает | PASS; FAIL: самопроизвольное переоткрытие. UI |
| B-13 | Повторить меню при en/ru и на другой ОС (раздел 10); IME | Клавиши от `event.key`; ru/en токены host-команд; IME pass | PASS: одинаково на macOS/Linux/Windows (где проверено); FAIL: платформенная зависимость. UI+AUTO |
| B-14 | Неlisted команда/неизвестная команда (мок/каталог) | Неlisted после Export; неизвестная не ломает меню; коллизия contribution — ошибка, не падение | PASS (если реализовано P1); FAIL: хардкод 8 строк без новых команд |

### 7.2. Клавиатурный сценарий (выполнять подряд в одной сессии)

1. Новая сессия, пустой композер. Ввести `/` → скриншот (меню с двумя
   секциями). AX: активная строка — первая (`File`).
2. `↓` ×3 → активна `Feedback`; `↑` → `Plan`; `Enter` → выбор Plan. Ожидание:
   `/`-токен потреблён, создан claim Plan (в draft — `/plan ` и подсказка),
   строка НЕ отправлена как сообщение.
3. Очистить draft (`Esc` при необходимости). Ввести `/mo` → только Model;
   `Tab` → открывается popupSelect моделей (drill), поиск автофокусирован;
   `Esc` → закрыт, фокус вернулся в композер, draft не изменён.
4. Ввести `/per` → Permission; `Enter` → popupSelect пресетов; `Esc`.
5. Ввести `/zzz` → пустое меню; `Esc`.
6. Ввести `hello /mo` (inline) → меню открывается (после пробела); строки с
   hint скрыты; `Esc` → закрыт.
7. Ввести `https://example.com/a/b` → меню не открывается; `hello/world` — не
   открывается.
8. Клик `+` → меню; клик по `File` (mousedown) → открывается file picker;
   отменить (Esc) — draft пуст, фокус в композере.
9. Выбрать `/compact` через клавиатуру → host-команда; в истории нет
   user-message `/compact`; появляется notice/результат команды.
10. `/export` → скачивание ZIP-лога сессии; проверить, что запрос/скачивание
    было и это не сообщение в чате (в одноразовой сессии).
11. Для `/goal`, `/plan`, `/feedback` — по матрице B-07; для деструктивных
    эффектов использовать одноразовую сессию/тестовую цель.

## 8. Full access, approval/deny, unknown и MCP

### 8.1. Политика и ожидания (после I3)

| ID | Режим доступа / вход | Инструмент | Ожидание политики (`decide_code` → `ApprovalPolicy::decide`) | Наблюдаемый UI | PASS/FAIL и evidence |
|---|---|---|---|---|---|
| FA-01 | Full access (`danger_full`) | `mcp__atlassian-internal__jira_search_jql` | `Unknown` → Allow (Full access) | **Нет** approval-карточки; сразу карточка tool + результат MCP | PASS: нет `approval` в SSE/UI, есть tool_result; FAIL: «Approval required»/зависание. UI+J+API |
| FA-02 | Full access | неизвестное имя (cassette `definitely_unknown_r2_tool`) | Allow политикой → registry: `unknown tool '<name>'` | Нет approval; error-карточка `invalid arguments: unknown tool '...'`; турн завершён | PASS: error без ожидания; FAIL: approval/сценарий исполнен. AUTO (S1) + J |
| FA-03 | Full access | bash `echo ...` | `TOOL_BASH` → Allow | Нет approval; результат команды | PASS; FAIL: approval. UI+J |
| FA-04 | Full access | зарегистрированный plugin tool (если появится) | `Unknown` → Allow | Нет approval; результат плагина | PASS (при наличии плагина); иначе BLOCKED/см. BC-21 |
| FA-05 | Full access | `read` пути вне workspace | `TOOL_READ` + outside → `OUTCOME_ASK_OUTSIDE` (предохранитель сохраняется) | Approval «path is outside the workspace» | PASS: карточка есть (не путать с MCP); FAIL: исчез предохранитель |
| FA-06 | Workspace write | `mcp__atlassian-internal__jira_search_jql` | `Unknown` → Ask `unknown tool` | «Approval required» с именем tool; Allow → MCP-вызов; Deny → вызова нет, error-результат, турн завершён | PASS: обе ветки; FAIL: вызов без карточки/Allow не исполняет. UI+J |
| FA-07 | Workspace write | `definitely_unknown_r2_tool` (cassette) | Ask `unknown tool` → Allow → registry error; Deny → нет вызова | Та же карточка approval; после Allow — `unknown tool '...'`; после Deny — нет registry-вызова | PASS; AUTO-прокси: без ответа на approval нет `tool_result` за 3 с → POST /cancel. J+API |
| FA-08 | Workspace write | `bash` | Ask `shell commands require approval` | Approval-карточка; Deny → файл не создан; Allow → исполнено | PASS; FAIL: исполнение без Allow. UI+J |
| FA-09 | ReadOnly access | `write`/`bash`/MCP/unknown | `OUTCOME_DENY_READ_ONLY` (для не-allowlist) | Отказ без approval-карточки; error-результат с «read-only access does not allow ...»; побочных эффектов нет | PASS; FAIL: карточка approval/исполнение. UI+J |
| FA-10 | AutoReview | MCP/unknown | Ask → reviewer (экспериментально) | Решает reviewer; UI может не показывать карточку | Авто-тесты политики; ручной — наблюдение, не обязателен |
| FA-11 | Full access + preset Plan/Question | MCP/bash | full_access обнуляет preset_denies → Allow | Баннер Full access активен, пресет Plan отображается; MCP без approval | PASS по R1 §5.5/A-? (P1 наблюдение) |
| FA-12 | Reload / новая сессия после Full access | — | Access сессии сохраняется/показывается в access-chip и баннере; audit-запись | После reload (той же сессии) — Full access и баннер; audit `security-audit.jsonl` содержит `to: danger_full`, `acknowledge: full-access` | PASS по существующему e2e (web-e2e строки 4335-4386, 5945-6252); FAIL: сброс без уведомления |

### 8.2. CUA-сценарии (S2, одна одноразовая сессия на сценарий)

1. **Открыть доступ.** Чип доступа → «Full access» → диалог последствий:
   confirm **disabled** до галочки-подтверждения; поставить галочку →
   confirm; ожидать чип «Full access» и persistent-баннер «Full access is
   active for this session: … approvals are skipped.» Скриншот+AX; сверить
   `~/.dshr/security-audit.jsonl` (последняя запись — danger_full +
   acknowledge). Это уже покрыто web-e2e; в V1 — повторить в настоящем
   десктопе.
2. **Bash под Workspace write.** Вернуть чип на «Workspace write» (новая
   сессия). Промпт BT-05 → approval-карточка; нажать **Deny** → файл
   `r2/bash-demo.txt` не создан, error-результат; повторить → **Allow** →
   файл создан. Записать оба UI-состояния и журнал.
3. **Full access.** Включить Full access в чистой сессии (п.1). Промпт
   `bash`: `printf 'fa ok\n' > r2/full-access-demo.txt` → карточка вызова
   сразу, **без** approval; файл появился.
4. **MCP в Full access.** Промпт MM-01 (`jira_search_jql`). Дождаться
   результата: approval не появляется; tool_result с данными/ошибкой MCP.
   Повторить с `mcp__memory-service__memory_health` (если Jira недоступна).
5. **MCP в Workspace write.** Вернуть доступ на Workspace write (ту же
   сессию или новую). Промпт MM-01 → «Approval required» (reason `unknown
   tool`) → Deny → error/нет вызова; повторить → Allow → результат MCP.
6. **Отмена approval.** Промпт bash; когда карточка появилась — нажать
   Stop/отмену турна. Ожидание: cancelled, карточка исчезла, побочного
   эффекта нет.
7. **Неизвестное имя** — только S1/cassette (в реальной модели недостижимо:
   модель не видит неизвестных имён в tool list). Зафиксировать в отчёте:
   «unknown проверен автоматически, не CUA».
8. **Аудит и персистентность.** `security-audit.jsonl` — записи permission
   change; журнал сессии не содержит `approval`-событий, показываемых
   пользователю в Full access.

### 8.3. Автоматические доказательства

- `cargo test -p dshr-kernels -p dshr-agent` — матрица `decide_code` и
  `ApprovalPolicy` (новые тесты из R1 §5.4: DangerFull+Unknown → Allow,
  WorkspaceWrite+Unknown → Ask, MCP то же, read-only/preset-предохранители).
  Ожидается exit 0; в логе — имена тестов `kernel_matches_the_original_policy_matrix`,
  `unknown_tool_escalates*`, `mcp...`.
- S1 cassette-рецепт (проверен 2026-12-20 на `target/debug/dshr`):
  `make_cassette.sh definitely_unknown_r2_tool '{}'` + `drive_tool.py … danger_full`
  → за ≤2 с `tool_result`: `invalid arguments: unknown tool
  'definitely_unknown_r2_tool'`, `is_error: true` — без approval. Тот же
  вызов с `--cassette` в Workspace write не должен дать `tool_result` без
  ответа на approval (таймаут 3 с → cancel) — это автоматический признак
  «ждёт approval».
- `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` —
  существующие проверки approval/full access (метки «approval dialog is shown
  for bash», «legacy Full access sends…», «persistent session banner …»).
  **Важно:** текущий web-e2e в основном гоняет `/legacy` (см. `web-e2e.py:1089-1092`);
  новые проверки React-shell `/` для Full access/unknown/MCP должны быть
  добавлены I1–I3 или V1 фиксирует их отсутствие как пробел автоматизации и
  закрывает CUA (§9.3).

## 9. Автоматические и ручные проверки

### 9.1. Автоматические команды (V1, из корня репозитория)

| # | Команда | Ожидание | Evidence |
|---|---|---|---|
| A-1 | `cargo test -p dshr-tools -p dshr-kernels -p dshr-agent -p dshr-server` | exit 0; policy/registry/agent/server зелёные | `auto/cargo-core.log` |
| A-2 | `cargo test -p dshr-office -p dshr-browser -p dshr-jobs -p dshr-skills -p dshr-mcp -p dshr-lsp -p dshr-cordis -p dshr-wasm -p dshr-workflow -p dshr-team -p dshr-schedule` | exit 0; семейства инструментов | `auto/cargo-families.log` |
| A-3 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | exit 0 | `auto/cargo-desktop-check.log` |
| A-4 | `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | exit 0; без skip (DSHR_REQUIRE_LIVE=1) | `auto/web-e2e.log` |
| A-5 | `python3 scripts/check-doc-pairs.py` | exit 0; `doc pairs: N pairs checked` | `auto/doc-pairs.log` |
| A-6 | `DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh /Users/maksim/.dshr r2-probe-token` | exit 0; 30 builtin + 217 MCP (текущий home) | `auto/tools-before.txt` |
| A-7 | `sh docs/reports/2026-12-20-desktop-clickthrough/make_cassette.sh <tool> '<args>' <file>` + `drive_tool.py …` для 30 встроенных и всех 217 MCP (L1, §5.3) | exit 0 на каждый; 247 записей `tool_result`; сводка | `auto/sweep/*.json`, `auto/sweep-summary.json` |
| A-8 | S1 unknown-full-access рецепт (§8.3) | exit 0; error `unknown tool '...'`; в Workspace write — нет tool_result за 3 с | `auto/unknown-full-access.json` |
| A-9 | Windows: `pwsh -File scripts/windows-gui-smoke.ps1 -ReportPath <out>` в VM | exit 0; `passed=true` | `auto/windows-gui-smoke.json` |
| A-10 | Linux: те же cargo-команды и `web-e2e.py` в Lima (и/или API sweep на Linux-бинаре) | exit 0 (если Chrome/сеть доступны; иначе BLOCKED с причиной) | `auto/linux-*.log` |

Дополнительно (по возможности): `cargo test --workspace` — полная регрессия;
`cargo build --manifest-path crates/desktop/Cargo.toml --locked` — сборка
десктопа; `cargo test -p dshr-server --test http` — HTTP-маршруты; `git diff
--stat` — продуктовых изменений V1 не вносит.

### 9.2. Ручные CUA-проверки (что автоматизация не закрывает)

- Реальные ответы модели (S2): 15 базовых + 16 условных (вкл. `subagent` в
  Orchestration) + 10 MCP-представителей + `ask_user` — с визуальной карточкой
  инструмента и результатом.
- Правая панель и форматы: визуальный рендер (не `<pre>`), вкладки, меню
  рендерера, wrap, reload, fullscreen, персистентность, ошибки (AF-01…AF-14,
  AF-00a…h).
- «/»-меню: секции, тексты ru/en, фильтр, клавиатура, popupSelect, `+`,
  dismiss (B-01…B-14; скриншоты + AX).
- Approval/Full access: карточки Allow/Deny, отсутствие approval в Full
  access, баннер, аудит, отмена.
- Платформенные отличия клавиатуры/путей: macOS — CUA; Windows — VNC/CDP
  смоук; Linux — если есть GUI-стенд, иначе документированный BLOCKED.

### 9.3. Стоп-правила

1. Любой P0-FAIL (A/B из R1, §4–§8) → V1 **failed**, findings с severity;
   нельзя компенсировать PASS-ами других строк.
2. Нельзя ставить PASS по коду/чтению исходников вместо наблюдения; PASS
   только по фактическому UI/API/логу.
3. BLOCKED не считается PASS; он остаётся в отчёте с причиной и указывает,
   что не проверено (например, «MCP positive blocked: Jira 401»).
4. Если авто-команда упала — сначала разобрать: дефект продукта → FAIL/finding;
   проблема стенда → BLOCKED + что чинить в стенде. Молчаливый пропуск хуже
   FAIL.
5. Если новая e2e-проверка для `/` отсутствует, это фиксируется как пробел
   автоматизации; ручной CUA всё равно обязателен для P0, а отчёт не
   называет авто-покрытием то, что проверено только руками.

## 10. Прогон macOS / Linux / Windows

### 10.1. Матрица платформ

| Платформа | Стенд | Что автоматически | Что вручную | Evidence |
|---|---|---|---|---|
| **macOS** (host) | S2: `/Applications/Dark Harness.app` (зафиксировать sha256 + версию) и/или `target/debug/dshr-desktop`; S1: `target/debug/dshr` | A-1…A-8, A-10; web-e2e; cassette sweep; `/v1/tools` | Вся CUA-матрица §4–§8 на S2 | `macos/*.png/.txt`, `journals/`, `auto/` |
| **Windows 11 x64** | QEMU VM `.vm` (guest `dshr`/`dshr`, ssh 127.0.0.1:2222, VNC 5901; `.vm/run-vm.sh`, `.vm/ssh.exp`); сборка текущего дерева `x86_64-pc-windows-gnu` / `pwsh scripts/windows-gui-smoke.ps1` | A-1…A-7 в VM (насколько доступны cargo/бинарники), `windows-gui-smoke.ps1` (CDP + WebView2), API sweep на `dshr.exe` | Через VNC/`click.py`/`input.py`: access-chip Full access, `/`-меню (Ctrl-клавиши), открытие 2–3 форматов (md/png/pdf/xlsx), approval Deny/Allow; если VNC-прогон невозможен — BLOCKED | `windows/report.json`, скриншоты VM, `auto/windows-gui-smoke.json` |
| **Linux x86_64** | Lima VM `anneal` (Ubuntu 24.04, kernel 7.0; `limactl start anneal`, `limactl shell anneal`); бинарь `target/x86_64-unknown-linux-gnu/debug/dshr` (пересобрать из текущего дерева); GUI — только при наличии WebKitGTK/дисплея | A-1…A-7 с Linux-бинарями; API/cassette sweep; web-e2e, если в VM есть Chrome | Linux GUI desktop — если есть дисплей/WebKitGTK, CUA-аналог недоступен с macOS; прокси — CDP/web-e2e + API; иначе BLOCKED (не PASS) | `linux/*.log`, `auto/linux-*.json` |

### 10.2. macOS (основной стенд, CUA доступен)

1. Записать: `sw_vers`, `uname -m`, версию/`sha256` приложения и `target/debug/dshr`,
   `git rev-parse HEAD`, `git status --short` (V1 не должен менять продуктовый код).
2. Собрать/пересобрать `cargo build -p dshr-cli --bin dshr` и
   `cargo build --manifest-path crates/desktop/Cargo.toml` (или использовать
   установленный `/Applications/Dark Harness.app`); зафиксировать, какой артефакт
   проверяется.
3. Запустить S1 (cassette) в temp home, выполнить A-6…A-8 и sweep.
4. Запустить S2: `DSH_HOME=~/.dshr DSHR_DESKTOP_LOCAL=1` (или attach к S1 через
   `DSHR_DESKTOP_SERVER_URL`/`DSHR_DESKTOP_TOKEN`) — **не** полагаться на
   унаследованный `DSH_HOME`; проверить окно, ввод, `cua.getCapabilities()`,
   `sessionLocked=false`. CUA-действия — с минимальной disruption, после
   активации приложения.
5. Пройти §8 (Full access/approval) → §7 («/»-меню) → §6 (форматы/панель) →
   §4–§5 (инструменты). После каждого этапа — `results.json`.
6. Собрать evidence, выполнить grep на секреты, записать отчёт.

### 10.3. Windows

1. Поднять VM (`.vm/start-swtpm.sh` + `.vm/run-vm.sh`; проверить VNC/ssh).
2. Собрать/скопировать актуальные артефакты: `dshr.exe` (цель
   `x86_64-pc-windows-gnu`, из текущего дерева: `cargo zigbuild -p dshr-cli
   --bin dshr --target x86_64-pc-windows-gnu --release`, либо сборка в VM) и
   `dshr-desktop.exe` + `dshr.exe` рядом (Windows-сборка Tauri в VM/CI
   `windows-2025`). Записать `sha256sum` в VM.
3. Автоматика: в VM `pwsh -NoProfile -ExecutionPolicy Bypass -File
   scripts\windows-gui-smoke.ps1 -ServerExe … -DesktopExe … -ReportPath
   <out>`. Ожидание `passed: true` (CDP к WebView2). Скопировать report в
   `docs/reports/2026-12-20-desktop-clickthrough/windows/`.
4. API/cassette sweep на `dshr.exe` в VM: те же `probe_tools.sh` (PowerShell
   или curl.exe/python) и `drive_tool.py` (Python в VM может отсутствовать —
   тогда curl.exe и разбор JSON; или перенести helper-скрипты). Ожидание:
   30 builtin; MCP зависит от сети VM (может быть BLOCKED по серверам).
5. GUI-ручной минимум через VNC + `.vm/click.py`/`.vm/input.py`: Full access
   (чип, диалог, баннер), approval Deny/Allow на bash, `/`-меню (Ctrl
   комбинации; в Windows `primary` = Ctrl), открыть `markdown-full.md`, `a.png`,
   `multi.pdf`, `sheet.xlsx`, «unsupported zip». Скриншоты — `windows/*.png`.
   Если VNC-ввод не работает (QEMU TCG медленный/фокус) — BLOCKED с evidence.
6. Записать отличия: пути `C:\…`, drive-буквы в адресах файлов, шорткаты,
   разделители в дереве.

### 10.4. Linux

1. `limactl start anneal` (если остановлена), `limactl list`.
2. Скопировать/пересобрать `dshr` из текущего дерева под Linux
   (`cargo zigbuild -p dshr-cli --bin dshr --target x86_64-unknown-linux-gnu`
   или сборка в Lima); проверить `dshr doctor --json` (sandbox: landlock) и
   `--version`.
3. Автоматика в Lima: cargo-тесты (если toolchain есть), `probe_tools.sh`
   (curl+python3), cassette sweep; `scripts/web-e2e.py` — если есть Chrome
   (`DSHR_REQUIRE_LIVE=1`); иначе зафиксировать, какие AUTO не запускались —
   BLOCKED.
4. GUI: установить зависимости Tauri (`libwebkit2gtk-4.1-dev`,
   `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf`) и собрать
   desktop; запустить под Xvfb/дисплеем. Из macOS CUA к Lima GUI недоступен:
   использовать `web-e2e`/CDP или Xvfb-скриншоты; полноценный CUA-матрикс на
   Linux не обещать — отразить как ограничение стенда.
5. Минимум для Linux-паритета: tool-реестр, форматы через сервер/web-e2e
   (Markdown/PNG/PDF/xlsx), «/»-меню через web-e2e (если новая проверка
   есть), Full access/unknown через cassette на Linux-бинаре. Всё, что не
   запускалось, — BLOCKED с причиной.

### 10.5. Сверка результатов между ОС

- Один и тот же `results.json`-формат и ID для всех платформ; различается
  только `platform`.
- Сравнить: набор инструментов `(имена)` — должен совпасть с точностью до
  MCP-серверов, доступных в сети VM; результаты P0-проверок; тексты ошибок,
  где они платформенные (пути), не считать FAIL, если смысл сохранён.
- Отличия зафиксировать таблицей «macOS / Windows / Linux: PASS/FAIL/BLOCKED»
  в итоговом отчёте.

## 11. Порядок выполнения V1

1. **Preflight (15 мин).** Загрузить skill `computer-use`; прочитать R1/D0;
   зафиксировать `git rev-parse HEAD`, `git status --short`, sha256 бинарей;
   создать каталог evidence; проверить `cua.getCapabilities()`.
2. **Сборка и авто-база (20–40 мин).** `cargo build` debug-бинаря и
   desktop; A-1…A-5 (фиксировать exit codes); создать фикстуры (§2.3);
   A-6/A-7 (inventory + sweep).
3. **Авто-политика (10 мин).** A-8; проверить, что новые тесты I3 есть в
   `cargo test -p dshr-kernels -p dshr-agent` выводе; existing web-e2e.
4. **CUA macOS: Full access (20 мин).** §8.2: access chip, audit, bash
   deny/allow, Full access, MCP без approval, Workspace write MCP approval,
   отмена.
5. **CUA macOS: «/»-меню (30 мин).** §7.2 полностью; скриншоты секций и
   popupSelect; ru/en.
6. **CUA macOS: файлы/панель (40–60 мин).** §6.2 все строки AF-01…AF-14 +
   AF-00a…h; плюс A-10…A-23 из §6.3, которые реализованы.
7. **CUA macOS: инструменты (30–60 мин).** BT-01…BT-15, BC-01…BC-16,
   BC-21…BC-23 (если плагин работает), по одному MCP-представителю MM-01…MM-10;
   `subagent` в Orchestration. S1-карточки для «unknown» — не CUA.
8. **Windows и Linux (по 20–40 мин + сборка).** §10.3/§10.4; при
   недоступности — BLOCKED и findings.
9. **Свод (20 мин).** `results.json`; findings (FAIL/BLOCKED); итоговый отчёт
   RU + EN; `check-doc-pairs.py`; grep секретов; финальный статус V1 и
   сообщение капитану с source_task_id/source_attempt_id.

Итоговый отчёт V1 (шаблон разделов): условия стенда; инвентарь и diff;
сводная таблица PASS/FAIL/BLOCKED по группам (BT/BC/MM/AF/B/FA/A); findings
(severity/problem/requiredFix/file:line); кросс-платформенная таблица; что не
проверено и почему; ссылки на evidence.

## 12. Риски и ограничения

- **Стохастичность модели (S2).** Модель может не вызвать нужный инструмент
  или вызвать другой; критерий — целевой инструмент в журнале. Один
  повтор/переформулировка допустимы, но оба факта фиксируются. Для строгого
  доказательства «инструмент вызывается» основной канал — S1 cassette (не
  зависит от модели); S2 доказывает, что реальная модель/UI это показывает.
- **MCP-зависимости.** Jira/Confluence/Postgres/ssh/context7/jev/tla требуют
  сети и доступа; часть может быть недоступна в VM/на Linux. Positive
  blocked → BLOCKED, L1-вызов (валидация/ошибка) — есть; не выдавать за
  PASS позитивного сценария.
- **Разрушительные MCP-инструменты.** Не вызывать с валидными args на
  реальных данных; только L1; write-тесты — на тестовой записи с
  последующей очисткой (memory-service) или не выполнять.
- **`codebase-memory-mcp` и Cordis.** В снимке они не стартуют/не
  синхронизируются — plugin-покрытие BLOCKED; без рабочего плагина нельзя
  ставить PASS за plugin tools. Причина в окружении (daemon endpoint) или в
  установленных плагинах, а не обязательно в коде Dark Harness — findings
  формулировать по факту.
- **Нет ключа web_search.** Позитив невозможен; фиксировать BLOCKED,
  негатив (`BRAVE_SEARCH_API_KEY is not set`) — PASS.
- **Office legacy `.doc/.ppt/.xls`** могут не генерироваться без
  LibreOffice; не ставить PASS для непроверенных расширений.
- **GUI-стенды Linux/Windows.** CUA доступен только на macOS; Windows —
  QEMU VNC/CDP, Linux — Xvfb/web-e2e. Ограничения фиксировать как BLOCKED;
  не выдавать серверный/headless-прогон за проверку нативного GUI.
- **Устаревшие UI-селекторы.** После I1/I2 React-shell меняется (вендорные
  пакеты 0.3.0-rc.4); в плане используются видимые тексты/роли, а не только
  старые CSS-классы. Для авто-проб по DOM — сверять селекторы на месте.
- **Время.** 217-инструментный sweep автоматизирован; ручной CUA — 30+10
  представителей, а не все 217, иначе прогон не поместится в разумное время.
- **Безопасность evidence.** Токены/ключи/пароли MCP не попадают в отчёт;
  перед сдачей — grep-проверка и чистка логов.

## Приложение A. Полный список MCP-инструментов (снимок)

Источник: [2026-12-20-desktop-tools-inventory.json](../reports/2026-12-20-desktop-tools-inventory.json)
(имена без префикса `mcp__<server>__`). Эти же имена обязаны появиться в
`results.json` после sweep (217 записей).

```
atlassian (100): confluence_add_comment confluence_add_inline_comment confluence_add_label confluence_check_content_permissions confluence_copy_page confluence_create_page confluence_create_page_from_template confluence_delete_attachment confluence_delete_page confluence_download_attachment confluence_download_content_attachments confluence_get_attachments confluence_get_comments confluence_get_inline_comments confluence_get_labels confluence_get_page confluence_get_page_children confluence_get_page_diff confluence_get_page_history confluence_get_page_images confluence_get_page_restrictions confluence_get_page_template confluence_get_page_views confluence_get_space_page_tree confluence_get_space_permissions confluence_list_page_templates confluence_move_page confluence_reply_to_comment confluence_search confluence_search_user confluence_set_page_restrictions confluence_update_page confluence_update_page_section confluence_upload_attachment confluence_upload_attachments get_prompt jira_add_comment jira_add_issues_to_sprint jira_add_watcher jira_add_worklog jira_assign_issue jira_batch_create_issues jira_batch_create_versions jira_create_customer_request jira_create_issue jira_create_issue_link jira_create_remote_issue_link jira_create_sprint jira_create_version jira_delete_issue jira_download_attachments jira_edit_comment jira_get_agile_boards jira_get_all_projects jira_get_board_issues jira_get_create_fields jira_get_cross_project_dependencies jira_get_field_options jira_get_issue jira_get_issue_dates jira_get_issue_development_info jira_get_issue_images jira_get_issue_proforma_forms jira_get_issue_sla jira_get_issue_watchers jira_get_issues_development_info jira_get_link_types jira_get_proforma_form_details jira_get_project_components jira_get_project_epic_hierarchy jira_get_project_fields jira_get_project_issue_types jira_get_project_issues jira_get_project_versions jira_get_queue_issues jira_get_request_type_fields jira_get_request_types jira_get_service_desk_for_project jira_get_service_desk_queues jira_get_sprint_issues jira_get_sprints_from_board jira_get_transitions jira_get_user_profile jira_get_worklog jira_link_to_epic jira_move_issues_to_backlog jira_remove_issue_link jira_remove_watcher jira_search jira_search_assignable_users jira_search_fields jira_search_projects jira_transition_issue jira_update_issue jira_update_proforma_form_answers jira_update_sprint jira_update_version list_prompts list_resources read_resource
atlassian-internal (22): bitbucket_get_pull_request bitbucket_healthcheck bitbucket_list_projects bitbucket_list_pull_requests bitbucket_list_repos confluence_get_page confluence_get_page_children confluence_healthcheck confluence_list_spaces confluence_search_cql confluence_search_text confluence_update_page get_prompt jira_get_issue jira_get_issue_comments jira_healthcheck jira_list_components jira_list_projects jira_search_jql list_prompts list_resources read_resource
context7 (6): get_prompt list_prompts list_resources query-docs read_resource resolve-library-id
jev (7): get_prompt jev_ask jev_check jev_rank list_prompts list_resources read_resource
memory-service (30): commit_session_legacy get_bootstrap_profile get_onboarding_guide get_prompt get_quarantined_memories list_prompts list_resources memory_cleanup memory_conflicts memory_consolidate memory_delete memory_detail memory_distill memory_explore memory_graph memory_health memory_list memory_quality memory_resolve memory_search memory_stats memory_store memory_store_session memory_update mistake_note_add mistake_note_delete mistake_note_search mistake_note_update read_resource unquarantine_memory
postgres-redos03 (5): get_prompt list_prompts list_resources query read_resource
postgres-redos08 (5): get_prompt list_prompts list_resources query read_resource
project-knowledge (24): collect_tests dag_impact dag_node doc find_symbol get_prompt get_symbol glossary java_class java_search jira_issue jira_search knowledge_status lesson list_prompts list_resources project_map read_resource registry_entry runs_summary schema_table schema_tables search tla_model
remote-ssh (6): get_prompt list_prompts list_resources read_resource run_remote_command run_remote_pytest
tla (12): get_prompt list_prompts list_resources read_resource tla_healthcheck tla_last_results tla_list_counterexamples tla_list_models tla_read_model tla_run tla_run_counterexample tla_validate_configs
```

## Приложение B. Cassette, вызов инструмента и probe

Файлы-помощники уже лежат в `docs/reports/2026-12-20-desktop-clickthrough/`
(это evidence-инструменты V1, не продуктовый код).

`make_cassette.sh` — детерминированная модель, вызывающая заданный инструмент:

```sh
#!/bin/sh
# usage: make_cassette.sh <tool> '<args-json>' <out.json>
python3 - "$1" "$2" "$3" <<'PY'
import json, sys
tool, args, out = sys.argv[1], json.loads(sys.argv[2]), sys.argv[3]
cassette = {"model": "deepseek-flash", "calls": [
  [{"type": "start", "model": "deepseek-flash"},
   {"type": "tool_use_start", "index": 0, "id": "call_r2", "name": tool},
   {"type": "tool_input_delta", "index": 0, "json": json.dumps(args)},
   {"type": "done", "stop_reason": "tool_use"}],
  [{"type": "start", "model": "deepseek-flash"},
   {"type": "text_delta", "text": "R2 done"},
   {"type": "done", "stop_reason": "end_turn"}],
]}
with open(out, "w", encoding="utf-8") as fh:
    json.dump(cassette, fh, ensure_ascii=False)
PY
```

`drive_tool.py` — создать сессию, отправить турн, дождаться `tool_result` в
журнале и напечатать его:

```python
import json, pathlib, sys, time, urllib.request
base, token, home, workdir = sys.argv[1:5]
access = sys.argv[5] if len(sys.argv) > 5 else None

def req(method, path, body=None):
    request = urllib.request.Request(
        base + path, method=method,
        headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"},
        data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)

sid = req("POST", "/v1/sessions", {"cwd": workdir})["session"]["id"]
body = {"prompt": "r2 cassette"}
if access:
    body["access"] = access
if access == "danger_full":
    body["acknowledge"] = "full-access"
req("POST", f"/v1/sessions/{sid}/turns", body)
journal = pathlib.Path(home) / "sessions" / sid / "session.v1.jsonl"
deadline = time.time() + 30
while time.time() < deadline:
    if journal.exists():
        rows = [json.loads(line) for line in journal.read_text(encoding="utf-8").splitlines() if line.strip()]
        results = [row for row in rows if row.get("type") == "tool_result"]
        if results:
            print(json.dumps(results, ensure_ascii=False))
            sys.exit(0)
    time.sleep(0.2)
print("TIMEOUT", journal)
sys.exit(2)
```

Запуск (S1; временный home; safe-mode для встроенных; для MCP убрать
`--safe-mode` и подложить `config.yaml`/`skills`/`ca`/`cordis` в `$TMP/home`):

```sh
TMP=$(mktemp -d /tmp/dshr-r2.XXXXXX)
sh docs/reports/2026-12-20-desktop-clickthrough/make_cassette.sh \
  glob '{"pattern":"*.md","path":"docs/plans"}' "$TMP/cassette.json"
DSH_HOME="$TMP/home" target/debug/dshr serve --home "$TMP/home" --profile default \
  --port 0 --token r2-token --safe-mode --cassette "$TMP/cassette.json" \
  >"$TMP/serve.log" 2>"$TMP/serve.err" &
SERVE_PID=$!
for i in $(seq 1 80); do grep -q listening "$TMP/serve.log" && break; sleep 0.25; done
PORT=$(grep -ho '127\.0\.0\.1:[0-9]*' "$TMP/serve.log" | head -1 | cut -d: -f2)
python3 docs/reports/2026-12-20-desktop-clickthrough/drive_tool.py \
  "http://127.0.0.1:$PORT" r2-token "$TMP/home" "$PWD" danger_full
kill "$SERVE_PID"; rm -rf "$TMP"
```

Проверено 2026-12-20 на текущем `target/debug/dshr` (лог: [preflight-2026-12-20.txt](../reports/2026-12-20-desktop-clickthrough/preflight-2026-12-20.txt)):

- `glob` через cassette → `tool_result` с `name: glob`, `is_error: false`,
  списком `docs/plans/*.md` (exit 0);
- `definitely_unknown_r2_tool` с `danger_full` → `tool_result`
  `invalid arguments: unknown tool 'definitely_unknown_r2_tool'`,
  `is_error: true`, без ожидания approval (exit 0). Это подтверждает
  выполнимость FA-02/§8.3 и рецепта sweep.

`probe_tools.sh <home> <token> [serve args]` — снимок `/v1/tools`:

```sh
DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh \
  /tmp/dshr-r2-home r2-probe-token --safe-mode | tail -5
```

## Приложение C. Сводные ID и трассировка к R1

| Группа | Кол-во ID | Покрывает R1 |
|---|---|---|
| BT-01…BT-15 | 15 | базовые tool-инструменты (не входят в A/B) |
| BC-01…BC-23 | 23 | условные/плагинные; A-xx не дублируют |
| MM-01…MM-11 | 11 | MCP-серверы, включая `mcp__atlassian-internal__jira_search_jql` |
| AF-00a…h, AF-01…AF-14 | 22 | A-01…A-23 (правая панель/форматы) |
| B-01…B-14 | 14 | B-01…B-14 («/»-меню) |
| FA-01…FA-12 | 12 | §5 R1 (Full access/unknown/MCP/approval) |
| A-1…A-10 | 10 | §7.2 R1 (команды) + инвентарь/сверка |

Итог: 15 + 23 + 11 + 22 + 14 + 12 + 10 = 107 ID; плюс 217 машинных
MCP-L1-записей и 30/217 счетчиков покрытия. Все ID должны иметь запись в
`results.json` (PASS/FAIL/BLOCKED) или быть явно помечены как справочные
(например, A-22/A-18 при отложенном P2 — «deferred P2»).
