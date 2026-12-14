[Русский](API.md) | English

# HTTP API

`dshr serve` starts an HTTP/SSE server and the built-in Web UI on a single port.

```sh
dshr serve --bind 127.0.0.1 --port 55678
# token печатается при старте; можно задать DSHR_API_TOKEN
```

Authentication — `Authorization: Bearer <token>`. For SSE, `?token=<token>` is allowed because `EventSource` cannot set headers. `/v1/health` is public. The `language` field (`ru`/`en`) returns `ui.language` from `config.yaml`: the web UI is static and cannot read the config itself, so the language of the Models section arrives with the handshake.

## REST

| Method | Path | Body / params | Response |
|---|---|---|---|
| GET | `/v1/health` | — | `{status, version, language, desktop, credential_onboarding, default_preset, enter_to_send, permission_mode, unsafe_eval}`; `home`/`workspace`/`profile`/`license` are added only with a valid token/cookie |
| GET | `/v1/tools` | — | `{tools: [{name, description, input_schema}]}` |
| GET | `/v1/plugins/search` | `?q=` | `{packages: [{name, version, description}]}` (npm registry) |
| GET | `/v1/plugins/info` | `?name=` | npm metadata (version/description/homepage/repository) |
| GET | `/v1/plugins/catalog` | `?q=&category=&limit=` | `{packages: [{name, description, category, tags, verified}], total, categories}` |
| GET | `/v1/plugins/catalog/{name}` | — | `{package, rating, reviews: {average, count}, installed}` |
| GET | `/v1/plugins/ratings` | — | `{ratings: {name: 1..5}}` |
| POST | `/v1/plugins/rate` | `{name, rating}` | `{ok}` (stores the local rating) |
| GET | `/v1/plugins/reviews` | `?name=` | `{average,count,reviews}` or `{plugins:{name:{average,count,reviews}}}` |
| POST | `/v1/plugins/review` | `{name,rating,text}` | `{ok,average,count}` (local review ≤2000) |
| POST | `/v1/plugins/install` | `{name}` | `{ok, output}` — runs `plugin npm add` (bearer token) |
| GET | `/v1/plugins/installed` | — | `{plugins: [{name, enabled, package, version}]}` (`package`/`version` — from the npm package manifest; `null` for file plugins) |
| POST | `/v1/plugins/toggle` | `{name, enabled}` | `{ok, output}` (enable/disable) |
| POST | `/v1/plugins/remove` | `{name}` | `{ok, output}` |
| POST | `/v1/plugins/update` | `{name}` | `{ok, output, package?, version?}` — `plugin npm update <name>` (keeps the alias; unknown plugin → 404) |
| GET | `/v1/plugins/updates` | — | `{plugins: [{name, package, installed, requirement, latest, update_available, error}]}` — `latest` is taken from the registry considering the wrapper's range (`^1.0.0` does not get 2.0.0) |
| GET | `/v1/plugin-settings` | — | `{namespaces: [{plugin, namespace: {ns, autoGenerate, schema, value, base, user, secrets, revision, applies}}]}` — settings descriptors of running plugins; secrets are already stripped by the sidecar, `401` without a token, `501` without a supervisor |
| POST | `/v1/plugin-settings` | `{plugin, ns, patch, revision?}` | `{namespace}` — edits the user layer; `409 {error, revision}` on a stale revision, `404` unknown plugin/namespace, `400` rejected value |
| GET | `/v1/config/model` | — | `{provider, active_provider, model, base_url, routes, note}` (`active_provider` — the live adapter) |
| POST | `/v1/config/model` | `{provider, model, base_url?, reasoning_effort?}` | `{ok, restart_required: false, applied, active_provider, apply_error, provider, model}` (writes the user layer of `config.yaml`, 0600; does not accept keys; reload — immediately) |
| GET | `/v1/config/ui` | — | `{language, credential_onboarding, default_preset, enter_to_send}` (`ui.*` from the user layer) |
| GET | `/v1/desktop/update` | — | `{available, channel, status}` — read-only mirror of `<home>/desktop-update-state.json` (desktop updater; `status.phase`, `status.errorKind` — `network`/`disk`/`checksum`/`asset`/`install`/`other`) |
| POST | `/v1/config/ui` | `{language?, credential_onboarding?, default_preset?, enter_to_send?}` | `{ok, language, default_preset}` (language — `en`/`ru`, preset — `plan`/`coding`/`question`/`orchestration`; writes `config.yaml`, 0600; the next handshake/reload sees the new value) |
| GET | `/v1/config/providers` | — | `{revision, credentials_revision, active, catalog, providers[], note}`; a row carries `key_reference`, `key_env_fallbacks`, `missing_variable`, `credential_*` |
| GET | `/v1/config/providers/events` | `?token=` | SSE: `providers` (snapshot), `apply_error`, `resync` |
| PUT/DELETE | `/v1/config/providers/{id}` | profile / `?expected_revision=` | `{ok, revision, applied, active_provider, apply_error}` (`409` on a stale revision) |
| PUT/DELETE | `/v1/credentials/{reference}` | `{value, expected_revision?}` / revision | write-only key; the same trio `applied`/`active_provider`/`apply_error` |
| GET | `/v1/sessions` | — | `{sessions: SessionSummary[]}` |
| POST | `/v1/sessions` | `{title?, cwd?}` — `cwd` — an absolute existing project path; without it the server workspace | `{session: SessionHeader}` |
| GET | `/v1/sessions/{id}` | — | `{session, messages}` |
| PATCH | `/v1/sessions/{id}` | `{title}` (1–200 chars, no control) | `{session}` — the title is written to the journal header and goes to the SSE session feed |
| DELETE | `/v1/sessions/{id}` | — | `204` — deletes the session directory (busy session → `409`); the row leaves the list cache and the SSE feed (`{"removed": id}`) |
| GET | `/v1/sessions/{id}/export?token=…` | — | `text/markdown` (`Content-Disposition: attachment`) — transcript: title, metadata, messages, tool calls/results (results truncated to 4000 chars), reasoning in `<details>` |
| POST | `/v1/sessions/{id}/turns` | `{prompt, preset?, access?, attachments?}` | `{accepted: true}` (with `session.auto_title`, the title is generated in the background); `preset` — `plan`/`coding`/`question`/`orchestration`; `access` — `read_only`/`workspace_write`/`danger_full`/`auto_review` (approval decisions are made by the LLM reviewer, each one a line in `<home>/review-audit.jsonl`) |
| GET | `/v1/sessions/{id}/events` | SSE | stream of `ServerEvent` |
| GET | `/v1/sessions/{id}/queue` | — | `{turns: [{prompt, preset?, access?, attachments?}]}` — saved queue of follow-ups |
| PUT | `/v1/sessions/{id}/queue` | `{turns: [...]}` (≤ 20, ≤ 64 MiB) | `{turns: n}` — atomic write of `<session>/queue.json` (0600) |
| POST | `/v1/sessions/{id}/queue/drain` | `{}` | `{started: bool}` — starts the first saved turn through its own HTTP entry (`x-dshr-queued`) if the session is free |
| POST | `/v1/sessions/{id}/cancel` | `{}` | `{cancelled}` |
| POST | `/v1/sessions/{id}/approvals/{approval_id}` | `{approved}` | `{resolved}` |
| POST | `/v1/sessions/{id}/questions/{question_id}` | `{answer}` | `{resolved}` |

`ServerEvent` (JSON, field `type`): `text`, `tool_start`, `tool_end`, `approval`, `review`, `question`, `queue`, `turn_started`, `done`, `cancelled`, `error`.

An `attachments` element: `{name?, media_type, data}` (base64). Up to 5 items of 8 MiB: PNG/JPEG/WebP/GIF images go as image blocks; PDF (`application/pdf`) is extracted into text (a scanned PDF without a text layer → `422`); text files (`text/*`, json/xml/yaml/toml/csv and extensions such as `.md`/`.rs`/`.log`) are inlined as `Attached file: <name>` (≤ 128 KiB of characters per file); other types → `415`.

Example:

```sh
TOKEN=... BASE=http://127.0.0.1:55678
SID=$(curl -s -X POST $BASE/v1/sessions -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{}' | jq -r .session.id)
curl -s -X POST $BASE/v1/sessions/$SID/turns -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"prompt":"hello"}'
curl -N "$BASE/v1/sessions/$SID/events?token=$TOKEN"
```

## JSON-RPC

`POST /v1/rpc` accepts JSON-RPC 2.0. The following methods are implemented:

- `session.list` → `{sessions}`
- `session.get` `{id}` → `{session, messages}`
- `session.create` `{title?}` → `{session}`

Errors — the standard `error` object with codes `-32601` (method not found), `-32602` (parameters), `-32000` (internal error).

## Web UI

`GET /` serves the Leptos CSR application: session list, chat with streaming, tool cards, approvals, a Plugins panel (tools + npm search), light/dark theme switcher (localStorage, `?theme=light`) and the server version. Source — `crates/web` (trunk + wasm-bindgen), the built `dist/` is embedded into the server. Rebuild: `cd crates/web && trunk build --release`.

| GET | `/v1/fs/dirs?path=…` | — | subdirectories for the folder picker tree (loopback only) |
