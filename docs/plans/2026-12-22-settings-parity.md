Русский | [English](2026-12-22-settings-parity.en.md)

# I1 — Паритет вкладки «Настройки» с DSH 0.3.0-rc.4 (t2)

Русский | [English](2026-12-22-settings-parity.en.md)

Статус: реализация завершена, все команды проверки зелёные.

## Результат

Самодельная панель General/Models/Quality/Search в официальном React-shell
(`/`) заменена официальной оболочкой **ui-settings-general**. Пакет
вендорен без изменений из npm-тарба (`@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4`,
MIT; атрибуция в `docs/ATTRIBUTION.md` и
`crates/server/assets/vendor/ui-settings-general/README.dshr.md` с upstream
`LICENSE`).

Оболочка монтирует модалку через официальный slot-ledger:

* **General** — официальные строки из official-пакетов (`Appearance`,
  `Font size` + шрифты, `Work details`, `When to Collapse Work Details`,
  `Replies After Collapse`, `Show coding view`, `Performance & usage`,
  `Send behavior while busy`, `Keyboard shortcuts`, `Current version`) и
  строки Dark Harness в том же ledger: `Language` (8 языков), `Default session
  permission`, `Personalized recommendations`, `Enable new file preview`,
  `Upload session log when using the official model API`.
* **Models** — список провайдеров (Account, DeepSeek API, все установленные
  адаптеры каталога, третьи профили), маска API-ключа / Show / Replace /
  Clear (staged), строки моделей (id, имя, context window, max tokens,
  Text/Image, Use), Add model, Restore defaults, Base URL, Retry policy
  (inherited / transient / all, max retries, коды, initial/max delay, jitter),
  Fetch available models, Add custom provider, Delete с подтверждением.
  Используются существующие Host API провайдеров/ключей
  (`/v1/config/providers*`, `/v1/credentials/*`, `/v1/config/model`), поэтому
  живой провайдер, `models.yaml` и `credentials.json` остаются единственным
  источником правды. Ключи write-only; на страницу попадает только masked
  preview.
* **Agent presets** — реальные `coding`, `plan`, `question`, `orchestration`
  TurnPreset'ы Host: бейдж Default, Set as default (пишет
  `agent-preset-registry.selectedDefault` и `ui.default_preset`), read-only
  диалог конфигурации, закрытие по Escape.
* **Account** — условная секция: при отсутствии настоящего account
  credential/service `settings.section account` не регистрируется (скрыт при
  загрузке и после sign-out). Локальная credential-страница удалена; OAuth,
  баланс и пополнение Host не предоставляет.
* **Remote connection** — вкладка только для Web (на Desktop не
  регистрируется): реальный Host API `/v1/remote-connection/*`, QR login
  (Create/Regenerate/Cancel, countdown, expiry, login link с fragment secret),
  Pairing requests Approve/Deny, Device management (status, last sign-in,
  Sign out с confirm, Reload) и сохранение устройств.
* **Plugins page** (не `settings.section`) — вкладки Installed/Discover и
  список **Built-in plugin settings** в официальном порядке: **Subagent**
  (лимиты + выбор моделей), **Web search and fetch** (провайдеры, результатов
  на запрос, максимум поисков, billing, legacy key/base URL), **Agent loop**
  (параллельные вызовы), **Shell** (таймаут, лимит вывода). Страницы
  появляются только когда Host отдаёт их namespace; Save/Reset/валидация/
  конфликт — настоящие.

Официальная оболочка даёт модалку 824×800, nav 212 px, адаптивную
полноэкранную полосу, Escape/фокус, connection chrome, section factory,
portal и словари 8 языков. Строки `ui-chat`, `ui-theme`, `ui-conversation`,
`ui-shortcuts` — официальные React-компоненты. Страницы, написанные Dark
Harness, имеют английскую и русскую копии и откатываются к английской для
остальных шести локалей; официальный chrome оболочки и строки имеют все
восемь официальных словарей.

## Документ настроек Host (I1-11)

`crates/server/src/host_settings.rs` добавляет один JSON-документ
(`<home>/settings.json`, режим 0600):

```json
{"revision": 3,
 "namespaces": {"ui-theme": {"revision": 2, "user": {"preference": "dark"}}}}
```

Итоговое значение = defaults → user layer. У каждого namespace монотонная
ревизия; устаревший `expectedRevision` получает
`409 {"error":"settings/conflict","revision":N}`, сохранённое значение не
меняется. Read-only home отвечает `403 settings/read-only` и `writable:false`;
браузер отключает запись по этому флагу.

| Endpoint | Смысл |
|---|---|
| `GET /v1/settings/describe` | `{writable, hasDocument, namespaces:[{ns, schema, value, base, user, revision, applies:"live", secrets:[]}]}` |
| `POST /v1/settings/update` | `{ns, value, expectedRevision?}` → новый view namespace |
| `POST /v1/settings/replace` | тот же контракт, что update |
| `POST /v1/settings/mutate` | `{ns, ops:[set/unset path…], expectedRevision?}` → view |
| `POST /v1/settings/open-document` | только loopback; открывает документ Host |

Успешная запись транслирует `settings/document-updated` в провайдер-фид
(`/v1/config/providers/events`, SSE-событие `settings`). Браузерный адаптер
`configForms` теперь настоящий: `get(ns)` возвращает
`{status, value, base, user, revision, writable}` с `set/unset/mutate`, общий
`settings.describe`-mirror, `whileServed` и
`developerTools.enabled/setEnabled`; обновляется по SSE, фокусу окна и после
отказанной записи. Старые заглушки форм удалены.

Проекции в runtime (t16): `agent-loop.maxParallelToolCalls` читается на каждом
ходе и ограничивает число одновременно выполняемых parallel-safe read-only
tool calls (`AgentConfig.max_parallel_tools`); `permission.defaultPreset`
использует официальные id и становится access каждой новой сессии;
`subagent.maxDepth`, `maxActiveSubagents` и
`subagent-model-selection-settings.enabled/allowedModels` проверяются в
`ServerSubagentRunner` при делегировании; `agent-preset-registry.selectedDefault`
управляет default/гейтингом ростера. Namespace'ы `web*`, `bash-sandbox`,
`pwsh-sandbox`, `session-log-deepseek` остаются реально сохраняемыми
настройками Host для своих строк/страниц и явно не заявляются как runtime
side-effects; `ui-chat.linkOpening` потребляется официальным ui-chat (вкладка
browser), `ui-settings.enabled` — гейтингом PTC/Minimal.

Язык: `POST /v1/config/ui` теперь принимает восемь официальных локалей
(`en, zh, ja, es, fr, de, ru, pt`; региональный тег сводится к базовому).
`ui.language` остаётся единственным сохраняемым источником правды;
`document.documentElement.lang` и все смонтированные официальные/кастомные
строки переключаются сразу, без reload.

## Явно не поддерживается этим Host (не фейковые заглушки)

* Баланс аккаунта, бонусы пополнения, ссылки Usage/Top up, браузерный
  OAuth-вход: account Remote отсутствует, поэтому секция Account не
  регистрируется.
* Импорт чатов DeepSeek: плагин/namespace импорта не отдаётся, поэтому строка
  не регистрируется (как и условная регистрация в оригинале).
* Desktop-only Update channel: показывается только в Desktop-оболочке (`desktop=1`/Tauri); в Web отсутствует.
* Протоколы `openai-responses` / Gemini: форма Add provider предлагает
  варианты и передаёт их Host; адаптеры не реализованы, Host возвращает
  типизированную ошибку (маршрутизируются OpenAI Chat Completions и
  Anthropic Messages).

## Файлы

* `crates/server/assets/vendor/ui-settings-general/` — вендоренный
  официальный пакет (`client.js`, `LICENSE`, `README.dshr.md`, `checksums.txt`).
* `crates/server/assets/next/settings-panels.js` — Models, Agent presets,
  Remote connection (Web) и остальные строки General, зарегистрированные
  через официальные слоты `settings.section` / `settings.general*`; страницы
  встроенных плагинов.
* `crates/server/assets/next/next.js` — монитирование ui-settings-general,
  настоящие host-backed `configForms`/`remote.settings`, открытие из toolbar
  и hash, вкладки Plugins + built-in settings, 8-языковая обработка; старый
  код урезанной панели Settings удалён.
* `crates/server/src/host_settings.rs` — единый документ настроек и HTTP API;
  маршруты в `lib.rs`; `next_shell.rs` отдаёт новый скрипт страницы.
* `crates/server/src/settings_api.rs` — валидация восьми локалей.
* `crates/server/tests/http.rs`, `crates/server/tests/ui_config.rs` —
  контрактные тесты describe/mutate/update/conflict/read-only/проекций/локалей.
* `scripts/web-e2e.py` — новое покрытие Settings на официальной оболочке.
* `docs/ATTRIBUTION*.md`, `crates/server/assets/vendor/ui-settings-general/{LICENSE,README.dshr.md,checksums.txt}`
  — происхождение и лицензии. Корневые THIRD_PARTY_NOTICES и vendor-реестр
  намеренно не менялись: они вне inScope этого контракта.

## Проверка

| Команда | Результат |
|---|---|
| `cargo test -p dshr-server` | **passed** — 237 теста, 0 failed |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | **passed** |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | **passed** — 490/490 проверок |
| `python3 scripts/check-vendor-inventory.py` | **passed** — 40 vendored, 36 decisions, clean |

E2E покрывает: открытие Settings из toolbar и `#settings`, геометрию
824×800 / 212 px, все пять официальных секций навигации и кликабельность
каждой страницы, все строки General, отсутствие старой JSON-панели, живое
переключение 8 языков и после reload, representative save (action cards,
permission, new file preview, session log) с сохранением после reload из
Host snapshot, 409 conflict + типизированная 400 ошибка, Plugins
Installed/Discover и четыре встроенные страницы по порядку, Agent loop
Save → `config.yaml` → reload → Reset to default → ошибка невалидного числа,
плюс все прежние legacy `cargo`/desktop и web-e2e проверки.

## Repair round 2 (t12)

- **Desktop Settings…/tray:** `show_settings` и `open_app_settings` навигируют основной
  official-shell webview на `?token=…&desktop=1#settings`; tray «Settings…» вызывает
  `open_app_settings`; рукописный `crates/desktop/ui/settings.html` удалён, при
  отсутствии сервера показывается recovery-окно. Desktop-only строка Update channel
  (`update_state`/`save_update_channel_form`) и `desktop=1`-вариант проверены e2e и
  unit-тестом `desktop_settings_entry_routes_to_the_official_shell`.
- **Account:** удалён безусловный локальный Account; при отсутствии настоящего
  account credential/service `settings.section account` не регистрируется (скрыт
  при загрузке и после sign-out).
- **Remote connection (Web only):** добавлен реальный Host API
  `/v1/remote-connection/{state,qr,qr/cancel,request,pairing/decide,devices/{id}}`
  и UI QR (Create/Regenerate/Cancel, countdown, expiry, SVG-код и login link),
  Pairing requests (Approve/Deny), Device management (current first, status,
  last sign-in, Sign out с confirm, Reload). Устройства хранятся в
  `<home>/remote-connection.json`; ticket одноразовый, с fragment secret.
  На Desktop секция не регистрируется.
- **Agent presets:** Host API `/v1/agent-presets/{list,read,composed,select,creator}`;
  ростер — реальный `TurnPreset`-реестр плюс PTC/Minimal, скрытые при Show coding
  view OFF (сброс PTC/Minimal default на Coding). UI: built-in/custom группы,
  default, Creator (создаёт реальную новую сессию Creator с orchestration preset),
  View configuration показывает настоящую read-only YAML (role, systemPrompt,
  allowedTools, turnPreset, default) из Host.
- **Models:** редактор Reasoning levels (`reasoning_efforts`), drag-order
  (`draggable` + ↑/↓, сохраняется в `models.yaml`), вкладка Third-party model
  provider (каталог Host: OpenAI/RouterAI/OpenAI-compatible, реальный профиль и
  ключ) и варианты протоколов OpenAI Responses / Gemini API (Host возвращает
  типизированную ошибку неподдерживаемого протокола — адаптеров пока нет).
- **Attribution:** пакет возвращён в `crates/server/assets/vendor/ui-settings-general/`;
  `decisions.json` содержит vendored provenance (tarball sha256/integrity),
  `THIRD_PARTY_NOTICES.md`/`.en.md` — строку пакета и раздел provenance
  (version/tag/commit/path, MIT); `check-vendor-inventory.py` clean
  (41 vendored, 35 decisions, 41 provenance).
- **Документация:** switcher'ы в строке 1 всех пар, EN-зеркало
  `2026-12-22-settings-implementation.en.md`, исправлены кириллица и fences в EN;
  `python3 scripts/check-doc-pairs.py` — 0 проблем.

## Repair round 3 (t14)

- **Desktop Update channel completed:** custom row now mirrors the official Desktop
  channel flow — **Stable**, **Development** (beta) and **Nightly**; Nightly is
  hidden until unlocked by five clicks on the row title; the unlock opens a
  warning confirmation and persists in `<home>/desktop-update-nightly-unlocked`.
  Every channel change opens a confirmation dialog (Cancel keeps the current
  channel and writes nothing); confirm shows a spinner, invokes the Tauri
  `save_update_channel_form` (or the Desktop-shell Host endpoints
  `/v1/desktop/channel|unlock-nightly`), settles against the real status and shows
  the toast `Update channel changed`. Desktop Rust (`updates.rs`, `main.rs`)
  gained `UpdateChannel::Nightly`, `nightly_unlocked`/`unlock_nightly`, the
  `unlock_nightly_channel` command, Nightly release parsing and locked-channel
  refusal; `UpdateStatus.unlocked` is surfaced. Server `GET /v1/desktop/update`
  returns `unlocked` and nightly channel; POST channel/unlock-nightly persist the
  same files. Desktop unit test `nightly_channel_requires_unlock_and_persists`,
  server contract test `desktop_update_channel_nightly_requires_unlock_and_persists`
  and e2e cover change, cancel, spinner/toast, unlock confirm/cancel, persisted
  reload and switching back to Stable.
- **Custom group visible:** Agent presets always renders the **Custom** group even
  when the Host has no user presets (empty message), and **Creator** moved inside
  that group alongside it (no standalone block outside groups). E2E asserts the
  visible Custom group, its empty marker and Creator inside it (not only builtin
  + Creator).

## Repair round 4 (t16)

- **Link opening row:** `file-sidebar.js` registers the official `browser`
  tab type (`sidebarRightTabs`) and renders a real browser tab (URL bar +
  sandboxed iframe); this activates the official `ui-chat` `link-opening` row
  (In-App Sidebar / Default Browser), persisted in `ui-chat.linkOpening` and
  covered by e2e through both values and reloads.
- **DeepSeek chat import:** new Host module `chat_import.rs` with real
  `deepseek-chat-import` namespace, `/v1/deepseek-chat-import/{limits,upload,account}`:
  decodes deepseek_data ZIP (manifest v3, chat_session_index.json,
  chat_sessions envelopes), imports conversation branches as Sessions with
  title/messages, reports imported/skipped counts and structured errors. The
  General → Data management row (order 92) opens a dialog with From account /
  Upload ZIP, Import into workspace, file picker, progress, result and error;
  the row disappears when the namespace is not served (disabled).
- **Permission default:** fresh-home `permission.defaultPreset` is the official
  `workspace-write`; new sessions persist that access (read-only server still
  clamps to read_only). e2e creates a session under read-only, verifies its
  permission, restores workspace-write; server test covers fresh-home value and
  the new-session effect.
- **Subagent models:** Subagent page now loads `/v1/config/providers` and shows
  a catalog-backed multi-select (loading/retry/error, saved-but-unavailable
  section, validation, default model restricted to allowed), saves the subagent
  limits and model namespace independently with per-namespace errors, and e2e
  covers selection, reload persistence, unavailable saved model removal.
- **Runtime enforcement:** `tools.max_parallel` → `AgentConfig.max_parallel_tools`
  chunks parallel-safe read-only tool execution (`run_read_only_batch`);
  permission default applied at session creation; `subagent.maxDepth`,
  `maxActiveSubagents`, enabled/allowedModels enforced in `ServerSubagentRunner`.
  The remaining namespaces are documented as stored settings without runtime
  claims.
- **Models draft retention:** ProviderEditor is keyed by provider id (no remount
  across revision refreshes); clean drafts merge external values, dirty drafts
  keep their fields, 409 triggers a providers refresh and the same draft applies
  successfully on retry. e2e covers a two-client conflict after an external
  revision bump.
- **Creator task start:** roster/gating now uses Standard, Chat, PTC, Minimal
  (PTC/Minimal require Show coding view), with Creator in the Custom group;
  `/v1/agent-presets/creator` creates the Creator session with orchestration
  preset and submits the initial turn via `start_turn`; e2e asserts turn_start +
  user_message in the journal.
- **Add-provider discovery:** Custom tab of AddProviderForm now has a real
  discovery flow using `/v1/config/providers/discover` (persists the credential
  reference first, loads models, checkbox picker with Add selected, remove,
  empty/error states), and the discovered models are sent on create; e2e covers
  the discovery path and creates/cleans a real provider.
