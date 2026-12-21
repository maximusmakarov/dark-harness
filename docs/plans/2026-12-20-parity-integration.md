Русский | [English](2026-12-20-parity-integration.en.md)

# Интеграция и финальная приёмка паритета DeepSeek Harness ↔ Dark Harness

**Задача:** t10 (INT), 2026-12-21. **Статус:** завершено; открытых блокеров нет.

Связанные документы: [требования R1](2026-12-20-dsh-parity-requirements.md),
[проверка V1](2026-12-20-parity-verification.md),
[матрица паритета](../UI-PARITY-MATRIX.md),
[D0 donor refresh](2026-12-20-donor-refresh.md),
[план прощёлкивания R2](2026-12-20-desktop-tool-clickthrough.md),
[пробелы совместимости](../COMPATIBILITY-GAPS.md).

## 1. Итог

Три implementation-трека (I1 правая панель и форматы, I2 «/»-меню, I3 Full
access/unknown/MCP) интегрированы в релизоспособное состояние. Все ревью
RV1–RV3 пройдены, замечания закрыты и перепроверены; вендор-инвентарь приведён
к 0.3.0-rc.4; `dist/` и desktop-бандл пересобраны из текущего дерева; финальные
проверки зелёные (§5). Остаточные ограничения перечислены в §6 — это
согласованные отклонения и P2-отложенности, а не открытые дефекты.

Что именно сделано в этой задаче (t10) поверх треков:

1. **Вендор-долг D0-I1-6/D0-I1-7 (был передан I1 → INT).** 38 вендоренных
   `@deepseek-ai/dsh-client-ui-*` обновлены с 0.2.3-alpha.4 до 0.3.0-rc.4 (npm
   tarball'ы, sha256/integrity записаны в `decisions.json`), `@deepseek-ai/cordis`
   пересобран из 4.2.1 (cosmokit 1.10.1), `reference-ui-packages.txt` = 74
   пакета 0.3.0-rc.4 (сверено с установленным app.asar), `decisions.json.reference`
   = `0.3.0-rc.4` / `22a53e1`. Ложные `equivalent-in-shell` для пяти R1-пакетов
   заменены статусом `implemented-in-shell` с конкретными путями реализации;
   7 новых пакетов 0.3.0-rc.4 записаны как `accepted-gap`. Гейт
   `scripts/check-vendor-inventory.py` расширен проверкой `implemented-in-shell`
   (нужен непустой список существующих путей) и проходит: 40 вендоренных
   пакетов (38 из 74), 36 решений, 40 provenance-записей, clean.
2. **Совместимость shim'а store с 0.3.0-rc.4.** `crates/server/assets/runtime/bootstrap.js`:
   `createSnapshotStore(initial, {persist:{name}})` теперь сохраняет снимок в
   `localStorage` (или в bridge-адаптер для opaque-origin фреймов) и
   восстанавливает его; `persistKeyOf` понимает `{name}` наравне с `{key}`.
   Это вернуло штатную персистентность ширин `dsh.layout.widths` из
   официального ui-layout 0.3.0-rc.4 (временный патч 0.2.3-alpha.4 снят).
3. **Low-замечание t15.** `readApiError` в `file-sidebar.js` сохраняет
   `parsed.error.kind`: symlink-файл показывает notSymlink-текст с
   `data-error-code="workspace-file/not-regular-file"`, без Retry и без
   `data-document-open-files`; для каталога handoff по-прежнему работает. В
   `scripts/web-e2e.py` добавлен symlink-фикстур и e2e-проверка (I1: 61 проверка),
   лимит цикла закрытия вкладок поднят до 40 (21 вкладка после нового фикстура).
4. **Документация и evidence.** Обновлены матрица, verification-отчёт (B-07
   частично, раунд RV2), COMPATIBILITY-GAPS, PARITY, C-FULL-ACCEPTANCE,
   THIRD_PARTY_NOTICES, CHANGELOG, README'ы вендоренных пакетов; добавлен этот
   отчёт (RU+EN). Единственная правка вне in-scope списка — одна строка `notes`
   в `reference/deepseek-harness.pin.json` (снято устаревшее примечание D0 про
   старый вендор); disclosure — §6.
5. **Артефакты.** `target/debug/dshr` пересобран после изменений ассетов;
   `dist/dshr.app` (dshr + dshr-desktop) пересобран скриптом
   `scripts/package-desktop.sh` из текущего дерева; `dist/dshr` обновлён.

## 2. Что вошло в релиз по трекам

### 2.1. I1 — правая панель файлов и preview всех форматов (t3; ремонт t12, t14)

- `crates/server/assets/next/file-sidebar.js` + регистрация в `next.js`:
  `ctx.sidebarRight` (openResource/openTab/openContent/close/hide/active/
  isExpanded/toggleExpanded/focus, fullscreen API), реестр
  `ctx.sidebarRightTabs`, вкладки, гайд, файловое дерево и files-страница,
  навигатор, рендереры (Markdown семантический, Code с Shiki/номерами строк,
  Plain text, Image, PDF, HTML в sandbox+CSP, Excel/CSV/TSV, Office
  best-effort), wrap/reload/changed/line-band, типизированные ошибки,
  unsupported, персистентность `dsh.sidebar-right.v1.<sessionId>`.
- `crates/server/src/fs_api.rs`: `/v1/workspace-files/{stat,read,bytes,list,changes,office,pdf-text}`
  с session cwd, containment (canonicalize + starts_with), paging, лимитами,
  symlink-семантикой, UNC/drive нормализацией.
- `crates/office/src/lib.rs`: docx/pptx/xlsx/xls чтение с бюджетами (32 MiB/запись,
  64 MiB/запрос, ≤512 слайдов, ≤20k записей, preflight 256 MiB), `TooLarge`,
  таймаут 15 c на сервере (`office-timeout`), `.doc/.ppt` — guidance.
- Тесты: `crates/server/tests/workspace_files.rs` (11), unit `fs_api.rs` (3),
  `crates/office` (35), e2e I1 — 61 проверка.

### 2.2. I2 — «/»-меню подсказок и команд (t4; ремонт t16)

- Официальные бандлы 0.3.0-rc.4 `ui-input-trigger`/`ui-commands` подключены из
  `crates/server/assets/next/{input-trigger,commands}.js` (+ LICENSE), заведены
  `inputTriggers`/`commandUi`, session-scope, `remote.commands`.
- Host-команды в `crates/server/src/slash_commands.rs` (+ `tests/slash_commands.rs`):
  `/goal`, `/plan`, `/feedback`, `/compact`, `/permission`, `/export` (ZIP
  session log), `/file` через официальный ui-conversation; client-вклады
  `/model` (popupSelect), `/permission` (popup + RiskConfirmation), `/feedback`
  (dialog).
- Отклонения (зафиксированы в R1 §4.6 и матрице §7): `/goal` возвращает явную
  ошибку вместо ложного успеха (B-07 — P0 частично); `/plan` реально ставит
  `TurnPreset::Plan` (durable header), `/plan off` возвращает предыдущий preset
  (process-local), `/plan <message>` запускает обычный turn; `/feedback` пишет
  synced JSONL в `<home>/feedback.jsonl`; вложения для команд без
  input-вложений отклоняются на сервере и в меню (сохраняя draft+attachments);
  success/error показываются notice/toast; неизвестная команда не матчится.
- Тесты: `slash_commands` 10, e2e I2 — 56 проверок.

### 2.3. I3 — Full access и unknown/MCP approval (t5)

- `crates/kernels/src/lib.rs::decide_code`: оба места `OUTCOME_ASK_UNKNOWN`
  выдают `OUTCOME_ALLOW` при `mode == MODE_DANGER_FULL`; предохранители
  read-only/preset/path/BASH не тронуты; остальные режимы по-прежнему
  спрашивают (read-only — запрещает). `ApprovalPolicy` не менялся: в Full
  access `Reason::None`, approver не вызывается.
- Незарегистрированное имя падает в `ToolRegistry::execute` ошибкой
  `unknown tool '<name>'`.
- Тесты: kernels 46 + agent 8 (включая `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`, `read_only_access_denies_unknown_and_mcp_tools`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access`, матрицу 7200
  комбинаций); policy probe реального сервера FA-01…FA-… (V1 §6); формальные
  модели `docs/formal/*` обновлены.

### 2.4. R2 — инвентарь и прощёлкивание инструментов (t1, QA t6)

- Инвентарь: 247 имён (30 встроенных + 217 MCP из 10 серверов); 245 прошли
  cassette-sweep (`tool_result` на каждый), `ask_user` — реальный SSE-вопрос,
  `memory_cleanup` не вызывался по L3 side-effect policy (документировано).
  CUA-выборка на реальном desktop: `/`-меню, клавиатура, реальный model read,
  переход по markdown-ссылке в правую панель.
- Evidence: `docs/reports/2026-12-20-desktop-tools-inventory.json`,
  `docs/reports/2026-12-20-parity-verification/` (`r2-sweep.json`, `ask-user.json`,
  `cua/`, `screens/`, логи), `docs/plans/2026-12-20-desktop-tool-clickthrough.md`.

## 3. Ревью и закрытие замечаний

| Раунд | Задача | Вердикт | Замечания | Закрытие |
|---|---|---|---|---|
| RV1 | t7 | needs_revision | F1 Office; F2 UNC; F3 zip-bomb/таймаут; F4 тесты/self-checks; F5 Escape/shortcuts/symlink | t14, повторное ревью t15 — **PASS** |
| RV2 | t8 | needs_revision | F1 `/plan`/`/goal`/`/feedback` — пустышки; F2 вложения; F3 data-driven; F4 notices | t16, повторное ревью t17 — **PASS** |
| RV3 | t9 | **PASS** | — | — |
| V1 | t6 → t13 | PASS (раунд 2) | F1 handoff каталога | t12, перепроверено t13 |

- **RV1 F1** — Office переведён в согласованное отклонение: P1 best-effort
  структурированный просмотр, PDF-конвертация P2 отложена (R1 §3.11/§8,
  матрица §6.1).
- **RV1 F2** — `normalize_display_path` для `\\?\C:` / `\\?\UNC\`, JS
  `normalizeWorkspacePath`, 3 unit-теста, e2e UNC/drive round-trip.
- **RV1 F3** — лимиты Office и серверный таймаут, 413 `too-large`, тесты;
- **RV1 F4** — e2e self-checks helper-API (6), Rust symlink-тесты ×3, fs_api
  unit ×3, office 35, Linux Lima 11/11.
- **RV1 F5** — Escape закрывает навигатор, 4 shortcut e2e (primary+shift+B,
  primary+alt+P/Enter/W/R), симлинк на файл → 409 `not-regular-file kind=symlink`
  (read/bytes/office/pdf-text), list следует dir-symlink'у.
- **RV2 F1** — `/plan` ставит реальный preset в runtime и durable header, `/plan
  off` его возвращает, `/plan <message>` запускает turn; `/feedback` пишет
  synced JSONL; `/goal` — явная ошибка.
- **RV2 F2** — `/commands/execute` отвергает непустые attachments для
  compact/feedback/permission/export/plan до любых эффектов; меню-пик показывает
  локализованный `attachmentsUnsupported`, сохраняет draft+attachments.
- **RV2 F3/F4** — добавлены data-driven 7-я команда `foo` и проверка notices/
  ошибок; чип пресета обновляется после `/plan`.
- **t15 low** — `readApiError` сохраняет `kind`; symlink-проверка e2e (§1 п.3).

## 4. Вендор-инвентарь 0.3.0-rc.4 (D0-I1-6/D0-I1-7)

- **`reference-ui-packages.txt`** — 74 имени, сверено с установленным
  `/Applications/DeepSeek Harness.app/.../app.asar` (74 каталога
  `dsh-client-ui-*`); заголовок указывает `dsh-v0.3.0-rc.4` / `22a53e1…`.
- **`decisions.json`** — `reference = {tag: dsh-v0.3.0-rc.4, version: 0.3.0-rc.4,
  commit: 22a53e17f6b4c38096bfa655da76c46f2f9887b3, count: 74}`; добавлен блок
  `refresh` (t10, from 0.2.3-alpha.4, to 0.3.0-rc.4).
- **Вендор (38 ui + cordis + zod = 40):** все 38 `ui-*` — 0.3.0-rc.4 (npm
  tarball + sha256 + npm integrity в provenance; `README.dshr.md` и
  `checksums.txt` пересчитаны; LICENSE из tarball'а). `cordis` — 4.2.1:
  `cordis.js` пересобран esbuild из npm `@deepseek-ai/cordis@4.2.1`
  (sha256 `45b08bbc…d060ec`) и `@deepseek-ai/cosmokit@1.10.1`, набор экспортов
  тот же (26). `zod` не менялся (4.6.6).
- **Локальные патчи после refresh:** `ui-primitives` — блок `FishLogo` заменён
  на бренд Dark Harness (44×44, gear + woven H, `#D34516`) в новом client.js;
  `ui-sidebar` — два `brand.localBuild` → литерал `Dark Harness`; `ui-layout` —
  патч ширин снят (официальный 0.3.0-rc.4 уже пишет `dsh.layout.widths`;
  совместимость shim'а — §1 п.2). Остальные пакеты — upstream с удалённым
  `sourceMappingURL`.
- **Статусы решений (36):** 23 `equivalent-in-shell` (старые owner-решения
  13.12.2026, не R1-пакеты), **5 `implemented-in-shell`** (`ui-commands`,
  `ui-input-trigger`, `ui-sidebar-right`, `ui-sidebar-files`,
  `ui-sidebar-documentpreview` — с непустым `implementation` из реальных
  файлов), 7 `accepted-gap` (новые в 0.3.0-rc.4: connectors, cordis,
  device-info, exec-host, office-frame-forwarding, read-aloud, slot-inspector),
  1 `external-boundary` (directory-picker-native, AB-2).
- **Гейт:** `python3 scripts/check-vendor-inventory.py` → `vendor inventory: 40
  vendored package(s) (38 of 74 reference ui packages), 36 recorded owner
  decision(s), 40 provenance record(s), clean`; `scripts/check-runtime-assets.sh`
  проверяет checksums всех пакетов.
- **THIRD_PARTY_NOTICES.md/.en.md** — версии 0.3.0-rc.4 / cordis 4.2.1 /
  cosmokit 1.10.1, итоговые счётчики 74/38/36.

## 5. Финальные проверки (macOS, 2026-12-21, t10)

| Команда | Результат |
|---|---|
| `cargo test -p dshr-server -p dshr-kernels -p dshr-agent` (с `DSHR_NODE=$(command -v node)`, чтобы не ждать сетевую загрузку Node) | exit 0; server **213 passed**, kernels **46**, agent **8** — всего **267 passed, 0 failed** (24 test-бинарника) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | exit 0 |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | exit 0; **352/352 PASS** (I1 — 61 проверка, включая symlink; I2 — 56) |
| `python3 scripts/check-doc-pairs.py` | exit 0; 142 пары (с этим отчётом) |
| `python3 scripts/check-vendor-inventory.py` | exit 0; clean (40 / 36 / 40) |
| `scripts/check-runtime-assets.sh` | exit 0 (checksums всех вендоренных пакетов + inventory) |
| `node --check` на `file-sidebar.js`, `bootstrap.js`, `cordis.js` | OK |
| `node scripts/vendor-ui-smoke.mjs` | exit 0; 356 exports, 48 module registrations, 38 packages materialized (24 feature), 33 stylesheets |

Примечание по окружению: без `DSHR_RUNTIME_AUTO=0` сервер в e2e может зависнуть
на автозагрузке node runtime с nodejs.org (тот же средовой stall, что описан в
t14/t15); с ним всё зелёное. Для `cargo test` используется `DSHR_NODE` из
системы. Это не дефект кода.

Проверки, унаследованные от треков и остающиеся в силе: `cargo test -p dshr-office`
(35), `cargo test -p dshr-server --test workspace_files` (11), Linux Lima
`workspace_files` 11/11 и kernels+agent 46+8, Windows-target `cargo check`
exit 0 и CLI-смоук (`dshr.exe --version`, `serve --safe-mode`, 29 tools), policy
probe 6/6, R2 sweep 245/245, CUA-выборка. См. verification report §6–§9, §14.

Артефакты: `target/debug/dshr` пересобран после правок (sha256 `fea6ec00…878b2b5`,
`dist/dshr` — `3fa26733…05ef8db`, `dist/dshr.app` — `0edeb55c…1b69b4` /
`86080f1d…ebc71e7`; полный список — `docs/reports/2026-12-20-parity-integration/sha256.txt`);
`dist/dshr.app` пересобран
`scripts/package-desktop.sh` (dshr + dshr-desktop, Info.plist «Dark Harness»),
`dist/dshr` обновлён; SHA256 артефактов и логи проверок —
`docs/reports/2026-12-20-parity-integration/`. Старые релизные архивы `dist/*0.1.0*`
(dmg/zip/tar.gz) не пересобирались — это артефакты прошлого релиза 0.1.0, не
входят в текущую приёмку.

## 6. Остаточные ограничения (согласованные, не блокеры)

- **Office (RV1 F1):** `.docx/.pptx/.xlsx/.xls` — P1 best-effort структурированный
  просмотр (не PDF); `.doc/.ppt` — guidance; PDF-конвертация через
  LibreOffice/office-kit — P2 отложена (провайдера в dshr нет).
- **P2 отложено:** `newFilePreview` (CodeMirror 6, Find in file, default off),
  workspace search и команда `workspace.files` в палитре (страница files/дерево
  есть), `DropZone`/HoverCard, поиск по workspace.
- **«/»-меню (RV2, t16):** `/goal` не поддерживается — явная ошибка (B-07 P0
  частично); `/plan off` возвращает прежний preset только в пределах процесса
  (после рестарта — `Coding`); `/plan` с вложениями — явная ошибка (в эталоне
  steer); `/feedback` — свой synced JSONL-стор, не официальный `feedback/record`
  RPC; `/model` не проецирует reasoning effort per-session.
- **Вендор:** 36 невендоренных reference-пакетов (23 `equivalent-in-shell` +
  7 `accepted-gap` + 1 `external-boundary` + 5 `implemented-in-shell`); новых
  слотов 0.3.0-rc.4 (session-panel activity и др.) вне объёма R1.
- **Кросс-платформа:** полный web-e2e и CUA выполнены на macOS; Linux Lima —
  нативные `workspace_files` и kernels/agent; Windows — проверка компиляции
  target'ов и CLI-смоук (VM в раунде t14 не перезапускалась; Windows-GUI — CI
  джоб). Windows UNC покрыт чистыми функциями и round-trip e2e.
- **`reference/deepseek-harness.pin.json`:** одна строка `notes` (устаревшее
  примечание D0 «decisions.json … still describe 0.2.3-alpha.4») исправлена в
  t10, хотя `reference/` формально не входит в in-scope списка задачи — это
  единственная правка вне списка, disclosure в отчёте.
