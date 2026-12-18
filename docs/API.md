Русский | [English](API.en.md)

# HTTP API

`dshr serve` поднимает HTTP/SSE-сервер и встроенный Web UI на одном порту.

```sh
dshr serve --bind 127.0.0.1 --port 55678
# token печатается при старте; можно задать DSHR_API_TOKEN
```

Аутентификация — `Authorization: Bearer <token>`. Для SSE допускается `?token=<token>`, потому что `EventSource` не умеет задавать заголовки. `/v1/health` публичный. Поле `language` (`ru`/`en`) отдаёт `ui.language` из
`config.yaml`: веб-UI статичен и не может прочитать конфиг сам, поэтому язык
секции Models приходит вместе с рукопожатием.

## REST

| Метод | Путь | Тело / параметры | Ответ |
|---|---|---|---|
| GET | `/v1/health` | — | `{status, version, language, desktop, credential_onboarding, default_preset, enter_to_send, permission_mode, unsafe_eval}`; `home`/`workspace`/`profile`/`license` добавляются только с валидным токеном/cookie |
| GET | `/v1/tools` | — | `{tools: [{name, description, input_schema}]}` |
| GET | `/v1/plugins/search` | `?q=` | `{packages: [{name, version, description}]}` (npm registry) |
| GET | `/v1/plugins/info` | `?name=` | npm metadata (version/description/homepage/repository) |
| GET | `/v1/plugins/catalog` | `?q=&category=&limit=` | `{packages: [{name, description, category, tags, verified}], total, categories}` |
| GET | `/v1/plugins/catalog/{name}` | — | `{package, rating, reviews: {average, count}, installed}` |
| GET | `/v1/plugins/ratings` | — | `{ratings: {name: 1..5}}` |
| POST | `/v1/plugins/rate` | `{name, rating}` | `{ok}` (сохраняет локальную оценку) |
| GET | `/v1/plugins/reviews` | `?name=` | `{average,count,reviews,federation}` или `{plugins:{name:{average,count,reviews}},federation}` — локальные + агрегированные фиды; каждый отзыв имеет `source` (`local` или URL фида), `federation` — статус источников `{url, ok, error, reviews}` |
| GET | `/v1/plugins/reviews/federation` | — | `{schema: "dshr.plugin-reviews.v1", generated_at, origin: "local", plugins: {name: {reviews: [{rating, text, at}]}}}` — read-only экспорт локальных отзывов для пиров (bearer-token) |
| POST | `/v1/plugins/review` | `{name,rating,text}` | `{ok,average,count}` (локальный отзыв ≤2000) |
| POST | `/v1/plugins/install` | `{name, approvedBuilds?}` (алиас `approved_builds`; массив — также старый `allowBuilds`) | `{ok, output, approvedBuilds, pendingBuilds}` — запускает `plugin npm add` с `--approved-build` для переданных имён и возвращает очередь build-скриптов из `<home>/cordis/build-policy.json` (bearer-token); заведомо несовместимый официальный bundle → `400 {error, package, compatible: false, reason}` |
| GET | `/v1/plugins/official` | — | `{source, runtime_version, entries:[{package, name, kind, title:{en,ru}, description, experimental, hidden, compatible, installable, installed, recommended, reason, missing, install:{packages:[{spec, name}], specs}}], recommendations:[...]}` — официальные optional/on-demand/connector bundles DSH (`kind`: `optional`/`on-demand`/`connector`) с совместимостью dshr; несовместимые C-full/хост-зависимые записи несут `compatible: false`, `reason` и `missing`, `install`: null |
| GET | `/v1/plugins/recommendations` | — | `{source, runtime_version, recommendations:[...]}` — подмножество рекомендаций DSH (shipped optional bundles и официальные connectors) с той же разметкой совместимости |
| POST | `/v1/plugins/official/install` | `{name}` | `{ok, output, package, specs, compatible}` — устанавливает совместимый официальный bundle через `plugin npm add` по spec из `install` (lifecycle-скрипты заблокированы); несовместимый → `400 {error, package, compatible: false, reason, missing}`, неизвестный → `404`, без официального install-target → `400` |
| GET | `/v1/plugins/installed` | — | `{plugins: [{name, enabled, package, version}]}` (`package`/`version` — из манифеста npm-пакета; `null` для файловых плагинов) |
| POST | `/v1/plugins/toggle` | `{name, enabled}` | `{ok, output}` (enable/disable) |
| POST | `/v1/plugins/remove` | `{name}` | `{ok, output}` |
| POST | `/v1/plugins/update` | `{name}` | `{ok, output, package?, version?}` — `plugin npm update <name>` (сохраняет alias; неизвестный плагин → 404) |
| GET | `/v1/plugins/updates` | — | `{plugins: [{name, package, installed, requirement, latest, update_available, error}]}` — `latest` берётся из registry с учётом диапазона wrapper'а (`^1.0.0` не получает 2.0.0) |
| GET | `/v1/plugin-settings` | — | `{namespaces: [{plugin, namespace: {ns, autoGenerate, schema, value, base, user, secrets, revision, applies}}]}` — дескрипторы настроек запущенных плагинов; секреты уже вырезаны sidecar'ом, `401` без токена, `501` без супервизора |
| POST | `/v1/plugin-settings` | `{plugin, ns, patch, revision?}` | `{namespace}` — правка пользовательского слоя; `409 {error, revision}` при устаревшей ревизии, `404` неизвестный плагин/пространство имён, `400` отклонённое значение |
| GET | `/v1/plugins/market/indexes` | — | `{indexes: [{url, title, description, plugin_count, insecure, error}], allow_insecure_market_indexes}` — настроенные format-1 источники (по умолчанию публичный DSH.SO `https://cdn.dsh.so/market/index.json`, если не переопределён) и статус последнего чтения; `insecure: true` — http-источник, отключённый без opt-in |
| PUT | `/v1/plugins/market/indexes` | `{indexes: [url]}` | `{ok, indexes, allow_insecure_market_indexes}` — валидирует и канонизирует источник (https по умолчанию; http только при `plugins.allow_insecure_market_indexes: true` в user-слое; `git+https://…?path=…&ref=…`, `git+ssh://git@host/…`, локальный `git+file:///…`; без credentials/fragment, без дублей) и пишет `plugins.market_indexes` в user-слой |
| GET | `/v1/plugins/market/index` | `?url=&q=&text=&category=&label=&labels=&sort=&direction=&limit=&offset=&refresh=` | `{url, title, description, metadata:{categories:{id:{title}}, labels:{id:{title}}, sortKeys:{id:{title, order}}}, total, offset, limit, nextOffset, plugins:[{name, title, description, icon, author, homepage, repository, category, labels, keywords, metadata:{category?, keywords, labels, sortKeys}, defaultVersion, versions:[{version, publishTimestamp, source, engines, spec, registry, install:{spec, registry?}, compatibility:{compatible, runtimeVersion?, requirements?, exempted?}}], installed}]}` (`url` — настроенный источник; `limit` 1..100, иначе `400`; `text`/`q` — поиск, `labels` — все через запятую, `label` — алиас одного; `sort` — `index`/`relevance`/`published`/id из `sortKeys`/`key:<id>`, `direction` — `asc`/`desc`; неизвестный id категории/метки не даёт совпадений; `defaultVersion` — старшая совместимая версия или `null`) |
| POST | `/v1/plugins/market/preview` | `{url, name, version}` | `{url, name, version, source, spec, npm_spec, registry, commit, engines, compatibility, requires_confirmation, lifecycle_scripts:{blocked_by_default, run_when_confirmed, opt_in_field, warning}, warning}` — описание точной цели установки (name/version/source/spec/registry/commit), `engines.dsh`-совместимость и предупреждение о lifecycle-скриптах; `404`, если плагин или версия не указаны в индексе; заведомо несовместимый официальный bundle → `400` с причиной |
| POST | `/v1/plugins/market/install` | `{url, name, version, confirm: true, allow_lifecycle_scripts?, approvedBuilds?}` | `{ok, output, url, name, version, source, spec, npm_spec, registry, commit, engines, compatibility, confirmed, lifecycle_scripts, approvedBuilds, pendingBuilds}` — установка любой указанной в индексе версии через `plugin npm add` (npm: `name@version`; git: `git+https://…git#commit[&path:/…]`, для npm переводится в `#commit::path:dir`; таймаут 180 с). Несовместимый `engines.dsh` или заведомо несовместимый официальный bundle → `400` с причиной; без `confirm: true` → `400`. Lifecycle-скрипты заблокированы по умолчанию; запускаются только явным `allow_lifecycle_scripts: true` (одноразово) или пакетным `approvedBuilds` из `pendingBuilds`; `pendingBuilds` возвращает очередь `<home>/cordis/build-policy.json` |
| GET | `/v1/config/model` | — | `{provider, active_provider, model, base_url, routes, note}` (`active_provider` — живой адаптер) |
| POST | `/v1/config/model` | `{provider, model, base_url?, reasoning_effort?}` | `{ok, restart_required: false, applied, active_provider, apply_error, provider, model}` (пишет user-слой `config.yaml`, 0600; ключи не принимает; reload — сразу) |
| GET | `/v1/config/quality` | — | `{revision, model, provider, max_steps, max_tokens, output_limit_chars, compaction:{threshold_tokens, keep_last_turns, max_summary_tokens}, defaults, reasoning_effort, instructions}` — эффективные значения из merged-конфига (`defaults → profile → bundles → user → patches`; явные `serve --max-steps/--max-tokens` сверху) и ревизия user-слоя |
| POST | `/v1/config/quality` | `{max_steps?, max_tokens?, output_limit_chars?, compaction_threshold_tokens?, compaction_keep_last_turns?, compaction_max_summary_tokens?, reset?, expected_revision?}` (`expected_revision` также принимается в query) | та же сводка с новым `revision` после записи в user-слой `config.yaml` (применяется со следующего хода; `reset: true` удаляет только user-переопределения; неверный диапазон → 400; устаревшая ревизия → `409` без записи) |
| GET | `/v1/config/ui` | — | `{revision, language, credential_onboarding, default_preset, enter_to_send}` — эффективные `ui.*` из merged-конфига и ревизия user-слоя |
| GET | `/v1/desktop/update` | — | `{available, channel, status}` — read-only зеркало `<home>/desktop-update-state.json` (десктопный updater; `status.phase`, `status.errorKind` — `network`/`disk`/`checksum`/`signature`/`asset`/`install`/`other`) |
| POST | `/v1/config/ui` | `{language?, credential_onboarding?, default_preset?, enter_to_send?, expected_revision?}` (`expected_revision` также принимается в query) | `{ok, revision, language, default_preset}` (язык — `en`/`ru`, preset — `plan`/`coding`/`question`/`orchestration`; пишет `config.yaml`, 0600, и ту же ревизию, что Quality; устаревшая ревизия → `409`; следующее рукопожатие/перезагрузка видит новое значение) |
| GET | `/v1/config/providers` | — | `{revision, credentials_revision, active, catalog, providers[], note}`; строка несёт `key_reference`, `key_env_fallbacks`, `missing_variable`, `credential_*` |
| GET | `/v1/config/providers/events` | `?token=` | SSE: `providers` (snapshot), `apply_error`, `resync` |
| PUT/DELETE | `/v1/config/providers/{id}` | профиль / `?expected_revision=` | `{ok, revision, applied, active_provider, apply_error}` (`409` при устаревшей ревизии) |
| PUT/DELETE | `/v1/credentials/{reference}` | `{value, expected_revision?}` / ревизия | write-only ключ; та же тройка `applied`/`active_provider`/`apply_error` |
| GET | `/v1/sessions` | — | `{sessions: SessionSummary[]}` |
| POST | `/v1/sessions` | `{title?, cwd?}` — `cwd` — абсолютный существующий путь проекта; без него workspace сервера | `{session: SessionHeader}` |
| GET | `/v1/sessions/{id}` | — | `{session, messages}` |
| PATCH | `/v1/sessions/{id}` | `{title}` (1–200 chars, без control) | `{session}` — заголовок пишется в journal header и уходит в SSE-фид сессий |
| DELETE | `/v1/sessions/{id}` | — | `204` — удаляет каталог сессии (занятая сессия → `409`); строка уходит из кэша списка и SSE-фида (`{"removed": id}`) |
| GET | `/v1/sessions/{id}/export?token=…` | — | `text/markdown` (`Content-Disposition: attachment`) — транскрипт: заголовок, метаданные, реплики, tool-вызовы/результаты (результаты обрезаны до 4000 символов), reasoning в `<details>` |
| POST | `/v1/sessions/{id}/turns` | `{prompt, preset?, access?, attachments?}` | `{accepted: true}` (при `session.auto_title` заголовок генерируется в фоне); `preset` — `plan`/`coding`/`question`/`orchestration`; `access` — `read_only`/`workspace_write`/`danger_full`/`auto_review` (решения по approvals принимает LLM-ревьюер, каждое — строка в `<home>/review-audit.jsonl`) |
| GET | `/v1/sessions/{id}/events` | SSE | поток `ServerEvent` |
| GET | `/v1/sessions/{id}/queue` | — | `{turns: [{prompt, preset?, access?, attachments?}]}` — сохранённая очередь follow-up'ов |
| PUT | `/v1/sessions/{id}/queue` | `{turns: [...]}` (≤ 20, ≤ 64 МиБ) | `{turns: n}` — атомарная запись `<session>/queue.json` (0600) |
| POST | `/v1/sessions/{id}/queue/drain` | `{}` | `{started: bool}` — запускает первый сохранённый turn через собственный HTTP-вход (`x-dshr-queued`), если сессия свободна |
| POST | `/v1/sessions/{id}/cancel` | `{}` | `{cancelled}` |
| POST | `/v1/sessions/{id}/approvals/{approval_id}` | `{approved}` | `{resolved}` |
| POST | `/v1/sessions/{id}/questions/{question_id}` | `{answer}` | `{resolved}` |

`ServerEvent` (JSON, поле `type`): `text`, `tool_start`, `tool_end`, `approval`, `review`, `question`, `queue`, `turn_started`, `done`, `cancelled`, `error`.

`attachments` элемента: `{name?, media_type, data}` (base64). До 5 штук по
8 МиБ: изображения PNG/JPEG/WebP/GIF уходят image-блоками; PDF
(`application/pdf`) извлекается в текст (сканированный PDF без текстового
слоя → `422`); текстовые файлы (`text/*`, json/xml/yaml/toml/csv и
расширения вроде `.md`/`.rs`/`.log`) инлайнятся как
`Attached file: <name>` (≤ 128 КиБ символов на файл); остальные типы → `415`.

Пример:

```sh
TOKEN=... BASE=http://127.0.0.1:55678
SID=$(curl -s -X POST $BASE/v1/sessions -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{}' | jq -r .session.id)
curl -s -X POST $BASE/v1/sessions/$SID/turns -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"prompt":"hello"}'
curl -N "$BASE/v1/sessions/$SID/events?token=$TOKEN"
```

## Internal host bridge

Внутренние endpoints для Cordis-сайдкара требуют `x-dshr-internal-token`; URL и токен публикуются в `<home>/cordis/host.json`.

| Метод | Путь | Ответ |
|---|---|---|
| GET | `/v1/internal/host-info` | сведения о профиле/workspace, пресетах, активном provider/model, Cordis-пакетах, `workspace`, `spillRoot` и `sandbox` |
| GET | `/v1/internal/session-snapshot` | `{sessions: [{id, title, created_at, cwd, model, turns, steps, llm_ms, turns_detail, usage_events, turn_outline, events, last_seq, parent_session, origin, delegation_depth, root_session}]}` — recent ≤50; `events` — редактированный журнал всех событий сессии (`seq`, DSH-подобный `type`, `at`, стабильный `turn_id`, ordinal `turn`, ограниченные `preview` ≤50/120 для user/assistant, метаданные tool/result без содержимого); `turn_outline` содержит только ограниченные preview, полные промпты/сообщения/tool-results не покидают сервер |
| GET | `/v1/internal/session-events` | SSE: `event: session` (та же запись сессии, что в снимке), `event: resync` при отставании |
| GET | `/v1/internal/agents` | `{agents, revision}` — живое дерево агентов |
| GET | `/v1/internal/jobs` | живые job-записи для host-сервиса `jobs` |

`parent_session`/`origin`/`delegation_depth` хранятся в journal header (`origin` — `subagent` для субагентских детей, `side`/`rewind` для боковых и перемотанных fork-сессий; fork-сессия ссылается на источник), `root_session` вычисляется обходом цепочки родителей. `turn_id` в событиях — стабильный `TurnId` журнала. Thread-поля доступны в `sessions`/`sessionProjections` сайдкара (см. `docs/PLUGINS.md`).

## JSON-RPC

`POST /v1/rpc` принимает JSON-RPC 2.0. Реализованы методы:

- `session.list` → `{sessions}`
- `session.get` `{id}` → `{session, messages}`
- `session.create` `{title?}` → `{session}`
- `session.events` `{id, from_seq?, to_seq?}` → `{session, events, last_seq, event_count}` — полный редактированный event-log (`seq`, `type`, `at`, `turn_id`, ordinal, preview/metadata; полные сообщения и tool-results не покидают сервер)
- `session.thread` `{id}` → `{session, root_session, parent_session, origin, delegation_depth, ancestors, children, lineage: [{session, events, last_seq}]}` — полное дерево lineage с событиями каждой сессии (`side`/`rewind` origins сохраняются)
- `session.fork` `{id, at?, origin?}` → `{session, source}` — fork до `at` включительно; `origin` — `side` или `rewind` (обычный fork без origin)
- `session.rewind` `{id, keep_turns}` → `{session, source}` — дочерняя сессия с `origin: "rewind"`, содержащая первые `keep_turns` ходов источника

Ошибки — стандартный объект `error` с кодами `-32601` (метод не найден), `-32602` (параметры), `-32000` (внутренняя ошибка); `error.message` локализован по `ui.language`, `error.data.message_key` стабилен, `error.data.fallback` — английский диагностический текст.

## Ошибки и локализация

Пользовательские тексты ошибок сервера локализованы ru/en по активному `ui.language` (как в `/v1/config/ui`) без изменения машинных кодов и `--json`:

- HTTP 4xx/5xx JSON сохраняет прежнее английское поле `error` (стабильная диагностика) и добавляет `code` (стабильный машиночитаемый код), `message_key` (стабильный ключ) и `message` (человекочитаемый текст на `ru`/`en`). Ответы, которые раньше были только статусом, получают JSON-тело с теми же полями (`http.<status>` / `auth.*`).
- Вложенные ошибки (например, `indexes[].error` в `/v1/plugins/market/indexes`) получают те же `code`/`message`/`message_key` рядом с прежним `error`.
- SSE-событие ошибки хода: `{"type":"error","code":"turn.*","message_key":"turn.*","message":"…"}` — `code`/`message_key` стабильны, `message` локализован.
- JSON-RPC: числовой `error.code` не меняется, `error.message` локализован, `error.data.message_key`/`fallback` сохраняют ключ и английский диагностический текст.
- `DshrError`/`ToolError` и `--json` CLI остаются английскими машинными форматами; локализация их не затрагивает.

## Web UI

`GET /` отдаёт Leptos CSR-приложение: список сессий, чат со стримом, карточки инструментов, approvals, панель Plugins (tools + поиск npm), переключатель темы light/dark
(localStorage, `?theme=light`) и версия сервера. Исходник — `crates/web` (trunk + wasm-bindgen), собранный `dist/` встроен в сервер. Пересборка: `cd crates/web && trunk build --release`.

| GET | `/v1/fs/dirs?path=…` | — | подкаталоги для дерева выбора папки (loopback only) |
