Русский | [English](2026-12-21-final-verification.en.md)

# V2. Финальная верификация текущего дерева после INT (re-bind вердиктов t9/t13/t15/t17)

- **Дата:** 2026-12-21 (Europe/Moscow); прогон 2026-12-20T22:35–22:52Z.
- **Задача:** t18 (V2), роль `qa-engineer`, attempt 1. Зависимости: t10 (INT),
  t9 (RV3), t13 (V1 round 2), t15/t17 (review round 2), t3/t4/t5 (I1–I3), t2 (R1),
  t1 (R2). Предыдущие вердикты были привязаны к ревизии до INT (до апгрейда 38
  `ui-*` до 0.3.0-rc.4, cordis 4.2.1, store-shim persist, снятия локального
  патча ui-layout, readApiError/symlink fix и пересборки dist).
- **Вердикт V2: PASS.** Текущие bytes зелёные по всем гейтам; апгрейд вендорных
  пакетов и store-shim не сломал I1/I2/Full access; symlink `notSymlink`-фикс и
  persistent widths работают; F1 handoff сохранился. Открытых findings нет.
- **Проверяемые bytes:** `git rev-parse HEAD` = `d5a481357d57b18fe9dca7048bb5f254e52169b6`
  + 235 изменённых/новых путей рабочего дерева после INT. `target/debug/dshr`,
  mtime 2026-12-21 01:22:31, sha256
  `fea6ec00ef71ad56144959d6fa2f1c4389f7eba41ade85bf48f62d750878b2b5`,
  `--version` → `dshr 0.3.0`. `dist/dshr` mtime 01:30:45, sha256
  `3fa26733feeb61beca0b518908f54db512e55bf87107d06c85d6f5c8205ef8db`,
  `--version` → `dshr 0.3.0`. Ассеты: `next.js` 00:18:07, `file-sidebar.js`
  01:18:08, `bootstrap.js` 01:22:17, `ui-layout/client.js` 01:16:30, `decisions.json`
  01:16:49, `scripts/web-e2e.py` 01:25:47 — все ≤ времени сборки
  `target/debug/dshr` (01:22:31), кроме e2e-скрипта (только тест). Node
  v26.13.0, Chrome 159.0.8154.113; vendored `ui-*` — 38 каталогов.
- **Evidence:** [docs/reports/2026-12-21-final-verification/](../reports/2026-12-21-final-verification/)
  (`environment.txt`, `auto/`, `screens/`).

## 0. Итог и re-bind

| Критерий приёмки V2 | Вердикт | Evidence |
|---|---|---|
| Отчёт `docs/plans/2026-12-21-final-verification.md` (+ `.en.md`) с вердиктом, командами, exit codes, evidence по текущим bytes | **PASS** | этот файл + `.en.md`; `check-doc-pairs` exit 0 |
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server -p dshr-kernels -p dshr-agent` | **PASS** | exit 0; **267 passed** (server 213 + agent 46 + kernels 8), 0 failed |
| `cargo test -p dshr-office` | **PASS** | exit 0; **35 passed**, 0 failed |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | **PASS** | exit 0 |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | **PASS** | exit 0; **352/352 PASS** (I1 61, I2 56, 0 FAIL) |
| `check-doc-pairs` / `check-vendor-inventory` / `check-runtime-assets` / `vendor-ui-smoke` / `node --check` | **PASS** | §2: exit 0; inventory clean; 356 exports, 48 modules, 38 packages |
| Апгрейд 38 `ui-*` 0.3.0-rc.4 + cordis 4.2.1 + store-shim persist не сломал I1/I2/Full access | **PASS** | §3: свежие e2e I1 61/61, I2 56/56, Full access метки + policy probe 6/6 на текущем бинаре |
| Symlink `notSymlink`-фикс работает | **PASS** | §4: e2e-метка + независимый `symlink_probe.py` |
| Persistent widths снова штатные (`ui-layout` persist → `dsh.layout.widths`) | **PASS** | §4: e2e drag/reload/widths/per-session метки; код `persist:{name:LAYOUT_WIDTHS_STORAGE_KEY}` + bootstrap persist |
| F1 handoff (t12) сохранился после INT | **PASS** | §4: independent `handoff_probe.py` на текущем бинаре |
| Старые вердикты t9/t13/t15/t17 re-bound к текущим bytes; открытых findings нет | **PASS** | этот отчёт: все гейты перезапущены 2026-12-20T22:35–22:52Z на текущем `target/debug/dshr`; findings нет |

**Re-bind:** настоящий отчёт заменяет привязку вердиктов t9 (I3 policy), t13 (V1
round 2), t15/t17 (review round 2) к текущей ревизии (HEAD `d5a4813` + 235
рабочих изменений после INT). Все проверки ниже выполнены **после** INT на
текущем `target/debug/dshr` / текущих ассетах; старые логи остаются историей,
но для приёмки текущих bytes используются логи
`docs/reports/2026-12-21-final-verification/`.

## 1. Команды и exit codes (текущие bytes)

| # | Команда | Exit | Результат | Лог |
|---|---|---:|---|---|
| 1 | `DSHR_NODE=$(command -v node) cargo test -p dshr-server -p dshr-kernels -p dshr-agent` | 0 | 267 passed, 0 failed | [auto/cargo-test-server-kernels-agent.log](../reports/2026-12-21-final-verification/auto/cargo-test-server-kernels-agent.log) |
| 2 | `cargo test -p dshr-office` | 0 | 35 passed, 0 failed | [auto/cargo-test-office.log](../reports/2026-12-21-final-verification/auto/cargo-test-office.log) |
| 3 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | Finished dev profile | [auto/cargo-check-desktop.log](../reports/2026-12-21-final-verification/auto/cargo-check-desktop.log) |
| 4 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **352/352 PASS** (I1 61, I2 56) | [auto/web-e2e.log](../reports/2026-12-21-final-verification/auto/web-e2e.log) |
| 5 | `python3 scripts/check-doc-pairs.py` | 0 | 142 pairs до добавления этого отчёта; 143 после (exit 0) | [auto/check-doc-pairs.log](../reports/2026-12-21-final-verification/auto/check-doc-pairs.log) |
| 6 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 40 vendored (38 из 74 ui), 36 decisions, 40 provenance | [auto/check-vendor-inventory.log](../reports/2026-12-21-final-verification/auto/check-vendor-inventory.log) |
| 7 | `sh scripts/check-runtime-assets.sh` | 0 | LICENSE: OK; vendor inventory clean | [auto/check-runtime-assets.log](../reports/2026-12-21-final-verification/auto/check-runtime-assets.log) |
| 8 | `node scripts/vendor-ui-smoke.mjs` | 0 | 356 exports, 48 module registrations, 38 packages, 24 feature, 33 stylesheets | [auto/vendor-ui-smoke.log](../reports/2026-12-21-final-verification/auto/vendor-ui-smoke.log) |
| 9 | `node --check` next.js / file-sidebar.js / commands.js / input-trigger.js / bootstrap.js | 0 | все 5 — OK | [auto/node-check.log](../reports/2026-12-21-final-verification/auto/node-check.log) |
| 10 | `python3 docs/reports/2026-12-20-parity-verification/policy_probe.py /tmp/v1home /tmp/v1fixture …` | 0 | 6/6 сценариев на текущем бинаре | [auto/policy/policy-probe.json](../reports/2026-12-21-final-verification/auto/policy/policy-probe.json) |
| 11 | `python3 docs/reports/2026-12-20-parity-verification/round2/handoff_probe.py` | 0 | F1 handoff PASS на текущем бинаре | [auto/handoff-probe.json](../reports/2026-12-21-final-verification/auto/handoff-probe.json) |
| 12 | `python3 docs/reports/2026-12-21-final-verification/symlink_probe.py` | 0 | symlink notSymlink PASS на текущем бинаре | [auto/symlink-probe.json](../reports/2026-12-21-final-verification/auto/symlink-probe.json) |

Полный журнал exit codes — [auto/commands.log](../reports/2026-12-21-final-verification/auto/commands.log).
**Замечание по окружению:** e2e запускался с `DSHR_RUNTIME_AUTO=0` — это
документированный в t14/t15 обход средового stall автозагрузки node runtime с
nodejs.org; без него сервер может не подняться по причинам сети, не связанным с
кодом. На текущих bytes с `DSHR_RUNTIME_AUTO=0` — 352/352.

## 2. Детали автоматических наборов

- **267 passed** в объединённом прогоне: `dshr-server` 213 (18 интеграционных тест-бинарей + unit; включая
  `workspace_files` 11, `slash_commands` 10, `fs_api` unit 3), `dshr-agent` 46
  (approval/Full access), `dshr-kernels` 8 (mode matrix/hard guards). Ключевые
  тесты I3 присутствуют: `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access`,
  `full_access_preserves_hard_guards_for_unknown_tools`;
  `read_only_access_denies_unknown_and_mcp_tools`; kernels
  `mode_matrix_for_unknown_and_mcp_tools`. 0 failed.
- **cargo test -p dshr-office** — 35 passed: включая zip-bomb/preflight и
  preview-модели (t14/t15); 0 failed.
- **web-e2e 352/352**, 0 `FAIL`: I1 61 проверка (включая 6 logic self-checks,
  symlink, Escape, 4 shortcut) и I2 56 проверок (включая attachments en+ru,
  data-driven `foo`, notices/errors, feedback store, plan chip effect, ru locale).
  Последняя строка — `web-e2e: 352/352 checks passed`.
- **Статические гейты:** `check-doc-pairs` exit 0 — 142 пары на момент прогона
  (после добавления этой пары — 143, повторный прогон exit 0);
  `check-vendor-inventory` — clean: 40 vendored, 38 из 74 reference ui,
  36 owner decisions, 40 provenance; `check-runtime-assets` — LICENSE OK +
  vendor clean; `vendor-ui-smoke` — 356 exports, 48 module registrations,
  38 vendored packages (24 feature), 33 stylesheets; `node --check` 5/5 OK.

## 3. UI-паритеты после апгрейда вендора и store-shim

### 3.1. Что изменил INT (проверяемая ревизия)

- 38 `dsh-client-ui-*` обновлены до npm `0.3.0-rc.4`; `@deepseek-ai/cordis` →
  `4.2.1` (`crates/server/assets/vendor/decisions.json` note: «38 vendored
  dsh-client-ui-* bundles moved to npm 0.3.0-rc.4; @deepseek-ai/cordis moved to
  4.2.1; reference list 67 -> 74 packages»); reference-список — 74 ui-пакета
  (`reference-ui-packages.txt`, 74 строки `@deepseek-ai/dsh-client-ui-*`).
- Store-shim `crates/server/assets/runtime/bootstrap.js` теперь поддерживает
  `persist` (`{name}`/`{key}`/string) через `window.__DSHR_STORAGE__` или
  `window.localStorage`: `persistKeyOf`, `storeStorage()`, запись с задержкой
  120 мс. Vendored `ui-layout/client.js` содержит
  `persist:{name:LAYOUT_WIDTHS_STORAGE_KEY}` и ключ `dsh.layout.widths` — локальный
  патч ui-layout снят, ширины сохраняет штатный пакет.
- `readApiError` сохраняет `error.kind` (symlink → `notSymlink`); `file-sidebar.js`
  и `web-e2e.py` обновлены; `next.js` — 00:18:07 (до сборки бинаря 01:22:31).

### 3.2. I1 — правая панель/форматы (свежий e2e, текущие bytes)

Все ниже — `PASS` в `auto/web-e2e.log` (I1 61/61):

- форматы: `Markdown renders semantically … not as plain text`, `Code … line
  numbers, language label, syntax highlighting, copy and wrap`, `PNG opens as an
  image`, `SVG`, `CSV opens as a spreadsheet table`, `TSV`, `HTML renders in a
  fully sandboxed srcdoc iframe`, `DOCX renders its document text`, `XLSX renders
  worksheet tabs`, `PPTX`, `PDF renders through the native page viewer`,
  unsupported zip, NUL not-text, missing not-found;
- панель/вкладки: expand/guide, file tree click, dedupe, replaceTab, fullscreen
  into/back, narrow <768px fullscreen, close/last-tab collapse, guide no close,
  per-session isolation, reload restore, `dsh.sidebar-right.v1.<sessionId>`;
- ошибки/edge: not-regular-file, outside-workspace, symlink notSymlink;
- новые/сохранённые после INT: `A workspace directory shows the files-page
  handoff without Retry`, `directory handoff opens the files page rooted at that
  folder`, `a symlink file shows the notSymlink text with not-regular-file and no
  files handoff`, `a directory outside the workspace is an explanation with
  neither Retry nor handoff`.

### 3.3. I2 — «/»-меню (свежий e2e, текущие bytes)

I2 56/56 PASS. Ключевые метки: `typing / opens Add then Commands with the eight
DSH rows in order`, `typing after / filters to Model`, `/per filters to
Permission`, `an unmatched query yields an empty list`, `ArrowDown moves the
highlight`, `ArrowUp moves the highlight back`, `Escape closes the menu without
changing the draft and returns focus`, `Tab accepts the highlighted row and the
popup focuses its search input`, `Shift+Tab closes the model popup without
selecting`, `/model opens popupSelect…`, `choosing a model changes the session
model, clears the draft`, `/permission opens the preset popup`, `mousedown on
Compact executes the host command`, `Enter on /export executes…`, `picking Goal
/ Plan / Feedback / File`, `the composer + button opens the same menu`, `no
command line entered the session transcript as a user message`, `ru locale renders
… with the reference labels, aliases and icons`, attachments ru/en refusals,
data-driven `foo`, notices/errors, feedback store, plan chip effect.

### 3.4. Full access / unknown / MCP (текущие bytes)

- `cargo test` (agent 46 + kernels 8) на текущих bytes — зелёные (см. §2).
- Свежий e2e на текущих bytes: `official Full access sends acknowledge:
  full-access and is audited`, `persistent session banner shows the active Full
  access consequences`, `Full access permission and its banner persist across
  reload`, `Full access stays effective in Plan mode…`, `returning to Coding
  keeps Full access…`, `leaving Full access is audited…`, `approval dialog is
  shown for bash`, `Allow button resolves the approval`.
- Независимый `policy_probe.py` (cassette через текущий `target/debug/dshr`,
  реальный MCP по копии `/tmp/v1home`), 6/6:
  * FA-01 Full access + `mcp__atlassian-internal__jira_search_jql` → `tool_start`,
    `tool_end`, `done`, **0 approval**, `is_error=false`, ответ 218 байт;
  * FA-02 Full access + `definitely_unknown_r2_tool` → **0 approval**,
    `is_error=true`, `invalid arguments: unknown tool 'definitely_unknown_r2_tool'`;
  * FA-03 Full access + `bash` → 0 approval, 33 байта;
  * FA-06 Workspace write + тот же MCP → 1 approval event, результата нет до
    cancel; FA-08 Workspace write + bash → 1 approval event, cancel;
  * FA-09 Read-only + тот же MCP → 0 approval, `is_error=true`, `denied:
    read-only access does not allow mcp__atlassian-internal__jira_search_jql tools`.
  JSON: `auto/policy/policy-probe.json`; лог `auto/policy/policy-probe.log`.

## 4. Symlink-фикс, persistent widths, F1 handoff — независимо на текущих bytes

- **Symlink `notSymlink`-фикс.** Свежий e2e: `I1: a symlink file shows the
  notSymlink text with not-regular-file and no files handoff` — PASS (symlink
  `preview/link-to-readme.md`). Независимый `symlink_probe.py` на текущем
  бинаре: обычный `r2/notes.md` открывается как Markdown; финальный symlink
  `r2/link-to-notes.md → notes.md` даёт
  `{code:"workspace-file/not-regular-file", openFiles:false, retry:false,
  text:"Это символическая ссылка; ссылки не открываются как файлы. Откройте
  файлы рабочей папки."}`. Скриншот:
  [screens/symlink-state.png](../reports/2026-12-21-final-verification/screens/symlink-state.png);
  JSON: `auto/symlink-probe.json`. Никакого handoff/Retry для symlink нет.
- **Persistent widths.** Свежий e2e: `I1: dragging the rightbar handle persists
  widths in dsh.layout.widths` — PASS; `I1: reload restores the persisted rightbar
  width (dsh.layout.widths)` — PASS; `the second Session persists under its own
  key without leaking into the first` — PASS. Код: vendored `ui-layout/client.js`
  `persist:{name:LAYOUT_WIDTHS_STORAGE_KEY}` + `dsh.layout.widths`; store-shim
  `bootstrap.js` пишет persist-ключи в `localStorage` (или
  `window.__DSHR_STORAGE__`). Ширины снова сохраняет штатный пакет, без
  локального патча.
- **F1 handoff (t12) после INT.** `handoff_probe.py` перезапущен на текущем
  бинаре: `directory_state` = `workspace-file/not-regular-file, openFiles:true,
  retry:false`; клик по `data-document-open-files` → `handoff_state` =
  `root:/tmp/v1fixture/r2, activeKind:files, entries:[a,b,errors,img,office,
  special,archive.zip,data.csv,markdown-full.md,notes.md,page.html,sample.pdf]`;
  `/tmp/v1-outside-r2` → `outside-workspace, openFiles:false, retry:false`.
  JSON: `auto/handoff-probe.json`; лог: `auto/handoff-probe.log`.

## 5. Кросс-платформа и границы

- Linux Lima (раунд 1, t13/t14): `cargo test -p dshr-kernels -p dshr-agent`
  46+8 passed, native exit 0; `cargo test -p dshr-server` частично (все
  завершившиеся бинари ok); Windows: `cargo check --target x86_64-pc-windows-gnu`
  exit 0, zigbuild release exit 0, `dshr.exe` в Windows 11 VM — `--version
  0.3.0`, `serve --safe-mode`, `/v1/tools` 29 — эти логи остаются в
  `docs/reports/2026-12-20-parity-verification/auto/`.
- INT изменил общие JS/vendor-ассеты, bootstrap-shim, docs и dist; заявленных
  платформо-специфичных изменений кода нет. Свежие гейты V2 выполнены на macOS
  (server/kernels/agent/office/desktop check/web-e2e/static). Для Linux/Windows
  новых прогонов в этом раунде не делалось; их доказательства — логи t13/t14
  (тот же общий JS/ассет; изменившийся код — общий, не `cfg`-ветки).
- **Границы:** ручное CUA-прощёлкивание в V2 не повторялось (9 CUA-снимков
  раунда 1 относятся к более старой ревизии вендорных ассетов и здесь не
  используются как доказательство текущих bytes). Текущие bytes подтверждены
  свежими e2e (352), policy probe (6), handoff/symlink probe и cargo-тестами.
  `DSHR_RUNTIME_AUTO=0` — обход средового stall autoload node runtime
  (задокументировано t14/t15); без него возможен «server did not become healthy»
  по сетевым причинам, не из-за кода. P2-отклонения (newFilePreview, workspace
  search, scripted HTML, split/float, tab context menu) и B-07 partial (/goal
  unsupported) сохраняются как задокументированные в R1/matrix.

## 6. Findings

**Открытых findings нет.** Все гейты и независимые пробы на текущих bytes —
PASS; регрессий от INT не обнаружено. Найденные ранее F1 (t12) и F1–F5
(t14/t16) закрыты и перепроверены на текущем бинаре (handoff/symlink/policy
probe + свежий e2e).

## 7. Воспроизведение

```sh
cd /Users/maksim/DeepSeekHarnessRust
DSHR_NODE=$(command -v node) cargo test -p dshr-server -p dshr-kernels -p dshr-agent
cargo test -p dshr-office
cargo check --manifest-path crates/desktop/Cargo.toml --locked
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr
python3 scripts/check-doc-pairs.py
python3 scripts/check-vendor-inventory.py
sh scripts/check-runtime-assets.sh
node scripts/vendor-ui-smoke.mjs
node --check crates/server/assets/next/next.js
node --check crates/server/assets/next/file-sidebar.js
node --check crates/server/assets/next/commands.js
node --check crates/server/assets/next/input-trigger.js
node --check crates/server/assets/runtime/bootstrap.js
```
