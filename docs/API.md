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
| GET | `/v1/health` | — | `{status, version, language, desktop, credential_onboarding, default_preset, enter_to_send, permission_mode, unsafe_eval, access}`; `access` — `{mode, full_access, unsafe_eval, unrestricted_reads, acknowledge:{danger_full}, banners:[{code, severity}]}` (контракт — в § «Доступ, ack и опасные режимы»); `home`/`workspace`/`profile`/`license` добавляются только с валидным токеном/cookie |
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
| GET | `/v1/plugins/market/index` | `?url=&q=&text=&category=&label=&labels=&sort=&direction=&limit=&offset=&refresh=` | `{url, title, description, metadata:{categories:{id:{title}}, labels:{id:{title}}, sortKeys:{id:{title, order}}}, total, offset, limit, nextOffset, dshrVersion, hostCapabilities, plugins:[{name, title, description, icon, author, homepage, repository, category, labels, keywords, metadata:{category?, keywords, labels, sortKeys}, defaultVersion, versions:[{version, publishTimestamp, source, engines, spec, registry, install:{spec, registry?}, compatibility:{status, compatible, blocking, advisory, runtimeVersion, apiProfiles, matchedProfile?, requirements?, exempted?, reason?, missing?, owner?}}], installed}]}` (`url` — настроенный источник; `limit` 1..100, иначе `400`; `text`/`q` — поиск, `labels` — все через запятую, `label` — алиас одного; `sort` — `index`/`relevance`/`published`/id из `sortKeys`/`key:<id>`, `direction` — `asc`/`desc`; неизвестный id категории/метки не даёт совпадений; `compatibility.status` — `declared-compatible`/`advisory-mismatch`/`unknown`/`capability-blocked`, `compatible` истинно только для `declared-compatible` и `null` только для `unknown`, `blocking` истинно только для `capability-blocked` (единственный блокер установки), `advisory` истинно для `advisory-mismatch`/`unknown`, `runtimeVersion` — DSH API-профиль (`0.3.0-rc.4`), а не версия продукта, `apiProfiles` — поддерживаемые DSH API-профили; `matchedProfile`/`requirements`+`exempted`/`reason`+`missing`+`owner` — по статусу; несовпадение `engines.dsh` — advisory-предупреждение и не блокирует установку; `dshrVersion` — версия продукта dshr; `hostCapabilities` — handshake `{schema: 1, host: "dshr", provided: [{id, version, owner}]}` (версии capability независимы от `dshrVersion` и DSH API-профилей); явные `versions[].capabilities` (`schema: 1`, `requires: [{id, range}]`) и legacy-overlay проверяются против `provided`: валидное отсутствующее или несовпадающее по диапазону требование даёт `capability-blocked` с `reason`/`missing`/`owner`, а невалидная/будущая декларация игнорируется; `defaultVersion` — старшая стабильная версия с `blocking != true` (advisory/unknown допустимы), иначе старшая не-blocked prerelease, иначе `null`) |
| POST | `/v1/plugins/market/preview` | `{url, name, version}` | `{url, name, version, source, spec, npm_spec, registry, commit, dshrVersion, hostCapabilities, engines, compatibility, requires_confirmation, lifecycle_scripts:{blocked_by_default, run_when_confirmed, opt_in_field, warning}, warning}` — описание точной цели установки (name/version/source/spec/registry/commit), версия продукта dshr (`dshrVersion`), `hostCapabilities` (тот же schema 1 handshake, `{schema, host, provided:[{id, version, owner}]}`), `compatibility` (`status`: `declared-compatible`/`advisory-mismatch`/`unknown`/`capability-blocked`, `blocking`, `advisory`, `runtimeVersion` = DSH API-профиль, `apiProfiles`, плюс `matchedProfile`/`requirements`+`exempted`/`reason`+`missing`+`owner`) и предупреждение о lifecycle-скриптах; `404`, если плагин или версия не указаны в индексе; preview возвращает `200` и для capability-blocked, `engines.dsh`-несовпадение — только advisory |
| POST | `/v1/plugins/market/install` | `{url, name, version, confirm: true, force?: true, allow_lifecycle_scripts?, approvedBuilds?}` | `{ok, output, url, name, version, source, spec, npm_spec, registry, commit, dshrVersion, engines, compatibility, confirmed, forced, lifecycle_scripts, approvedBuilds, pendingBuilds}` — установка любой указанной в индексе версии через `plugin npm add` (npm: `name@version`; git: `git+https://…git#commit[&path:/…]`, для npm переводится в `#commit::path:dir`; таймаут 180 с). `400` без `confirm: true`, а также при capability-блоке (`compatibility.blocking: true`, включая блок из явной декларации `dsh.capabilities`) без `force: true`; несовпадение `engines.dsh` — advisory и не блокирует; `force: true` — явный обход только capability-блока (`forced: true` в успешном ответе) и no-op для advisory/unknown/declared. Lifecycle-скрипты заблокированы по умолчанию; запускаются только явным `allow_lifecycle_scripts: true` (одноразово) или пакетным `approvedBuilds` из `pendingBuilds`; `pendingBuilds` возвращает очередь `<home>/cordis/build-policy.json` |
| GET | `/v1/config/model` | — | `{provider, active_provider, model, base_url, routes, note}` (`active_provider` — живой адаптер) |
| POST | `/v1/config/model` | `{provider, model, base_url?, reasoning_effort?}` | `{ok, restart_required: false, applied, active_provider, apply_error, provider, model}` (пишет user-слой `config.yaml`, 0600; ключи не принимает; reload — сразу) |
| GET | `/v1/config/quality` | — | `{revision, model, provider, max_steps, max_tokens, output_limit_chars, compaction:{threshold_tokens, keep_last_turns, max_summary_tokens}, defaults, reasoning_effort, instructions}` — эффективные значения из merged-конфига (`defaults → profile → bundles → user → patches`; явные `serve --max-steps/--max-tokens` сверху) и ревизия user-слоя |
| POST | `/v1/config/quality` | `{max_steps?, max_tokens?, output_limit_chars?, compaction_threshold_tokens?, compaction_keep_last_turns?, compaction_max_summary_tokens?, reset?, expected_revision?}` (`expected_revision` также принимается в query) | та же сводка с новым `revision` после записи в user-слой `config.yaml` (применяется со следующего хода; `reset: true` удаляет только user-переопределения; неверный диапазон → 400; устаревшая ревизия → `409` без записи) |
| GET | `/v1/config/ui` | — | `{revision, language, credential_onboarding, default_preset, enter_to_send}` — эффективные `ui.*` из merged-конфига и ревизия user-слоя |
| GET | `/v1/desktop/update` | — | `{available, channel, status}` — read-only зеркало `<home>/desktop-update-state.json` (десктопный updater; `status.phase`, `status.errorKind` — `network`/`disk`/`checksum`/`signature`/`asset`/`install`/`other`) |
| POST | `/v1/config/ui` | `{language?, credential_onboarding?, default_preset?, enter_to_send?, expected_revision?}` (`expected_revision` также принимается в query) | `{ok, revision, language, default_preset}` (язык — `en`/`ru`, preset — `plan`/`coding`/`question`/`orchestration`; пишет `config.yaml`, 0600, и ту же ревизию, что Quality; устаревшая ревизия → `409`; следующее рукопожатие/перезагрузка видит новое значение) |
| GET | `/v1/config/providers` | — | `{revision, credentials_revision, active, catalog, providers[], note}`; строка несёт `key_reference`, `key_env_fallbacks`, `missing_variable`, `credential_*` |
| GET | `/v1/setup` | — | `{needs_provider, ready, active, last_error, credentials_checked_at}` — состояние первого запуска без провайдера; всегда `200`; форма и коды — в § «Setup и проверка провайдера» |
| POST | `/v1/config/providers/{id}/check` | — (тело не требуется) | `200` для известного route: `{ok, provider, status, checked_at, elapsed_ms, http_status, url, models[], model_count, credential, error}`; `404 {error}` для неизвестного; статусы — в § «Setup и проверка провайдера» |
| GET | `/v1/config/providers/events` | `?token=` | SSE: `providers` (snapshot), `apply_error`, `resync` |
| PUT/DELETE | `/v1/config/providers/{id}` | профиль / `?expected_revision=` | `{ok, revision, applied, active_provider, apply_error}` (`409` при устаревшей ревизии) |
| PUT/DELETE | `/v1/credentials/{reference}` | `{value, expected_revision?}` / ревизия | write-only ключ; та же тройка `applied`/`active_provider`/`apply_error` |
| GET | `/v1/sessions` | — | `{sessions: SessionSummary[]}` |
| POST | `/v1/sessions` | `{title?, cwd?}` — `cwd` — абсолютный существующий путь проекта; без него workspace сервера | `{session: SessionHeader}` |
| GET | `/v1/sessions/{id}` | — | `{session, messages}` |
| PATCH | `/v1/sessions/{id}` | `{title}` (1–200 chars, без control) | `{session}` — заголовок пишется в journal header и уходит в SSE-фид сессий |
| DELETE | `/v1/sessions/{id}` | — | `204` — удаляет каталог сессии (занятая сессия → `409`); строка уходит из кэша списка и SSE-фида (`{"removed": id}`) |
| GET | `/v1/sessions/{id}/export?token=…` | — | `text/markdown` (`Content-Disposition: attachment`) — транскрипт: заголовок, метаданные, реплики, tool-вызовы/результаты (результаты обрезаны до 4000 символов), reasoning в `<details>` |
| GET | `/v1/sessions/{id}/permission` | — | `{preset, access}` — текущие preset/access сессии; `access` может быть `null`, пока уровень не выбран (действует режим сервера) |
| PUT | `/v1/sessions/{id}/permission` | `{preset?, access?, acknowledge?}` | `{preset, access}`; для `access: "danger_full"` обязателен `acknowledge: "full-access"`, иначе `400` без изменения состояния; ack не обходит `403` read-only сервера. Смена в/из `danger_full` пишется в `<home>/security-audit.jsonl` |
| POST | `/v1/sessions/{id}/turns` | `{prompt, preset?, access?, acknowledge?, attachments?}` | `{accepted: true}` (при `session.auto_title` заголовок генерируется в фоне); `preset` — `plan`/`coding`/`question`/`orchestration`; `access` — `read_only`/`workspace_write`/`danger_full`/`auto_review` (решения по approvals принимает LLM-ревьюер, каждое — строка в `<home>/review-audit.jsonl`); явный `access: "danger_full"` в этом запросе тоже требует `acknowledge: "full-access"` |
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

## Доступ, ack и опасные режимы

`access` принимает `read_only`, `workspace_write`, `danger_full`, `auto_review`.
Полный доступ — явный opt-out от песочницы, поэтому сервер требует
подтверждение (D-4):

- `PUT /v1/sessions/{id}/permission` с `access: "danger_full"` обязан нести
  `acknowledge: "full-access"`. Без поля или с другим значением — `400`,
  состояние сессии не меняется и аудит не пишется.
- `POST /v1/sessions/{id}/turns` с явным `access: "danger_full"` в теле требует
  тот же `acknowledge: "full-access"` — иначе эскалацию можно было бы обойти
  мимо permission-эндпоинта.
- Ack — только подтверждение выбора: read-only сервер по-прежнему отвечает
  `403` даже с правильным токеном, неизвестный preset/access — `400`,
  preset- и sandbox-ограничения не меняются.
- Каждое принятое изменение, входящее в `danger_full` или выходящее из него,
  дописывается JSON-строкой в `<home>/security-audit.jsonl` (0600 на Unix):
  `{at, event:"permission_change", surface:"server", session, from, to,
  full_access, acknowledge}`. Запуск `dshr run|serve|tui --danger` пишет
  `{at, event:"cli_full_access", surface, mode:"danger_full",
  execution:"unconfined", acknowledge:"--danger"}`. Ошибка записи логируется
  и не меняет HTTP-ответ; секреты и тела запросов в аудит не попадают.

`/v1/health` отдаёт публичный объект `access` для шелла:

```json
{
  "mode": "danger_full",
  "full_access": true,
  "unsafe_eval": false,
  "unrestricted_reads": false,
  "acknowledge": { "danger_full": "full-access" },
  "banners": [{ "code": "full_access", "severity": "danger" }]
}
```

`banners` перечисляет только активные опасные режимы сервера; коды:
`full_access` (`danger`) — режим сервера `danger_full`;
`unsafe_eval` (`warning`) — `--allow-unsafe-eval`;
`unrestricted_reads` (`warning`) — `sandbox.read_scope: unrestricted`.
`unsafe_eval` и `permission_mode` верхнего уровня сохранены для совместимости.
Текущий уровень конкретной сессии по-прежнему возвращает
`GET /v1/sessions/{id}/permission`.

CLI: `dshr run|serve|tui --danger` печатают предупреждение в stderr до запуска
инструментов. `dshr doctor --json` добавляет секцию `access` с `mode`,
`full_access`, `unsafe_eval`, `read_scope`, `unrestricted_reads`,
`unconfined_sandbox`, `native_addons`, `insecure_market_indexes` и `banners`
(опасные значения merged-конфига видны всегда); `doctor --danger` и
`doctor --allow-unsafe-eval` показывают режим с теми же флагами, ничего не
запуская.

Пример:

```sh
TOKEN=... BASE=http://127.0.0.1:55678
SID=$(curl -s -X POST $BASE/v1/sessions -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{}' | jq -r .session.id)
curl -s -X POST $BASE/v1/sessions/$SID/turns -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"prompt":"hello"}'
curl -N "$BASE/v1/sessions/$SID/events?token=$TOKEN"
```

## Setup и проверка провайдера

`dshr serve` стартует на чистом home без провайдера: пока для активного route нет пригодного ключа, живой провайдер — placeholder (`UnconfiguredProvider`), а LLM-ход завершается SSE-ошибкой `{"type":"error","code":"turn.credential_missing","message_key":"turn.credential_missing",...}`. Оба endpoint ниже требуют обычную аутентификацию (`Authorization: Bearer <token>` или loopback cookie) и без неё отвечают `401`; значения ключей не попадают в ответы, сообщения и логи.

### `GET /v1/setup`

Всегда `200`, в том числе без провайдера и без `credentials.json`:

```json
{
  "needs_provider": true,
  "ready": false,
  "active": {
    "provider": "deepseek-account",
    "model": "deepseek-flash",
    "reasoning_effort": null,
    "display_name": "DeepSeek Account",
    "protocol": "anthropic-messages",
    "base_url": "https://api.deepseek.com/anthropic",
    "unconfigured": true,
    "usable": false,
    "account": true,
    "key_reference": "DSH_DEEPSEEK_TOKEN",
    "credential_configured": false,
    "credential_source": null,
    "credential_masked": null,
    "error": null
  },
  "last_error": {
    "code": "credential_missing",
    "message": "no credential configured for provider 'deepseek-account' (set DSH_DEEPSEEK_TOKEN in the environment or save it in Settings -> Models)",
    "provider": "deepseek-account",
    "checked_at": "2026-12-18T09:00:00Z"
  },
  "credentials_checked_at": "2026-12-18T09:00:00Z"
}
```

- `needs_provider` — `true`, пока живой провайдер является placeholder'ом без пригодного credential для активного route; `ready` — `!needs_provider`. Сохранение ключа или выбор модели применяются без рестарта (live reload через `apply_settings`), удаление ключа или внешняя правка `credentials.json` возвращает `needs_provider: true`.
- `active` — активный route/model и его credential-факты: `provider`, `model`, `reasoning_effort`, `display_name`, `protocol`, `base_url` (эффективный), `unconfigured` (живой адаптер — placeholder), `usable` (credential resolvable), `account` (каталоговый account route), `key_reference`, `credential_configured`, `credential_source` (`"env"`/`"config"`/`null`), `credential_masked` (маска `credentials::mask`, например `sk-l…7890`; полное значение не отдаётся), `error` (ошибка профиля `models.yaml` или `null`). На чистом home `provider` — `deepseek-account`, `model` — `deepseek-flash`; явный `serve --provider/--model` и сохранённый `config.yaml` имеют приоритет.
- `last_error` — `null` или ошибка **активного** провайдера `{code, message, provider, checked_at}`; `code`: `credential_missing`, `auth_rejected`, `network_error`, `http_error`, `protocol_error`, `apply_failed`. Для unconfigured-активного без сохранённой ошибки синтезируется `credential_missing`. Успешный reload (`apply_settings`) очищает ошибку; ошибка check другого route не становится `last_error` активного.
- `credentials_checked_at` — RFC 3339 UTC; обновляется при старте, каждом `apply_settings` и каждом `check`.
- `message` не содержит секретов и значений ключей.

### `POST /v1/config/providers/{id}/check`

Проверяет credential одного route, запрашивая список моделей с теми же заголовками, что и адаптер. Тело запроса не требуется (`{}` игнорируется); значение ключа в запросе не передаётся. Для известного route всегда `200`, даже если проверка не прошла; неизвестный route — `404 {"error": "unknown provider route '<id>'"}`.

```json
{
  "ok": true,
  "provider": "deepseek-official",
  "status": "ok",
  "checked_at": "2026-12-18T09:02:00Z",
  "elapsed_ms": 123,
  "http_status": 200,
  "url": "https://api.deepseek.com/models",
  "models": [{"id": "deepseek-chat", "name": "deepseek-chat", "context_window": null, "max_tokens": null, "input": []}],
  "model_count": 1,
  "credential": {
    "configured": true,
    "source": "config",
    "masked": "sk-a…wxyz",
    "key_reference": "DEEPSEEK_API_KEY",
    "account": false
  },
  "error": null
}
```

- `status` (и `error.code` при неуспехе):
  - `ok` — листинг получен (`ok: true`, `error: null`).
  - `listing_unsupported` — endpoint не отдаёт список моделей (`404`/`405`/`501` по всем кандидатам); это не ошибка: `ok: true`, `error: null`, `models: []`.
  - `credential_missing` — ключ не найден; сетевой запрос не выполняется; `error.retryable: false`.
  - `auth_rejected` — `401`/`403`; `error.retryable: false`.
  - `network_error` — таймаут/DNS/соединение; `error.retryable: true`.
  - `http_error` — прочие не-2xx; `http_status` заполнен, `error.retryable: true` для `429` и `5xx`.
  - `protocol_error` — `2xx` не JSON-листинг (нет `data`/`models`); `error.retryable: false`.
- `error` — `null` при `ok: true`, иначе `{code, message, retryable}`. `message` — фиксированный текст без тела ответа провайдера и без значения ключа.
- `credential` — `{configured, source, masked, key_reference, account}`; `masked` — маска (`credentials::mask`, `""` если ключа нет); полное значение ключа не возвращается и не логируется.
- `models[]` — `{id, name, context_window, max_tokens, input}`, `model_count` — их число.
- Таймаут одного запроса — 8 с (connect — 5 с).
- Заголовки как у адаптеров: Anthropic-протокол — account token (`DSH_DEEPSEEK_TOKEN`) в `x-dsh-auth-token`, API key — в `x-api-key`, плюс `anthropic-version: 2023-06-01`; OpenAI-chat — `Authorization: Bearer <key>`. Fallback-цепочка ссылок та же, что у `provider_router`.
- URL листинга: OpenAI-chat — `{base}/models`; Anthropic — `{root}/models` и `{base}/v1/models` для base с суффиксом `/anthropic`, `{base}/models` для base с `/v1`, иначе `{base}/v1/models` и `{base}/models` (кандидаты пробуются по очереди при `404`/`405`/`501`).
- Неуспешный check активного route попадает в `last_error` в `GET /v1/setup`; успешный check активного route очищает его. Check другого route на setup не влияет.

## Internal host bridge

Внутренние endpoints для Cordis-сайдкара требуют `x-dshr-internal-token`; URL и токен публикуются в `<home>/cordis/host.json`.

| Метод | Путь | Ответ |
|---|---|---|
| GET | `/v1/internal/host-info` | сведения о профиле/workspace, пресетах, активном provider/model, Cordis-пакетах, `workspace`, `spillRoot`, `hostCapabilities` (schema 1 `{schema, host, provided:[{id, version, owner}]}`) и `sandbox` |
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
- Типизированные ошибки проверки провайдера (`POST /v1/config/providers/{id}/check`) и `/v1/setup`: `error.message` и `last_error.message` локализованы по `ui.language`; `error.code` (и `status`) прежний, `error.message_key` равен коду, `error.fallback` (и `last_error.fallback`) — английский диагностический текст. Неизвестный будущий код оставляет английский текст в `message` без утечки значения ключа.
- Вложенные ошибки в успешных ответах получают `code`/`message`/`message_key` рядом с прежним английским `error`: строки провайдеров `GET /v1/config/providers` (`providers[].error` — ошибки профиля/модели), источники федерации отзывов (`federation[].error`), ошибки проверки обновлений плагинов (`plugins[].error`).
- Ошибка применения настроек: `apply_error` локализован, `apply_error_key` — стабильный ключ, `apply_error_fallback` — прежний английский текст; SSE-событие `apply_error` несёт локализованный `error`, `message_key` и `fallback`.
- Не переводятся имена провайдеров/моделей, содержимое плагинов и каталога и произвольные ответы провайдера: локализуется серверный конверт ошибки, техническая деталь провайдера/инструмента остаётся как пришла.
- `DshrError`/`ToolError` и `--json` CLI остаются английскими машинными форматами; локализация их не затрагивает.

## Web UI

`GET /` отдаёт Leptos CSR-приложение: список сессий, чат со стримом, карточки инструментов, approvals, панель Plugins (tools + поиск npm), переключатель темы light/dark
(localStorage, `?theme=light`) и версия сервера. Исходник — `crates/web` (trunk + wasm-bindgen), собранный `dist/` встроен в сервер. Пересборка: `cd crates/web && trunk build --release`.

| GET | `/v1/fs/dirs?path=…` | — | подкаталоги для дерева выбора папки (loopback only) |
