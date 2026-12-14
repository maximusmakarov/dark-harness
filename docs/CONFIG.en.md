[Русский](CONFIG.md) | English

# Configuration

Layers: defaults < profile < user < patch. Schema: `dshr config show --schema`.

```yaml
model:
  provider: deepseek-account
  name: deepseek-flash
  reasoning_effort: high   # null/пусто = дефолт провайдера
profile-композиция: `profiles/<name>/profile.yaml` может включать
`bundles: [base, tools]` — сначала применяются `<home>/bundles/<bundle>/config.yaml`
(с учётом `requires: [name@^1.0]`, semver-проверка и циклы запрещены), bundle-патчи `patches: [file.yaml]` (до профиля), затем `patches` профиля
(после user config),
затем профиль, пользовательский конфиг и патчи.

session:
  dir: ~/.dshr/sessions
  auto_title: true   # LLM-заголовок при первом prompt (run)
tools:
  output_limit_chars: 30000
  web_fetch_max_chars: null    # отдельный лимит web_fetch; null = output_limit_chars
search:
  api_key: null      # Brave Search для web_search; env BRAVE_SEARCH_API_KEY важнее
  base_url: null     # переопределение endpoint'а
ui:
  language: ru                  # ru | en
  credential_onboarding: true   # first-run API-key step in the web shell
  default_preset: coding        # plan | coding | question | orchestration
  enter_to_send: true           # false: Enter = newline, Cmd/Ctrl+Enter sends
plugins:
  trusted_keys: []           # Ed25519 public keys (32-byte hex)
  cordis:                    # JS/npm plugins через node-sidecar
    - name: demo
      entry: plugins/demo.mjs
      enabled: true
logging:
  level: info
  format: json
```

`ui.language` affects hints, statuses and the approval dialog of the TUI, as well as the **Models** section of the web UI (strings come from `dshr-i18n`, the language arrives from `GET /v1/health`). The other web UI screens are still English. For the CLI, the language is set by `--lang en|ru` or `DSHR_LANG`; localized are the top-level help, the arguments of `run`/`sessions`, the output of `sessions`, `doctor`, `plugin`, `schedule`, the `run` summary and `serve`. Part of the help for the other commands and errors remain English.

`ui.credential_onboarding` (default `true`) controls only the first-run API-key step in the web shell: the welcome notice remains, while the key step is skipped. The desktop shell suppresses both steps with the `DSHR_DESKTOP=1` marker, which it sets for the embedded server; its own sign-in window owns the key. If at least one provider is already `usable`, the key step is not shown.

`ui.default_preset` (default `coding`) is the mode with which a new session opens in the web shell; an open session keeps its mode and access level in `session.json`. The value is read from the user layer on every `GET /v1/health` request, so Settings → Agent presets applies it without a restart.

`ui.enter_to_send` (default `true`) controls whether Enter sends a message in the composer. When `false`, Enter inserts a newline, while `Ctrl/Cmd+Enter` always sends; the setting also arrives with `GET /v1/health` and is changed from Settings → General without a restart.

`plugins.trusted_keys` enables WASM plugin signature mode. An empty list means signatures are not verified (a signed plugin without keys is rejected); a non-empty list means every WASM plugin must have a `signature` in its manifest, which is verified against one of the keys. A missing signature or a foreign key means loading is refused. Keys and signatures are created by the `dshr plugin keygen` and `dshr plugin sign` commands — see [PLUGINS.md](PLUGINS.en.md).

## Secrets: `<home>/credentials.json`

Keys entered in Models (or in first-run onboarding) are stored in `<home>/credentials.json` (0600, atomic write) as `{version, revision, values: {REF: value}}`. An environment variable with the same name always takes precedence (so `desktop.env` continues to work), therefore `credentials::resolve` reads env first, then the document.

- The API returns only `configured`/`source`/`masked` — the value does not leave the server (`POST /v1/credentials/describe`).
- Writing — `PUT /v1/credentials/{reference}` (write-only, `1..=4096` printable ASCII, optional `expected_revision`), deleting — `DELETE` with a revision.
- The final provider key is looked up as env → `credentials.json`. Both sources are read by all commands: the resolver is shared (`crates/cli/src/provider_router.rs`), so a profile from `models.yaml` and a saved key work the same in `serve`, `run`, `tui`, `acp` and `schedule`. The profile's reference is checked first, then come the adapters' historical fallbacks: for `anthropic-messages` — `DEEPSEEK_API_KEY`, then `DSH_DEEPSEEK_TOKEN`; for `openai-chat` — `OPENAI_API_KEY`, then `ROUTERAI_API_KEY`. The web row shows this list as `key_env_fallbacks`.

## Models: providers and model lists

The **Models** tab of the web UI (a port of the React section `ui-settings-models`) stores provider profiles in a separate document `<home>/models.yaml` (0600, atomic write). The active route and model remain in `config.yaml` (the `model` section), so editing a profile does not rewrite the rest of the configuration.

```yaml
version: 1
revision: 3
welcome_version: 1      # подтверждённая версия first-run notice
providers:
  deepseek-official:
    protocol: anthropic-messages   # anthropic-messages | openai-chat
    base_url: https://gateway.example/anthropic   # null = каталог/env
    api_key_env: MY_DEEPSEEK_KEY                   # null = каталог
    models:
      - id: deepseek-flash
        name: DeepSeek Flash
        context_window: 1000000
        max_tokens: 64000
        input: [text, image]
        reasoning_efforts:          # false | карта уровень → значение | null
          off: off
          minimal: null            # уровень объявлен, но модель его не держит
          high: high
    retry:                          # null = дефолт адаптера
      mode: normal                  # normal | always
      max_retries: 5
      retryable_codes: [EMPTY_RESPONSE, RATE_LIMIT, SERVER, TIMEOUT, TRANSPORT]
      backoff:
        initial_delay_ms: 500
        max_delay_ms: 10000
        jitter_ratio: 0.1
```

- A route without a profile uses the built-in catalog: `deepseek-account`, `deepseek-official`, `openai`, `openai-compatible`, `routerai` (alias `deepseek`). A profile can override the endpoint and the key variable name.
- An empty `models` list means "default catalog"; a non-empty one is a contract: the active model cannot be chosen outside the list (`POST /v1/config/model` → 400).
- `reasoning_efforts` is a "level → value on the wire" map. The levels `off`, `minimal`, `low`, `medium`, `high` need not be listed: they are supported by default and get a value from the remap table (`off`→`off`, `minimal`→`low`, `low`→`low`, `medium`→`medium`, `high`→`high`) — as `missing standard levels through high use provider defaults` in upstream. `xhigh` and `max` are opt-in: without an explicit entry the level is not offered and not sent. A `null` value declares the level unsupported: it disappears from the list and is rejected on selection (`POST /v1/config/model` → 400, `dshr serve` → configuration error). The built-in catalog writes `null` for levels not in its list — so DeepSeek models still have exactly `off`/`low`/`high`/`max`.
- A route outside the catalog (a custom provider) must declare `protocol` and `base_url`; `dshr serve` builds it with the same adapter.
- Endpoint priority: `providers.<route>.base_url` → `model.base_url` → env `base_url_env` (`DEEPSEEK_BASE_URL`/`OPENAI_BASE_URL`) → catalog.
- Keys are not written to the file: the profile stores the variable **name**, while the value is read from the environment (`desktop.env` on desktop). The web UI shows only the "key found/not found" state. The **Fetch available models** button queries the endpoint for its catalog (`POST /v1/config/providers/discover`) with the same variable name and offers to select models; only the selection goes into the file.
- `retry` — the request retry policy: `normal` retries only the listed codes (the five transient ones by default) up to `max_retries`, `always` — any error until success or cancellation. Backoff is exponential from `initial_delay_ms` with a ceiling of `max_delay_ms` and symmetric jitter (`0..1`); the provider's `Retry-After` is honored and also capped by the ceiling. Empty fields take the defaults (5 / 500 / 10000 / 0.1), `null` — the adapter default. The policy is executed by the DeepSeek and OpenAI-compatible adapters in all commands.
- `welcome_version` — the last acknowledged first-run notice version (the web UI shows the notice while the value is less than the current version); written by a separate `POST /v1/config/providers/welcome` and not part of the profiles' revision-fence.
- `revision` — a monotonic revision; every write through the API sends the revision it read, and a stale one gets `409`.
- `dshr serve` applies profile/list/key changes without a restart: a write through the API rebuilds the adapter immediately, an external file edit is picked up by the poller (`DSHR_SETTINGS_POLL_MS`, default 2000 ms, `0` — disable). A new turn sees the new adapter; if a rebuild fails, the settings remain saved and turns continue to be served by the previous one. Other commands (`run`/`tui`/`acp`/`schedule`) build the provider at startup. Details — [ADR-044](adr/044-live-provider-reload.en.md).
### `model.reasoning_effort`

The reasoning effort level of the active model lives in `config.yaml` (the `model.reasoning_effort` field), not in `models.yaml`: the provider document describes **which** levels the model supports (`reasoning_efforts`, a level → value map for the provider, where `null` means the level is declared but unsupported), while the user's choice is a single value.

- An empty/missing field (or the **Provider default** item in Models) removes the `model.reasoning_effort` key from the configuration: the request goes out without a reasoning parameter.
- The value must be a supported level of this model (otherwise `POST /v1/config/model` → 400): the standard `off`…`high` are supported unless the profile marks them `null`; `xhigh`/`max` — only by explicit entry. For a model missing from the profile, the general level list is checked: `off`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max`.
- The level is resolved to the provider value from `models.yaml` (`reasoning_efforts.<level>`) and passed to the adapter by any command that builds the provider; an undeclared level is not silently dropped — the command warns and sends it as is (permissive), while a level declared but unsupported by the protocol is rejected before the network request.
- What goes on the wire differs: DeepSeek Messages — `thinking` plus `output_config.effort` (for `off` — only `thinking: disabled`); OpenAI-compatible — a flat `reasoning_effort` for `gpt-oss` models, a nested `reasoning.effort` for the other `gpt-*`, nothing for the rest ([ADR-043](adr/043-reasoning-effort-wire.en.md)).
- The field is read by all commands through the shared resolver; `dshr serve` applies an edit of the active route without a restart, `run`/`tui`/`acp` — on the next launch.
