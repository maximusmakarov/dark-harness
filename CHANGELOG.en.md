[Русский](CHANGELOG.md) | English

# Changelog

## 0.3.0 — 2026-12-15

Dark Harness release (formerly dshr):

- Public project name is **Dark Harness**; repository moved to
  `github.com/maximusmakarov/dark-harness`. Historical technical identifiers
  (`dshr` binary, `dshr-*` crates, `DSHR_*`, `~/.dshr`) are kept for
  compatibility. Origin/attribution is documented in `docs/ATTRIBUTION.md`.
- Windows AppContainer is now the default sandbox (fail-closed when the helper
  cannot create the profile); `DSHR_WINDOWS_SANDBOX` is no longer required.
- Release pipeline signs Windows PE files and the NSIS installer with
  Authenticode when `WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD` are
  configured; macOS Developer ID signing/notarization remains enabled by the
  existing `APPLE_*` secrets. Without secrets the builds remain ad-hoc/unsigned.
- The Homebrew tap formula is synced automatically from the latest release by
  the tap's `sync-formula.yml` workflow (manual script retained).
- Verified on arm64 macOS with the full `scripts/check.sh` gate; local plugin
  check: `dshmarket` works, `@nanmicoder/dsh-agent-teams` and
  `@local/dsh-session-status` need host services that remain a C-full boundary.
- Host compat shim for `@deepseek-ai/dsh-llm` now exposes `LlmError` and
  `ReasoningEffortId`.

## Unreleased

### Human tool-call summaries instead of “Unknown surface event” (2026-12-22)

- The official React shell (`/` and desktop) now mounts the vendored
  `@deepseek-ai/dsh-client-ui-tool` 0.3.0-rc.4. It registers the keyed
  `conversation.chat.node` renderer for `tool-call` and the official per-tool
  rows: instead of the raw `Unknown surface event: tool-call.` fallback the
  user sees one action line (for example, `Read files` → `Read · notes.txt`),
  its state and expandable details.
- `crates/server/src/plugin_web.rs` includes the bundle in the official-shell
  runtime, and `next.js` materializes and applies `ui-tool` next to `ui-chat`.
  The package is in the vendor inventory with 0.3.0-rc.4 provenance (tarball
  sha256 `4553824344bc332a0838fdd9d8383d2bbf098cc5798adf1bf5239a10dd1447c2`),
  `LICENSE`/checksums/README, notices and `decisions.json`; counts updated.
- The `scripts/web-e2e.py --only-tool-call` regression starts a separate server
  and Chrome with one read call: it fails on the old binary (`fallback: 1`) and
  passes after the fix (`fallback: 0`, `[data-tool="read"]`, `Read · notes.txt`,
  `state=ok`). `vendor-ui-smoke.mjs` expects 26 feature packages and supplies
  the VM `TextEncoder`/`TextDecoder` that `ui-tool` needs.

### Tool names and schemas pass provider validation (2026-12-22)

- `ToolRegistry` normalizes every registered tool name to the provider alphabet
  `^[a-zA-Z0-9_-]+$` (invalid characters become `_`), so the scoped name
  `@nanmicoder/dsh-agent-teams` no longer sends `cordis__@nanmicoder/...` or
  `cmd__@nanmicoder/...` to the model. Registration, listing, lookup and prefix
  operations use that same safe name, as do allow/deny filters; MCP, WASM and
  Cordis tools are covered by the shared registry.
- The `@deepseek-ai/dsh-tools` compatibility layer (`projectToolSchema`/`defineTool`)
  now recursively compiles authoring-style boolean `required: true` into the
  parent object's `required` array (including nested `properties`, `items` and
  `oneOf`/`anyOf`/`allOf`). Previously only the top level was converted, and a
  real request containing `agent_teams_create` failed with `Invalid schema ...
  required: true is not of type "array"`.
- Verified with a real DeepSeek request carrying the full live tool set: after
  the fix the reply succeeded (`OK`), the live `/v1/tools` had 262 tools, zero
  names outside the pattern and zero boolean `required` fields. Regressions:
  `scoped_plugin_tool_names_are_provider_safe`,
  `scoped_package_names_register_provider_safe_tools` and
  `dsh_define_tool_compiles_nested_required_flags`.

### Recompaction reuses the previous summary (2026-12-22)

- `Session::derive_messages_until` now projects history like
  `derive_messages`: the latest `compaction` is the first summary and events
  at or before its `replaced_until_seq` are omitted. The second
  `maybe_compact` used to rebuild the transcript from the entire history and
  sent ~1.2M tokens to the summarizer (HTTP 400 maximum context length), so
  the turn failed with `compaction failed` before the main request.
- `maybe_compact` no longer re-summarizes the same boundary while new turns
  have not moved the cutoff (otherwise it would keep summarizing its own
  summary when the kept turns alone stay above the threshold).
- Added regressions `recompaction_uses_previous_summary_instead_of_replaced_events`
  and `does_not_recompact_the_same_boundary_when_kept_turns_exceed_threshold`:
  the second request contains the previous `SUMMARY` and none of the messages
  already replaced. On the affected 43-turn journal the projection reduced
  the summarizer prompt from ~1.05M to ~430k estimated tokens.

### Persist the partial assistant answer on Stop (2026-12-22)

- `BlockAssembler::snapshot_partial` (`dshr-llm`) snapshots already received
  text/thinking chunks and usage without unfinished tool calls: an invalid
  partial tool input never becomes a journaled `AssistantMessage`.
- `dshr-agent` handles every cancel exit after chunks arrived (mid-stream
  `Err(Cancelled)`, the fence after the ordinary stream ends, the final-prose
  stream and its fence) by writing an `AssistantMessage` with the partial
  content before the final `TurnEnd(Cancelled)`; an empty snapshot adds no
  message, a tool flow keeps its already recorded `AssistantMessage` with
  `tool_use` without a duplicate, a cancelled turn never writes `Completed`,
  and seq/usage stay consistent. After reopen/`derive_messages` the partial
  remains in history.
- The official React shell no longer synthesizes a live partial when the
  journal already has an `assistant/message` for that turn (the fallback for
  older journals stays), so Stop does not duplicate the answer and a full
  reload restores the partial and the localized Stopped marker from the
  journal.
- `scripts/web-e2e.py`: the Stop scenario checks `assistant_message` before
  `turn_end(cancelled)`, a full `Page.reload` restoring partial and Stopped,
  no duplicate, and a new successful turn after reload. Agent unit tests now
  cover mid-stream cancel, cancel without chunks, tool-flow without
  duplicates and the final-prose fence; `docs/ARCHITECTURE*.md` and
  `docs/testing/test-cases*.md` were updated.

### Agent Stop button, web-e2e and DSH API profile guard (2026-12-22)

- The official React shell (`/` and desktop) now publishes the live `running`
  flag to the Session controller: the composer primary button becomes a square
  Stop while running with an empty draft; a separate Stop button
  (`data-dshr-composer-stop`) appears for a non-empty draft or attachments when
  no submission is in flight, while an in-flight submission uses the vendored
  interruptible Stop without a duplicate. Both are localized (`input.stop`:
  ru/en), keyboard reachable and call the existing
  `POST /v1/sessions/{id}/cancel`; the partial answer and draft survive, and a
  new turn can be sent after cancelling. Double Escape runs through the
  vendored `installStopShortcut` (`observeFixedInput`/`stopSequenceMs`) and
  ignores modals, terminals and approval keys. During a live window
  `loadTranscript` compares the fresh detail with the terminal `turn_results`
  count; once the turn is terminal/non-running it closes the live window and
  applies the transcript, so a fast turn that finished before the EventSource
  subscription no longer gets stuck.
- The Leptos `/legacy` shell shows the same square Stop button
  (`composer-stop`) only while a turn is active; it is hidden when idle, with
  localized `aria-label`/tooltip (`stop_generating`: ru/en) and the draft
  preserved.
- `scripts/web-e2e.py`: added live Stop checks in React and `/legacy`
  (running → visible, en/ru aria-label/localization, square glyph, focus,
  click/double Escape → `/cancel` and `turn_end(cancelled)`, idle → hidden,
  partial answer and draft preserved, a new turn after cancel), plus a
  slow-stream test-provider mode. In a local nested agent sandbox the fixture
  Cordis sidecars explicitly get `sandbox.mode: danger-full-access` (normal
  terminals/CI keep the confined default). Full
  `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`:
  524/524 checks; the artificial POST `/turns` delay in the harness is removed.
- The outdated test was renamed to
  `install_requires_confirmation_and_treats_incompatible_versions_as_advisory`;
  links in the current `docs/testing/test-cases*.md` were updated.
- Added `crates/server/tests/api_profiles.rs`: schema 1, non-empty `profiles`,
  unique id/version and the primary profile matching `reference`
  (`version`/`repository`/`tag`/`commit`) in `decisions.json`; the rule for
  adding a new DSH API profile is documented in `docs/COMPATIBILITY*.md`.
  Runtime `engines.dsh`/capability semantics are unchanged.

### Host capability contract v1 (2026-12-22)

- Added `crates/server/src/host_capabilities.rs`: a closed `provided` registry
  (`host.http-routes`, `host.config-forms`, `host.sessions-snapshot`,
  `host.session-projections`, `host.plugin-manager`; all `1.0.0`, owner
  `dshr-host`), the `{schema:1, host:"dshr", provided:[{id,version,owner}]}`
  handshake and lenient parsing of `versions[].capabilities` (`schema:1`,
  `requires:[{id,range}]`; unknown keys are ignored, invalid elements are
  skipped, a future/malformed schema never blocks). Capability versions are
  never compared with `dshrVersion` or a DSH API profile.
- `compatibility_for_plugin` computes a capability block from explicit D
  requirements and the legacy L overlay through the shared `evaluate`: an
  unadvertised id or a range mismatch with the `provided` version yields
  `capability-blocked` with `reason`/`missing`/`owner` (missing deduplicated
  in D→L order), while satisfied requirements return the previous
  `engines.dsh` verdict (advisory/unknown do not block). `force:true`
  bypasses only such a block; the curated official verdict remains
  authoritative in v1.
- The static `host_service_incompatibility`/`HostServiceBlock` was replaced
  by the `LEGACY_HOST_OVERLAYS` table; `connection`/`subagents` for
  `@nanmicoder/dsh-agent-teams` keep the previous `reason`/`missing`/`owner`
  but clear automatically once the host advertises them. The official block
  uses the shared `CapabilityBlock`; an invariant test forbids advertising
  any `missing` id from the official catalog.
- `hostCapabilities` is now top-level in `GET /v1/plugins/market/index`,
  `POST /v1/plugins/market/preview` and `GET /v1/internal/host-info`; the
  install shape is unchanged. The Cordis sidecar copies the handshake from
  host-info (default without a bridge — `{schema:1, host:"dshr",
  provided:[]}`) and publishes a read-only `hostCapabilities` service
  (`snapshot()`, `ctx.inject`).
- Updated OpenAPI descriptions, RU/EN `PLUGINS`, `COMPATIBILITY`, `API`,
  `docs/testing/test-cases` and CHANGELOG; Leptos/React/i18n already render
  capability-block (reason/missing/owner/force) unchanged, with no new
  strings. Added unit/integration/live/sidecar tests for provided/missing,
  version ranges, unknown/malformed declarations, backward compatibility,
  payload and force bypass; existing checks were not weakened. The product
  version, `Cargo.toml`/`Cargo.lock` and API profiles are unchanged.

### Plugins: DSH API profile instead of the product version in engines.dsh (2026-12-21)

- `engines.dsh` is no longer compared with the dshr product version
  (`CARGO_PKG_VERSION`): an explicit DSH API profile source was added at
  `crates/server/assets/vendor/dsh-api-profiles.json` (profile `0.3.0-rc.4`
  from the vendor reference: `dsh-v0.3.0-rc.4` / `0.3.0-rc.4` / `22a53e17…`). A
  range is checked for overlap with the profiles using DSH prerelease
  semantics (`includePrerelease: true`), not npm-gated `satisfies`.
- An `engines.dsh` mismatch is an advisory warning
  (`status: "advisory-mismatch"`, `advisory: true`, `blocking: false`);
  preview/install are allowed without `force`. Absent `engines.dsh` is
  `unknown`/`unverified` (`compatible: null`), not confirmed compatible.
  `0.3.0-rc.1` is only the official catalog provenance, not an API profile.
- The only real blocker is known missing host capabilities:
  `status: "capability-blocked"`, `blocking: true`, `compatible: false`,
  `reason`, `missing`, `owner` (host-service `@nanmicoder/dsh-agent-teams` and
  official-block catalog entries). Preview returns `200` for them; install
  without `force:true` → `400`, with `confirm:true` + `force:true` reaches the
  installer (`forced: true`), while `/v1/plugins/official/install` still refuses
  unconditionally.
- `compatibility` gained `status`, `blocking`, `advisory`, `apiProfiles`;
  `runtimeVersion` is now the DSH API profile (`0.3.0-rc.4`), and the product
  version is reported separately as the top-level `dshrVersion`
  (index/preview/install). `defaultVersion` is the highest stable non-blocked
  version (advisory/unknown are eligible), otherwise the highest non-blocked
  prerelease, otherwise `null`.
- Updated the Leptos UI, the official React shell, ru/en i18n
  (advisory/unknown/blocked/force), openapi, RU/EN docs and tests (profile
  overlap, prerelease, advisory without blocking, capability block with force,
  `defaultVersion`, payload fields, independence from the product version);
  `crates/web/dist` was rebuilt.
- The formal model `formal/MarketInstall.tla` follows the new semantics:
  `CapabilityBlockRequiresForce` (a capability block only with an explicit
  `force`; advisory/unknown install without force) replaced the hard
  `NoIncompatibleInstall`; `CapabilityBlockedVersions`/`AdvisoryVersions` and
  `installForce` replaced `CompatibleVersions`; all `MarketInstall*.cfg` and
  `run_negative.sh` were updated (new negative control
  `MarketInstallBlockedNoForce`, witnesses `ReachAdvisoryRunning`/
  `ReachBlockedForced`), as were docs/formal and docs/testing; `run_tlc.sh` —
  10/10 (MarketInstall/Live 18,720/18,720), `run_negative.sh` — 16 negative
  controls + 22 witnesses.

### Full access without redundant warnings (2026-12-21)

- After choosing Full access, the green floating notice “Full access enabled
  for this session” (which covered the composer text) and the top session
  banner “Full access is active for this session…” are no longer shown. The
  access chip already communicates the mode; server-level `--danger` banners
  and the auto-review warning stay.

### AgentTeams: the plugin now loads and `/agent-teams` is visible in `/` (2026-12-21)

- Why `/agent-teams` was missing: after force-install the plugin did not start —
  host modules `@deepseek-ai/dsh-session`, `dsh-subagent`, `dsh-agent` and
  `schemastery` were absent. Added compatible shims and `ctx.logger`;
  added `HarnessError`, `SubagentError`, `delegationDepthOf`,
  `foldSubagentDescriptor`, `installModelSelection` and a minimal
  Schemastery-compatible builder.
- DSH `defineTool` (`execute(args, exec)`) now receives `exec.agent` with
  `session` and `cwd`; `ctx.subagents` gained `followup`, `sendMessage` and
  `registerContinuableSetup` so registration can finish.
- `/v1/sessions/{id}/commands` now appends `cmd__<plugin>__<name>` commands;
  `/agent-teams` appears in `/` with the hint `[--profile <name>] <goal>`.
  Execution starts a captain turn carrying the activation directive.
- Replay-verified: `/agent-teams probe goal` → `agent_teams_create` →
  `phase: staged`, state at `.agent-teams/probe/team.json`.
- Limit: the full subagent lifecycle (spawn/approve members) is not yet
  verified and depends on further host contracts.

### Session token meter at the bottom (2026-12-21)

- The official ui-chat StatsPills now receive the `tokenUsage` and
  `sessionStats` projections after the session detail loads: the footer shows
  “N tok · Cache hit %” and “N turns M steps · X tok/s”. Clicking usage shows
  Uncached input, Cached input, Cache write, Output; clicking activity shows
  LLM time and Speed.
- `tokenUsage`: `input_tokens` → `uncachedInputTokens`,
  `cache_read_input_tokens` → `cacheReadTokens`,
  `cache_creation_input_tokens` → `cacheWriteTokens`,
  `output_tokens` → `outputTokens`. Speed is output/llm_ms average (TTFT is not
  stored, so this is not decode-only tok/s).
- `projectionFaces` in the React shell are now reactive
  (`projectionObservable` + `setProjectionValues`) and are read through the
  official `useProjection`; previously the faces used immutable
  `nextObservable(undefined)`.

### Marketplace: fast install and honest incompatibility (2026-12-21)

- For a git-sourced market entry, install now prefers the same published
  `name@version` from the npm registry (for `@nanmicoder/dsh-agent-teams@0.1.34`
  the registry install takes seconds instead of a stuck git clone); the git
  spec remains the fallback.
- The Install button shows "Installing…", is disabled while the request is in
  flight (`aria-busy`) and a second click cannot start a duplicate; the server
  holds a single-flight per profile+plugin (a repeat gets 409).
- `@nanmicoder/dsh-agent-teams` is marked `compatibility.compatible=false` with
  a reason (C-full boundary: requires DSH host services dshr lacks) in preview
  and install — instead of an endless download. An explicit override was added:
  “Install anyway” (`confirm:true` + `force:true`) runs the install despite the
  warning. The partial plugin install was removed from the user profile
  (backup in `/tmp`).

### Automatic session titles and a bounded tool budget (2026-12-21)

- `session.auto_title` now actually fires: the missing-title flag is captured
  before the first-prompt fallback, so the generated title can replace it
  (previously the check ran after the fallback and the branch was unreachable).
  Regression: `auto_title_replaces_the_first_prompt_fallback_after_the_first_turn`
  in `crates/server/tests/turn_delivery.rs`. The user profile enables
  `session.auto_title: true`.
- `dshr serve --max-steps` default 64 → 32 so a turn cannot spend requests on
  exploratory work indefinitely; `--max-steps` / `agent.max_steps` still set a
  larger explicit budget, and the `turn.max_steps` error explains how to continue.

### TLA+: TurnDelivery, MarketInstall, SettingsWrite coverage (2026-12-22)

- **Three new models and five positive configurations** in `formal/`:
  `TurnDelivery` (turn loop: BusyExclusive, AssistantOnlyAfterStart,
  ToolUseMatched, TerminalClean, TerminalRecorded, QueueFIFO, CancelMonotonic,
  NoLostTurnRecord; liveness AcceptedTurnTerminal/PendingQuestionResolved under
  Fairness; 1,891 distinct states ×2), `MarketInstall` (PreviewFromSelected,
  InstallTargetExact, InstallRequiresConfirm, CapabilityBlockRequiresForce,
  ScriptsOnlyWithOptIn, NoFalseInstalled, ErrorNotSticky, OriginTruthful;
  RetryEventuallySucceeds/InstallEventuallyDecided; 18,720 ×2) and
  `SettingsWrite` (NoLostUpdate, ConfigRevisionAtomic, RevisionMonotonic,
  StaleRejected, ConflictReturnsCurrent, MirrorConsistent, LockSerializes;
  temporal RevisionNeverDecreases; 4,127). `./formal/run_tlc.sh` — 10/10 pairs
  `all models checked`; the old state counts are unchanged.
- **Negative controls and reachability:** the new `formal/run_negative.sh`
  runs 16 counterexample configurations that violate the named invariant or
  property and 22 witnesses that reach their target states (`all negative and
  witness controls reproduced`); `Bug=` switches historical behaviour
  (mutation set).
- **Found and fixed through the models:** F10 — compaction/policy errors
  returned without `turn_end` (closed by `end_with_attempt`); F11 — 300 s
  negative cache of 502 and a false "Installed" in the market (see the market
  section); F12 — the `config.yaml`/`config.revision` crash window (durable
  `config.revision.pending` + read-time recovery); F13 — Models/Search writers
  outside the lock/fence (shared `settings_lock` + `save_user_config_fenced`);
  F14 — explicitly drawn model boundaries (time, network, bytes, fsync are not
  modelled).
- Docs: `docs/formal/README{,.en}.md`, `docs/formal/AUDIT{,.en}.md`,
  `docs/testing/test-cases{,.en}.md`; report —
  `docs/plans/2026-12-22-tla-coverage{,.en}.md`.

### Settings tab parity with DeepSeek Harness 0.3.0-rc.4 (2026-12-22)

- **Official Settings shell:** the hand-written General/Models/Quality/Search
  panel is replaced by the unmodified vendored
  `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4` package (MIT,
  attribution in `docs/ATTRIBUTION{,.en}.md`); the modal, nav, slots and
  connection chrome are official. General: official rows (Appearance, Font
  size, Work details, Collapse, Performance & usage, Send behavior, Keyboard
  shortcuts, Current version) plus Dark Harness rows (Language — 8 locales,
  Default session permission, Personalized recommendations, Enable new file
  preview, Upload session log).
- **Models:** providers (Account, DeepSeek API, catalog adapters, third-party
  profiles), API key mask/Show/Replace/Clear, model rows, Add model, Restore
  defaults, Base URL, Retry policy (inherited/transient/all, max retries,
  codes, delay, jitter), Fetch available models, Add custom provider with a
  discovery picker, Delete with confirmation; a 409 conflict keeps the draft
  and applies it after refresh; keys stay write-only.
- **Agent presets, Account, Remote connection:** real Host TurnPresets
  (coding/plan/question/orchestration, Set as default), a conditional Account
  section (hidden without an account credential), Remote connection on Web
  only (QR login, pairing Approve/Deny, devices, Sign out).
- **Plugins page:** Installed/Discover + Built-in plugin settings — Subagent
  (limits, catalog-backed multi-select of models; runtime enforces
  maxDepth/maxActive/enabled/allowedModels), Web search and fetch, Agent loop
  (maxParallel → `tools.max_parallel`), Shell; Save/Reset/validation/409.
- **Permissions:** the default `workspace-write` is applied to new sessions;
  `danger_full` does not bypass a read-only server and requires an ack.
- Reports — `docs/plans/2026-12-22-settings-parity{,.en}.md` and
  `docs/plans/2026-12-22-settings-implementation{,.en}.md`.

### Plugin market: loading and installation (2026-12-22)

- **Root cause:** `fetch_index` cached `Err` with a 300 s TTL
  (`plugin_index.rs`): one 502 was served from the cache for five minutes
  (2–3 ms), and after upstream recovery the index stayed 502. The UI ignored
  the `/indexes` error, and `install` returned HTTP 200 on `{ok:false}` while
  the UI said "Installed".
- **Fix:** the negative TTL is bounded to 2 s, `refresh=true` bypasses the
  cache (`/v1/plugins/market/indexes?refresh=true`); preview/install never
  take an error from the cache; an install failure is HTTP 500
  `{ok:false,code,message,output}`, a 180 s timeout is HTTP 504 with
  `kill_on_drop`; `installed_names` reads the live CordisManager.
- **UI:** index loading shows a localized error and Retry, an index selector,
  honest install confirmation and install output; legacy `/legacy` — Retry and
  honest installation.
- **Logs:** `market_failure_line`/`log_market_failure` — route, redacted url,
  reason, cache hit/miss, duration_ms, upstream_attempt.
- Report — `docs/plans/2026-12-22-market-fix{,.en}.md` (I2-01…I2-07).

### Response latency and missing replies (2026-12-22)

- **Root cause:** reqwest total timeout 120 s × 6 attempts + backoff ≈ 735 s;
  `cancel` did not race `send()`; SSE had no attempt/retry/heartbeat;
  compaction/policy errors returned without `turn_end`; there was no restart
  reconciliation.
- **Timeouts and cancellation:** per-attempt header timeout 20 s, 30 s
  per-chunk idle (total timeout removed), default worst-case budget 167.05 s
  ≤ 180 s (`max_retries=0` → 50 s, always → ∞); configurable via
  `DSHR_LLM_ATTEMPT_TIMEOUT_MS` / `DSHR_LLM_STREAM_IDLE_TIMEOUT_MS`; cancel
  races `send`/backoff/stream; `cancel` is re-checked before both Completed
  commits → `Cancelled` + `turn_end cancelled`.
- **Observability and termination:** SSE `attempt`/`retry`/`retry_started`/
  `heartbeat` (1 s), official `llm/retry`/`llm/retry-started` nodes and a
  status pill; `end_with_attempt` on every path (compaction/policy/budget);
  `turn_results` → `turn/end` reasons; startup reconciliation closes
  interrupted turns (`interrupted:` + `turn_end(Error)`); the persisted queue
  drains FIFO once after terminal; structured attempt/retry/terminal logs
  carry no failure text.
- Protocol `TurnDelivery` and timed tests — `crates/server/tests/
  turn_delivery.rs`; report — `docs/plans/2026-12-22-latency-fix{,.en}.md`.

### Final integration (2026-12-22)

- RV1–RV4 are closed (RV1-F1…F8, RV3-F1…F3, TLA findings F10–F13, V1/V2
  Settings); no open findings. Rebuilt `target/debug/dshr`,
  `target/release/dshr`, `dist/dshr`, `dist/dshr.app`; `/Applications/Dark
  Harness.app` replaced from `dist/dshr.app` (bundle byte-identical, codesign
  verify OK).
- Final gates: `./formal/run_tlc.sh` 10/10 pairs, `./formal/run_negative.sh`
  16+20, `cargo test -p dshr-server -p dshr-agent -p dshr-kernels
  -p dshr-llm-deepseek` 318 passed / 0 failed / 1 ignored, desktop check
  exit 0, web-e2e 490/490, check-doc-pairs 158 pairs, vendor inventory clean.
  Open residual limitations are in
  `docs/plans/2026-12-22-final-integration{,.en}.md` §6.

### Chat file links (2026-12-21)

- **A single click opens the file in the right sidebar:** the complaint was
  reproduced only on the stale installed `/Applications/Dark Harness.app`
  (binary from 2026-12-20 21:07, pre-514b7eb): the old `next.js` did not call
  `layout.openRightbar`, the `.pI_x6G_rightbarCol` column had width 0 and the
  viewer was rendered beyond the window edge. Fresh 514b7eb builds open the
  file; integrated by rebuilding `dist/dshr`, `dist/dshr.app` and installing
  the app (probe on the installed binary — 9/9).
- **Closing the right sidebar:** the fixed `#dshr-official-toolbar`
  (Settings/Plugins/Market) covered `[data-collapse-sidebar]` and
  `[data-fullscreen-toggle]`. `OfficialPanels` in
  `crates/server/assets/next/next.js` now reserves the tab strip's
  `padding-right` from its actual overlap with the toolbar
  (`<style id="dshr-official-toolbar-inset">`, recomputed on resize, mutations
  and `ResizeObserver`); a real single click on collapse closes the panel.
- **Regression e2e:** `scripts/web-e2e.py` — `run_filelink_click_e2e` and the
  `--only-filelink` flag: a real CDP click `clickCount:1` on an assistant
  markdown link; checks a visible right sidebar and viewer inside the
  viewport, the active file tab, renderer, line band, the independently
  computed `openResource` address, a repeated click, real fullscreen/collapse
  clicks and a hard reload; 40 checks (9 R0 scenarios + code-line).
- **Checks:** web-e2e 392/392, `--only-filelink` 40/40 (target/debug,
  dist/dshr, dist/dshr.app, installed), server 213 passed, desktop check
  exit 0, V1 probe 87/87 on the installed binary, R0 probe 9/9, doc pairs 148.
  Report — `docs/plans/2026-12-21-filelink-integration.md`.

### Faster startup (2026-12-21)

- `dshr` now connects enabled MCP servers in parallel (`join_all`) instead of
  waiting for each one sequentially: on the user profile, time to `/v1/health`
  dropped from ~4.5–6 s to ~1.3–1.5 s (10 servers, including the slow context7).
  Tool registration order is preserved.

### DeepSeek Harness 0.3.0-rc.4 parity (2026-12-21)

- **File right sidebar and previews:** the official React shell gained a right
  sidebar with tabs, a file tree and a navigator; Markdown, code (Shiki), plain
  text, images, PDF, HTML (sandbox+CSP), CSV/TSV and best-effort Office;
  reload/wrap/changed/line navigation/fullscreen and per-session persistence;
  server routes `/v1/workspace-files/*` with session cwd, containment, paging,
  limits and symlink semantics (`fs_api.rs`, `file-sidebar.js`,
  `crates/office`).
- **Tool and command "/" menu:** official `ui-input-trigger` and `ui-commands`
  0.3.0-rc.4; host commands `/goal`, `/plan`, `/feedback`, `/compact`,
  `/permission`, `/export`, `/file`; `/model` popupSelect, `/permission` with
  RiskConfirmation, `/feedback` dialog; `/plan` really sets
  `TurnPreset::Plan`; `/export` — a ZIP session log; `/feedback` — synced JSONL.
  Deviations: `/goal` is an explicit error (no durable goal loop); `/plan off`
  is process-local; attachments for these commands are refused.
- **Full access and unknown/MCP:** in `danger_full` unknown and `mcp__*` tools
  no longer ask for approval (ALLOW); other modes keep ASK/DENY, the
  read-only/preset/path/BASH guards are untouched.
- **0.3.0-rc.4 vendor inventory:** 38 vendored `ui-*` refreshed to 0.3.0-rc.4,
  `cordis` rebuilt from 4.2.1 (cosmokit 1.10.1), reference — 74 packages /
  `22a53e1`; five R1 packages `implemented-in-shell`, 7 new `accepted-gap`; the
  store shim supports `persist:{name}`.
- **Checks:** server 213 + kernels 46 + agent 8 passed, desktop check,
  web-e2e 352/352 (I1 61, I2 56), doc pairs 142, vendor inventory clean,
  `dist/dshr.app` and `target/debug/dshr` rebuilt. Report —
  `docs/plans/2026-12-20-parity-integration.md`.

### Documentation

- The documentation map was simplified (2026-12-19): `README.en.md` is now a
  short entry point, current status is `docs/STATUS.en.md`; historical plans,
  rounds and old reviews moved to `docs/history/`; closed TECH-DEBT records
  moved to `docs/history/TECH-DEBT-ARCHIVE.en.md`.

### Branding

- The Dark Harness brand mark and application icons are now an orca instead of
  the upstream whale. Updated: `ui-primitives` brand path, PWA icons (192/512),
  desktop PNG/ICO, sidebar fallback brand title (`Dark Harness`, `0.3.0`), and
  vendor checksums. Source artwork — `docs/screenshots/ui/dshr-orca-icon.svg`
  and `dshr-orca-mark.svg`.
  The desktop window and macOS bundle are now named `Dark Harness` (`CFBundleName`/`CFBundleDisplayName` and the window title); the build path `dist/dshr.app` is unchanged.

### MCP

- HTTP MCP accepts optional `ca_bundle` (PEM) for an internal/self-signed CA.
  This was needed to migrate the user's internal Atlassian MCP; all 11 migrated
  servers (6 from the desktop profile + 5 extra from the orlan profile, with the
  duplicate `atlassian` deduplicated) connect successfully.

### First run and diagnostics

- `dshr serve` now starts without a model provider: `GET /v1/setup` reports
  `needs_provider` and the active route; saving or deleting a credential
  switches the running server between unconfigured and configured without a
  restart, and model requests without a key return the typed
  `turn.credential_missing` error. `POST /v1/config/providers/{id}/check`
  verifies a provider with account/API-key auth, an 8-second timeout, typed
  errors and no key in the response.
- `dshr doctor` now reports `ready`, `configured`, `validated`, `issues`,
  per-check results and credential sources (environment, `desktop.env`,
  `credentials.json`) without values. Offline `ready: true` means the
  configuration is usable, not that the key was checked; `dshr doctor --check`
  runs live auth/network/model checks and uses exit codes 0/1/2 (ADR-053).
- Desktop first-run is driven by the server's `/v1/setup` state, so credentials
  from `credentials.json` and the login environment are respected. The default
  `/` shell has onboarding (provider cards, write-only key save/replace/remove,
  test connection, model selection) and a composer banner while no provider is
  configured. `serve --provider/--model` overrides stay visible in `/v1/setup`
  and survive live reload.
- Setup and provider-check endpoints, `sandbox.startup_timeout_secs`, the
  desktop first-run flow and the `doctor` contract are documented in the API,
  configuration, desktop and ADR pages.

### Localization

- Server user-facing `error.message` now covers `ui.language=ru|en`:
  provider-check and `/v1/setup` messages (`error.message`,
  `last_error.message`), profile/model diagnostics in `/v1/config/providers`
  rows, settings-apply errors (`apply_error`), nested review-feed and plugin
  update-check errors. Stable `code`/status/`message_key` are unchanged and the
  English diagnostic stays in `error`/`fallback`; unknown future keys fall back
  to English without leaking the key. Provider/model names, plugin and catalog
  content and arbitrary provider responses are not translated (the turn SSE
  error localizes the envelope; the provider technical detail stays as-is).
- The official custom panels Settings / Plugins / Market on `/` follow
  `ui.language`. With Russian selected, their local titles, tabs, labels,
  buttons, loading/empty/notice states, plugin metadata, “Client halves” and
  “plugin(s)”/“installed” counters are Russian; switching the language in
  Settings re-renders the open panel immediately without reloading or losing
  its draft, and English keeps the previous text and stays the fallback for a
  missing key. Server error bodies show the localized `message` field (the
  legacy English `error` stays unchanged) in panel alerts, onboarding and
  access; plugin content and provider/model names stay as returned.
  `scripts/web-e2e.py` pins both locales, the invalid-model alerts in RU and
  EN with the legacy English `error` intact, and checks that no raw message
  keys leak into the DOM.

### Access control

- `dshr serve --read-only` starts the server in read-only mode (mutually
  exclusive with `--danger`); `/v1/health` reports the mode and the official
  `/` access menu disables workspace-write, Full access and auto review.
- On a `--danger` server without an explicit session access level, selecting
  Plan, Question or Orchestration applies the read-only preset for that turn.
  An explicit Full access level still overrides the preset; no session-level
  Full-access warning banner is shown (server-level danger banners stay).

### Sandbox and long-lived MCP/Cordis

- Windows AppContainer helper: the setup timeout now bounds only preparation
  and spawn; waiting for the child no longer shares the 300-second setup
  deadline. Persistent bash runs for the session lifetime
  (`DSHR_SANDBOX_TIMEOUT_SECS=0`), while setup errors remain fail-closed.
- `sandbox.startup_timeout_secs` for MCP servers and Cordis plugins (default
  30, range 1..600) bounds helper + Node + `initialize` + `tools/list`
  separately from the fixed 30-second per-request MCP timeout. Overrides warn
  and are forbidden in acceptance B8. `dshr serve` and live reload pass the
  configured value to the Cordis manager; startup failures include phase timing
  and a bounded stderr tail.
- Strict Windows AppContainer tests (B8 A/B/C) and F1 regressions were added;
  require-live tests fail instead of silently skipping when their runtime is
  missing. CI pins the Windows runner to `windows-2025`, installs Node 24.21.0
  and verifies that the strict tests actually ran. B8 remains `blocked_external`
  until the non-elevated Windows stand (D-10) confirms the full helper-only ACE
  path.
- **B8 native acceptance (2026-12-19):** on a self-hosted VMware Windows
  Server 2019 x64 VM (not QEMU/TCG), strict Cordis B8 and all 18
  `windows_sandbox` tests passed under a UAC-filtered non-elevated Medium
  token in interactive session 2: `manual_aces_before=[]`,
  `startup_timeout_secs=30`, `acl_restored_after_run/repeat=true`, repeat OK,
  `npx` passed in 17.47s. Stand precondition: temporary admin `WDAC` on
  `C:\` and `C:\Users` for the test user (helper ancestor metadata), removed
  afterwards. Report: `docs/reports/b8-native-2026-12-19.md`, JSON:
  `docs/reports/b8-native-2026-12-19.json`.
- Crash-safe Windows ACL state (A-3): the AppContainer helper writes a
  per-run journal (run id, profile SID, workspace, phase, original/hardened
  SDDL and the exact original security descriptor) before changing any ACL,
  replaces DACLs through the Windows security API in one call (`icacls` is a
  fallback) and restores the exact original DACL on exit instead of only
  `inheritance:e`, removing the per-run AppContainer SID ACEs. Concurrent
  helpers serialize through a per-workspace lock and refcounted baseline: the
  secret stays hardened until the last helper exits. A hardening error rolls
  back fail-closed. `dshr sandbox repair [--dry-run] [--json]` idempotently
  restores orphaned state, and `dshr doctor` reports a `sandbox.acl` section
  (active/stale runs, hardened paths, orphan ACE paths) plus a
  `sandbox_acl_stale` issue. State lives in `<home>/sandbox-acl`
  (`DSHR_SANDBOX_ACL_DIR` overrides it). Accepted boundaries: the fixed
  `S-1-15-2-2` ancestor metadata ACE is never removed, and a secret created
  while the helper runs is not hardened.
- Windows ACL state follow-up (A-3 review): the sandbox helper receives the
  CLI-resolved harness home as `--home <dir>`, so `dshr --home X ...`,
  `dshr sandbox repair --home X` and `dshr doctor --home X` share
  `X/sandbox-acl` even when `DSH_HOME` differs. `dshr sandbox repair` re-reads
  state and journals under the workspace lock, so a helper that begins
  concurrently is never undone and only the last holder restores the shared
  baseline; failed cleanups are retryable, leftover `done` journals are
  removed, and doctor/repair agree on a live shared baseline (no stale/
  orphan report while a holder still owns it). Run-guard refcount, finish,
  hardening rollback and begin-recovery are now covered by host unit tests.
- A-3 live ACL fixes after the first D-10 run (7/7 live tests pass):
  per-run AppContainer SID detection now matches the real
  `S-1-15-2-<subauthorities>` profile format (not `S-1-15-2-1-`, which is
  ALL APPLICATION PACKAGES) for doctor/repair orphan cleanup and tests; the
  hardening fault-injection used by the fail-closed rollback test works in
  release helpers; ACL tests hold the child with marker files instead of
  `ping -n` (ICMP is denied inside the AppContainer, so ping exited at once)
  and compare exact DACL SDDL before/after (`icacls` starts printing `(I)`
  after any SetFileSecurity roundtrip even with a byte-identical descriptor);
  a failed post-hardening journal write now rolls back via the shared
  baseline. Report: docs/reports/a3-acl-live-2026-12-19.md.
- Prompt/session ACL cleanup (A-3/B8): after commands that own long-lived
  sandboxed helpers (`prompt`, `run`, `tui`, `serve`, `acp`, `schedule`,
  `plugin`) return, the CLI reclaims the ACL state left by helpers killed via
  `kill_on_drop` (`sandbox_acl::reclaim_after_command`: bounded retry of the
  journal/baseline repair under the workspace lock; a genuinely live helper is
  never touched). `dshr prompt` no longer leaves `.env` hardened or the
  per-run ACE after exit/repeat without a manual `dshr sandbox repair`; the
  strict Cordis B8 test asserts exact DACL restore, no per-run ACE and clean
  journal/state after both runs. `dshr doctor` and `dshr sandbox repair` stay
  read-only/explicit (they do not auto-reclaim).
- A-3 review low findings (t19): `RunGuard::finish` with a lost state file
  merges every non-DONE journal of the workspace (case-insensitive) into the
  shared baseline, so a second live helper's grant roots are restored too; the
  post-command reclaim exits early when only a foreign live helper remains and
  prints an explicit `dshr sandbox repair` hint for still-pending state;
  `dshr doctor` reports unreadable/corrupt ACL state (`sandbox_acl.errors`) as
  stale instead of clean; per-run AppContainer SIDs are matched only in the
  real seven-subauthority format and orphan ACE removal only touches SIDs
  recorded in our journals for that workspace; the lossy
  `icacls /inheritance:e` restore fallback was removed — a failed exact DACL
  restore keeps the baseline for repair instead of dropping it.

### Windows

- B8 retest t17 on D-10 (2026-12-19, after t15/t16), final build `dshr.exe` sha256 `6c6b97e1…c796`: strict Cordis B8 PASSED (105.96 s) with `acl_restored_after_run=true` and `acl_restored_after_repeat=true` (cleanup assertions); A-3 ACL live 7/7 passed; `npx_cmd_shim_is_executable` failed on TCG due to the test-level 60 s `DSHR_SANDBOX_TIMEOUT_SECS` and passed in a diagnostic run with 240 s (47.74 s, not a product defect). `b8_verdict` remains `blocked_external`: the only boundary is that QEMU/TCG is not an acceptance stand per §5.1 — a native/self-hosted non-elevated Windows x64 run is required. Report: `docs/reports/b8-non-elevated-2026-12-19.md`.

- B8 strict on non-elevated D-10 (2026-12-19): `cordis_sidecar_starts_from_helper_only_aces` passed under `b8user` (`outside=DENIED secret=DENIED node=v24.21.0`, repeat, helper-only ACE, default 30); A `direct_node_plugin_in_appcontainer`, C `mcp_cmd_shim_outside_workspace`, all 4 F1 and 3 AppContainer tests also passed. B8 is NOT closed (`blocked_external`): the QEMU/TCG stand is diagnostics only; after `dshr prompt` `.env` stays hardened (`acl_restored_after_run/repeat=false`), all 7 A-3 ACL live tests failed, and `npx_cmd_shim_is_executable` failed. Report: `docs/reports/b8-non-elevated-2026-12-19.md`.

- Windows AppContainer under a standard (non-elevated) user: `PrivateDesktop::create` no longer passes a name to `CreateWindowStationW` (only Administrators may specify a name, so `dshr __sandbox-exec` failed with `Access is denied` at spawn for `b8user`). The station is created unnamed and its actual name is read back via `GetUserObjectInformationW(UOI_NAME)` for `lpDesktop`; the desktop stays unique and private, the security descriptor/isolation/cleanup are unchanged. For non-interactive service sessions (OpenSSH session 0), where the unnamed form is denied even to an administrator, the named form is kept as a compatibility branch (Administrators only; a standard user gains nothing from it). Verified on D-10 (`b8user`, Medium): workspace-write inside/outside, protected read, read-only, network deny/allow, `node --version` in AppContainer, two concurrent helpers; admin SSH regression OK. Report: `docs/reports/non-elevated-appcontainer-2026-12-19.md`.

- Windows: the NSIS installer `dshr-<version>-setup.exe` (per-user, no
  administrator rights) is built by the `desktop-windows` job of `release.yml`
  via `scripts/package-windows.ps1`: both executables, app-local
  `vcruntime140.dll`, licenses, shortcuts, an HKCU entry and an optional user
  PATH. CI runs a silent install and uninstall and checks the cleanup. The
  installer is part of `SHA256SUMS` and the release assets, and gets GitHub
  build provenance. Self-building and verification are documented in
  `docs/WINDOWS.md`.

### Desktop / macOS

- macOS interactive GUI (CUA, 2026-12-19): debug `dshr-desktop` in a clean
  `DSH_HOME` passed 15/15 checks: RU/EN onboarding, live `ui.language`
  switch in Settings, RU Settings/Plugins/Market, access chip, Full access
  risk gate + acknowledgment + persistent banner, revert. The run found a
  crash when switching the language back to Russian: the language-refresh
  worker called `remove_tray_by_id`/rebuilt the tray off the main thread;
  AppKit aborted with `EXC_BREAKPOINT` in `NSStatusBar _removeStatusItem`.
  The refresh is now scheduled via `AppHandle::run_on_main_thread`; after
  rebuild repeated RU→EN→RU survived and no new crash report appeared.
  Report: `docs/reports/macos-gui-2026-12-19.md`.

### Release tooling

- Release descriptions are generated from the matching `CHANGELOG` version
  section by `scripts/release-notes.sh` for GitHub and GitLab release jobs. A
  missing or empty section fails the release instead of publishing without a
  description.

## 0.2.1 — 2026-12-15

Fixes for the 0.2.0 production release:

- Plugin route auth now covers the browser APIs that cannot set custom headers:
  the frame bridge adds the per-frame capability to same-origin
  `XMLHttpRequest`, `EventSource` and `sendBeacon` calls, and the HTTP proxy
  accepts the `__dshr_frame_token` query parameter and strips it before the
  sidecar. This restores real plugins such as `dsh-plugin-notify` that stream
  events through `EventSource`.
- Plugin upgrade tunneling no longer forwards the browser `Authorization`,
  `Cookie` or `x-dshr-frame-token` headers to the sidecar; CORS error responses
  no longer advertise `Access-Control-Allow-Origin: *`.
- The frame bridge derives its same-origin check from `location.href` instead of
  `location.origin`, so opaque-origin frames behave consistently across engines.
- Release checksums are generated from the release files themselves, so
  `SHA256SUMS` is verifiable; the recovery workflow validates tag/version/run
  provenance, supports optional checksum signing and fixes conditional assets.
- CI: the Intel macOS test leg gets 60 minutes; perf budgets retry once on a
  loaded runner; e2e/smoke flaky assertions were stabilized.

## 0.2.0 — 2026-12-14

0.2.0 is the production-readiness release: the mandatory CI gates are green on
all supported platforms, the version is bumped past the already published
`v0.1.0`, and the first-party documentation is available in Russian and English.
Supported artifacts: macOS (aarch64/x86_64), Linux (x86_64/aarch64), Windows
x86_64 archives, Homebrew bottle/tap and the macOS/Linux/Windows desktop
packages. Known boundaries for this release: macOS builds are ad-hoc signed and
not notarized, Windows binaries are not Authenticode-signed, the Windows NSIS
installer is not part of the release pipeline, and the plugin/sandbox
limitations in `docs/LIMITATIONS.md` and `docs/TECH-DEBT.md` apply.

- Live DeepSeek browser OAuth was verified end to end on 14.12.2026:
  `auth_init` → Chrome approval → loopback callback → `auth_exchange`, then the
  returned `DSH_DEEPSEEK_TOKEN` answered a live `/anthropic/v1/messages` request
  (HTTP 200) and a `dshr run` through the `deepseek-account` provider.

- Plugin host routes now follow the reference WebServer auth policy
  ([ADR-052](docs/adr/052-plugin-route-auth.en.md)): routes carry `auth`
  (`required` by default, `anonymous` or `deny`); shell calls use bearer/cookie
  and sandboxed frames authenticate with a per-frame capability that the bridge
  adds to same-origin `fetch` and `WebSocket` calls. `Origin: null` without a
  capability is 401; a foreign origin is still 403.
- Windows CI and `dshr sandbox create`: git clones pass an explicit `file://`
  URL instead of a drive-letter path, and the path assertion compares canonical
  paths, so the sandbox tests pass on Windows.

- Formal verification is now part of the repository. `dshr-kernels` is a
  dependency-free, `no_std` crate holding the approval-decision core
  (`decide_code`) and the scalar `read_only_allowed_code` guard, and
  `formal/anneal/` carries the Anneal/Lean 4 request and proof for the guard's
  MIR Profile v1 safety/termination lane. `scripts/formal-verify.sh` runs TLA+
  always and Anneal on x86-64 Linux; `.github/workflows/formal.yml` schedules
  the heavy lane. The policy is checked against the previous implementation
  over the documented finite matrix (6 800 cases) plus a non-normalized
  workspace case.
- Cancelling a turn while an approval is pending now really clears it:
  `ApprovalPolicy::check` selects the approver/reviewer against the turn's
  cancellation token, `POST /v1/sessions/{id}/cancel` drains and denies pending
  approvals and questions, `HttpApprover` removes its slot with an RAII guard,
  `ask_user` waits through a cancel-aware `select!`, and the turn
  records a synthetic `ToolResult{cancelled}` plus `TurnEnd{Cancelled}` instead
  of hanging until the UI answers or leaving a dangling `tool_use` (TLA
  `ApprovalGate!Cancel` / `FinishedTurnClean`). New tests:
  `cancellation_clears_a_pending_approval`,
  `cancellation_wins_a_race_with_a_ready_approval`,
  `cancellation_clears_a_pending_question`,
  `cancel_denies_every_pending_approval`,
  `dropping_a_pending_http_approval_removes_its_slot`,
  `cancel_clears_every_pending_question`.
- The Cordis supervisor TLA model now matches the zero-downtime reload:
  `reloading`, `ConnectReload`/`FailReload`, `ReloadPreservesService`; a stale
  `UNCHANGED inflight` made `Call`/`FinishCall` unsatisfiable and
  `InflightSound` vacuous, which is fixed. `ClientAssets` uses the same strict
  TTL boundary as the code (`now < expires`). A failed reload that keeps the old
  generation serving is covered by
  `a_failed_reload_keeps_the_old_generation_serving`.
- Session listing is metadata-only now. Each session carries a `summary.json`
  sidecar with turn/event counts and the journal/header revision it describes;
  `list` reads only that sidecar, falling back to a full scan (and rewriting the
  cache) when it is missing or stale. `publish_session` no longer calls
  `store.list()` after every turn: it opens the one finished session in
  `spawn_blocking`, and `GET /v1/sessions` serves a two-second warm cache that
  is updated point-wise by create/turn/title. On a synthetic 1000-session store
  a warm `SessionStore::list` dropped from ~100 ms to 17.7–19.5 ms p95, and the warm
  HTTP list to ~0.9 ms; the first list on an upgraded store pays a one-time scan
  to warm the sidecars.
- Journal appends are grouped per agent step. `SessionStore::append_batch`
  writes a contiguous batch with one `write_all` and one `sync_data`; the agent
  batches turn start, assistant settlement plus tool results, and the final
  assistant/turn-end pair. A four-step tool turn dropped from 40–50 ms to ~30 ms
  on APFS; previous turns stay durable, while a crash can lose at most the
  in-flight batch (ADR-045).
- `grep`, `glob`, and `apply_patch` run their filesystem walk and writes in
  `tokio::task::spawn_blocking` instead of blocking the async executor, check
  the cancellation token inside the loop, and surface a `JoinError` as a tool
  failure. Limits, output shape, and behavior are unchanged.
- Dependency advisories that appeared while this work was in flight were cleared
  to keep `cargo deny check` green: `wasmtime` 50.0.3 → 50.0.4
  (RUSTSEC-2026-0648), `serde_json` 1.0.154 → 1.0.157, `wasmi`/`wasmi_core`/
  `wasmi_ir` 2.0.2 → 2.0.5, `pin-project-lite` 0.2.17 → 0.2.19, and `calamine`
  0.38 → 0.39 in `dshr-office` (RUSTSEC-2026-0628). No behavior change.
- The Models port is deferred: stage 5 (onboarding) is checkpointed on the
  `models-port-wip` branch, and the remaining R26–R30/stages 5–7 work is recorded
  in `docs/MODELS-PORT.md`. The reference upstream was refreshed to
  `deepseek-harness@da0d984` (`0.2.3-alpha.4`); the parity matrix stays pinned to
  `39163dd`, while `docs/history/PERF-PLAN.md` audits the new pin.
- Turning reasoning on in the Models editor now seeds the level list from the
  catalog instead of a fixed `off`/`low`/`medium`/`high` set. For a DeepSeek
  model the old behaviour offered `medium`, which the endpoint rejects, and
  dropped `max`, which it accepts; the switch now writes the same declaration
  the catalog provides, with the other levels marked unsupported. A model the
  catalog does not describe keeps the generic default, since its vocabulary is
  unknown.
- `chrono` is gone from the build graph. It was unmaintained (RUSTSEC-2026-0543,
  ignored in `deny.toml` with no upgrade path) and reached us three ways: our own
  RFC-3339 timestamps, `cron`'s mandatory dependency, and `rusqlite`'s `bundled-full`
  feature set. Timestamps and schedule arithmetic now use `jiff`, `cron` is replaced
  by `croner` (same cron syntax, including the six-field seconds form the stores
  already use) with its `jiff` backend, and `rusqlite` drops to `bundled` — FTS5
  survives, so session search is unchanged. `croner` still lists `chrono` as an
  optional dependency, so the lockfile keeps the entry while nothing compiles it;
  `cargo deny check` resolves features, so removing the advisory ignore now fails
  on any build that actually enables it again. `scripts/check.sh` also gates the
  Tauri shell now: it is a separate crate with its own lockfile, so neither
  `cargo test --workspace` nor clippy ever reached it, and a stale `chrono`
  dependency there went unnoticed until CI's macOS step.
- Reasoning levels now follow upstream's per-model `thinkingLevelMap` instead of
  requiring an explicit entry per level. In `models.yaml`, `reasoning_efforts`
  may leave out the standard levels: `off`…`high` are supported by default and
  get a wire value from the remap table (`minimal` maps to `low`, the rest keep
  their own name), while `xhigh` and `max` only exist when the profile names
  them. A `null` value marks a level unsupported: it disappears from the
  selector and is refused before a request. The built-in catalog writes those
  nulls itself, so the DeepSeek models still offer exactly `off`, `low`, `high`
  and `max` — the endpoint would reject `medium`. The Models editor keeps the
  null entries it does not render, so editing one row cannot silently re-enable
  a level the profile disabled.
- Every command that talks to a model now resolves the provider the same way.
  `serve` read `<home>/models.yaml` and `<home>/credentials.json`, while `run`,
  `tui`, `acp` and `schedule` went through the adapters' `from_env` and saw
  only environment variables, so a profile edited in Settings -> Models or a
  key saved there applied to the server alone. The resolution now lives in one
  function (`crates/cli/src/provider_router.rs`): an explicit
  `--provider`/`--model` flag wins over `config.yaml`, the profile in
  `models.yaml` supplies the endpoint, key reference, retry policy and
  reasoning level, and the secret comes from the environment first and
  `<home>/credentials.json` second. This also makes `model.reasoning_effort`
  and the stored retry policy take effect outside `serve`, and a blank
  `--model` now falls back to the configured model instead of being sent as an
  empty id. Two behaviour deltas follow: the profile's key reference is tried
  before the adapter's historical fallbacks, so with both `DEEPSEEK_API_KEY`
  and `DSH_DEEPSEEK_TOKEN` set the account grant wins (the order `serve`
  already had), and a route that exists only in `models.yaml` now works for
  every command.
- A custom provider profile written by hand with `protocol: openai-chat` was
  rejected: `Protocol` derived `kebab-case`, which splits the identifier into
  `open-ai-chat`, while `docs/CONFIG.md`, the provider API and `Protocol::id`
  all use `openai-chat`. The value is now spelled out, the split form stays
  readable as an alias, and a test pins both directions.
- The Models settings section speaks Russian and English. Its 103 display
  strings and 27 parameterized messages moved into `dshr-i18n` as
  `ModelsLabels` (the `ExportLabels` shape: one `match` arm per language, so the
  two languages cannot drift), and the section reads `ui.language` from
  `config.yaml`. The Web bundle is a compiled-in static that never sees the
  config, so the server now returns `language` from the public `GET /v1/health`
  handshake and the UI switches on the reply; the language defaults to `ru` and
  an older server that omits the field leaves the UI working. Wire values —
  provider ids, protocols, model ids, API-key variable names, status codes —
  stay untranslated. The rest of the Web UI is still English, so with the
  default `ru` the Models tab is Russian inside an English shell.
- Reasoning effort now reaches the wire: the active model's level
  (`config.yaml` -> `model.reasoning_effort`, chosen in Models with a
  **Provider default** entry) is resolved through `models.yaml` into the
  provider value and handed to both adapters. DeepSeek sends `thinking` plus
  `output_config.effort` (only `thinking: disabled` for `off`);
  OpenAI-compatible sends a flat `reasoning_effort` for `gpt-oss`, a nested
  `reasoning.effort` for other `gpt-*` and nothing otherwise. An unsupported
  level fails before any network I/O, and an absent level sends no reasoning
  parameter at all. `dshr serve` is the only command that reads the level;
  `run`/`tui`/`acp` stay environment-only (ADR 043).
- `scripts/check.sh` now runs `cargo deny check` and
  `cargo test --workspace --doc`, the two CI gates it was missing. `cargo deny`
  is clean again: the wasmtime chain moved to 50.0.3 (clearing
  `RUSTSEC-2026-0566..0573` and `-0587`), the yanked `wasmi` 2.0.0 family moved
  to 2.0.2, `url` moved to 2.5.9 for `RUSTSEC-2026-0592` (stack overflow in
  `Url::origin()` on nested `blob:` URLs), and unmaintained `chrono` carries a
  justified `deny.toml` ignore.
- The UI crate is gated. `crates/web` is excluded from the root workspace, so
  neither `cargo test --workspace` nor nextest reached it even though its bundle
  is compiled into the server with `include_bytes!`. `check.sh` gained
  `web_check` (host tests plus a `wasm32-unknown-unknown` check) and CI gained a
  `web` job with the same two steps. `check.sh` also runs the workspace suite
  through nextest when it is installed, matching CI, instead of always falling
  back to `cargo test`, and `rust-version` is raised to the real dependency
  floor of 1.97.
- `scripts/plugin-smoke.py` covers the Models config API: the active reasoning
  effort, the route catalog with per-model levels, the running profile as a
  provider row, a reasoning level that round-trips and survives a re-read, an
  undeclared level refused before a restart, and **Provider default** clearing
  the key from `config.yaml` (97 checks).
- The Models first-run key field spans the welcome card with its hint below,
  and retry jitter is stored as f64 so the API and UI show `0.1` instead of an
  f32 artifact.
- API keys entered in Models or the first-run onboarding are stored
  write-only in `<home>/credentials.json` (0600, revision-fenced, environment
  wins); the Models card gains a masked key field with show/remove actions.
- The Models section mounts the upstream child slots
  `settings.models.provider-card` (per provider card, keyed by route with the
  row in owner props) and `settings.models.footer`, each in its own shell region
  instead of the flat Settings region.
- Models deletions are confirmed in a modal that names the provider or model,
  and a versioned first-run notice (durably acknowledged in `models.yaml`)
  explains where profiles and environment keys live.
- Models can ask an OpenAI-compatible or Anthropic-shaped endpoint for its
  model list (`POST /v1/config/providers/discover`) and adopt the result through
  a filterable picker; the key comes from the named environment variable and
  never reaches the page.
- Models providers carry a retry policy (`normal`/`always`, max retries,
  retryable codes, exponential backoff with jitter). It is edited in Settings,
  persisted in `models.yaml`, resolved into `dshr-llm`'s `RetryPlan`, and
  executed by both the DeepSeek and OpenAI-compatible adapters, replacing their
  hard-coded three-attempt loops.
- Models settings gained a hand-declared provider flow (Custom model API: id,
  protocol, endpoint, key variable, at least one model) and per-model reasoning
  levels (off/on, level -> API value rows, validated and persisted in
  `models.yaml`). The editor is one card shared by catalog adoption, editing and
  creation (sending the effort itself landed later — see the first entry).
- Models settings is now a real provider section, not a single route pair:
  a five-provider catalog (DeepSeek Account / DeepSeek API / OpenAI /
  OpenAI-compatible / RouterAI), per-provider profiles in `<home>/models.yaml`
  (0600, atomic writes, monotonic revision with a `409` fence), a model list
  editor (id, name, context window, max output, input types), active-route
  switching checked against the list, and profile deletion with an inline
  confirmation. `dshr serve` resolves the profile's endpoint, API-key variable
  and custom routes at start-up; `model.base_url` is finally honoured. API keys
  stay in the environment (the document stores only the variable name).
- M0–M2: workspace, config, LLM adapters, JSONL sessions, tools, agent loop, TUI.
- M3: prompt/AGENTS, skills, compaction, fork/rewind/title/search.
- M4: MCP stdio, web tools, jobs, subagents.
- M5: Seatbelt/Landlock sandbox, MCP plugin manager.
- M6: HTTP/SSE server, Web UI, JSON-RPC.
- M7: workflows, teams (durable), worktrees, schedules, LSP, Office, CUA, FTS5, WASM, OTel, ACP.
- Hardening: Linux seccomp/network, tool allowlist, agent-tree budget, scheduler lock.
- Packaging: Dockerfile, release workflow, install script.
- Desktop: attach mode is now the default. The Tauri shell opens an existing
  `dshr serve` (`desktop-server.json`, `DSHR_DESKTOP_SERVER_URL`/
  `DSHR_DESKTOP_TOKEN`, or the "Server setup… (attach)" tray dialog), does not
  spawn or stop a server, and skips provider setup. Local supervision stays
  available for dev/CI via `"mode":"local"`, `DSHR_DESKTOP_LOCAL=1` or
  `--local`.
- Desktop Settings is rendered with the official design system: the theme
  token sheets and the Models section CSS from DSH 0.2.2-rc.3 are embedded
  verbatim, so provider cards, status dots, the masked API-key field with its
  reveal button and the editor match the original visually.
- Desktop Settings is a single page again: provider, model, API key, base URL
  and the server choice (embedded/attach + URL/token) share one Save, and the
  route is passed to the embedded server immediately. The web UI sidebar merges
  Account and Server into one Connection section.
- Plugin routes stream server-sent events (and chunked bodies) instead of
  buffering them, with no total timeout for SSE; buffered responses keep the
  8 MiB guard.
- Windows: draft per-user NSIS installer (`packaging/windows/dshr.nsi`) and a
  manual workflow; unverified on Windows and kept out of the release pipeline.
- Plugin routes reject cross-site browser requests: `Origin: null` (sandboxed
  plugin frames), loopback origins and native clients pass, any other origin
  gets 403; the loopback-only policy stays.
- Desktop shell is bilingual (ru/en via `DSHR_DESKTOP_LANG` or the system
  locale) for tray items and dialogs, and the tray gains "About dshr" and
  "Developer tools".
- Cordis sidecars provision a pinned Node 24.21.0 runtime pack on first use
  (macOS/Linux, sha256-verified, cached in `<home>/runtimes`); `DSHR_RUNTIME_AUTO=0`
  keeps the old PATH-only behaviour, and a failed download falls back to `node`.
- Sign-in can be cancelled (Cancel sign-in / `cancel_sign_in`) and honours
  `DSHR_DESKTOP_LOGIN_TIMEOUT_SECS` (5–3600 s). The settings sidebar gains a
  Server tab showing the origin, `/v1/health` status and the active model.
- Settings: the web UI settings screen is now a sidebar (Account / Models /
  Web search / Plugins) instead of one long page, matching the official app;
  `#settings` opens it directly.
- Settings: the web UI owns Models, Web search and Plugins (a `#settings` deep
  link opens them); a new `search` config section and `/v1/config/search`
  endpoint store the Brave key and re-register `web_search` live. The desktop
  window keeps Account + Server and links to the app settings; provider/model
  now come from `config.yaml` instead of `--provider/--model` flags.
- Desktop: "Sign in with DeepSeek" uses the public platform OAuth the official
  client uses (PKCE S256 against `/auth-api/v0/dsh/auth_init` +
  `/auth_exchange`, five `x-client-*` headers, loopback callback); the grant is
  stored as `DSH_DEEPSEEK_TOKEN` in `desktop.env`. Settings gained the Models,
  Web search (Brave key) and Plugins sections, the plugin list driving the same
  `/v1/plugins/*` endpoints as the web UI.
- Desktop: self-contained by default again, like the official app — the shell
  runs its embedded `dshr serve` and opens the UI; attach to an external server
  is an option. The native provider dialogs are gone: the in-app Settings window
  covers Account (provider, model, DeepSeek account token / API key, base URL)
  and Server (embedded or attach), validates the fields, probes `/v1/health`
  for attach, writes `desktop.env`/`desktop-server.json` (0600) and restarts.
  There is no OAuth sign-in: the token is entered in Settings.
- Desktop: server settings moved in-app (the official app's Settings pattern): a
  "dshr server" window edits the attach URL/token or switches to the supervised
  local server, validates the URL, probes `/v1/health`, saves
  `desktop-server.json` and restarts. A first run without a configured URL opens
  that window instead of a blocking native dialog.- Tests: the desktop crate gets its missing `tempfile` dev-dependency and unique
  temp-home names; the npm registry stub now switches accepted sockets to
  blocking mode (macOS inherits non-blocking) and installs routes before
  accepting, removing intermittent 404s.- Cordis compat: the sidecar answers the service probes real plugins make —
  `loader`, `profileContext`, `workspaceRegistry`, `agentPresets`,
  `credentials`, `jobs`, `sessionPersistence`, `sessionQuery`, `pluginPackages`,
  `agentDefaultModel` and a fail-closed `approval` — with honest empty or
  denial results instead of `undefined`. docs/PLUGINS.md now carries the
  service-by-service support matrix.
- TUI: `/help` lists built-in and plugin commands and `/name args` runs a
  `cmd__<plugin>__<name>` tool in the current session; plugin commands are now
  reachable from the agent, over HTTP and from the terminal. A nightly workflow
  runs the conformance matrix and uploads its report.
- Cordis compat: `scripts/conformance.py` and docs/CONFORMANCE.md run the set of
  real DSH plugins and record which tools and commands work. The pass fixed two
  real bugs: plugins that `console.log` no longer corrupt the MCP channel
  (stdout carries JSON only, console goes to stderr), and duplicate tar entries
  or half-unpacked store entries no longer fail an install. A plugin that needs
  a newer Node now gets a hint instead of a bare stack trace.
- Cordis compat: plugin commands are published to the agent as
  `cmd__<plugin>__<name>` tools (with the host session descriptor injected) and
  over HTTP via `GET /v1/commands` and `POST /v1/commands/{name}`, instead of
  living only in the sidecar registry.
- Cordis compat: the sidecar exposes a `settings` service implementing the
  reference layering (schema defaults → composition base → persisted user
  layer) with `register`/`describe`/`get`/`update`/`replace`/`mutate`, watchers,
  revisions and a JSON document at `<home>/cordis/settings.json`.
  `dsh-mnemon` now mounts without any warning next to `dsh-remote`.
- Cordis compat: `dshr-core` gained an `AgentRegistry` of live agents, the
  server publishes it on `/v1/internal/agents` (bridge token only, metadata
  only), and the sidecar exposes an `agents` service (`list`/`roots`/`get`/
  `isOwnedBy`/`rootOf`/`resolveName`) hydrated from that endpoint with
  `agent/created`/`agent/disposed` events. A `commands` registry service was
  added as well. `dsh-mnemon@0.5.46` now mounts with three tools next to
  `dsh-remote@1.2.0`.
- Cordis compat: the sidecar exposes a `subagents` service (provider registry
  with `list`/`getProvider`/`registerProvider` and `subagent/provider-*`
  events). It is a registry, not a runtime: the agent tree lives in the host, so
  plugins that need to start children degrade through their own feature probes.
- Cordis compat: the sidecar exposes the reference `ctx` surface (`effect`,
  `on`/`emit`, `provide`, `tools.register`, `systemPrompt.section`,
  `sandbox.confine`, `config`), resolves a named `export const Config` for
  `apply(ctx, config)`, and accepts host tools (`parameters`/`execute` from
  `defineTool`). `plugin npm add` installs peer dependencies as host-level
  singletons with cycle guards, so real DSH plugins resolve
  `@deepseek-ai/dsh-tools`; `dsh-remote@1.2.0` now loads and executes its 21
  tools through the sidecar.
- npm resolver: `dshr-npm` resolves registry specs (ranges, dist-tags, npm
  spacing/hyphen/`||` syntax), walks transitive dependencies with hoisting and
  nested conflicts, verifies tarballs against `dist.integrity`, stores them once
  in `<home>/npm/cas`, hard-links the tree and writes `dshr-npm-lock.json`; no
  lifecycle scripts run. `dshr plugin npm add|update` use it instead of the npm
  binary (file:/git specs still fall back to npm).
- Runtime packs: `dshr runtime install|list|use|remove` installs a pinned engine
  (Node) for Cordis sidecars from a local `.tar.gz` or an https URL. sha256 is
  mandatory, an optional Ed25519 signature is verified over the archive before
  unpacking, extraction rejects absolute paths, `..`, escaping symlinks and
  special files, and the pack is staged then renamed into place. The sidecar now
  resolves `DSHR_NODE` → installed `node` pack → PATH, and its failure message
  names the install command.
- Distribution: first tagged release `v0.1.0` (run 43832256936) shipped all 17
  artifacts, including the Linux `.deb` and a multi-platform GHCR bottle index;
  `maximusmakarov/homebrew-dshr` carries the GHCR formula, and
  `brew fetch maximusmakarov/dshr/dshr` pulls the `arm64_sequoia` bottle from
  GHCR anonymously with a matching sha256, and `brew install` poured that bottle
  (`poured_from_bottle: true`, `brew test dshr` passes). Homebrew 7 needs
  `brew trust maximusmakarov/dshr` before installing from the tap.
- Release path: the GHCR bottle publisher now writes one OCI index per version
  containing every platform; per-bottle pushes replaced the index and left only
  the last platform installable. `bottles-ghcr` pushes all bottles in one call.
- Release path: the Linux desktop job uploaded only `dist/*.tar.gz*`, so the
  promised `.deb` never reached the release or `SHA256SUMS`; it is uploaded now.
- Release path: `publish` waits for `bottles-ghcr` but still ships the binaries
  when the package push fails, and only renders `dshr-ghcr.rb` after a successful
  push.
- Release path: `workflow_dispatch` with a `version` input runs build, desktop
  and bottle jobs without publishing (no tag, no release), so the desktop-release
  path can be verified before the first tag.
- Release path: the rendered Homebrew formulas pass `brew audit --strict` (brew
  7.0.13): bottles are ordered ARM-macOS/Intel-macOS/ARM-Linux/Intel-Linux,
  digests are aligned, and the redundant `version` line is gone (brew scans it
  from the URL).
- Release path: `scripts/release-version.sh` normalises the version, and
  `scripts/sync-homebrew-tap.sh` installs the GHCR formula into a tap checkout
  with `root_url`/bottle-`sha256`/`ruby -c` validation.
- Plugins: experimental `dsh.client.runtime` — a package-relative classic script
  embedded into the sandboxed host page and executed before the client bundle; the
  half may publish `window.__DSHR_MODULES__`, and module-table bundles
  (`__ModuleLoader__.load({id, factory})`) resolve `require(specifier)` from it.
  Validation: package-confined path, ≤ 8 MiB, `</script>` rejected (400), CSP stays
  network-free, no separate signature. This is the enabler for plugins that bring
  their own UI stack, React included (React 18.3.1 PoC verified manually).
- Plugins: tier B PoC of ADR-040 — shared host module table `dsh.client.host_modules`.
  A half lists ids from a fixed allowlist (`react`, `react/jsx-runtime`,
  `react/jsx-dev-runtime`, `react-dom`, `react-dom/client`); unknown ids are rejected
  at discovery. An opted-in host page loads one versioned immutable artifact,
  `GET /v1/runtime/react-18.3.1.js` (React + ReactDOM UMD + `bootstrap.js`, ~143 KB,
  `Cache-Control: public, max-age=31536000, immutable`), so the browser downloads
  React once per page instead of embedding ~140 KB into every host page. Order is
  shared runtime → plugin-shipped `dsh.client.runtime` (may override entries) → bundle;
  the only new CSP permission is `script-src <server origin>` for opt-in frames
  (`connect-src` stays `'none'`, frames without `host_modules` stay network-free).
  Vendored assets `crates/server/assets/runtime/` are checksum-gated by
  `scripts/check-runtime-assets.sh` (wired into `scripts/check.sh` and CI). Each
  iframe keeps its own JS realm, so "one version per page" means one artifact/download,
  not a shared JS context. Full React compatibility is the open C-full decision in
  ADR-040. Evidence: smoke 63/63, workspace tests 361 passed + 3 ignored (desktop 21,
  total 382), web-e2e 16/16. Also: WASM hot reload (fingerprint
  watcher, shared registry); Cordis hot reload (supervisor, file/config watcher,
  `/v1/plugins/reload`)
  and the client half: every `dsh.client` half gets an eager hidden registry
  frame, and every slot registration renders in its own sandboxed iframe mounted
  into the shell region its DSH slot key maps to — the full 116-key DSH 0.2.2-rc.2
  slot vocabulary plus legacy `panel`/`message.action` mapped to 17 regions, with
  unknown names falling back to the plugin panel; bridge protocol v1.2 (frame
  token, region, slot mode, occurrence context).
- Plugins: C-lite PoC of ADR-040 — React component slots over the shared host
  runtime. When a frame has host React (`host_modules` includes `react`),
  `ctx.slots.register(entry, Component)` is a React component (reference
  contract): one React root per frame, re-rendered on theme/host-state/context
  changes, wrapped in an error boundary that reports render errors to the shell.
  The shell broadcasts `host-state` (`theme`, `wide`, `session`, `sessions`) on
  ready and on session/list/theme changes; component props gain `useTheme()`,
  `useSession()`, `useSessions(selector?)`, `useHostState(selector?)` and `wide`
  (currently always true — recorded limitation). `ctx.get('sessions')` returns a
  partial reference service (`currentProvideInfo.getSnapshot`/`subscribe`,
  `get(id)`, `list()`); unknown names are `undefined`. The shared runtime
  (148,140 bytes: React + ReactDOM UMD + `bootstrap.js` + new `primitives.js`)
  publishes an independent PARTIAL `@deepseek-ai/dsh-client-ui-primitives` shim
  (`Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner`; not the upstream package)
  and the `HOST_MODULES` allowlist accepts that id. Conformance: the real MIT
  plugin `@kt11/dsh-deepseek-balance@0.2.1` is vendored as a fixture (client half
  verbatim, sha256 in `package.json`, host half stubbed) and renders its React
  card in `sidebar.footer.action`, injects its CSS and opens the popup (the data
  branch fails because dshr has no DSH host routes — recorded limitation).
  Evidence: smoke 60/60 at the C-lite cut (new `hooks`/`ui-kit` fixtures plus
  the real plugin), extended to 63/63 with the second conformance plugin in the
  follow-up below; bridge harness 73 checks at the cut, 79 after the bridge
  services below; cordis lib 26, server `plugins_live` 12, workspace 361 passed
  + 3 ignored (desktop 21, total 382), web-e2e 16/16.
- Plugins: C-lite conformance extended to n=2 and the bridge services reference
  DSH plugins expect (`ctx.get('slots')`, `ctx.get('locale')`, `ctx.inject`,
  diagnostics `window.__DSHR_LAST_ERROR__`). `ctx.get('slots')` is the same
  registry as `ctx.slots` (`inject`/`register`/`remove`/`list`) plus
  `entries(key)`; `ctx.get('locale')` is a minimal `{active: "en", locale: "en"}`
  service with `subscribe`; `ctx.inject(deps, callback)` runs `callback(ctx)`
  only when every dependency resolves (optional `betterSidebar`/`sidebarRight`/
  `webTerminals` integrations stay unmounted — the graceful degradation DSH
  plugins are written for); the last frame error is available inside the frame
  as `window.__DSHR_LAST_ERROR__` (`{message, stack}`). Conformance n=2: the
  vendored `dsh-remote@1.1.2` (MIT, client half verbatim, sha256 in
  `package.json`, host half stubbed, `host_modules` added) registers React slots
  in `conversation.session.header.actions`/`utilities` and
  `sidebar.workspaces.directoryFlow` and activates without errors when the
  optional services are absent (the existing `@kt11/dsh-deepseek-balance@0.2.1`
  fixture stays). Rejected from the set for now (recorded in TECH-DEBT and
  LIMITATIONS, not part of n=2): `@michengai/dsh-archive-manager` 1.3.6 needs
  `'unsafe-eval'` in the CSP (deliberately not enabled) and
  `@michengai/dsh-skills-manager` 1.4.8 throws during bundle init (`Object.assign`
  over `undefined`) — needs source triage. Evidence: smoke 63/63 (+3: second real
  plugin discovery, its error-free registry frame, its header-region mount),
  bridge harness 79 checks (+6: slots alias/register/entries, locale,
  `ctx.inject`, diagnostics); workspace 361 passed + 3 ignored (desktop 21,
  total 382), cordis lib 26, server `plugins_live` 12, web-e2e 16/16; the shared
  runtime artifact is unchanged (148,140 bytes).

- Plugins: C-lite conformance n=4 and the React-contract gaps the two new real
  plugins exposed (ADR-040). The bridge now accepts React component *types*
  (`React.memo`/`forwardRef` objects carrying `$$typeof`, not only functions),
  gives keyed registrations without an `id` a unique `<slot>:<key>` id (and
  `ctx.get('slots').entries(key)` returns the reference shape with `component`
  and `options`), supports `ctx.locale.register(ns, dicts)` plus a `t()` seat in
  component props (English dictionary, `{name}` substitution), and tears down
  `ctx.interval`/`ctx.timeout` with the frame. The primitives shim gained
  `JsonBlock`/`MarkdownText` (`Button`, `StateDot`, `Tooltip`, `Icon`, `Spinner`,
  `JsonBlock`, `MarkdownText` — 7 components), so the shared runtime artifact is
  now 149,442 bytes. Conformance n=4: the vendored
  `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` (MIT, client half verbatim, sha256
  `ca700695…`, host half stubbed) renders a floating badge in `shell.overlay`
  via `ctx.effect`/`ctx.interval`/`ctx.locale`, and `dsh-genui@0.3.3`
  (MIT, client half verbatim, sha256 `8f0500ad…`, host half stubbed) adds a GenUI
  toggle in `conversation.input.left` and a keyed `conversation.chat.node`
  registration; the existing `@kt11/dsh-deepseek-balance@0.2.1` and
  `dsh-remote@1.1.2` fixtures stay. Evidence: bridge harness 87 checks (+8: memo
  type, host props/hooks, `t()` seat, keyed ids, `slots.entries` shape), smoke
  66/66 (+3: two-plugin discovery, the overlay badge render, the GenUI toggle render
  in `conversation.input.left`), cordis lib 26, server `plugins_live` 12,
  workspace 361 passed + 3 ignored (desktop 21, total 382), web-e2e 16/16.

- Plugins: C-lite conformance n=6 — two more real MIT plugins with the upstream
  client half unchanged (only `host_modules` added to the manifest). The vendored
  `dsh-session-superagent@0.10.12` (MIT, sha256 `d58f0fa2…`, host half stubbed)
  commits a composer dock (`conversation.composer.dock`) and activates without
  errors; the vendored `dsh-mnemon@0.5.46` (MIT, sha256 `d967402b…`) is a large
  multi-region plugin (conversation header, composer, panel, settings,
  `plugins.*`) that activates, publishes slots and reconciles its own shadow
  registrations through the reference slots surface
  (`ctx.slots.subscribe`/`getVersion`/`entriesOfSlot`) shipped in round 81 — no
  bridge changes were needed, so the surface held against a real plugin. The
  existing `@kt11/dsh-deepseek-balance@0.2.1`, `dsh-remote@1.1.2`,
  `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` and `dsh-genui@0.3.3` fixtures
  stay. Evidence: smoke 69/69 (+3: the two-plugin discovery, the composer-dock
  mount, the mnemon activation with published slots), bridge harness 87, cordis
  lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop
  21, total 382), web-e2e 16/16; the shared runtime artifact is unchanged
  (149,442 bytes).

- Plugins: C-lite conformance n=9 — the ADR-013 §6 target of 8–12 real plugins
  is reached, with three more real MIT plugins whose upstream client half is
  unchanged (sha256 in `package.json`, host halves stubbed, the fixture
  manifest opts into the shared runtime via `host_modules`): the vendored `@99galaxy/dsh-plugin-market@1.2.2`
  (sha256 `27abb2db…`) registers its sidebar entry (`sidebar.panellist` → region
  `sidebar.footer`, only `react`) and its frame mounts; the vendored
  `dsh-plugin-codegraph-panel@0.6.5` (sha256 `f834fadb…`) publishes a
  `settings.section` panel (`immediately: true` upstream, only `react`
  required); and the vendored
  `@goodandready/dsh-plugin-notify@0.4.9` (sha256 `7a2843fa…`) publishes rows in
  `plugins.item`/`plugins.row.config` (region `plugins.detail`, primitives +
  react). All three activate, publish slots and leave no errors; the existing
  six fixtures stay. The smoke fixture set is now 22 configured client halves
  (nine real, the rest synthetic). Rejected from the set and still outside n=9:
  `@michengai/dsh-archive-manager` (`'unsafe-eval'` in the CSP, deliberately not
  enabled) and `@michengai/dsh-skills-manager` (bundle-init failure). Evidence:
  smoke 72/72 (+3: the three-half discovery, the three-plugin activation with
  published slots, the market sidebar-frame mount), bridge harness 87, cordis
  lib 26, server `plugins_live` 12, workspace 361 passed + 3 ignored (desktop
  21, total 382), web-e2e 16/16; the shared runtime artifact is unchanged
  (149,442 bytes). Full React compatibility stays an owner decision (ADR-040
  C-full, still Proposed).

- Plugins: C1 — plugin host HTTP routes work end-to-end (ADR-040 §C1). A host
  half calls `ctx.inject(['webServer'], scope => scope.webServer.register({name,
  kind: 'exact', path, handler}))` with a plain Node `(req, res)` handler, exactly
  like DSH. The Cordis sidecar now runs a loopback-only HTTP server (`127.0.0.1`,
  random port, per-process token; reserved `/v1`/`/dshr`/`/openapi`/UI prefixes
  rejected), exposes an internal `__dshr_routes` control tool (port, token, route
  table), and reads `credentials.resolve(name)` from the environment so keys never
  reach the browser. `CordisManager` keeps the table in `Running` and answers
  `http_route(path)` for exact paths only; `__dshr_*` tools are filtered out of the
  agent tool registry. The dshr server has a fallback proxy for allowlisted exact
  paths only: it forwards method/query/body (request cap 1 MiB, response cap 8 MiB,
  15 s timeout), answers reserved and unknown paths with the normal dshr 404, and
  adds permissive CORS for opaque-origin frames (the global `CorsLayer` answers
  preflight first). Routes are live — reload/stop removes them. CSP change: frames
  that opt into `host_modules` now get `connect-src <server origin>` — the real
  cause of the earlier "Failed to fetch" — while external network stays denied and
  frames without `host_modules` stay network-free (`connect-src 'none'`). The real
  `@kt11/dsh-deepseek-balance` host half is no longer stubbed: the upstream host
  half is vendored verbatim (host sha256 `8771ae90…`, client sha unchanged
  `f0a4080…`), and smoke proves through the plugin frame that `/dsh-balance/deepseek`
  answers 500 JSON `{ok:false, code:"not-configured"}` without a key,
  `/dsh-usage/sessions?tz=UTC` answers 200 JSON with a `sessions` array, and an
  unknown plugin path keeps the dshr 404. Remaining C1 limits (recorded in
  TECH-DEBT/LIMITATIONS): no `sessions`/`sessionProjections` services yet (usage
  routes that build session statistics return empty/error data), no
  SSE/WebSocket/streaming through the proxy, exact paths only, plugin routes are
  unauthenticated/public like DSH and reachable on the LAN interface in LAN mode;
  a Cordis sidecar connects through MCP, so MCP meta-tools (`list_resources`/
  `read_resource`/`list_prompts`/`get_prompt`) still appear in the tool list of a
  host-only plugin. Evidence: smoke 75/75 (+3: proxied host route with its own
  JSON, query/status preservation, unknown-path 404), bridge harness 87, cordis lib
  26, server `plugins_live` 14 (+2: `proxies_plugin_host_routes`,
  `plain_frames_stay_network_free`), workspace 363 passed + 3 ignored (desktop 21,
  total 384), web-e2e 16/16; the shared runtime artifact is unchanged (149,442
  bytes). Full React compatibility (full design-system, host React context, SlotMap
  semantics) stays an owner decision (ADR-040 C-full, still Proposed).

- Plugins: C2 — the design-system shim grew from 7 to 30+ exports based on what
  the real conformance plugins actually import (ADR-040 §C2). New components:
  `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`, `Menu` (`items`/`onSelect`/
  `anchor`/`selectedId`/`align`/`side`/`portal`), `MenuSurface` (forwardRef
  container), `Modal` (`title`/`description`/`footer`/`onClose`/`closeLabel`,
  portalled), `Toast` (`text`/`tone`/`holdMs`/`onDone`/`icon`, auto-dismiss),
  `SegmentedControl` (radiogroup + arrow keys), `SegmentedTabs` (tablist),
  `DisclosureRow` (`title`/`open`/`expandable`/`collapsedContent`/
  `headerAccessory`), `PathLabel`, `TextShimmer`; the previous `Button`,
  `StateDot`, `Tooltip`, `Icon`, `Spinner`, `JsonBlock`, `MarkdownText` are kept
  and `Tooltip` is now a `forwardRef`. Named `Icon*` components
  (close/chevron/search/settings/link/refresh/warning/skill/check/info/plus/
  trash/copy) ship SVG glyphs, and a `Proxy` fallback resolves any unmodelled
  `Icon*` name to a generic glyph so an import never yields `undefined` and
  crashes the bundle. Also new: `writeClipboard` (navigator.clipboard +
  execCommand fallback) and the hooks `useAnchoredPosition` /
  `useDismissOnOutsidePointer`. Conformance reaches **n=11**: the vendored MIT
  `dsh-plugin-debugging@0.8.1` (client sha256 `9b828160…`) and
  `dsh-plugin-studio@0.3.1` (client sha256 `1194c18b…`) have verbatim upstream
  client halves (sha256 in `package.json`) and stubbed host halves; both activate
  cleanly, but their UI is gated on the host services `pluginManager`/settings
  that dshr does not provide, so it stays unmounted — the same graceful
  degradation as `dsh-remote` with its optional services. Smoke gets two more
  checks: a tree of every modelled primitive renders inside a host-React frame
  (12 text markers, portal Menu/Modal/Toast) and the real `dsh-plugin-notify`/
  `dsh-mnemon` contributions mount in the Plugins dialog without
  `__DSHR_LAST_ERROR__`. Evidence: smoke 79/79 (+2), bridge harness 87, cordis
  lib 26, server `plugins_live` 14, workspace 363 passed + 3 ignored (desktop 21,
  total 384), web-e2e 16/16; the shared runtime artifact grew to **176,725 bytes**
  (React + ReactDOM UMD + `bootstrap.js` + `primitives.js` with 30+ exports).
  Remaining C2/C-full: the full `@deepseek-ai/dsh-client-ui-*` design-system and
  visual tokens (the shim is an independent partial implementation driven by
  real imports), more components as the set grows, the `pluginManager`/`settings`
  host services, SlotMap semantics, host React context and inter-plugin
  composition — an owner decision (ADR-040 C-full, still Proposed).

- Plugins: C1 hardening (the C1 hardening section of ADR-040). Route kinds:
  `webServer.register` now accepts `kind: "exact"` and `kind: "prefix"`; the
  sidecar matches exact before prefix and the longest prefix wins, and
  `CordisManager::http_route` plus the server fallback proxy follow the same
  rules (`crates/cordis/src/bootstrap.mjs`, `crates/cordis/src/manager.rs`,
  `crates/server/src/lib.rs`). Diagnostics: `GET /v1/plugins/status` now exposes
  a per-plugin `routes` list (the live host-route table) beside `tools` — also
  useful when the host half registers a prefix route. MCP noise: the bridge
  pseudo-tools `list_resources`/`read_resource`/`list_prompts`/`get_prompt` are
  filtered out of a Cordis plugin's tool registry, next to the internal
  `__dshr_*` tools (`crates/cordis/src/lib.rs`), so the agent sees only real
  plugin tools. LAN policy: plugin routes are unauthenticated (the browser frame
  has no token), so when the server binds a non-loopback address the proxy
  answers 403 unless the new `--allow-lan-plugin-routes` flag /
  `ServerConfig.allow_plugin_routes_lan` opts in (`crates/cli/src/serve_cmd.rs`,
  `crates/server/src/lib.rs`) — this closes the recorded "plugin routes public
  as DSH / LAN exposure" debt item instead of just documenting it. Evidence:
  server `plugins_live` 15 (+1: `plugin_routes_are_loopback_only_unless_opted_in`;
  `proxies_plugin_host_routes` gained prefix/status/meta-tool assertions), bridge
  harness 87, cordis lib 26, workspace 364 passed + 3 ignored (desktop 21,
  total 385), web-e2e 16/16, smoke 79/79 unchanged; the shared runtime artifact
  is unchanged (176,725 bytes). Remaining after C1 hardening: the
  `sessions`/`sessionProjections` bridge (C1.1), SSE/WebSocket/streaming through
  the proxy, full design-system/SlotMap/host React context (C-full, owner
  decision) and the `pluginManager`/settings host services.

- Plugins: C1.1 — the sessions/sessionProjections bridge (the C1.1 section of
  ADR-040). The server writes a per-run internal bridge file
  `<home>/cordis/host.json` (`{url, token}`; `write_host_bridge` in
  `crates/server/src/lib.rs`, the token is generated by `serve()`,
  `ServerConfig.internal_token`) and serves `GET /v1/internal/session-snapshot`:
  the recent ≤50 sessions with id/title/created_at/model/turns/steps plus
  assistant usage events (input/output/cache tokens) — message content and prompts
  never leave the server; the endpoint is 404 when no internal token is configured
  (tests/embeddings) and 401 on a wrong `x-dshr-internal-token`. The Cordis
  sidecar receives the file path through the `DSHR_HOST_BRIDGE` env var
  (`crates/cordis/src/lib.rs`), reads it in `bootstrap.mjs`, refreshes the snapshot
  every 5 s on an unref'd timer (`refreshHostSessions`) and translates it into the
  DSH-shaped services that reference plugins resolve lazily
  (`dshSessionFromSnapshot`): `ctx.get('sessions')` (`list()`/`get(id)`,
  `header.createdAt` in epoch ms, a DSH-shaped `log` with `request/context`,
  `session/title` and `assistant/message` usage) and
  `ctx.get('sessionProjections')` (`snapshot(session).values` with `sessionStats`
  turns/steps/`llmMs=0` and `tokenUsage`). The methods are synchronous over the
  cached snapshot, so data can lag up to 5 s. Effect: the real
  `@kt11/dsh-deepseek-balance` plugin's usage routes (`/dsh-usage/sessions`) now
  list actual dshr sessions and compute totals; the smoke polls that route from
  the plugin frame and requires `sessions >= 1` plus totals. Evidence: smoke
  80/80 (+1), server `plugins_live` 16 (+1:
  `internal_session_snapshot_feeds_the_host_bridge`, with the 401/404 cases),
  bridge harness 87, cordis lib 26, workspace 365 passed + 3 ignored (desktop 21,
  total 386), web-e2e 16/16; the shared runtime artifact is unchanged (176,725
  bytes). Remaining C1.1 limits: the bridge is a snapshot rather than a live RPC
  (staleness ≤ 5 s), the projections are simplified (`llmMs=0`, no thread
  history), session content is deliberately not bridged, and there is still no
  SSE/WebSocket/streaming through the proxy. C-full (design-system/SlotMap/host
  React context) remains an owner decision.

- Docs: round 88 recorded the C-full decision as ADR-041 — C-full (the full
  design-system, SlotMap semantics, host React context/state, the
  `pluginManager`/`settings` host services and streaming) is **deferred**;
  further work is targeted increments on demand, and the return criterion is
  ≥3 real plugins that need those capabilities (there are none right now).
  Candidate increments: the `pluginManager`/`settings` host services, a SlotMap
  PoC for `conversation.*` and a streaming proxy. The full `scripts/check.sh`
  gate suite passes, the reproducible build was verified and the release
  artifacts were rebuilt and re-checked.

- Plugins: C1.2 — seat inject, Cordis generator factories and the `configForms`
  host service (the C1.2 section of ADR-040), the contracts without which the real
  settings UIs stayed inert. Slot registrations may supply extra component props
  with `inject: () => ({...})` (merged into the component at mount in both the
  React and the imperative path); a throwing factory degrades the component,
  logs into the frame and does **not** mark the plugin failed
  (`injectedProps` in `crates/cordis/src/bridge.js`). `ctx.slots.inject`,
  `ctx.inject` and `ctx.effect` accept `function*` factories: the body runs,
  every yielded disposer is collected and run in reverse on teardown
  (`cordisDisposer`) — this unblocked `dsh-plugin-studio`, which registers its
  settings tabs through a generator. The browser bridge exposes
  `ctx.get('configForms')`/`ctx.configForms` with `get(entryId)` returning a form
  `{getSnapshot, subscribe, mutate(ops, revision)}`: the snapshot object is stable
  between notifications (`useSyncExternalStore` requirement), the revision
  contract is enforced (a stale revision returns `false`), and the in-frame form
  is in-memory and writable — **edits do not survive a frame reload** (recorded
  limit). Host halves additionally get a file-backed form from the bootstrap at
  `<home>/cordis/config-forms/<entry>.json`. Effect: `dsh-plugin-studio@0.3.1`
  now renders real tabs in the Settings dialog (`settings.plugins.tab`, its own
  CSS, honest error states when host routes are stubbed) and
  `dsh-plugin-debugging@0.8.1` renders its settings card in the Plugins dialog
  (`plugins.bundle.config`) with a working toggle + Save round-trip through
  `configForms`. Evidence: smoke 82/82 (+2: the real studio settings tab with
  seat inject; the debugging config card renders and saves), bridge harness 90
  (+3: seat props, generator `slots.inject`, generator `effect`), cordis lib 26,
  server `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21,
  total 386), web-e2e 16/16; the shared runtime artifact is unchanged
  (176,725 bytes). C1.2 limits: browser `configForms` is in-memory (no reload
  persistence), the DSH configuration-engine semantics are not reproduced, and
  seat-inject failures are only logged; C-full stays deferred per ADR-041.

- Plugins: C1.3 — the reference slot contract (the C1.3 section of ADR-040). The
  client slot catalog is no longer hand-made: `crates/cordis/src/slot-catalog.json`
  is generated from the reference repository (`deepseek-ai/deepseek-harness` @
  `39163dd`, `packages/extensions/cordis-client-runner/src/client/slot-catalog.ts`)
  and holds 122 slots with kind (single 45 / list 48 / keyed 22 / chain 4 / hoc 3),
  scope (root 57 / session 60 / session-maybe 5), framework standard-kit names and a
  slot-`inject` flag; every host page publishes it as `window.__DSHR_SLOT_META__`.
  Bridge registration mirrors reference `SlotCore`: an undeclared slot throws (the
  dshr extension namespaces `panel`/`message.action`/`custom.*`/`x-*`/`dshr.*` are
  exempt), `keyed` requires `key`, `list`/`hoc` require `id`, `chain` requires
  `select`; a second registration in the same cell (single = slot, keyed = key,
  otherwise id) at the same priority throws while a different priority shadows
  (lowest renders); registrations may declare child slots with
  `children: {key: {kind, scope}}` that live and cascade away with the parent entry
  (this unblocked `dsh-mnemon`'s own `mnemon.component.*` slots);
  `ctx.slots.inject(key, factory)` defers until the slot is declared and re-runs on
  declaration; the shell mounts only shadowing winners (single one, keyed one per
  key, list/chain/hoc all layers ordered priority → order → registration); component
  props compose as catalog standard kit (unimplemented hooks stay callable and return
  `undefined`, `sessionId` from host state) → seat `inject` → `ownerProps` from
  `window.__DSHR_FRAME__.ownerProps` → `t`; and `ctx.slots.spec(key)` returns
  `{key, kind, scope, standardProps, inject}` like the reference introspection mnemon
  uses. The region map gained 6 upstream slot keys (`conversation.input.model.pane`,
  `forge.*`) — 124 vocabulary keys including the 2 legacy ones — and the synthetic
  smoke fixtures supply the now-required `key` for keyed slots. Effect: `dsh-mnemon`
  registers its own child slots and deferred injections by the reference rules.
  Evidence: bridge harness 98 (+8: undeclared/keyed/chain/duplicate throws, single
  shadowing, catalog standard kit, ownerProps spread, plain values), smoke 82/82
  (three consecutive green runs; no new checks — the real plugins already followed the
  rules), cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored
  (desktop 21, total 386), web-e2e 16/16; the shared runtime artifact is unchanged
  (176,725 bytes). C1.3 limits: `chain` select dispatch is not implemented (layers
  mount instead), `hoc` children nesting across frames is absent, store seats
  (`PropsStore`/`BoundActions`) and the mounted session model are missing, and
  `ownerProps` are only supplied through the frame seam/harness — real shell render
  sites (`conversation.chat.node` etc.) do not provide data yet. The C-full remainder
  (full design-system, store/renderer semantics, chain/hoc rendering) stays deferred
  per ADR-041.

- Plugins: C1.4 — host services aligned with the reference repository (the C1.4
  section of ADR-040). `webServer` follows `packages/host/webserver/src/index.ts`:
  exact and prefix routes are independent tables, a duplicate `(kind, path)` throws
  `webserver: duplicate <kind> route`, a registered path must be an absolute
  pathname without a trailing slash, query or hash and must stay out of dshr's
  reserved API prefixes; `getOrigin()`/`port`/`protocol` return the dshr server
  origin read from `<home>/cordis/host.json` (the host bridge) instead of the
  loopback sidecar proxy port; `registerFallback`/`registerUpgrade` are unsupported
  in the sidecar and throw an explicit error (recorded as remaining debt — no
  conformance plugin needs them). `ctx.baseUrl` mirrors the reference loader
  context: the `file://` URL of the plugin package root, which host halves like
  `dsh-plugin-studio` resolve paths from. `configForms` follows
  `packages/client/ui-settings/src/client/config-form-types.ts`: the snapshot is
  exactly `{status, value, base, user, revision: number, writable}` with a stable
  identity between reads, `mutate(ops, expectedRevision?)` supports atomic
  `set`/`unset` ops with a numeric revision fence, and `set(field, value)`/
  `unset(field)` helpers exist; the browser form stays in-memory (edits do not
  survive a reload, documented) and the host-side form stays file-backed under
  `<home>/cordis/config-forms/`. Evidence: bridge harness 102 (+4: reference
  snapshot shape, stable identity between reads, `set` with a numeric revision
  fence, `unset`), server `plugins_live` 16 (the proxy test now covers
  duplicate-route and trailing-slash rules), smoke 82/82, cordis lib 26,
  workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; the
  shared runtime artifact is unchanged (176,725 bytes). C1.4 limits:
  `registerFallback`/`registerUpgrade` are unsupported in the sidecar, browser
  `configForms` are not persisted across a reload, and there is no live RPC
  settings mirror (file/memory stand-ins). Remaining reference work: a real
  `ui-primitives` port from `packages/client/ui-primitives` (next candidate),
  store seats/renderer, chain dispatch/hoc nesting and ownerProps from the real
  shell sites.

- Plugins: C2.1 — the design-system atoms and all 204 icons are ported from the
  reference repository (the C2.1 section of ADR-040) instead of the previous
  independently written shim. `primitives.js` now follows
  `deepseek-ai/deepseek-harness` @ `39163dd`,
  `packages/client/ui-primitives/src`: `Button` (variants
  primary/ghost/outline/toolbar, sizes md/sm, leading icon, forwardRef),
  `Input` (wrapper + leading icon), `Switch` (role switch, `aria-label`, thumb
  only), `Checkbox` (native input + label, `data-modal-autofocus`), `Tag`
  (`data-tone`: outline/solid/neutral/quiet/success/info/warning/danger), `Pill`
  (span/button by `onClick`, `active`), `SegmentedControl` (tablist + indicator,
  roving tabindex, walk keys, `<id>-<value>`/`-panel` wiring), `SegmentedTabs`
  (Pill tabs, grid indicator, arrow/Home/End focus), `DisclosureRow`
  (header/row, `expandOnRowClick`, `previewChevron`, `collapsedContent`,
  `headerAccessory`, running shimmer), `TextShimmer` (nested context +
  decoration/sweep), `StateDot` (done/warning/ongoing/error/idle, SVG spinner,
  `appearance: "step"`), `PathLabel` (directory/name split, clipped mask,
  `title`), `Toast` (portal, `role=alert`, success check-circle, `holdMs`+fade,
  actions, anchor), `Modal` (portal, mask, Escape, focus, warning tone,
  headless, footer), `Menu` (data rows/separators/labels, fixed list,
  outside/Escape, `selectedId`/`selectedIds`, portal; the full submenu/focus
  machinery is not ported), `MenuSurface` (forwardRef,
  `data-menu-material`/`phase`), `Tooltip` (label-based cloneElement anchor +
  hover/focus bubble; the full placement engine is not ported). All **204**
  reference `Icon*` exports are generated from upstream `icons/artwork.ts` with
  exact SVG paths and regular (1) / medium (1.3) strokes, inlined instead of the
  document sprite, and the Proxy fallback is kept for future names. Styles use
  the reference `--dsw-alias-*` token names with fallbacks. Extensions that stay
  dshr-only: `Spinner`, simplified `JsonBlock`/`MarkdownText` (upstream needs
  shiki/katex/mdast) and `useAnchoredPosition`; `writeClipboard` and
  `useDismissOnOutsidePointer` are ported from the reference algorithms.
  Synthetic fixtures follow the reference contracts (`StateDot`
  `state: "done"`, `Tooltip` with an element child) and the C2 smoke probe now
  asserts structural markers — `role=switch` with `aria-label`, `data-tone`,
  tablist tabs, inline `svg` count, `label.dshr-checkbox`, path-label
  `textContent` — instead of text only. Evidence: smoke 82/82 (two consecutive
  green runs), bridge harness 102, cordis lib 26, server `plugins_live` 16,
  workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; the
  shared runtime artifact grew from 176,725 to **375,894 bytes** (React +
  ReactDOM UMD + `bootstrap.js` + the ported `primitives.js`; cached immutable
  once per page). C2.1 limits: the full `Menu` submenu/focus machinery and the
  full `Tooltip` placement engine are not ported, and `MarkdownText`/`JsonBlock`
  stay simplified; store seats/renderer semantics, chain dispatch/hoc nesting
  and ownerProps from real shell sites remain C-full.
- Plugins: C2.2 — the last simplified C2.1 atom, `Tooltip`, is now a full port
  of `packages/client/ui-primitives/src/Tooltip.tsx` (the C2.2 section of
  ADR-040): the label resolver is evaluated only on show, hover and focus
  triggers are independent (`delayMs`/`focusDelayMs`), `openOnClick` pinning is
  dismissed by an outside pointer, Escape or Tab, plus `onlyWhenClipped`,
  `maxWidth`, `portal`, `data-side`/`data-pinned`, nested suppression through
  context, `aria-describedby` while pinned, pointer modality (focus after a
  pointer never raises the bubble), touch hover excluded, and a forward ref
  through the cloned anchor. `tooltip-placement.ts` is ported as-is (requested
  side → opposite → perpendicular, viewport clamp, overflow fallback) and
  `input-modality.ts` (`data-input-modality`, `pointerModality`) plus
  `ShortcutKeys` (keycaps with `+` separators) are ported and exported.
  Evidence: smoke 82/82 (the C2 probe adds a `Tooltip` node to the synthetic fixture; `ShortcutKeys` is exported and rendered inside the Tooltip label), bridge harness 102, cordis lib 26, server
  `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386),
  web-e2e 16/16; the shared runtime artifact grew from 375,894 to
  **387,613 bytes**. Remaining partials: the full `Menu` submenu/focus
  machinery, `MarkdownText`/`JsonBlock` (upstream needs shiki/katex/mdast),
  store seats/renderer semantics, chain dispatch/hoc nesting and ownerProps
  from real shell sites.
- Plugins: C2.3 — `Menu`/`MenuItemButton` are now a reference-core port of
  `packages/client/ui-primitives/src/Menu.tsx`/`MenuRow.tsx` (the C2.3 section
  of ADR-040): data and component rows, separators/labels, `reserveIcon`
  columns (contextual), selection `check`/`fill`, `danger`/`current`,
  disabled-reason through the reference `Tooltip`, `shortcut` + `ShortcutKeys`,
  `children` rows and a `footer` group, aria (`menuitem`/`haspopup`/`expanded`/
  `disabled`/`describedby`/`keyshortcuts`/`current`), `dense`/`compact`, portal
  placement from the anchor rect (`minWidthFromAnchor`/`anchorPoint`/`align`/
  `side`) and the contextual attribute; keyboard walk (Arrow/Home/End with
  roving focus, Escape closes and returns focus via `focusWithoutRing`, Tab
  settles the row / Shift+Tab leaves, `autoFocus`), a one-level submenu on
  hover/ArrowRight closing on ArrowLeft/Escape/selection, outside-pointer
  dismissal plus close-on-iframe-blur, and `closeOnPointerLeave` with a 200 ms
  pointer grace (`usePointerGrace`); `MenuItemButton`, `MENU_TRANSITION_MS`,
  `usePointerGrace`, `focusWithoutRing` and `isMobileDevice` are exported.
  Evidence: smoke 82/82, bridge harness 102, cordis lib 26, server
  `plugins_live` 16, workspace 365 passed + 3 ignored (desktop 21, total 386),
  web-e2e 16/16; the shared runtime artifact grew from 387,613 to
  **405,323 bytes**. Remaining partials: the full upstream submenu machinery
  (`useMenuSubmenu` single-panel back-page, cross-level hover grace) and
  `MenuGroup`/`observeStickyMenuGroups` are not ported; `MarkdownText`/
  `JsonBlock` (upstream needs shiki/katex/mdast), store seats/renderer
  semantics, chain dispatch/hoc nesting and ownerProps from real shell sites
  remain.

- Plugins: C2.4 — reference submenu page-layout and `MenuGroup` (the C2.4
  section of ADR-040). Submenu placement follows `menu-submenu-position.ts`: a
  side child card when either side of the parent card fits, otherwise the
  single-page layout where child rows replace the parent page behind a
  non-selecting back row (`data-menu-back`, chevron-left, `submenuBackLabel` or
  the parent label) plus a separator, with Escape/ArrowLeft returning to the
  parent page and focus on the parent row. Focus contract: hovering opens the
  submenu without stealing focus, ArrowRight/click focus the first child row.
  200 ms hover grace between the parent and child cards (entering the child
  cancels the close via `cancelSubmenuClose`). `MenuGroup` +
  `observeStickyMenuGroups` ported from `MenuGroup.tsx`: `section[role=group]`
  with `aria-labelledby`, `data-menu-group`/`data-menu-group-start`/
  `data-menu-group-heading` and sticky headings (`data-stuck`) driven by
  IntersectionObserver/ResizeObserver. The C2 smoke probe now renders
  `MenuGroup` and a submenu parent and asserts `menuRows >= 3`. Evidence:
  smoke 82/82, bridge harness 102, cordis lib 26, server `plugins_live` 16,
  workspace 365 passed + 3 ignored (desktop 21, total 386), web-e2e 16/16; the
  shared runtime artifact grew from 405,323 to **415,972 bytes**. Remaining
  partials: the detailed `useMenuSubmenu` focus-transition/page-anchor
  mechanics stay simplified (our own CSS/JS placement); `MarkdownText`/
  `JsonBlock` (upstream needs shiki/katex/mdast), store seats/renderer
  semantics, chain dispatch/hoc nesting and ownerProps from real shell sites
  remain.

- Plugins: C2.5 — reference `JsonBlock` and an API-compatible `MarkdownText`
  subset (the C2.5 section of ADR-040). `JsonBlock` is ported from
  `packages/client/ui-primitives/src/markdown/JsonBlock.tsx`: collapsible
  (▾/▸), `label`/`payload`/`defaultOpen`/`truncatedLabel` props, a
  20,000-character cap with a truncated footer and a safe `JSON.stringify`
  fallback to `String`. `MarkdownText` now has the reference prop surface
  (`text`/`streaming`/`labels`/`fileMentions`/`pathImages`/`variant`/`omitHtml`/
  `textInteractionSource`) and a dependency-free GFM-subset renderer: headings
  1–6, paragraphs, ul/ol, fenced code, blockquotes, hr, inline
  code/bold/italic/strike, links and images restricted to `http(s)`/`mailto`
  (unsafe protocols — `javascript:`/`data:` — are dropped and relative images are not rendered), raw HTML rendered
  as nothing and `variant="compact"` data attributes. The upstream
  micromark/mdast pipeline, shiki highlighting, KaTeX, footnotes and
  incremental streaming are **not** bundled at this round (closed by the
  round-103 C2.7 entry below). The C2 smoke probe now renders
  `MarkdownText` (heading, bold, fenced code, link) and `JsonBlock` (expanded
  JSON) and asserts the DOM/text. Evidence: smoke 82/82, bridge harness 102,
  cordis lib 26, server `plugins_live` 16, workspace 365 passed + 3 ignored
  (desktop 21, total 386), web-e2e 16/16; the shared runtime artifact grew from
  415,972 to **424,801 bytes**. Remaining partials: the upstream markdown stack
  (micromark/mdast, shiki, KaTeX, footnotes, streaming), the detailed
  `useMenuSubmenu` focus-transition/page-anchor mechanics, store seats/renderer
  semantics, chain dispatch/hoc nesting and ownerProps from real shell sites.

- Plugins: C2.6/C3.1/C1.5 — submenu mechanics, store seats, fallback routes
  and ownerProps plumbing (rounds 98–101). **C2.6** completes the reference
  submenu mechanics in `primitives.js`: the side-card vs single-page decision
  measures the natural child width before choosing (`menu-submenu-position.ts`),
  the side card is positioned `fixed` and flipped/clamped against the parent
  card, the keyboard is routed through the `activeList` (parent list vs child
  page), Escape/ArrowLeft return focus to the parent row and close the menu,
  the 200 ms hover grace between levels is honoured, hovering another row
  collapses an open submenu, and `data-menu-back`/`submenuBackLabel` render the
  non-selecting back row; hover is gated by `menuHoverAllowed` (non-touch,
  `any-hover: hover`). **C3.1** publishes `@deepseek-ai/dsh-client-store` in
  the shared module table (`createSnapshotStore`, `defineStore`,
  `shallowEqual`; a plain deep-copied draft stands in for immer and the
  `persist` key is accepted but not persisted): a slot registration may declare
  `store: handle|factory`, the frame owns one instance per scope key (`session`
  / `session-maybe` key by session id), hands the component
  `useStore(selector, eq)` plus baked `actions`, and calls the inject factory
  with the reference `(sessionId, actions)` arguments. **C1.5** implements
  `webServer.registerFallback` (one fallback seat, a second owner throws
  `webserver: fallback already registered`) and dshr proxies only
  non-reserved unmatched paths to it; `registerUpgrade` stays explicitly
  unsupported. **ownerProps plumbing**: the shell can pass render-site owner
  props via `/v1/plugins/{name}/host?ownerProps={...}`; the server validates
  the JSON object and embeds it as `window.__DSHR_FRAME__.ownerProps`, and the
  bridge merges them into component props after the store/seat share (reference
  `PropsRuntime` order). Real shell render sites still need the chat/turn data
  model and supply nothing yet. Evidence: smoke 82/82 (new store-engine check:
  `defineStore` → `create` → `actions.inc` → snapshot `n === 1`), bridge
  harness 105 (+3 store-seat), server `plugins_live` 17 (+fallback test plus
  ownerProps validation), cordis lib 26, workspace 366 passed + 3 ignored
  (desktop 21, total 387), web-e2e 16/16; the shared runtime artifact grew from
  424,801 to **430,139 bytes**. Remaining partials: the upstream markdown stack
  (micromark/mdast, shiki, KaTeX, footnotes, streaming), renderer semantics,
  chain dispatch/hoc nesting in the frame-per-slot architecture, ownerProps
  from real shell sites and `registerUpgrade` (WebSocket).
- Plugins: C4.1 (round 102) — chat/turn model in the Leptos shell and chain
  election by owner props. The shell opens a new turn per user message and
  writes the ordinal to every message `data-turn` and to the owner share;
  `SlotFrame`/`SlotRegion` gained `owner_props` (the frame URL carries
  `&ownerProps=...`). Real render sites now supply owner props:
  `sidebar.session.action` → `{wide:true}`, `message.action` for user messages
  → `{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`) and
  `composer.actions` → `ComposerChainProps`
  `{sessionId, session:{id,model,turns}, pendingInteraction:null}`. The bridge
  elects chain slots: a frame calls its registration `select(ownerProps)`; a
  `false` election clears the frame, leaves an empty DOM and reports
  `chain-unselected`, while `true` renders the selected entry — owner-specific
  dispatch without server-side JS. Evidence: bridge harness **107** (+2
  chain-select false/true), web-e2e **18** (+2: the turn ordinal on messages
  and the mounted `composer.actions`/`message.action` owner-props regions),
  server `plugins_live` 17 (ownerProps validation), smoke 82/82, cordis 26,
  workspace 366 passed + 3 ignored (desktop 21, total 387); the shared runtime
  artifact is unchanged at 430,139 bytes. Limits: owner props that carry
  functions (e.g. `settings.section.close`) are not delivered (no callback
  bridge), several `select === true` results render several frames (per-frame
  filtering, not one owner renderer), and `conversation.chat.node` plus the
  other conversation slots still need a full chat view.

- Plugins: C2.7 (round 103) — the upstream markdown stack ships in the shared
  runtime. `markdown.js` (**814,222 bytes**) is built by
  `scripts/build-markdown-runtime.mjs` from pinned npm packages
  (`scripts/markdown-runtime/pins.json` pins every one of the 135 installed
  packages through `overrides`; the install tree lives in the gitignored
  `target/markdown-runtime`) and concatenated after `primitives.js`, so client
  halves get the real `MarkdownText` instead of the dependency-free GFM subset:
  the reference component over micromark/mdast + GFM (tables, task lists,
  strikethrough, autolinks, footnotes) + math/KaTeX 0.16.47, shiki 4.3.1 core
  with the JavaScript regex engine and the TypeScript/shellscript/JSON boot
  grammars, and the reference incremental streaming parser (frozen blocks plus
  trailing-tail reparse). The build is a classic-script IIFE (no ESM import, no
  `eval`) with React, ReactDOM and `react/jsx-runtime` aliased to small shims
  over `window.React`/`window.ReactDOM`/`window.__DSHR_MODULES__`, so no second
  React is bundled. `markdown.js` overrides `MarkdownText` in the
  `@deepseek-ai/dsh-client-ui-primitives` module entry (plus the additive
  `extractMarkdownPlainText`) and keeps every other port export; the port's
  `.dshr-markdown` styling hooks are restored on an outer div and `JsonBlock`
  stays the reference port (`primitives.js`) because it matches the upstream
  DOM and keeps the `.dshr-json-block-*` classes. KaTeX's `@font-face` is
  stripped (no font files ride in the artifact) and the reference's lazy
  read-card shiki grammars are stubbed empty so ~1.6 MB of never-used grammars
  stay out (such fences render as plain code). Evidence: smoke **84/84** (+2
  C2.7 probes: `$x^2$` and a display block → `.katex`/MathML; a TypeScript
  fence → `pre.shiki` with `--shiki-*` spans and a computed color; `[^1]` +
  definition → `.footnotes` with `#user-content-fn-1` and a backref; an
  unfinished streaming tail renders with no error), `cargo test -p dshr-server`
  47 passed, `scripts/check-runtime-assets.sh` OK (5 files),
  `node scripts/build-markdown-runtime.mjs --check` OK; the shared runtime
  artifact grew from 430,139 to **1,244,361 bytes**.

- Plugins: C4.2 (round 104) — the SlotMap remainder is closed: owner props carry
  functions, a chain slot renders through one owner-renderer, `hoc` children nest
  across frames, the shell has a full chat view, and `webServer.registerUpgrade`
  (WebSocket) works end-to-end. Owner props with callbacks: the shell encodes a
  callback as the JSON marker `{"$callback": "<name>"}` (the server still
  validates `ownerProps` as a JSON object), and `crates/cordis/src/bridge.js`
  materializes markers into functions that post
  `ctx.action("callback", {name, args})` to the shell and resolve with its
  `action-result`; `settings.section.close` closes the settings dialog,
  `openFile` opens the new `/v1/workspace/file` inspector (workspace-confined
  after canonicalization, 64 KiB cap, truncation flag), `inspectCall` opens the
  tool-call inspector. Materialized callbacks keep their marker, so a parent
  component forwarding owner props into a child slot re-serializes them, and big
  owner shares (a whole chat node) travel out of band as an `owner-props` bridge
  message instead of a URL. Chain: `select(ownerProps)` follows the reference
  election (the first registration whose selector does not decline wins and the
  component receives `{...ownerProps, matched}`); `SlotRegion` serves every chain
  slot through a single `ChainHost` owner-renderer that mounts one candidate
  frame at a time and advances on `chain-unselected` (or a candidate `error`), so
  several `select === true` registrations no longer render several frames. `hoc`:
  an entry that declares `children` gets `renderSlot`/`renderSlotChain`; the
  frame reports each placeholder box (`anchor`), the shell mounts the declared
  child slot frames absolutely over it inside the parent wrapper, and reports the
  child's measured height back (`anchor-size`) so the parent reserves that space
  — children nest in the parent's layout instead of being flattened into a
  region. Shell chat view: the transcript is projected into the reference
  turn/node model (`user`/`assistant-step` nodes with text, thinking, images and
  tool calls; tool results attach to their call) and the conversation slots mount
  per node: `conversation.chat.node` (keyed by node kind; the shell's two core
  kinds stay built-in and plugin-specific kinds are replaced by their
  registration), `assistant-actions`, `message.images`/`user.images`,
  `reasoning.body`, `text-interaction`, `turnTail`, `user.before` (chain),
  `flow`, `markdown.fence` (hoc) and the `conversation.composer` chain seat.
  The shell's two core node kinds keep their built-in renderer (`user`,
  `assistant-step`) because a plugin frame cannot host the shell's rendering and
  the reference plugins fall back to a builtin component dshr does not publish —
  a documented divergence. Owner callback surfaces are wired at
  `settings.section` (`close`), `conversation.chat.node`
  (`openFile`/`inspectCall`/`forkAt`/`loadImage`) and `tool.call.toolview`
  (`openFile`/`inspectCall`). `webServer.registerUpgrade`: the sidecar keeps an
  exact-path upgrade table (duplicate path throws, the same path rules as HTTP
  routes), publishes it in `__dshr_routes` and the per-plugin `upgrades` array of
  `GET /v1/plugins/status`; dshr tunnels the upgraded connection (request-head
  replay, upstream handshake replay, bidirectional copy) under the same
  loopback/exact-route policy as HTTP routes. Evidence: bridge harness **119**
  (+12: callback materialization and resolution, deferred owner props, chain
  `matched`, hoc anchors/`anchor-size`/undeclared-child rejection, wire
  metadata), `crates/server/tests/plugins_live.rs` **18**
  (+`proxies_plugin_websocket_upgrade`: real-socket 101 handshake, byte
  tunneling, duplicate/trailing rejection, status surface), web-e2e **18/18**,
  smoke **88/88** (+owner callback closes the Settings dialog; +3 hoc-nesting probes: child frame mounts inside the parent wrapper, gets its own measured height, and renders the declared child slot), cordis 26,
  workspace 367 passed + 3 ignored (desktop 21, total 388); the shared runtime
  artifact is unchanged at 1,244,361 bytes.

- Desktop: hardening against the official `apps/desktop` shell
  (`deepseek-harness` `39163dd`, 0.2.2-rc.3). `crates/desktop/src/instance.rs`
  holds an exclusive `<home>/desktop.lock` for the process lifetime, waits up to
  3 s so a tray restart can hand the lock over, and a second launch forwards its
  folder argument through `<home>/desktop-pending-folder` before exiting (the
  running shell restarts its server on that folder). `crates/desktop/src/login_env.rs`
  runs the login shell once (`-ilc`, `env -0` between delimiters), clamps
  `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS` to 1–2,147,483,647 ms (default 10,000),
  and merges the result into the child `dshr serve` environment ahead of
  `desktop.env` while filtering shell bookkeeping and shell-owned names
  (`DSHR_*`, `TAURI_*`, `DSH_HOME`) — provider keys exported from `~/.zshrc`
  now reach a GUI launch. `crates/desktop/src/cli.rs` writes
  `<home>/bin/dshr` (`dshr.cmd` on Windows), a launcher for the bundled binary
  bound to the home and active profile that is refreshed on every start and
  works while the application is closed; the tray's "Install CLI command…"
  links it into `~/.local/bin` without overwriting a foreign command. Evidence:
  desktop tests 38 (35 unit + 3 integration; was 21, +17), `dshr-desktop --check` logs
  `login shell environment: 54 variables from /bin/zsh`, fmt/clippy clean.
  Deferred by the owner: NSIS installer, Windows signing and the mandatory /
  differential update machinery of the official shell.

- C-full phase (ADR-042) opened on the owner's decision; slice C5.1 rebased the
  core chat-node renderer onto the reference SlotMap contract. The built-in
  `conversation.chat.node` view is no longer hard-coded for `user`/
  `assistant-step`: `crates/web/src/main.rs` resolves the keyed cell by priority
  (`CORE_RENDERER_PRIORITY = 0`, `chat_node_replaced_by_plugin`), so a plugin
  shadows the built-in view only with `priority < 0` (the reference
  `dsh-genui@0.3.3` registers `assistant-step` at `-1`), while the default
  priority keeps it. Only keyed cells can be shadowed; shell-owned `single`
  cells stay reserved, and built-in capture is impossible for a Leptos view in a
  sandboxed frame (recorded in PLUGINS.md; the refusing-frame fallback is C5.2).
  Evidence: 6 host-target unit tests in the web crate (`cargo test --bins`),
  `trunk build --release`, rebuilt `dshr` (embedded dist), client-half smoke
  88/88; browser e2e 17/18 locally only because the agent sandbox cannot nest
  `sandbox-exec` (CI is unaffected), and `web-e2e` gained an opt-in
  `DSHR_E2E_DANGER=1` for such environments.

- C5.2: a crashed renderer no longer leaves an empty chat node. Frame `error`
  messages are recorded by slot token (`UiState.renderer_errors`), and
  `chat_node_renderer` resolves the keyed cell to the built-in view when the
  winning plugin frame failed; the message row exposes
  `data-renderer-state="builtin|plugin"` and `data-renderer-token` for
  diagnostics. A null render stays a renderer decision (reference parity) — only
  errors fall back. Evidence: web unit tests 8 (was 6), rebuilt dist and `dshr`,
  client-half smoke 88/88; the browser probe with a crashing chat-node renderer
  ships together with C5.3 (chat and plugin in one scenario).

- C5.3: live session feed for plugin host halves. The server broadcasts the same
  session entry the internal snapshot serves (`AppState.feed` +
  `publish_session` after create, title generation and turn completion) through
  `GET /v1/internal/session-events` (SSE, `x-dshr-internal-token`, 404 when the
  bridge is disabled, `resync` on lag). The sidecar hydrates from the snapshot,
  then merges `session` events (`mergeHostSession`) and re-hydrates/reconnects
  with backoff; the fixed 5 s poll is gone. Evidence: server tests +3
  (401/404/200, creation event, usage after a finished turn), cordis
  26+1+8+2, client-half smoke 88/88; workspace 369 passed + 3 ignored.

- C5.4a: the shell's session list is event-driven. `GET /v1/sessions/events`
  (bearer token, same feed as the internal bridge) streams `session` frames, and
  `connect_session_feed` merges them into the sidebar: a known id is replaced in
  place, a new one is inserted newest-first by `created_at`, and `resync`
  re-reads `/v1/sessions`. No page action or reload is needed to see a created,
  renamed or finished session. Evidence: web unit tests 11 (+3), server 20 (+1
  public-feed auth/event test), client-half smoke 88/88; workspace 370 passed +
  3 ignored.

- C5.4b: `sessionStats.llmMs` is real instead of a zero placeholder.
  `SessionEvent::AssistantMessage` gained an optional `latency_ms` (serde
  default + skip-when-none, so pre-existing journals replay), the agent measures
  the provider call, and the session entry now carries `llm_ms`, `turns_detail`
  (per turn: steps, llm time, tokens) and per-step latency; the sidecar maps
  `llm_ms` into `sessionStats.llmMs`. There is no DSH thread model in dshr —
  subagent sessions are standalone sessions — recorded as an absence, not a
  debt. Evidence: session tests 6 (+1 backward-compatible round-trip), server 20
  (feed fields), smoke 88/88; workspace 371 passed + 3 ignored.

- C5.5: the `pluginManager` host service. A plugin's host half resolves
  `ctx.get('pluginManager')` and calls `list`/`listBundles`/`status` or
  `setPluginEnabled`/`installBundle`/`removeBundle`; the sidecar forwards those
  to `/v1/plugins/*` with the per-run internal token, and the server accepts
  `x-dshr-internal-token` on its plugin endpoints next to the user bearer
  (`authorize_service`). It is a facade over dshr's CLI-backed operations, not a
  port of the upstream pnpm manager (bundle patches, registry plans,
  `allowBuilds`, version exemptions are not reproduced). Evidence: cordis tests
  26+1+9+2 (+1: probe fixture drives list/toggle against a stub server), server
  21 (+1 internal-token), smoke 88/88; workspace 373 passed + 3 ignored.

- C5.6a: a settings store behind `configForms`. `GET/POST
  /v1/config-forms/{entry}` serve the same
  `<home>/cordis/config-forms/<entry>.json` documents the host halves already
  used: `{status, value, base, user, revision, writable}`, `ops` (`set`/`unset`,
  dot-string or array paths), a numeric `expected_revision` fence (stale form →
  409), atomic temp-file write, and internal-token access next to the user
  bearer. Entry names are validated. Browser halves still keep their form in the
  frame memory until the C5.6b host relay. Evidence: server tests 23 (+2:
  round-trip with 409, unset, persistence, bad entry, internal token), smoke
  88/88; workspace 375 passed + 3 ignored.

- C5.6b: browser `configForms` is a relay to the settings store. A frame has no
  user token and no network, so `configForms` sends `config-form-read` /
  `config-form-mutate` (with `expected_revision`) to the shell; the shell calls
  `/v1/config-forms/{entry}` with the user token and answers
  `config-form-snapshot`. The frame applies the returned snapshot, so edits
  survive a frame reload, a stale revision is rejected, and
  `useSyncExternalStore` keeps a stable snapshot. A numeric revision arriving as
  f64 is narrowed to u64 before serialization (0.0 used to be rejected as a
  float). Evidence: bridge harness 121 (+2), client-half smoke 89/89 (+1: after
  Save the settings document exists with revision >= 1); workspace 375 passed +
  3 ignored.

- C-full phase closed (ADR-042), rounds 106-114. Three directions now have a
  recorded contract and evidence: (1) core renderer semantics — the built-in
  chat-node view is a keyed-cell entry at `CORE_RENDERER_PRIORITY`, a plugin
  shadows it only with `priority < 0`, a crashed winner falls back to the
  built-in view (`data-renderer-state`), shell-owned `single` cells stay
  reserved, builtin-capture is impossible for a Leptos view in a sandboxed frame
  (boundary, not debt); (2) mounted-model sessions — internal and public
  `session` feeds, sidecar without the 5 s poll (`resync` → snapshot), shell
  applies deltas to the sidebar, real `llmMs` from per-step latency and
  `turns_detail`; there is no DSH thread model (subagent sessions are
  standalone); (3) host services — `pluginManager` facade over the CLI-backed
  operations with the internal token, settings store
  `/v1/config-forms/{entry}` with a revision fence and atomic writes, browser
  forms persisted through the shell relay. Out of C5 scope and recorded in
  LIMITATIONS/TECH-DEBT: the upstream pnpm plugin manager, the DSH configuration
  engine semantics (schema/layers/migrations), builtin capture, thread model.
  Gates: workspace 376 passed + 3 ignored, desktop 38, web 11, bridge harness
  121, client-half smoke 89; fmt/clippy/deny clean.

Known gaps: Windows AppContainer is experimental/opt-in; desktop Tauri and full i18n are deferred; full React compatibility is not a host contract (iframe bridge, ADR-013 §5): C-lite supports React slot components with host hooks/services (`ctx.get('sessions')`, plus the round-80 `ctx.get('slots')`/`ctx.get('locale')`/`ctx.inject` and `__DSHR_LAST_ERROR__` diagnostics, the round-81 React contract — `React.memo`/`forwardRef` types, keyed ids, `ctx.locale.register`/`t()`, `ctx.interval`/`ctx.timeout` — the round-82 reference slots surface check via the real `dsh-mnemon@0.5.46` and the round-83 conformance n=9 set with `dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5` and `@goodandready/dsh-plugin-notify@0.4.9`, and the round-85 C2 expansion — 30+ design-system exports and conformance n=11 with `dsh-plugin-debugging@0.8.1`/`dsh-plugin-studio@0.3.1`, whose settings UI stayed inert without the `pluginManager`/settings host services until the round-89 C1.2 seat-inject/`configForms` work made it render — browser forms are in-memory and the DSH configuration engine is not reproduced), the round-91 C1.3 reference slot contract is generated from the reference catalog (122 slots with kind/scope/standard kit; undeclared/keyed/chain/duplicate registration rules, shadowing winners, children declarations, deferred inject, standard kit + ownerProps; `chain` select dispatch and owner shares of three real shell sites were closed by the round-102 C4.1 work, while `hoc` nesting, owner props carrying functions and the full chat view were closed by the round-104 C4.2 work (the shell's two core node kinds keep a built-in renderer); store seats are closed by the round-98–101 C3.1 work), the round-92 C1.4 host services follow the reference contract (`webServer` independent exact/prefix tables, duplicate `(kind, path)` throws, absolute pathname rules, `getOrigin()`/`port`/`protocol` read from the host bridge, the `file://`-baseUrl, and the reference `configForms` snapshot `{status, value, base, user, revision, writable}` with a numeric revision fence and `set`/`unset`; the round-98–101 C1.5 work implemented `registerFallback` — one seat, non-reserved unmatched paths only — and the round-104 C4.2 work implemented `registerUpgrade` (exact-path socket protocol owners tunneled to the sidecar)) and, since the round-93 C2.1 port (with the round-94 C2.2 full Tooltip, the round-95 C2.3 Menu core, the round-96 C2.4 submenu page-layout/`MenuGroup`, the round-97 C2.5 reference `JsonBlock` plus the dependency-free `MarkdownText` GFM subset, the round-98–101 C2.6 submenu mechanics + C3.1 `@deepseek-ai/dsh-client-store`, and the round-103 C2.7 upstream markdown stack), design-system atoms, the full Tooltip, the reference Menu (core + submenu page layout + sticky groups), the reference `JsonBlock`, the upstream `MarkdownText` markdown stack (C2.7; `markdown.js`, 814,222 bytes), all 204 icons and the store-seat module following the reference sources (`primitives.js`/`bootstrap.js` are a reference port, not an independent shim; the shared runtime artifact is 1,244,361 bytes), but the full `@deepseek-ai/dsh-client-ui-*` design-system, host React context/state, the SlotMap remainder (hoc nesting, renderer semantics, owner props carrying functions without a callback bridge, per-frame chain filtering and a full chat view — all closed by the round-104 C4.2 work; chain election by `select(ownerProps)` and owner shares of three real shell sites were closed by the round-102 C4.1 work), a selectable React version and the conformance report/nightly run await the ADR-040 C-full decision, which is now an owner decision rather than unfinished C-lite work (D not recommended). C1 host HTTP routes work (sidecar loopback server + allowlist proxy + `connect-src` for opt-in frames, with the real `@kt11/dsh-deepseek-balance` host half answering through the plugin frame); round 86 added exact and prefix routes, a live per-plugin `routes` table in `GET /v1/plugins/status`, a filter for MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) in the plugin tool registry, and a loopback-only LAN policy (403 unless `--allow-lan-plugin-routes`). Remaining C1 limits are recorded too: C1.1 now bridges `sessions`/`sessionProjections` from an internal server snapshot (≤ 5 s staleness, simplified projections: `llmMs=0`, no thread history; session content deliberately not bridged), so usage routes see real dshr sessions; dshr's own API still has no SSE/WebSocket/streaming (plugin upgrades are tunneled since round 104), and plugin routes still lack authentication. The bridge services are a subset (snapshot-based `sessions`/`sessionProjections` with simplified projections), eval-based bundles need an opt-in `'unsafe-eval'` CSP (not enabled) and `@michengai/dsh-skills-manager` still fails at bundle init — all recorded in TECH-DEBT/LIMITATIONS.


## 0.1.0 — 2026-11-16

First public release: the `v0.1.0` tag and its archives, Homebrew bottles and
GHCR index. See the `v0.1.0` GitHub Release for the full artifact list.
