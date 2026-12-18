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
| GET | `/v1/plugins/reviews` | `?name=` | `{average,count,reviews,federation}` or `{plugins:{name:{average,count,reviews}},federation}` — local + aggregated feeds; each review has `source` (`local` or a feed URL), `federation` is the source status `{url, ok, error, reviews}` |
| GET | `/v1/plugins/reviews/federation` | — | `{schema: "dshr.plugin-reviews.v1", generated_at, origin: "local", plugins: {name: {reviews: [{rating, text, at}]}}}` — read-only export of local reviews for peers (bearer token) |
| POST | `/v1/plugins/review` | `{name,rating,text}` | `{ok,average,count}` (local review ≤2000) |
| POST | `/v1/plugins/install` | `{name, approvedBuilds?}` (alias `approved_builds`; the older `allowBuilds` array is accepted too) | `{ok, output, approvedBuilds, pendingBuilds}` — runs `plugin npm add` with `--approved-build` for the given names and returns the build-script queue from `<home>/cordis/build-policy.json` (bearer token); a known-incompatible official bundle → `400 {error, package, compatible: false, reason}` |
| GET | `/v1/plugins/official` | — | `{source, runtime_version, entries:[{package, name, kind, title:{en,ru}, description, experimental, hidden, compatible, installable, installed, recommended, reason, missing, install:{packages:[{spec, name}], specs}}], recommendations:[...]}` — official DSH optional/on-demand/connector bundles (`kind`: `optional`/`on-demand`/`connector`) with dshr compatibility; incompatible C-full/host-dependent entries carry `compatible: false`, `reason` and `missing`, with `install`: null |
| GET | `/v1/plugins/recommendations` | — | `{source, runtime_version, recommendations:[...]}` — the DSH recommendation subset (shipped optional bundles and official connectors) with the same compatibility marking |
| POST | `/v1/plugins/official/install` | `{name}` | `{ok, output, package, specs, compatible}` — installs a compatible official bundle through `plugin npm add` using the spec from `install` (lifecycle scripts stay blocked); incompatible → `400 {error, package, compatible: false, reason, missing}`, unknown → `404`, no official install target → `400` |
| GET | `/v1/plugins/installed` | — | `{plugins: [{name, enabled, package, version}]}` (`package`/`version` — from the npm package manifest; `null` for file plugins) |
| POST | `/v1/plugins/toggle` | `{name, enabled}` | `{ok, output}` (enable/disable) |
| POST | `/v1/plugins/remove` | `{name}` | `{ok, output}` |
| POST | `/v1/plugins/update` | `{name}` | `{ok, output, package?, version?}` — `plugin npm update <name>` (keeps the alias; unknown plugin → 404) |
| GET | `/v1/plugins/updates` | — | `{plugins: [{name, package, installed, requirement, latest, update_available, error}]}` — `latest` is taken from the registry considering the wrapper's range (`^1.0.0` does not get 2.0.0) |
| GET | `/v1/plugin-settings` | — | `{namespaces: [{plugin, namespace: {ns, autoGenerate, schema, value, base, user, secrets, revision, applies}}]}` — settings descriptors of running plugins; secrets are already stripped by the sidecar, `401` without a token, `501` without a supervisor |
| POST | `/v1/plugin-settings` | `{plugin, ns, patch, revision?}` | `{namespace}` — edits the user layer; `409 {error, revision}` on a stale revision, `404` unknown plugin/namespace, `400` rejected value |
| GET | `/v1/plugins/market/indexes` | — | `{indexes: [{url, title, description, plugin_count, insecure, error}], allow_insecure_market_indexes}` — configured format-1 sources (by default the public DSH.SO `https://cdn.dsh.so/market/index.json` unless overridden) and their last read status; `insecure: true` — an http source disabled without opt-in |
| PUT | `/v1/plugins/market/indexes` | `{indexes: [url]}` | `{ok, indexes, allow_insecure_market_indexes}` — validates and canonicalizes a source (https by default; http only when `plugins.allow_insecure_market_indexes: true` is set in the user layer; `git+https://…?path=…&ref=…`, `git+ssh://git@host/…`, local `git+file:///…`; no credentials/fragment, no duplicates) and writes `plugins.market_indexes` to the user layer |
| GET | `/v1/plugins/market/index` | `?url=&q=&text=&category=&label=&labels=&sort=&direction=&limit=&offset=&refresh=` | `{url, title, description, metadata:{categories:{id:{title}}, labels:{id:{title}}, sortKeys:{id:{title, order}}}, total, offset, limit, nextOffset, plugins:[{name, title, description, icon, author, homepage, repository, category, labels, keywords, metadata:{category?, keywords, labels, sortKeys}, defaultVersion, versions:[{version, publishTimestamp, source, engines, spec, registry, install:{spec, registry?}, compatibility:{compatible, runtimeVersion?, requirements?, exempted?}}], installed}]}` (`url` must be a configured source; `limit` 1..100, otherwise `400`; `text`/`q` search, `labels` all comma-separated, `label` a single-label alias; `sort` — `index`/`relevance`/`published`/a `sortKeys` id/`key:<id>`, `direction` — `asc`/`desc`; an undeclared category/label id matches nothing; `defaultVersion` is the highest compatible version or `null`) |
| POST | `/v1/plugins/market/preview` | `{url, name, version}` | `{url, name, version, source, spec, npm_spec, registry, commit, engines, compatibility, requires_confirmation, lifecycle_scripts:{blocked_by_default, run_when_confirmed, opt_in_field, warning}, warning}` — describes the exact install target (name/version/source/spec/registry/commit), `engines.dsh` compatibility and warns about lifecycle scripts; `404` when the plugin or version is not listed in the index; a known-incompatible official bundle → `400` with the reason |
| POST | `/v1/plugins/market/install` | `{url, name, version, confirm: true, allow_lifecycle_scripts?, approvedBuilds?}` | `{ok, output, url, name, version, source, spec, npm_spec, registry, commit, engines, compatibility, confirmed, lifecycle_scripts, approvedBuilds, pendingBuilds}` — installs any version listed by the index through `plugin npm add` (npm: `name@version`; git: `git+https://…git#commit[&path:/…]`, translated to `#commit::path:dir` for npm; 180 s timeout). An incompatible `engines.dsh` or a known-incompatible official bundle → `400` with the reason; without `confirm: true` → `400`. Lifecycle scripts are blocked by default; they run only with explicit `allow_lifecycle_scripts: true` (one-shot) or per-package `approvedBuilds` from `pendingBuilds`; `pendingBuilds` returns the queue from `<home>/cordis/build-policy.json` |
| GET | `/v1/config/model` | — | `{provider, active_provider, model, base_url, routes, note}` (`active_provider` — the live adapter) |
| POST | `/v1/config/model` | `{provider, model, base_url?, reasoning_effort?}` | `{ok, restart_required: false, applied, active_provider, apply_error, provider, model}` (writes the user layer of `config.yaml`, 0600; does not accept keys; reload — immediately) |
| GET | `/v1/config/quality` | — | `{revision, model, provider, max_steps, max_tokens, output_limit_chars, compaction:{threshold_tokens, keep_last_turns, max_summary_tokens}, defaults, reasoning_effort, instructions}` — effective values from the merged config (`defaults → profile → bundles → user → patches`; explicit `serve --max-steps/--max-tokens` on top) plus the user-layer revision |
| POST | `/v1/config/quality` | `{max_steps?, max_tokens?, output_limit_chars?, compaction_threshold_tokens?, compaction_keep_last_turns?, compaction_max_summary_tokens?, reset?, expected_revision?}` (`expected_revision` is also accepted in the query) | the same summary with the new `revision` after writing the user layer of `config.yaml` (applies from the next turn; `reset: true` removes only user overrides; out-of-range → 400; stale revision → `409` without writing) |
| GET | `/v1/config/ui` | — | `{revision, language, credential_onboarding, default_preset, enter_to_send}` — effective `ui.*` from the merged config plus the user-layer revision |
| GET | `/v1/desktop/update` | — | `{available, channel, status}` — read-only mirror of `<home>/desktop-update-state.json` (desktop updater; `status.phase`, `status.errorKind` — `network`/`disk`/`checksum`/`signature`/`asset`/`install`/`other`) |
| POST | `/v1/config/ui` | `{language?, credential_onboarding?, default_preset?, enter_to_send?, expected_revision?}` (`expected_revision` is also accepted in the query) | `{ok, revision, language, default_preset}` (language — `en`/`ru`, preset — `plan`/`coding`/`question`/`orchestration`; writes `config.yaml`, 0600, and shares the Quality revision; a stale revision → `409`; the next handshake/reload sees the new value) |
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

## Internal host bridge

Internal endpoints for the Cordis sidecar require `x-dshr-internal-token`; the URL and token are published in `<home>/cordis/host.json`.

| Method | Path | Response |
|---|---|---|
| GET | `/v1/internal/host-info` | profile/workspace info, presets, active provider/model, Cordis packages, `workspace`, `spillRoot`, and `sandbox` |
| GET | `/v1/internal/session-snapshot` | `{sessions: [{id, title, created_at, cwd, model, turns, steps, llm_ms, turns_detail, usage_events, turn_outline, events, last_seq, parent_session, origin, delegation_depth, root_session}]}` — recent ≤50; `events` is the redacted journal of every session event (`seq`, DSH-like `type`, `at`, stable `turn_id`, ordinal `turn`, bounded `preview` ≤50/120 for user/assistant, tool/result metadata without content); `turn_outline` carries only bounded previews, full prompts/messages/tool results never leave the server |
| GET | `/v1/internal/session-events` | SSE: `event: session` (the same session record as in the snapshot), `event: resync` on lag |
| GET | `/v1/internal/agents` | `{agents, revision}` — live agent tree |
| GET | `/v1/internal/jobs` | live job records for the `jobs` host service |

`parent_session`/`origin`/`delegation_depth` live in the journal header (`origin` is `subagent` for delegated children, `side`/`rewind` for side and rewound fork sessions; a fork session references its source), and `root_session` is computed by walking the parent chain. `turn_id` in events is the durable journal `TurnId`. Thread fields are exposed in the sidecar `sessions`/`sessionProjections` services (see `docs/PLUGINS.md`).

## JSON-RPC

`POST /v1/rpc` accepts JSON-RPC 2.0. The following methods are implemented:

- `session.list` → `{sessions}`
- `session.get` `{id}` → `{session, messages}`
- `session.create` `{title?}` → `{session}`
- `session.events` `{id, from_seq?, to_seq?}` → `{session, events, last_seq, event_count}` — the full redacted event log (`seq`, `type`, `at`, `turn_id`, ordinal, preview/metadata; full messages and tool results never leave the server)
- `session.thread` `{id}` → `{session, root_session, parent_session, origin, delegation_depth, ancestors, children, lineage: [{session, events, last_seq}]}` — the full lineage tree with each session's events (`side`/`rewind` origins preserved)
- `session.fork` `{id, at?, origin?}` → `{session, source}` — fork up to `at` inclusive; `origin` is `side` or `rewind` (an ordinary fork omits it)
- `session.rewind` `{id, keep_turns}` → `{session, source}` — a child session with `origin: "rewind"` containing the source's first `keep_turns` turns

Errors — the standard `error` object with codes `-32601` (method not found), `-32602` (parameters), `-32000` (internal error); `error.message` is localized by `ui.language`, `error.data.message_key` is stable and `error.data.fallback` carries the English diagnostic.

## Errors and localization

User-facing server error texts are localized ru/en by the active `ui.language` (the same value `/v1/config/ui` reports) without changing machine codes or `--json`:

- An HTTP 4xx/5xx JSON error keeps the legacy English `error` field (stable diagnostic) and adds `code` (stable machine-readable code), `message_key` (stable key) and `message` (human-readable `ru`/`en` text). Responses that previously carried only a status now get a JSON body with the same fields (`http.<status>` / `auth.*`).
- Nested errors (for example `indexes[].error` in `/v1/plugins/market/indexes`) get the same `code`/`message`/`message_key` beside the existing `error`.
- SSE turn error event: `{"type":"error","code":"turn.*","message_key":"turn.*","message":"…"}` — `code`/`message_key` are stable and `message` is localized.
- JSON-RPC: the numeric `error.code` is unchanged, `error.message` is localized, and `error.data.message_key`/`fallback` keep the key and the English diagnostic.
- `DshrError`/`ToolError` and CLI `--json` remain English machine formats and are not localized.

## Web UI

`GET /` serves the Leptos CSR application: session list, chat with streaming, tool cards, approvals, a Plugins panel (tools + npm search), light/dark theme switcher (localStorage, `?theme=light`) and the server version. Source — `crates/web` (trunk + wasm-bindgen), the built `dist/` is embedded into the server. Rebuild: `cd crates/web && trunk build --release`.

| GET | `/v1/fs/dirs?path=…` | — | subdirectories for the folder picker tree (loopback only) |
