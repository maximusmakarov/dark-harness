[Русский](044-live-provider-reload.md) | English

# 044. Live apply of Models settings: RwLock provider, reloader and events

- **Status:** Accepted (implemented in round 161; stage 6 [MODELS-PORT](../MODELS-PORT.en.md))
- **Date:** 2026-12-07
- **Clarifies:** [043](043-reasoning-effort-wire.en.md) (effort lives on the connection config), [MODELS-PORT](../MODELS-PORT.en.md) stage 5
- **Affects:** CONFIG.md, API.md, SERVER.md, PARITY.md, MODELS-PORT.md, TECH-DEBT.md, ROUNDS.md

## Context

`dshr serve` builds the provider once at startup: `crates/cli/src/serve_cmd.rs`
→ `provider_router::build` → `AppState.provider: Arc<dyn LlmProvider>`. So editing a profile, key, retry or active model in Settings → Models is written to `models.yaml`/`credentials.json`/`config.yaml`, but applies only after a restart. This is the last open item of stage 5 of the `ui-settings-models` port: upstream applies settings in the live process via settings events and connection rebuild.

Constraints:

- `AppState` is `Clone` and is passed to every turn; the provider is read in 11
  places (`models_api`, `set_model_config`, `start_turn`, title, session create).
- `provider_router::build` lives in `crates/cli`; `dshr-server` must not
  depend on the CLI (circular dependency), so the server receives not an
  implementation but a **reloader closure**.
- The built-in server can be started with `--provider/--model` (desktop
  passes them) and with a cassette (`ReplayProvider`); live apply must not break
  these modes.
- Settings are already revision-fenced; concurrent writes from two tabs
  are rejected with `409`.

## Decision

1. **The provider is a replaceable slot.** `AppState.provider` becomes
   `Arc<RwLock<Arc<dyn LlmProvider>>>`; all read sites use
   `state.provider()` (an Arc clone under a short read lock). An in-flight turn
   keeps running with the old `Arc`; a new turn sees the new provider.

2. **The reloader is a closure from the CLI.** `AppState` gains
   `Option<Arc<dyn Fn() -> Result<Arc<dyn LlmProvider>, String> + Send + Sync>>`.
   `serve_cmd` builds it from `ConfigLoader::new(home, profile)` and
   `provider_router::build`; `--provider/--model` remain the fallback if
   `config.yaml` has no selected route. Cassette mode gets no reloader.

3. **Apply after write.** `POST /v1/config/model`,
   `PUT/DELETE /v1/config/providers/{id}`, `PUT/DELETE /v1/credentials/{reference}`
   call reload under `settings_mutex` after a successful commit:
   - success — swap and `applied: true`;
   - error — settings remain written, the old provider keeps working, and the response carries `applied: false` + `apply_error`.

   Settings are not rolled back: the user sees the saved state and
   diagnostics; the next successful reload or edit fixes the process.

4. **External edits.** A background poller (`DSHR_SETTINGS_POLL_MS`, default
   2000, `0` — disabled) compares `(mtime,len)` of `models.yaml`,
   `credentials.json`, `config.yaml`; a change → reload + broadcast. A parse
   error → `apply_error` event, the old provider stays alive.

5. **Events.** `GET /v1/config/providers/events?token=…` (SSE, same bearer)
   sends `providers` on a successful apply and `apply_error` on failure;
   `resync` — when lagging. The web section subscribes to the stream, updates
   the snapshot without resetting an open draft; `409` triggers a snapshot
   reload with diagnostics.

6. **API contract.** `restart_required` remains a response field for older
   clients, but is always `false`; new fields — `applied`, `active_provider`,
   `apply_error`. "applies after restart" texts are removed from the UI/i18n, the note in
   `GET /v1/config/providers` changes to a description of live apply.

## Implementation (round 161)

- `AppState.provider` — `Arc<RwLock<Arc<dyn LlmProvider>>>`, read via
  `AppState::provider()`; in `start_turn` the snapshot is taken once, so a
  turn finishes with the old adapter.
- `dshr_server::Reloader` — a closure from the CLI; `serve_with_reloader` — the
  `dshr serve` entry, `serve` remains without a reloader for tests and embedding.
  `build_reloader` (`crates/cli/src/serve_cmd.rs`) re-reads
  `ConfigLoader` and returns `provider_router::build`; cassette mode gets no reloader.
- `models_api::apply_settings` takes the `settings` mutex, rebuilds the
  provider in `spawn_blocking`, swaps the slot and broadcasts the snapshot or
  `apply_error`. It is called by `POST /v1/config/model`,
  `PUT/DELETE /v1/config/providers/{id}` and `PUT/DELETE /v1/credentials/{reference}`.
- `AppState::spawn_settings_watch` compares `(mtime, len)` of `config.yaml`,
  `models.yaml`, `credentials.json`; the interval is `DSHR_SETTINGS_POLL_MS`
  (default 2000 ms, `0` disables).
- `GET /v1/config/providers/events?token=…` — SSE under the same bearer token;
  events `providers`, `apply_error`, `resync`.
- The web section subscribes to the stream, applies a snapshot only when
  `(revision, credentials_revision)` is non-decreasing, does not touch the `editing` draft; `409`
  reloads the snapshot and leaves the card open.
- R12: the row exposes `key_env_fallbacks` — historical variables that
  `provider_router::read_secret` tries after the effective reference; the UI
  shows them next to it.

## Consequences

- The live apply slice of stage 6 of `MODELS-PORT` is closed (the stage 5 closure criterion): changing the model, endpoint, retry and key
  applies without a restart; if reload fails, the old connection keeps
  serving turns.
- `run`/`tui`/`acp`/`schedule` do not change: they still build the
  provider at command startup.
- We pay: `state.provider` is read through a lock (fast read-clone), and the
  reloader is an `Fn`, not a serializable config; tests without a reloader keep
  their previous behavior.
- We pay: the poller is a compromise instead of `notify`; the interval is configurable, errors
  do not crash the server.
- We pay: deleting the active provider/key is recorded in settings, but the
  runtime keeps the old provider until the next successful reload; the UI must
  show `apply_error`, otherwise the user will think the deletion took effect.

## Alternatives

- **A new `dshr-provider` crate and a direct call from the server** — cleaner in
  dependencies, but moving `provider_router` touches five CLI commands;
  the reloader closure gives the same live apply without moving it.
- **Recreate `AppState`/the server** — sessions, agents and SSE are lost;
  rejected.
- **A `notify` watcher** — a new dependency and platform differences for
  a <2 s latency; the poller is sufficient and testable without races.
- **Roll back the write on a reload error** — races with a concurrent tab and
  loses the user's edit; rejected in favor of `applied: false`.
