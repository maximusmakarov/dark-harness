[Русский](2026-12-22-settings-parity.md) | English

# I1 — Settings parity with DSH 0.3.0-rc.4 (t2)

English | [Русский](2026-12-22-settings-parity.md)

Status: implementation complete, all verification commands green.

## Result

The hand-written General/Models/Quality/Search panel on the official React
shell (`/`) is replaced by the official **ui-settings-general** Settings shell.
The official package is vendored unmodified from the npm tarball
(`@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4`, MIT; attribution in
`docs/ATTRIBUTION.en.md` and `crates/server/assets/vendor/ui-settings-general/README.dshr.md`
with the upstream `LICENSE`).

The shell mounts the modal through the official slot ledger:

* **General** — official rows contributed by the official packages
  (`Appearance`, `Font size` + fonts, `Work details`, `When to Collapse Work
  Details`, `Replies After Collapse`, `Show coding view`, `Performance & usage`,
  `Send behavior while busy`, `Keyboard shortcuts`, `Current version`) plus
  Dark Harness rows in the same ledger: `Language` (8 locales), `Default
  session permission`, `Personalized recommendations`, `Enable new file
  preview`, `Upload session log when using the official model API`.
* **Models** — provider list (Account, DeepSeek API, every installed catalog
  adapter, third-party profiles), API key mask / Show / Replace / Clear
  (staged), model rows (id, name, context window, max tokens, Text/Image,
  Use), Add model, Restore defaults, advanced Base URL, Retry policy
  (inherited / transient / all, max retries, codes, initial/max delay,
  jitter), Fetch available models, Add custom provider, Delete with
  confirmation. Uses the existing Host provider/credential APIs
  (`/v1/config/providers*`, `/v1/credentials/*`, `/v1/config/model`), so the
  live provider, `models.yaml` and `credentials.json` remain the single
  truth. Keys stay write-only; only the masked credential preview crosses to the page.
* **Agent presets** — the Host's real `coding`, `plan`, `question`,
  `orchestration` TurnPresets: default badge, Set as default (writes
  `agent-preset-registry.selectedDefault` and `ui.default_preset`), read-only
  configuration dialog, Escape closes.
* **Account** — conditional section: without a real account credential/service
  `settings.section account` is not registered (hidden while loading and after
  sign-out). The local credential page was removed; the Host provides no OAuth,
  balance or top-up.
* **Remote connection** — Web-only tab (never registered on Desktop): real Host
  API `/v1/remote-connection/*`, QR login (Create/Regenerate/Cancel, countdown,
  expiry, login link with fragment secret), Pairing requests Approve/Deny,
  Device management (status, last sign-in, Sign out with confirm, Reload) and
  persisted devices.
* **Plugins page** (not `settings.section`) — Installed/Discover tabs and the
  **Built-in plugin settings** list in official order: **Subagent** (limits +
  model selection), **Web search and fetch** (providers, results per search,
  max searches, billing, legacy key/base URL), **Agent loop** (parallel tool
  calls), **Shell** (timeout, output cap). Pages only appear when the Host
  serves their namespaces; Save/Reset/validation/conflict are real.

The official shell supplies the 824×800 modal, 212 px navigation, responsive
full-viewport strip, Escape/focus handling, connection chrome, section
factory, modal portal and 8-locale dictionaries. The `ui-chat`, `ui-theme`,
`ui-conversation` and `ui-shortcuts` rows are the official React components.
The Dark Harness-authored pages carry English and Russian copy and fall back
to English for the remaining six locales; the official shell chrome and rows
have all eight official dictionaries.

## Host settings document (I1-11)

`crates/server/src/host_settings.rs` adds one JSON document
(`<home>/settings.json`, mode 0600):

```json
{"revision": 3,
 "namespaces": {"ui-theme": {"revision": 2, "user": {"preference": "dark"}}}}
```

The resolved view is defaults → user layer. Each namespace carries a
monotonic revision; a stale `expectedRevision` is answered with
`409 {"error":"settings/conflict","revision":N}` and the stored value is not
touched. A read-only home answers `403 settings/read-only` and reports
`writable:false`; the browser disables write controls from that flag.

| Endpoint | Meaning |
|---|---|
| `GET /v1/settings/describe` | `{writable, hasDocument, namespaces:[{ns, schema, value, base, user, revision, applies:"live", secrets:[]}]}` |
| `POST /v1/settings/update` | `{ns, value, expectedRevision?}` → new namespace view |
| `POST /v1/settings/replace` | same contract as update |
| `POST /v1/settings/mutate` | `{ns, ops:[set/unset path…], expectedRevision?}` → view |
| `POST /v1/settings/open-document` | loopback only; opens the Host document |

A committed write broadcasts `settings/document-updated` on the provider
event feed (`/v1/config/providers/events`, SSE event `settings`). The browser
`configForms` adapter is now real: `get(ns)` returns
`{status, value, base, user, revision, writable}` with `set/unset/mutate`,
one shared `settings.describe` mirror, `whileServed`, and
`developerTools.enabled/setEnabled`; it refreshes on the SSE event, window
focus and after a refused write. The old stub forms are gone.

Runtime projections (t16): `agent-loop.maxParallelToolCalls` is read on every
turn and caps concurrently running parallel-safe read-only tool calls
(`AgentConfig.max_parallel_tools`); `permission.defaultPreset` uses the official
ids and becomes each new session's access; `subagent.maxDepth`,
`maxActiveSubagents` and `subagent-model-selection-settings.enabled/allowedModels`
are enforced in `ServerSubagentRunner` when delegating;
`agent-preset-registry.selectedDefault` drives roster default/gating. The
`web*`, `bash-sandbox`, `pwsh-sandbox` and `session-log-deepseek` namespaces
remain real persisted Host settings for their rows/pages and are explicitly not
claimed as runtime side-effects; `ui-chat.linkOpening` is consumed by the
official ui-chat browser tab, `ui-settings.enabled` gates PTC/Minimal.

Language: `POST /v1/config/ui` now accepts the eight official locales
(`en, zh, ja, es, fr, de, ru, pt`; regional tags map to the base language).
`ui.language` remains the single persisted truth; `document.documentElement.lang`
and every mounted official/custom row switch live without a reload.

## Explicitly unsupported by this Host (not fake stubs)

* Account balance, recharge bonus, usage/top-up links, browser OAuth sign-in:
  no account Remote exists, so the Account section is not registered.
* DeepSeek chat import: the import plugin/namespace is not served, so the row
  is not registered (same as the official conditional registration).
* Desktop-only update channel: shown only in the Desktop shell (`desktop=1`/Tauri); absent in Web.
* `openai-responses` / Gemini protocols: the Add provider form offers the
  choices and sends them to the Host; the adapters are not implemented, so the
  Host returns its typed error (OpenAI Chat Completions and Anthropic Messages
  are routed).

## Files

* `crates/server/assets/vendor/ui-settings-general/` — vendored official
  package (`client.js`, `LICENSE`, `README.dshr.md`, `checksums.txt`).
* `crates/server/assets/next/settings-panels.js` — Models, Agent presets,
  Remote connection (Web) and the remaining General rows, registered via the
  official `settings.section` / `settings.general*` slots; built-in plugin
  settings pages.
* `crates/server/assets/next/next.js` — mounts ui-settings-general, real
  host-backed `configForms`/`remote.settings` services, toolbar/hash opening,
  Plugins tabs + built-in settings, 8-locale language handling; the old
  miniature Settings panel code is removed.
* `crates/server/src/host_settings.rs` — unified settings document and HTTP
  API; routes in `lib.rs`; `next_shell.rs` serves the new page script.
* `crates/server/src/settings_api.rs` — eight-locale validation.
* `crates/server/tests/http.rs`, `crates/server/tests/ui_config.rs` — contract
  tests for describe/mutate/update/conflict/read-only/projections/locales.
* `scripts/web-e2e.py` — new official-shell Settings coverage.
* `docs/ATTRIBUTION*.md`, `crates/server/assets/vendor/ui-settings-general/{LICENSE,README.dshr.md,checksums.txt}`
  — provenance/attribution. Root THIRD_PARTY_NOTICES and the vendor registry were
  intentionally left unchanged: they are outside this contract's inScope.

## Verification

| Command | Result |
|---|---|
| `cargo test -p dshr-server` | **passed** — 237 tests, 0 failed |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | **passed** |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | **passed** — 490/490 checks |
| `python3 scripts/check-vendor-inventory.py` | **passed** — 40 vendored, 36 decisions, clean |

The e2e run covers: opening Settings from the toolbar and `#settings`, the
824×800 / 212 px geometry, all five official navigation sections and every
page clickable, all General rows, no legacy JSON panel, 8-language switching
live and after reload, representative saves (action cards, permission, new
file preview, session log) persisting across reload from the Host snapshot,
409 conflict + typed 400 error, Plugins Installed/Discover and the four
built-in pages in order, Agent loop Save → `config.yaml` → reload → Reset to
default → invalid-number error, plus the existing legacy `cargo`/desktop and
web-e2e checks.

## Repair round 2 (t12)

- **Desktop Settings…/tray:** `show_settings` and `open_app_settings` navigate the
  main official-shell webview to `?token=…&desktop=1#settings`; the tray Settings…
  item calls `open_app_settings`; the hand-written `crates/desktop/ui/settings.html`
  is deleted and a missing server shows the recovery window. The Desktop-only
  Update channel row (`update_state`/`save_update_channel_form`) and the
  `desktop=1` variant are covered by e2e and by the unit test
  `desktop_settings_entry_routes_to_the_official_shell`.
- **Account:** the unconditional local Account page was removed; without a real
  account credential/service `settings.section account` is not registered (hidden
  while loading and after sign-out).
- **Remote connection (Web only):** real Host API
  `/v1/remote-connection/{state,qr,qr/cancel,request,pairing/decide,devices/{id}}`
  and UI QR (Create/Regenerate/Cancel, countdown, expiry, SVG code and login link),
  Pairing requests (Approve/Deny), Device management (current first, status, last
  sign-in, Sign out with confirm, Reload). Devices persist in
  `<home>/remote-connection.json`; the ticket is single-use with a fragment secret.
  Desktop never registers the section.
- **Agent presets:** Host API `/v1/agent-presets/{list,read,composed,select,creator}`;
  the roster is the real `TurnPreset` registry plus PTC/Minimal hidden when Show
  coding view is OFF (a PTC/Minimal default resets to Coding). UI: built-in/custom
  groups, default, Creator (starts a real new Creator Session with the orchestration
  preset), View configuration shows the actual read-only YAML (role, systemPrompt,
  allowedTools, turnPreset, default) from the Host.
- **Models:** Reasoning levels editor (`reasoning_efforts`), drag-order (`draggable`
  + ↑/↓, persisted in `models.yaml`), Third-party model provider tab (Host catalogue:
  OpenAI/RouterAI/OpenAI-compatible, real profile and credential) and OpenAI
  Responses / Gemini API protocol choices (the Host returns its typed
  unsupported-protocol error — adapters are not implemented yet).
- **Attribution:** the package is back in `crates/server/assets/vendor/ui-settings-general/`;
  `decisions.json` has the vendored provenance (tarball sha256/integrity),
  `THIRD_PARTY_NOTICES.md`/`.en.md` have the package row and a provenance section
  (version/tag/commit/path, MIT); `check-vendor-inventory.py` clean (41 vendored,
  35 decisions, 41 provenance).
- **Documentation:** switchers on line 1 of every pair, EN mirror
  `2026-12-22-settings-implementation.en.md`, fixed Cyrillic and fences in EN;
  `python3 scripts/check-doc-pairs.py` — 0 problems.

## Repair round 3 (t14)

- **Desktop Update channel completed:** the custom row mirrors the official Desktop
  channel flow — **Stable**, **Development** (beta) and **Nightly**; Nightly is
  hidden until unlocked by five clicks on the row title; the unlock opens a
  warning confirmation and persists in `<home>/desktop-update-nightly-unlocked`.
  Every channel change opens a confirmation dialog (Cancel keeps the current
  channel and writes nothing); confirm shows a spinner, invokes the Tauri
  `save_update_channel_form` (or the Desktop-shell Host endpoints
  `/v1/desktop/channel|unlock-nightly`), settles against the real status and shows
  the toast `Update channel changed`. Desktop Rust (`updates.rs`, `main.rs`) gained
  `UpdateChannel::Nightly`, `nightly_unlocked`/`unlock_nightly`, the
  `unlock_nightly_channel` command, Nightly release parsing and locked-channel
  refusal; `UpdateStatus.unlocked` is surfaced. Server `GET /v1/desktop/update`
  returns `unlocked` and the nightly channel; POST channel/unlock-nightly persist
  the same files. Desktop unit test `nightly_channel_requires_unlock_and_persists`,
  server contract test `desktop_update_channel_nightly_requires_unlock_and_persists`
  and e2e cover change, cancel, spinner/toast, unlock confirm/cancel, persisted
  reload and switching back to Stable.
- **Custom group visible:** Agent presets always renders the **Custom** group even
  when the Host has no user presets (empty message), and **Creator** moved inside
  that group alongside it (no standalone block outside groups). E2E asserts the
  visible Custom group, its empty marker and Creator inside it (not only builtin
  + Creator).

## Repair round 4 (t16)

- **Link opening row:** `file-sidebar.js` registers the official `browser` tab
  type (`sidebarRightTabs`) and renders a real browser tab (URL bar + sandboxed
  iframe); this activates the official `ui-chat` `link-opening` row (In-App
  Sidebar / Default Browser), persisted in `ui-chat.linkOpening` and covered by
  e2e through both values and reloads.
- **DeepSeek chat import:** new Host module `chat_import.rs` with a real
  `deepseek-chat-import` namespace and `/v1/deepseek-chat-import/{limits,upload,account}`:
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
  section, validation, default model restricted to allowed), saves subagent
  limits and model namespace independently with per-namespace errors; e2e covers
  selection, reload persistence and unavailable saved model removal.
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
  empty/error states), and discovered models are sent on create; e2e covers the
  discovery path and creates/cleans a real provider.
