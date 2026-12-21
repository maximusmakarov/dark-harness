[Русский](SERVER.md) | English

# HTTP/SSE server

```sh
dshr serve --bind 127.0.0.1 --port 4317 --rate-limit 60
```

- Bearer auth: `Authorization: Bearer <token>`; the token is generated if not set and printed at startup. For `--bind` on loopback (`127.0.0.1`, `::1`), `GET /` additionally sets an `HttpOnly; SameSite=Strict` cookie `dshr_session` (a per-process random value, not the bearer); the same-origin Web UI and SSE use it, so no token needs to be entered in the browser/desktop. On LAN bind (`0.0.0.0`) the cookie is not set — a bearer or `?token=…` is required.
- `/v1/health` requires no auth and is not rate-limited; returns `{status, version, language, desktop, credential_onboarding, default_preset, permission_mode, unsafe_eval, home, workspace, profile, license}`. `desktop` is the `DSHR_DESKTOP` marker (the desktop shell owns onboarding), `credential_onboarding` is `ui.credential_onboarding`, `language` is read from the user layer on every request (Settings changes the language without a restart); `unsafe_eval` is whether the opt-in `--allow-unsafe-eval` for plugin-frame CSP is enabled; `home`/`workspace`/`profile`/`license` are local identity for the Account section and are returned **only to an authorized** client (the public handshake carries only UI toggles).
- Rate limit: `--rate-limit N` or `DSHR_RATE_LIMIT` — N requests/min **per bearer token**; `0` disables. Unauthorized requests share the `anonymous` bucket.
- On excess: `429`, `Retry-After: 60`, JSON `{"error":"rate limit exceeded"}`.
- The counter is a fixed 60 s window in process memory; multiple instances do not coordinate.

## API

`GET /openapi.json` — OpenAPI 3.1 specification.

`POST /v1/sessions` accepts `cwd` (an absolute existing project);
`GET /v1/fs/dirs?path=…` returns subdirectories for the folder picker tree (loopback server only),
`/v1/sessions`, `/v1/sessions/{id}`, `/v1/sessions/{id}/turns` (`preset` —
`plan`/`coding`/`question`/`orchestration`: plan/question/orchestration are
read-only, coding keeps the server mode; `access` — `read_only`/
`workspace_write`/`danger_full`/`auto_review`: full access is allowed on a
workspace server after explicit confirmation in the UI, and not on a read-only server;
`auto_review` sends would-be approvals to an LLM reviewer (audit — `<home>/review-audit.jsonl`);
each turn executes in the `cwd` of its own session (the project folder), not in the server's launch cwd;
`--max-steps` defaults to 32 (model requests per turn; use more only explicitly);
`attachments` — up to 5 inline attachments of 8 MiB each: PNG/JPEG/WebP/GIF go as
image blocks, PDF is extracted to text (text layer; without a layer — 422),
text files (txt/md/json/csv/yaml/… — by media type or extension)
are inlined with the header `Attached file: <name>`; other types — 415),
`/v1/sessions/{id}/events` (SSE; the snapshot `GET /v1/sessions/{id}` carries
aggregate `usage`/`last_input_tokens`/`steps`/`llm_ms`), `/v1/sessions/{id}/cancel`, `/v1/sessions/{id}/permission` (GET/PUT
`preset`/`access`; PUT applies to an already running turn: the next tool call
sees the new level, and a transition to `danger_full` clears a pending approval and
releases the turn), approvals, `/v1/rpc`.

`/v1/config/model` (GET/POST) — the active route/model/base URL and reasoning effort (`reasoning_effort`: an empty value removes the key, a non-empty one must be a declared level of the model, otherwise `400`). POST writes `config.yaml` and applies it immediately: the response carries `restart_required: false`, `applied`, `active_provider`, `apply_error`.

`/v1/config/providers` (GET) — the provider catalog, saved profiles, and
the active selection from `<home>/models.yaml`; the `active` block contains `provider`,
`model` and `reasoning_effort` (the active model's level or `null`), while model items have
`reasoning_efforts` (declared levels; a `null` value marks a level as unsupported) and catalog `reasoning_levels` (see
[CONFIG](CONFIG.en.md#models-providers-and-model-lists)). A profile row
returns the effective key reference with its source, `key_env_fallbacks`
(historical variables after it) and `missing_variable`.

`GET /v1/config/providers/events?token=…` — SSE for the Models page: `providers`
with a fresh snapshot after a successful reload, `apply_error` with diagnostics,
`resync` when lagging. The stream is open the whole time the Settings tab is alive;
events arrive both after writes by another client and after external edits to
files.
`POST /v1/credentials/describe` (`references`) — state and mask for up to 64
keys (no values); `PUT /v1/credentials/{reference}`
(`{value, expected_revision}`) — write-only write, `DELETE` with a revision.
`POST /v1/config/providers/welcome` (`version`) — first-run
notice acknowledgment (durable, without a revision-fence).
`POST /v1/config/providers/discover` (`protocol`, `base_url`, `api_key_env`) —
asks the endpoint for its model list (`data`/`models`, OpenAI and
Anthropic formats) and returns candidates; the key is read only from the environment.
`PUT /v1/config/providers/{id}` replaces the profile (`expected_revision`,
`protocol`, `base_url`, `api_key_env`, `models`, `retry`), `DELETE` with
`?expected_revision=N` restores the default catalog; a stale revision is
`409`, an unknown route is `404`/`400`. All writes that change the provider
(model, profile, key) rebuild the adapter and return
`applied`/`active_provider`/`apply_error`: if reload fails, the settings
remain saved and the previous adapter continues serving turns.

## Live reload

- `dshr serve` gets a reloader from `ConfigLoader` + `provider_router::build`;
  `--cassette` does not get one.
- External edits to `config.yaml`, `models.yaml`, `credentials.json`
  are picked up by the poller: `DSHR_SETTINGS_POLL_MS` (default 2000 ms,
  `0` — disable). It compares `(mtime, len)`, not content.
- The provider is a replaceable slot `Arc<RwLock<Arc<dyn LlmProvider>>>`: a new turn
  sees the new adapter, a started turn finishes with the old one.
- `run`/`tui`/`acp`/`schedule` still build the provider at command startup;
  live apply is a property of `dshr serve`.
- Decision and boundaries: [ADR-044](adr/044-live-provider-reload.en.md).
