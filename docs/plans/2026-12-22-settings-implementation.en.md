[Русский](2026-12-22-settings-implementation.md) | English

# I1 — Settings parity implementation with DSH 0.3.0-rc.4

Date: 2026-12-22. Contract: t2 (I1), repair round 2 (t12). Detailed report:
[2026-12-22-settings-parity.en.md](2026-12-22-settings-parity.en.md).

## What was done

1. **Official Settings shell.** Vendored unmodified
   `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4` (MIT, tarball sha256
   `a680533f…dc21d`) in `crates/server/assets/vendor/ui-settings-general/`
   (LICENSE, README.dshr.md with repo/tag/commit/path, checksums.txt,
   provenance in `decisions.json` and a row in `THIRD_PARTY_NOTICES.md`/`.en.md`).
   It provides the 824×800 modal, 212 px navigation, mobile strip, Escape/focus,
   portal, section factory, connection chrome and General groups. Appearance,
   Font size, Work details, Show coding view, Performance & usage, Send
   behavior and Keyboard shortcuts rows come from the official vendored
   `ui-theme`, `ui-chat`, `ui-conversation` and `ui-shortcuts` packages.
2. **Dark Harness pages** (`crates/server/assets/next/settings-panels.js`) are
   registered through the official `settings.section` and `settings.general*.item`
   slots: Models (10), Agent presets (20), Remote connection (25, Web only);
   Language, Default session permission, Personalized recommendations, Enable
   new file preview, Upload session log. The old hand-written
   General/Models/Quality/Search JSON code is removed.
3. **Conditional Account removed:** this Host has no real account
   credential/service, so `settings.section account` is not registered (like
   the official conditional registration; hidden while loading and after
   sign-out). The local credential page was removed rather than disguised.
4. **Remote connection (Web only):** new Host service
   `crates/server/src/remote_connection.rs` with `GET /v1/remote-connection/state`,
   `POST /v1/remote-connection/qr` (single-use ticket + secret in fragment,
   TTL 120 s), `POST /v1/remote-connection/qr/cancel`,
   `POST /v1/remote-connection/request` (public capability request),
   `POST /v1/remote-connection/pairing/decide` (Approve/Deny) and
   `DELETE /v1/remote-connection/devices/{id}` (Sign out). Devices persist in
   `<home>/remote-connection.json`; the UI shows devices, requests, QR
   countdown/expiry, Copy and Reload. Desktop never registers the section.
5. **Desktop Settings…/tray → official modal:** `show_settings` and the
   `open_app_settings` command navigate the main official-shell webview to
   `…?token=…&desktop=1#settings`; the tray Settings… item calls
   `open_app_settings`. The hand-written `crates/desktop/ui/settings.html`
   was deleted, its legacy template/tests removed, and a missing server shows
   the recovery window. The Desktop-only **Update channel** row (`update_state`,
   `save_update_channel_form`) and `desktop=1` mode are covered by e2e; the
   Web-only Remote connection is not registered on Desktop.
6. **Agent presets:** new Host API `GET /v1/agent-presets/list|read|composed`,
   `POST /v1/agent-presets/select`, `POST /v1/agent-presets/creator`
   (`crates/server/src/agent_presets.rs`). The roster is the real
   `dshr-agent::TurnPreset` registry (Coding, Plan, Question, Orchestration)
   plus PTC/Minimal gated by `ui-settings.enabled` (Show coding view OFF hides
   them and resets a PTC/Minimal default to Coding). The UI shows built-in and
   custom groups, default, Creator (starts a real new Host Session with the
   orchestration preset), and View configuration renders the actual read-only
   YAML configuration (role, systemPrompt, allowedTools, turnPreset, default)
   from `/v1/agent-presets/read`.
7. **Models:** added a **Reasoning levels** editor (switch + level/API value
   rows, add/remove; writes `reasoning_efforts`), drag-order for model rows
   (HTML5 drag + ↑/↓ buttons; order persists in `models.yaml`), a
   **Third-party model provider** tab (installed Host catalogue: OpenAI,
   RouterAI, OpenAI-compatible; creates a real profile and credential) and
   **OpenAI Responses** / **Gemini API** choices in Custom model API. The Host
   currently routes OpenAI Chat Completions and Anthropic Messages; choosing
   Responses/Gemini reaches the Host and shows its typed unsupported-protocol
   error (not a silent no-op).
8. **Plugins page:** Installed/Discover tabs; Built-in plugin settings in the
   official order Subagent, Web search and fetch, Agent loop, Shell — real
   fields, Save/Reset/validation/conflict, hidden without a served namespace.
9. **Host settings API** (`crates/server/src/host_settings.rs`): one document
   `<home>/settings.json`; `/v1/settings/describe|update|replace|mutate|open-document`;
   per-namespace revision fence, `409 settings/conflict`, `403 settings/read-only`
   when `writable=false`, SSE `settings/document-updated`. Real browser
   `configForms`, projections `agent-loop → tools.max_parallel` and
   `agent-preset-registry.selectedDefault → ui.default_preset`.
10. **i18n:** `/v1/config/ui` accepts eight locales (`en,zh,ja,es,fr,de,ru,pt`,
    pt-PT → pt); live switching, `<html lang>`, official strings have all 8
    dictionaries; Dark Harness pages are en/ru with en fallback.
11. **Documentation:** switchers on line 1 of every pair, EN mirrors
    `2026-12-22-settings-implementation.en.md`, corrected Cyrillic/fences in
    EN files; `python3 scripts/check-doc-pairs.py` — 0 problems.

## Verification

- `cargo test -p dshr-server` — **passed**, 237 tests, 0 failed.
- `cargo check --manifest-path crates/desktop/Cargo.toml --locked` — passed.
- `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`
  — **passed**, 490/490 checks.
- `python3 scripts/check-doc-pairs.py` — 0 problems.
- `python3 scripts/check-vendor-inventory.py` — clean: 41 vendored, 35 decisions,
  41 provenance.

## Boundaries

Real Host limits: Responses/Gemini adapters are not implemented (the choice
exists and the Host error is shown); the custom preset group is empty because
the Host does not store user presets; Account OAuth/balance is absent (section
not registered); DeepSeek chat import and Desktop update channel are not shown
in Web. This is reflected in the UI and documentation without fake stubs.
