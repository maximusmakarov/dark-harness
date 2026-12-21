Русский | [English](2026-12-21-filelink-e2e.en.md)

# I1. filelink e2e — одиночный клик по chat markdown file link открывает видимую правую панель

- **Дата:** 2026-12-21 (Europe/Moscow).
- **Задача:** t2 (I1), роль `ui-engineer` (`link-engineer`), attempt 1
  `19a3426b-d795-422f-bcbb-d63cadfca09f`.
- **Вход:** R0 ([2026-12-21-filelink-repro.md](2026-12-21-filelink-repro.md)):
  на `main` 514b7eb одиночный клик уже работает; жалоба воспроизводится только
  на старом установленном `/Applications/Dark Harness.app` (бинарь до 514b7eb:
  `openFileResource` кладёт viewer в колонку нулевой ширины и не вызывает
  `layout.openRightbar`). Уточнённый контракт t2: не искать несуществующую
  регрессию; добавить e2e, который **в реальном DOM** кликает chat markdown file
  link и проверяет **видимую** `[data-sidebar-right]` и 9/9 сценариев R0;
  продуктовый код менять только если тест выявит дефект.
- **Итог:** продуктовый код **не менялся** — новый регрессионный e2e дефекта не
  выявил (**37/37** на `target/debug/dshr`, exit 0). Добавлен только тест в
  `scripts/web-e2e.py` (+ флаг `--only-filelink` для изолированного red/green
  прогона). На старом установленном бинаре тот же тест падает: **10/37**, и все
  10 PASS — это проверки адреса вызова `openResource`; ни одна проверка видимой
  панели/строки/повтора не проходит. Root cause из R0 остаётся прежним:
  устаревшая установленная сборка; пересборку/установку делает INT (t5).
- **Обновление (t6, repair r2):** V1 нашёл F1 (toolbar перекрывал кнопки
  закрытия/полноэкранного режима) и F2 (collapse-шаг закрывал панель JS
  `.click()`). Шаг теперь проверяет `elementFromPoint(центр)` и кликает
  реальным CDP-кликом; I1-блок — **40** проверок, полный web-e2e — **392/392**.
  См. [2026-12-21-filelink-r2.md](2026-12-21-filelink-r2.md).

## 1. Что добавлено в `scripts/web-e2e.py`

Модульный блок «chat file links» (функция `run_filelink_click_e2e`) поднимает
собственный одноразовый `dshr serve` (свой `home`, `workspace`, `config.yaml`,
cassette и порт) в официальном React-shell `/` и работает через настоящий
headless Chrome/CDP:

1. Фикстуры в `workspace/filelink/`: `notes.md`, `sub/deep.md`,
   `sub/dir with space.md`, `sub/hash#q?.md`, `sub/файл.md`, `sub/lines.txt`
   (40 строк), `sub/code.rs` (40 строк). Cassette — 8 детерминированных
   ответов-ассистента с markdown-ссылками (`MARKER-REL`, `ABS`, `SPACE`, `HASH`,
   `CYR`, `LINE`, `CODE`, `CLOSE`, `REL2`).
2. `window.__nextShellContext.get('sidebarRight').openResource` оборачивается
   только для наблюдения (адрес, options, результат), плюс слушатели
   `error`/`unhandledrejection`/`console.error`.
3. Промпт уходит в `[data-composer-input]` (focus + `Input.insertText` + Enter),
   тест ждёт маркер ответа и `button[class*="fileLink"]` с нужным `innerText`.
4. Клик — **одиночный** CDP-клик мышью по центру кнопки после
   `scrollIntoView({block:'center'})`: `Input.dispatchMouseEvent` `mousePressed`
   + `mouseReleased`, `button:"left"`, `clickCount:1`. JS `.click()` не
   используется.
5. Снимок DOM после клика проверяет **видимость**: `[data-sidebar-right]` есть,
   его `getBoundingClientRect()` имеет `width>0` и `height>0`, computed
   `display/visibility` не скрывают его; `[data-document-preview-root]` имеет
   ненулевой бокс **внутри viewport** (left < innerWidth, right > 0); активная
   вкладка `[data-tab-id][aria-selected="true"]` — `data-tab-kind="file"` с
   текстом basename; `data-document-renderer` — ожидаемый; нет
   `[data-document-error]`.
6. `openResource` вызывается ровно один раз с адресом
   `dsh-resource://file/session/<sid>/<encoded absolute path>`; ожидаемый адрес
   вычисляется в Python (`_filelink_address`, независимая от страницы копия
   `encodeURIComponent`-грамматики), а не через debug-API shell. Результат
   вызова равен id активной вкладки.
7. Повторный одиночный клик по ссылке (после повторного `scrollIntoView` и
   свежего замера прямоугольника) должен вернуть тот же `data-tab-id`, не
   изменить число вкладок и снова вызвать `openResource` с тем же адресом.
8. Закрытие панели — настоящая кнопка `[data-collapse-sidebar]`; затем клик по
   `[closenotes](filelink/notes.md)` должен снова раскрыть панель и сохранить
   число file-вкладок. `Page.reload({"ignoreCache": true})` — вкладки
   восстанавливаются из `localStorage` до клика, затем `[notes2]` открывает
   `notes.md` одним кликом.
9. Во всех сценариях `errors=[]`, `consoleErrors=[]`.

## 2. Матрица сценариев (37 проверок)

Markdown-ссылки в ответе ассистента, workspace = cwd сессии.

| id | ссылка | что проверяет | fresh `target/debug` | старый установленный |
|---|---|---|---|---|
| relative | `[notes](filelink/notes.md)` | относительный путь | PASS | FAIL (панели нет) |
| absolute | `[absdeep](/…/filelink/sub/deep.md)` | абсолютный путь | PASS | FAIL |
| space-encoded | `[spenc](filelink/sub/dir%20with%20space.md)` | `%20` | PASS | FAIL |
| hash-question | `[hq](filelink/sub/hash%23q%3F.md)` | `%23`/`%3F` | PASS | FAIL |
| cyrillic | `[файл](filelink/sub/файл.md)` | кириллица | PASS | FAIL |
| line-colon | `[colon3](filelink/sub/lines.txt:3)` | `:line` → Plain text, строка 3 | PASS | FAIL |
| line-hash | `[hash5](filelink/sub/lines.txt#L5)` | `#Lline` → Plain text, строка 5 | PASS | FAIL |
| line-code | `[code7](filelink/sub/code.rs:7)` | `:line` → Code, строка 7 | PASS | FAIL |
| repeat | второй одиночный клик в каждом сценарии | тот же tab id, без дубля | PASS | FAIL |
| after-collapse-relative | `[data-collapse-sidebar]` → `[closenotes](…)` | панель снова видима, вкладки сохранены | PASS | FAIL |
| after-hard-reload-relative | `Page.reload` → `[notes2](filelink/notes.md)` | вкладки восстановлены, клик открывает | PASS | FAIL |

Для line-сценариев дополнительно: `openResource(address, {params:{line:N}})`,
`[data-line="N"]` с inline-анимацией `dshr-line-band` и непустой текст строки
(`[data-code-text]`).

## 3. Red/green

```bash
# green: свежий main-бинарь
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary target/debug/dshr --only-filelink
# → filelink-e2e: 37/37 checks passed (exit 0)

# red: старый установленный бинарь (e2256f…, до 514b7eb)
DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py \
  --binary "/Applications/Dark Harness.app/Contents/MacOS/dshr" --only-filelink
# → filelink-e2e: 10/37 checks passed (exit 1)
```

В red-прогоне PASS только 10 проверок адреса (`openResource` вызывается с верным
адресом даже в старом бинаре); каждый `sidebarPresent/sidebarVisible` — `false`,
`activeText/renderer` — `null`, поэтому все проверки видимой панели, строки и
повтора — FAIL. Это ровно симптом R0: клик отрабатывает, но пользователь не
видит файл.

Логи: [filelink-only-debug.log](../reports/2026-12-21-filelink-e2e/filelink-only-debug.log),
[filelink-only-old.log](../reports/2026-12-21-filelink-e2e/filelink-only-old.log).

## 4. Verify-прогоны

| Команда | Результат |
|---|---|
| `DSHR_NODE=$(command -v node) cargo test -p dshr-server` | exit 0; **213 passed, 0 failed** (server 213) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | exit 0; `Finished dev profile` |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | exit 0; **389/389 checks passed** (352 прежних + 37 новых) |
| `python3 scripts/web-e2e.py --binary target/debug/dshr --only-filelink` | exit 0; **37/37** |
| `python3 scripts/web-e2e.py --binary <старый installed> --only-filelink` | exit 1; **10/37** (red) |

`DSHR_NODE=$(command -v node)` для `cargo test` нужен только потому, что в этом
окружении недоступен `nodejs.org`: без него `plugins_live` ждёт 600-секундный
`curl` за pinned Node-паком (это не дефект кода; так же делали предыдущие
верификации). `DSHR_RUNTIME_AUTO=0` в web-e2e использует системный `node`.

Полный лог: [web-e2e.log](../reports/2026-12-21-filelink-e2e/web-e2e.log).

## 5. Что не менялось и почему

- Продуктовый код (`crates/server/`, `crates/web/`, `next.js`/`file-sidebar.js`,
  `parseFileAddress`/`fileAddressFor`, `ui-chat.openFile`) **не менялся**: новый
  e2e не нашёл дефекта на main 514b7eb — поведение совпадает с установленным
  DSH 0.3.0-rc.4 (сравнение в R0 §6).
- Root cause пользовательской жалобы — старый установленный бинарь; его замена
  (пересборка `dist/desktop` из 514b7eb и установка в `/Applications`) — t5 (INT).
- Поверхности `@` file mentions и ссылок в tool results на main отсутствуют
  (R0 §9) и в этот тест не входят: кликать не по чему; тест покрывает
  markdown-ссылки чата, включая ссылку в ходе после tool-call (R0 `post_tool_link`).
- Тест кросс-платформенный: Python/CDP, без OS-specific веток; адрес
  нормализуется `_filelink_address` с поддержкой POSIX/Windows-грамматики.
- Флаг `--only-filelink` запускает только этот блок (для быстрого red/green);
  полный `web-e2e.py` всегда включает его после I2 перед закрытием страницы.
