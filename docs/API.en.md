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
| GET | `/v1/health` | — | `{status, version, language, desktop, credential_onboarding, default_preset, enter_to_send, permission_mode, unsafe_eval, access}`; `access` is `{mode, full_access, unsafe_eval, unrestricted_reads, acknowledge:{danger_full}, banners:[{code, severity}]}` (contract in § "Access, ack and dangerous modes"); `home`/`workspace`/`profile`/`license` are added only with a valid token/cookie |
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
| GET | `/v1/plugins/market/index` | `?url=&q=&text=&category=&label=&labels=&sort=&direction=&limit=&offset=&refresh=` | `{url, title, description, metadata:{categories:{id:{title}}, labels:{id:{title}}, sortKeys:{id:{title, order}}}, total, offset, limit, nextOffset, dshrVersion, hostCapabilities, plugins:[{name, title, description, icon, author, homepage, repository, category, labels, keywords, metadata:{category?, keywords, labels, sortKeys}, defaultVersion, versions:[{version, publishTimestamp, source, engines, spec, registry, install:{spec, registry?}, compatibility:{status, compatible, blocking, advisory, runtimeVersion, apiProfiles, matchedProfile?, requirements?, exempted?, reason?, missing?, owner?}}], installed}]}` (`url` must be a configured source; `limit` 1..100, otherwise `400`; `text`/`q` search, `labels` all comma-separated, `label` a single-label alias; `sort` — `index`/`relevance`/`published`/a `sortKeys` id/`key:<id>`, `direction` — `asc`/`desc`; an undeclared category/label id matches nothing; `compatibility.status` is `declared-compatible`/`advisory-mismatch`/`unknown`/`capability-blocked`, `compatible` is true only for `declared-compatible` and null only for `unknown`, `blocking` is true only for `capability-blocked` (the only install blocker), `advisory` is true for `advisory-mismatch`/`unknown`, `runtimeVersion` is the DSH API profile (`0.3.0-rc.4`), not the product version, `apiProfiles` lists the supported DSH API profiles; `matchedProfile`/`requirements`+`exempted`/`reason`+`missing`+`owner` appear by status; an `engines.dsh` mismatch is an advisory warning and does not block install; `dshrVersion` is the dshr product version; `hostCapabilities` is the handshake `{schema: 1, host: "dshr", provided: [{id, version, owner}]}` (capability versions are independent of `dshrVersion` and DSH API profiles); explicit `versions[].capabilities` (`schema: 1`, `requires: [{id, range}]`) and the legacy overlay are evaluated against `provided`: a valid unadvertised or range-mismatched requirement yields `capability-blocked` with `reason`/`missing`/`owner`, while a malformed/future declaration is ignored; `defaultVersion` is the highest stable version with `blocking != true` (advisory/unknown are eligible), otherwise the highest non-blocked prerelease, otherwise `null`) |
| POST | `/v1/plugins/market/preview` | `{url, name, version}` | `{url, name, version, source, spec, npm_spec, registry, commit, dshrVersion, hostCapabilities, engines, compatibility, requires_confirmation, lifecycle_scripts:{blocked_by_default, run_when_confirmed, opt_in_field, warning}, warning}` — describes the exact install target (name/version/source/spec/registry/commit), the dshr product version (`dshrVersion`), `hostCapabilities` (the same schema 1 handshake, `{schema, host, provided:[{id, version, owner}]}`), `compatibility` (`status`: `declared-compatible`/`advisory-mismatch`/`unknown`/`capability-blocked`, `blocking`, `advisory`, `runtimeVersion` = DSH API profile, `apiProfiles`, plus `matchedProfile`/`requirements`+`exempted`/`reason`+`missing`+`owner`) and warns about lifecycle scripts; `404` when the plugin or version is not listed in the index; preview returns `200` for capability-blocked targets too, and an `engines.dsh` mismatch is advisory only |
| POST | `/v1/plugins/market/install` | `{url, name, version, confirm: true, force?: true, allow_lifecycle_scripts?, approvedBuilds?}` | `{ok, output, url, name, version, source, spec, npm_spec, registry, commit, dshrVersion, engines, compatibility, confirmed, forced, lifecycle_scripts, approvedBuilds, pendingBuilds}` — installs any version listed by the index through `plugin npm add` (npm: `name@version`; git: `git+https://…git#commit[&path:/…]`, translated to `#commit::path:dir` for npm; 180 s timeout). `400` without `confirm: true`, and for a capability block (`compatibility.blocking: true`, including one derived from an explicit `dsh.capabilities` declaration) without `force: true`; an `engines.dsh` mismatch is advisory and does not block; `force: true` explicitly bypasses only a capability block (`forced: true` in the success response) and is a no-op for advisory/unknown/declared. Lifecycle scripts are blocked by default; they run only with explicit `allow_lifecycle_scripts: true` (one-shot) or per-package `approvedBuilds` from `pendingBuilds`; `pendingBuilds` returns the queue from `<home>/cordis/build-policy.json` |
| GET | `/v1/config/model` | — | `{provider, active_provider, model, base_url, routes, note}` (`active_provider` — the live adapter) |
| POST | `/v1/config/model` | `{provider, model, base_url?, reasoning_effort?}` | `{ok, restart_required: false, applied, active_provider, apply_error, provider, model}` (writes the user layer of `config.yaml`, 0600; does not accept keys; reload — immediately) |
| GET | `/v1/config/quality` | — | `{revision, model, provider, max_steps, max_tokens, output_limit_chars, compaction:{threshold_tokens, keep_last_turns, max_summary_tokens}, defaults, reasoning_effort, instructions}` — effective values from the merged config (`defaults → profile → bundles → user → patches`; explicit `serve --max-steps/--max-tokens` on top) plus the user-layer revision |
| POST | `/v1/config/quality` | `{max_steps?, max_tokens?, output_limit_chars?, compaction_threshold_tokens?, compaction_keep_last_turns?, compaction_max_summary_tokens?, reset?, expected_revision?}` (`expected_revision` is also accepted in the query) | the same summary with the new `revision` after writing the user layer of `config.yaml` (applies from the next turn; `reset: true` removes only user overrides; out-of-range → 400; stale revision → `409` without writing) |
| GET | `/v1/config/ui` | — | `{revision, language, credential_onboarding, default_preset, enter_to_send}` — effective `ui.*` from the merged config plus the user-layer revision |
| GET | `/v1/desktop/update` | — | `{available, channel, status}` — read-only mirror of `<home>/desktop-update-state.json` (desktop updater; `status.phase`, `status.errorKind` — `network`/`disk`/`checksum`/`signature`/`asset`/`install`/`other`) |
| POST | `/v1/config/ui` | `{language?, credential_onboarding?, default_preset?, enter_to_send?, expected_revision?}` (`expected_revision` is also accepted in the query) | `{ok, revision, language, default_preset}` (language — `en`/`ru`, preset — `plan`/`coding`/`question`/`orchestration`; writes `config.yaml`, 0600, and shares the Quality revision; a stale revision → `409`; the next handshake/reload sees the new value) |
| GET | `/v1/config/providers` | — | `{revision, credentials_revision, active, catalog, providers[], note}`; a row carries `key_reference`, `key_env_fallbacks`, `missing_variable`, `credential_*` |
| GET | `/v1/setup` | — | `{needs_provider, ready, active, last_error, credentials_checked_at}` — first-run state without a provider; always `200`; shape and codes in § "Setup and provider check" |
| POST | `/v1/config/providers/{id}/check` | — (no body needed) | `200` for a known route: `{ok, provider, status, checked_at, elapsed_ms, http_status, url, models[], model_count, credential, error}`; `404 {error}` for an unknown one; statuses in § "Setup and provider check" |
| GET | `/v1/config/providers/events` | `?token=` | SSE: `providers` (snapshot), `apply_error`, `resync` |
| PUT/DELETE | `/v1/config/providers/{id}` | profile / `?expected_revision=` | `{ok, revision, applied, active_provider, apply_error}` (`409` on a stale revision) |
| PUT/DELETE | `/v1/credentials/{reference}` | `{value, expected_revision?}` / revision | write-only key; the same trio `applied`/`active_provider`/`apply_error` |
| GET | `/v1/sessions` | — | `{sessions: SessionSummary[]}` |
| POST | `/v1/sessions` | `{title?, cwd?}` — `cwd` — an absolute existing project path; without it the server workspace | `{session: SessionHeader}` |
| GET | `/v1/sessions/{id}` | — | `{session, messages}` |
| PATCH | `/v1/sessions/{id}` | `{title}` (1–200 chars, no control) | `{session}` — the title is written to the journal header and goes to the SSE session feed |
| DELETE | `/v1/sessions/{id}` | — | `204` — deletes the session directory (busy session → `409`); the row leaves the list cache and the SSE feed (`{"removed": id}`) |
| GET | `/v1/sessions/{id}/export?token=…` | — | `text/markdown` (`Content-Disposition: attachment`) — transcript: title, metadata, messages, tool calls/results (results truncated to 4000 chars), reasoning in `<details>` |
| GET | `/v1/sessions/{id}/permission` | — | `{preset, access}` — the session's current preset/access; `access` may be `null` until a level is chosen (the server mode applies meanwhile) |
| PUT | `/v1/sessions/{id}/permission` | `{preset?, access?, acknowledge?}` | `{preset, access}`; `access: "danger_full"` requires `acknowledge: "full-access"`, otherwise `400` without changing state; the ack does not bypass a read-only server's `403`. Entering/leaving `danger_full` is written to `<home>/security-audit.jsonl` |
| POST | `/v1/sessions/{id}/turns` | `{prompt, preset?, access?, acknowledge?, attachments?}` | `{accepted: true}` (with `session.auto_title`, the title is generated in the background); `preset` — `plan`/`coding`/`question`/`orchestration`; `access` — `read_only`/`workspace_write`/`danger_full`/`auto_review` (approval decisions are made by the LLM reviewer, each one a line in `<home>/review-audit.jsonl`); an explicit `access: "danger_full"` in this request also requires `acknowledge: "full-access"` |
| GET | `/v1/sessions/{id}/events` | SSE | stream of `ServerEvent` |
| GET | `/v1/sessions/{id}/queue` | — | `{turns: [{prompt, preset?, access?, attachments?}]}` — saved queue of follow-ups |
| PUT | `/v1/sessions/{id}/queue` | `{turns: [...]}` (≤ 20, ≤ 64 MiB) | `{turns: n}` — atomic write of `<session>/queue.json` (0600) |
| POST | `/v1/sessions/{id}/queue/drain` | `{}` | `{started: bool}` — starts the first saved turn through its own HTTP entry (`x-dshr-queued`) if the session is free |
| POST | `/v1/sessions/{id}/cancel` | `{}` | `{cancelled}` |
| POST | `/v1/sessions/{id}/approvals/{approval_id}` | `{approved}` | `{resolved}` |
| POST | `/v1/sessions/{id}/questions/{question_id}` | `{answer}` | `{resolved}` |

`ServerEvent` (JSON, field `type`): `text`, `tool_start`, `tool_end`, `approval`, `review`, `question`, `queue`, `turn_started`, `done`, `cancelled`, `error`.

An `attachments` element: `{name?, media_type, data}` (base64). Up to 5 items of 8 MiB: PNG/JPEG/WebP/GIF images go as image blocks; PDF (`application/pdf`) is extracted into text (a scanned PDF without a text layer → `422`); text files (`text/*`, json/xml/yaml/toml/csv and extensions such as `.md`/`.rs`/`.log`) are inlined as `Attached file: <name>` (≤ 128 KiB of characters per file); other types → `415`.

## Access, ack and dangerous modes

`access` accepts `read_only`, `workspace_write`, `danger_full`, `auto_review`.
Full access is an explicit opt-out from the sandbox, so the server requires
confirmation (D-4):

- `PUT /v1/sessions/{id}/permission` with `access: "danger_full"` must carry
  `acknowledge: "full-access"`. Without the field or with a different value the
  answer is `400`, the session state does not change and nothing is audited.
- `POST /v1/sessions/{id}/turns` with an explicit `access: "danger_full"` in the
  body requires the same `acknowledge: "full-access"` — otherwise escalation
  could bypass the permission endpoint.
- The ack only confirms the choice: a read-only server still answers `403`
  even with the right token, an unknown preset/access is `400`, and preset and
  sandbox limits do not change.
- Every accepted change entering or leaving `danger_full` appends one JSON
  line to `<home>/security-audit.jsonl` (0600 on Unix):
  `{at, event:"permission_change", surface:"server", session, from, to,
  full_access, acknowledge}`. Starting `dshr run|serve|tui --danger` writes
  `{at, event:"cli_full_access", surface, mode:"danger_full",
  execution:"unconfined", acknowledge:"--danger"}`. A write error is logged and
  does not alter the HTTP response; secrets and request bodies never reach the
  audit.

`/v1/health` exposes a public `access` object for the shell:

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

`banners` lists only active server-wide dangerous modes; codes:
`full_access` (`danger`) — server mode `danger_full`;
`unsafe_eval` (`warning`) — `--allow-unsafe-eval`;
`unrestricted_reads` (`warning`) — `sandbox.read_scope: unrestricted`.
The top-level `unsafe_eval` and `permission_mode` fields remain for
compatibility. The current level of a specific session is still returned by
`GET /v1/sessions/{id}/permission`.

CLI: `dshr run|serve|tui --danger` print a warning to stderr before any tool
runs. `dshr doctor --json` adds an `access` section with `mode`, `full_access`,
`unsafe_eval`, `read_scope`, `unrestricted_reads`, `unconfined_sandbox`,
`native_addons`, `insecure_market_indexes` and `banners` (dangerous values from
the merged config always appear); `doctor --danger` and
`doctor --allow-unsafe-eval` show the mode with those flags without running
anything.

Example:

```sh
TOKEN=... BASE=http://127.0.0.1:55678
SID=$(curl -s -X POST $BASE/v1/sessions -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{}' | jq -r .session.id)
curl -s -X POST $BASE/v1/sessions/$SID/turns -H "Authorization: Bearer $TOKEN" \
  -H 'content-type: application/json' -d '{"prompt":"hello"}'
curl -N "$BASE/v1/sessions/$SID/events?token=$TOKEN"
```

## Setup and provider check

`dshr serve` starts on a clean home without a provider: while the active route has no usable key, the live provider is a placeholder (`UnconfiguredProvider`) and an LLM turn ends with the SSE error `{"type":"error","code":"turn.credential_missing","message_key":"turn.credential_missing",...}`. Both endpoints below require the normal authentication (`Authorization: Bearer <token>` or the loopback cookie) and answer `401` without it; key values never appear in responses, messages or logs.

### `GET /v1/setup`

Always `200`, including without a provider and without `credentials.json`:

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

- `needs_provider` — `true` while the live provider is the placeholder without a usable credential for the active route; `ready` — `!needs_provider`. Saving a key or selecting a model applies without a restart (live reload through `apply_settings`); deleting a key or editing `credentials.json` externally brings `needs_provider: true` back.
- `active` — the active route/model with its credential facts: `provider`, `model`, `reasoning_effort`, `display_name`, `protocol`, `base_url` (effective), `unconfigured` (the live adapter is the placeholder), `usable` (credential resolvable), `account` (catalog account route), `key_reference`, `credential_configured`, `credential_source` (`"env"`/`"config"`/`null`), `credential_masked` (a `credentials::mask` preview such as `sk-l…7890`; the full value is never returned), `error` (a `models.yaml` profile error or `null`). On a clean home `provider` is `deepseek-account` and `model` is `deepseek-flash`; an explicit `serve --provider/--model` and a saved `config.yaml` take priority.
- `last_error` — `null` or the **active** provider's error `{code, message, provider, checked_at}`; `code`: `credential_missing`, `auth_rejected`, `network_error`, `http_error`, `protocol_error`, `apply_failed`. For an unconfigured active route without a stored error `credential_missing` is synthesized. A successful reload (`apply_settings`) clears the error; a failed check of another route never becomes the active provider's `last_error`.
- `credentials_checked_at` — RFC 3339 UTC; updated on startup, on every `apply_settings` and on every `check`.
- `message` never contains secrets or key values.

### `POST /v1/config/providers/{id}/check`

Checks one route's credential by asking for its model listing with the same headers the adapter sends. No request body is needed (`{}` is ignored); the key value is never passed in the request. A known route always answers `200`, even when the check fails; an unknown route answers `404 {"error": "unknown provider route '<id>'"}`.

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

- `status` (and `error.code` on failure):
  - `ok` — the listing was fetched (`ok: true`, `error: null`).
  - `listing_unsupported` — the endpoint does not expose a model listing (`404`/`405`/`501` on every candidate); this is not an error: `ok: true`, `error: null`, `models: []`.
  - `credential_missing` — no key was found; no network request is made; `error.retryable: false`.
  - `auth_rejected` — `401`/`403`; `error.retryable: false`.
  - `network_error` — timeout/DNS/connection; `error.retryable: true`.
  - `http_error` — any other non-2xx; `http_status` is set, `error.retryable: true` for `429` and `5xx`.
  - `protocol_error` — a `2xx` that is not a JSON listing (no `data`/`models`); `error.retryable: false`.
- `error` — `null` when `ok: true`, otherwise `{code, message, retryable}`. `message` is fixed text without the provider response body and without the key value.
- `credential` — `{configured, source, masked, key_reference, account}`; `masked` is the `credentials::mask` preview (`""` when there is no key); the full key value is neither returned nor logged.
- `models[]` — `{id, name, context_window, max_tokens, input}`, `model_count` is their count.
- One request times out after 8 s (connect — 5 s).
- Headers match the adapters: Anthropic protocol — the account token (`DSH_DEEPSEEK_TOKEN`) in `x-dsh-auth-token`, an API key in `x-api-key`, plus `anthropic-version: 2023-06-01`; OpenAI-chat — `Authorization: Bearer <key>`. The reference fallback chain is the same as in `provider_router`.
- Listing URLs: OpenAI-chat — `{base}/models`; Anthropic — `{root}/models` and `{base}/v1/models` for a base ending in `/anthropic`, `{base}/models` for a base ending in `/v1`, otherwise `{base}/v1/models` and `{base}/models` (candidates are tried in order on `404`/`405`/`501`).
- A failed check of the active route lands in `GET /v1/setup` as `last_error`; a successful check of the active route clears it. A check of another route does not affect setup.

## Internal host bridge

Internal endpoints for the Cordis sidecar require `x-dshr-internal-token`; the URL and token are published in `<home>/cordis/host.json`.

| Method | Path | Response |
|---|---|---|
| GET | `/v1/internal/host-info` | profile/workspace info, presets, active provider/model, Cordis packages, `workspace`, `spillRoot`, `hostCapabilities` (schema 1 `{schema, host, provided:[{id, version, owner}]}`), and `sandbox` |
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
- Typed provider-check errors (`POST /v1/config/providers/{id}/check`) and `/v1/setup`: `error.message` and `last_error.message` are localized by `ui.language`; `error.code` (and `status`) is unchanged, `error.message_key` equals the code and `error.fallback` (and `last_error.fallback`) carries the English diagnostic. An unknown future code leaves the English text in `message` and never leaks a key value.
- Nested errors in successful responses get `code`/`message`/`message_key` beside the existing English `error`: provider rows of `GET /v1/config/providers` (`providers[].error` — profile/model diagnostics), review-federation sources (`federation[].error`) and plugin update checks (`plugins[].error`).
- Settings-apply errors: `apply_error` is localized, `apply_error_key` is the stable key and `apply_error_fallback` is the previous English text; an `apply_error` SSE event carries the localized `error`, `message_key` and `fallback`.
- Provider/model names, plugin and catalog content and arbitrary provider responses are not translated: only the server-owned error envelope is localized, while the provider/tool technical detail stays as it arrived.
- `DshrError`/`ToolError` and CLI `--json` remain English machine formats and are not localized.

## Web UI

`GET /` serves the Leptos CSR application: session list, chat with streaming, tool cards, approvals, a Plugins panel (tools + npm search), light/dark theme switcher (localStorage, `?theme=light`) and the server version. Source — `crates/web` (trunk + wasm-bindgen), the built `dist/` is embedded into the server. Rebuild: `cd crates/web && trunk build --release`.

| GET | `/v1/fs/dirs?path=…` | — | subdirectories for the folder picker tree (loopback only) |
