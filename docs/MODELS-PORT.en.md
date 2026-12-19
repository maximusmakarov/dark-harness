[Русский](MODELS-PORT.md) | English

# Port of the Models section (`ui-settings-models`)

Behavior reference: upstream `deepseek-harness@39163dd`, package
`packages/client/ui-settings-models` (README, `src/client` and tests).
The goal is to port the user-facing surface into the native `dshr` web UI, not to
copy React code: `dshr` has no React shell context, DSH settings engine
and provider catalog, so equivalents are built on Rust/Leptos.

> **The port is complete in branch `models-port-wip`.** Stages 1–4 on `main`; round 161
> closed the live-reload slice of stage 6 (R12, R14, R15, R28–R30); round 162 closed
> stage 5 (R5, R26, R27) and stage 7: `dist` was rebuilt, browser e2e covers
> onboarding, live refresh and `409`, full gates and manual smoke passed.
> [PERF-PLAN](history/PERF-PLAN.en.md) remains the priority for other work.

## Status as of 07.12.2026

Rounds 140–155 closed the main scenarios: catalog, profiles, keys, discovery,
retry, reasoning, slots and i18n. That was a **functional equivalent**, not
full behavioral parity: comparison against the upstream README and `src/client`
shows 30 discrepancies (R1–R30 below). The full port proceeds in stages 0–7,
each stage a separate green slice; the R1–R30 table is updated as items close.

**Closed in round 156 (stages 0–1):** R1–R4, R6–R9, R19; R12 partially
(effective reference and missing variable name; the env-fallback list is stage 2).
**Closed in round 157 (stage 2):** R10, R11, R16–R18; R12 partially (the env-fallback
list remains).
**Closed in round 158 (stage 3):** R13, R20–R24.
**Closed in round 159 (stage 4):** R25.
**Closed in round 161 (live-reload slice of stage 6):** R12, R14, R15, R28–R30.
**Closed in round 162 (stage 5 and stage 7):** R5, R26, R27; `dist`, browser e2e,
full gates.

## What already exists (rounds 140–155)

- Catalog of five providers (`deepseek-account`, `deepseek-official`,
  `openai`, `openai-compatible`, `routerai`; alias `deepseek`) with protocol,
  default endpoint, base URL and key env variables, summary and
  initial model list.
- Profiles document `<home>/models.yaml`: `version`, monotonic `revision`,
  `providers` (protocol/base_url/api_key_env/models), atomic write 0600,
  revision fence (`409`), validation of all fields.
- API: `GET /v1/config/providers`, `PUT /v1/config/providers/{id}` (full
  replacement), `DELETE …?expected_revision=N`; `POST /v1/config/model` accepts
  a custom route with a profile and validates the model against the list.
- Web UI: provider rows (key dot, active/defaults/protocol tags),
  a separate editor card (base URL, key variable name, model list
  with id/name/context/max output/input types and reasoning levels),
  add from catalog, custom provider, activation, profile deletion with
  confirmation, saving with revision.
- Reasoning effort selector on the active model (round 148): the level from
  `config.yaml` → `model.reasoning_effort` → the provider value, in both
  adapters.
- `dshr serve` resolves the profile (endpoint, key, custom protocol, retry
  plan, reasoning effort) and warns honestly if the active model is no longer
  in the list.
- Retry policy (normal/always, maxRetries, codes, backoff) is editable,
  stored and executed by the adapters (rounds 142, 153).
- Endpoint model discovery with a picker (`Fetch available models`, checkboxes,
  filter, Update list) — round 143.
- Key storage `<home>/credentials.json` (0600, write-only API, env
  takes precedence) and the key in onboarding — round 146.
- Slots `settings.models.provider-card` (in the bridge — `settings.models.card`) and
  `settings.models.footer` — round 145.
- i18n ru/en for the section via `ui.language` — round 151.
- `thinkingLevelMap` level semantics, including `null` and `minimal → low`
  (round 153); the reasoning toggle takes levels from the catalog (round 155).

## Stages

| Stage | Scope | Status |
|---|---|---|
| 1 | Catalog, profiles, model list, API, serve resolution | ✅ round 140 |
| 2 | Custom provider in UI (id/protocol/endpoint/at least one model) — ✅ round 141; `/v1/models` discovery with picker — ✅ round 143 | ✅ |
| 3 | Reasoning-level editor — ✅ round 141 (save/validation), effort sending by both adapters + selector in UI — ✅ round 148; retry policy (normal/always, maxRetries, codes, backoff, execution in adapters) — ✅ round 142 | ✅ |
| 4 | Delete confirmation modals and first-run notice (`welcome_version`) — ✅ round 144; slots `settings.models.provider-card`/`.footer` in their own regions — ✅ round 145; DeepSeek onboarding with key, i18n ru/en — ✅ round 151 | ✅ |
| 5 | Key storage — ✅ round 146; onboarding (`credential_onboarding`, desktop marker, two steps, any-usable, "Configure later"), slots and `settings.models.sign-in` — ✅ round 162 | ✅ |
| 6 | **Full behavioral parity R1–R30**: live apply/R12/R14/R15/R28–R30 — ✅ round 161; R5/R26/R27 — ✅ round 162 | ✅ |
| 7 | Closure: exceptions recorded, all R closed, `dist` and docs updated, full gates | ✅ round 162 |

## Full port: remaining work (audit `39163dd`)

This is a fixed backlog. `Now` is the actual behavior before the stage; `Stage` is
the wave of work from the "Order of work" section.

### Catalog, document, rows

| ID | What remains | Now | Stage |
|---|---|---|---|
| R1 | `display_name` of a custom route is not saved | ✅ `ProviderProfile.display_name`, write via API and UI, header/tag; a catalog route cannot be renamed | 1 |
| R2 | Row order | ✅ account → official → catalog → custom (by id); the active route is in its own rank | 1 |
| R3 | Error in one profile breaks the whole page | ✅ `load_lenient` + `validate_provider`; a row with `error`, the valid profile is preserved; a serde error of the file remains a document-level error | 1 |
| R4 | Catalog does not carry model input types | ✅ `CatalogModel.input` and `input_default` in the row; UI inheritance — stage 3 | 1 |
| R5 | No `ui.credential_onboarding` and desktop marker | ✅ `ui.credential_onboarding` (default `true`) and `DSHR_DESKTOP` in `/v1/health`; desktop suppresses both steps, the flag only the key step | 5 |
| R6 | Row does not expose `declared/editable/signed_in/usable/key_reference/missing_variable/base_url_env` | ✅ all fields in the `GET /v1/config/providers` response | 1 |
| R7 | Account row is editable | ✅ read-only: no Edit/Delete, "Signed in" present; "Use" kept as a difference | 1 |
| R8 | Provider deletion goes "profile → key" | ✅ key → profile; the account profile cannot be deleted | 1 |

### Key and API

| ID | What remains | Now | Stage |
|---|---|---|---|
| R9 | Key: `NAME=value` and quotes are accepted | ✅ `valid_api_key` on the server and in the UI; `NAME=value`, matching quotes and spaces are rejected | 1 |
| R10 | Editable "key variable" field | ✅ a single API-key input; the effective reference is shown as a hint with its source | 2 |
| R11 | No staged removal and no copy/cut blocking | ✅ Backspace/Delete stage removal until Save, Cancel preserves, the saved mask blocks copy/cut | 2 |
| R12 | No env-fallback hints and missing variable name | ✅ effective reference with source, missing variable name and `key_env_fallbacks` list next to it; web row-parsing test | 1, 2 |
| R13 | Discovery does not carry capacities/input from the response | ✅ server parses `context_window`/`max_tokens`/`input`, merge fills only new rows | 3 |
| R14 | No SSE config updates | ✅ `GET /v1/config/providers/events` sends `providers`/`apply_error`/`resync`; the page is subscribed and merges the snapshot by revisions | 6 |
| R15 | No live apply | ✅ provider `RwLock` slot, reloader from CLI, reload after writes and external-change poller; `restart_required` is always `false` | 6 |

### Editor

| ID | What remains | Now | Stage |
|---|---|---|---|
| R16 | Retry: inheritance of empty fields | ✅ empty fields remain `Option::None`, the placeholder shows the inherited value, the body sends `null`/omits the field | 2 |
| R17 | Retry: custom code, bounds, backoff fold, policy deletion | ✅ Add/Enter, bounds and cross-rules, backoff fold by stored fields, default mode with empty fields = inheritance | 2 |
| R18 | No "Customized settings"/"Model options" folds, save error outside the card | ✅ both folds, error and `role=alert` inside the card, Save disabled on invalid retry | 2 |
| R19 | Fixed ID only for custom; custom display name is lost | ✅ new provider ID is editable, existing one is not; display name is written to the profile | 1 |

### Models

| ID | What remains | Now | Stage |
|---|---|---|---|
| R20 | No expand/collapse of a model row and capacity hints `1M`/`128K` | ✅ the row shows id, expands into options; placeholders `1M`/`128K` | 3 |
| R21 | Input types are always materialized as `["text"]` | ✅ `Option<InputTypes>`, catalog fallback, empty `input` on inheritance, at least one type | 3 |
| R22 | No reorder (drag + keyboard) and order saving | ✅ drag handle and ↑/↓ move the whole row, order is saved to `models.yaml` | 3 |
| R23 | Reasoning rows: alphabetical order, editable `off` value, level change does not reset value | ✅ escalation order, `off` value disabled, value follows the level/resets to `off` | 3 |
| R24 | No inline validation of duplicate model ids | ✅ duplicate is highlighted on the row before Save; the server still checks the write | 3 |

### Add, first run, slots

| ID | What remains | Now | Stage |
|---|---|---|---|
| R25 | Add card: two independent buttons instead of one card with modes | ✅ one button and a card with modes, the panel mounts once and preserves the selection, disabled mode with a reason, switch blocked during write/interrogation | 4 |
| R26 | First run: welcome only inside Models, one step instead of two | ✅ shell onboarding: welcome → key; any-usable gate, "Configure later", desktop suppression, durable `welcome_version` | 5 |
| R27 | Slots: `entryKey=route`, incomplete owner props, no `settings.models.sign-in` | ✅ `entryKey=settingsNs=route`, `settingsPath=[]`, owner props with `declared`/`defaultBaseURL`/`baseURLEnv`, global region `settings.models.sign-in` | 5 |
| R28 | No live update and draft preservation | ✅ a live snapshot does not reset an open draft; `409` reloads the snapshot and keeps the card for a retry Save | 6 |
| R29 | "Applies after restart" texts remain | ✅ removed from `ModelsLabels`, UI and note; messages say "applied" | 6 |
| R30 | No ADR on live reload, tests/e2e/docs do not cover new scenarios | ✅ ADR-044 Accepted; `live_reload` 5 server tests, CLI process e2e (write + external edit), web tests for merge/feed and owner props; browser e2e 31/31 covers onboarding, live refresh and `409`; API/SERVER/CONFIG/ROUNDS updated | 6, 7 |

## Closure criterion for the full port

For every behavior from the upstream README, one of the following holds:

1. the behavior is implemented in `dshr` and covered by a test (unit/integration/e2e);
2. the behavior is recorded in "Differences from the original" with a reason.

Plus stage 5 is closed: changing the active model, endpoint, retry and key
applies in `dshr serve` without a restart; on a failed reload the
previous provider keeps working, and the UI shows diagnostics.

## Order of work

| Stage | Content | Gate |
|---|---|---|
| 0 | Record R1–R30 in this document, ROADMAP and TECH-DEBT | links/tables consistent |
| 1 | Catalog: `display_name`, order, lenient validation, catalog input types; row API flags, `valid_api_key`, deletion order, discovery metadata; base UI row | config/provider_settings/web tests |
| 2 | Editor: key UX (single field, staged removal, copy/cut, env hint), retry inheritance/custom code/bounds/fold, folds, inline errors | web + server tests |
| 3 | Models: expand/collapse, capacity `1M`/`128K`, input inheritance, reorder, restore, reasoning order, inline duplicates, discovery metadata | web/e2e |
| 4 | Add card: one card, modes, panel preservation, lock, disabled reasons | e2e |
| 5 | First run: `credential_onboarding`, desktop marker, two-step shell onboarding, account row, slots (`entryKey=settingsNs`) | health/server/e2e |
| 6 | Live apply: `RwLock<provider>`, reloader, poller, SSE, live UI, removal of restart texts, ADR-044 — ✅ round 161 (e2e scenario — stage 7) | server/web tests |
| 7 | Closure: all R ✅/exceptions, docs, `dist`, full gates, manual smoke | `scripts/check.sh` |

## Differences from the original (intentional)

- The model document stores only the variable name; the value is in the environment or
  in a separate `<home>/credentials.json` (0600, write-only API, env takes precedence).
- There is one active route (`config.yaml` → `model`), not a set of live adapters:
  `dshr serve` applies edits without a restart (round 161), the other commands
  build the provider at startup.
- The catalog reflects only `dshr` adapters (DeepSeek Messages and
  OpenAI-compatible), not the full upstream pi-ai catalog; Anthropic/Gemini
  will appear together with the adapters. Therefore Gemini level restrictions,
  `inputModalities`, native-auth chains (Bedrock/Vertex/OAuth) and the
  Responses API are not ported.
- Upstream React primitives/slots are not reused: the section renders in the
  Leptos shell; slots for plugins are provider-card/footer.
- Per-model `thinkingLevelMap` is ported with upstream semantics (round 153):
  standard levels `off`…`high` may be omitted — they get
  a value from the remap table (`minimal`→`low`), `xhigh`/`max` are opt-in, and
  `null` declares a level unsupported. A difference remains: thinking budgets
  (`thinkingBudgetTokens` on older Anthropic models) and
  `output_config.effort` are not remapped by model family — the value from
  `models.yaml` goes through as is, and the OpenAI adapter, when effort is absent,
  does not send a reasoning parameter at all (upstream substitutes `high` and always sends
  `thinking`) — see `docs/adr/043-reasoning-effort-wire.md`.
- Reasoning is read by all commands: resolution is shared (round 152), so
  `run`/`tui`/`acp`/`schedule` are no longer env-only.
- `models.yaml` is a strict schema with full profile replacement and a revision fence, not DSH's
  settings engine with path-ops; unknown fields of the document are a schema
  error, not a preserved tail.
- The account catalog is static: DeepSeek Account live listing is not ported,
  the account row is read-only, but keeps the "Use" action while the shell has no
  composer picker.
- Languages — ru/en: `Lang` is shared with CLI/TUI, upstream's eight locales are not
  ported (decision recorded in PARITY/TECH-DEBT).
- The composer model picker is a shell-level concern, not the section's; it remains a separate
  task. The settings-namespace setup-card is not duplicated: the first key is collected by the
  onboarding step; a missing provider is added via Add.
- `settings.onboarding` is not mounted: the shell has no coordinator for plugin
  steps; onboarding is the shell component `Onboarding` (welcome → DeepSeek key),
  not the Models section. `settings.models.sign-in` is mounted globally, so the
  sign-in plugin is available to both onboarding and the Models page.
- Pixel diff is not a gate: structure, states and behavior are ported;
  visual tokens follow the current `dshr` CSS.
