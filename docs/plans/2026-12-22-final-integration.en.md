English | [Русский](2026-12-22-final-integration.md)

# INT. Final integration: TLA+ coverage, DSH-style Settings, plugin market, response stability

- **Date:** 2026-12-22 (Europe/Moscow); rebuild and installation — 2026-12-21
  18:46–18:48 MSK (machine clock; report naming follows the task date).
- **Task:** t11 (INT), role `release-integrator`, attempt id
  `0e57abdf-d63c-403c-b41e-91d14ddc531b`.
- **Status:** complete; no open findings or blockers.
- **Inputs:** R0 [gap-requirements](2026-12-22-gap-requirements.en.md), I1
  [settings-parity](2026-12-22-settings-parity.en.md) +
  [settings-implementation](2026-12-22-settings-implementation.en.md), I2
  [market-fix](2026-12-22-market-fix.en.md), I3
  [latency-fix](2026-12-22-latency-fix.en.md), I4
  [tla-coverage](2026-12-22-tla-coverage.en.md), V1/V2
  [post-repair-verification](2026-12-22-post-repair-verification.en.md),
  reviews RV1–RV4 (t7–t10, t19). HEAD =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` (`514b7eb`); no commit was made.

## 1. Outcome

The combined request is integrated into a release-ready state. All four
workstreams are integrated, every RV1–RV4 remark is closed, and no findings or
blockers remain open:

- **TLA+ (I4):** added `TurnDelivery`, `MarketInstall`, `SettingsWrite`
  (5 positive configurations, 10 pairs in total) + 16 negative controls and
  20 witnesses. The models found and anchored fixes F10–F13 (`turn_end` on
  compaction/policy errors, the market's negative cache/false Installed, the
  `config.revision` crash window, writers outside the lock/fence).
  `./formal/run_tlc.sh` — `all models checked`, 10/10 pairs;
  `./formal/run_negative.sh` — 16+20.
- **Settings as in DSH 0.3.0-rc.4 (I1):** the official `ui-settings-general`
  shell (vendored unmodified, MIT), all tabs/sections/functions: General,
  Models, Agent presets, Account (conditional), Remote connection (Web),
  Plugins page (Installed/Discover + Subagent, Web search and fetch, Agent
  loop, Shell); official rows, slots, 409 drafts, permission default.
- **Plugin market (I2):** negative TTL 2 s + `refresh=true`; preview/install
  never take an error from the cache; honest HTTP 500/504 on installation;
  localized error+Retry in the UI; structured `market_failure_line` logs.
- **Response latency and missing replies (I3):** per-attempt header 20 s /
  idle 30 s, worst case 167.05 s ≤ 180 s; cancel races send/backoff/stream;
  SSE attempt/retry/retry_started/heartbeat; `turn_end` on every path; restart
  reconciliation; FIFO drain of the persisted queue.
- **t11 changed no product code, tests, `formal/` or `scripts/`:** along those
  paths the final tree matches what V2 (t20) verified. t11 added only
  `CHANGELOG{,.en}.md`, `docs/STATUS{,.en}.md`, this report (+ EN) and fresh
  logs under `docs/reports/2026-12-22-final-integration/`.
- **Artifacts rebuilt and installed:** `target/debug/dshr` (up to date per
  cargo, no sources newer), `target/release/dshr`, `dist/dshr`,
  `dist/dshr.app`; `/Applications/Dark Harness.app` replaced from
  `dist/dshr.app` (bundle byte-identical, `codesign --verify --deep --strict`
  OK). Details — §4.
- **Final gates (fresh, on the current tree):** `./formal/run_tlc.sh` exit 0
  (10/10), `./formal/run_negative.sh` exit 0 (16+20), `cargo test -p
  dshr-server -p dshr-agent -p dshr-kernels -p dshr-llm-deepseek` exit 0 —
  **318 passed / 0 failed / 1 ignored**, `cargo check --manifest-path
  crates/desktop/Cargo.toml --locked` exit 0, `DSHR_RUNTIME_AUTO=0
  DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr`
  exit 0 — **490/490 checks passed**, `python3 scripts/check-doc-pairs.py`
  exit 0 — **158 pairs checked**, `python3 scripts/check-vendor-inventory.py`
  exit 0 — clean 41/35/41. Details — §5.

## 2. Closing the RV1–RV4 remarks

| Review / Finding | Status in the final tree | Evidence |
|---|---|---|
| **RV1-F1** link-opening row missing | **Closed** (t16) | `file-sidebar.js` registers the official `browser` tab type (URL bar + sandboxed iframe); e2e PASS "official ui-chat link-opening row registers because the browser sidebar tab type exists" and "…keeps both In-App Sidebar and Default Browser values across reloads". |
| **RV1-F2** deepseek-chat-import missing | **Closed** (t16) | `crates/server/src/chat_import.rs`, routes `/v1/deepseek-chat-import/{limits,upload,account}`, General→Data row/dialog; e2e — a real deepseek_data ZIP imports into the workspace. |
| **RV1-F3** permission default mismatched/inert | **Closed** (t16) | `host_settings.rs` default `workspace-write` is applied when a session is created; fresh server test `permission_default_preset_is_official_and_applies_to_new_sessions ... ok`; e2e "permission.defaultPreset=read-only becomes the access of a newly created session". |
| **RV1-F4** Subagent allowed-models free text | **Closed** (t16) | Catalog-backed multi-select from `/v1/config/providers` (`settings-panels.js`), loading/retry/unavailable/validation; 3 e2e PASS (catalog, save via namespace, unavailable persists removed). |
| **RV1-F5** runtime projections inert | **Closed** (t16) | `AgentConfig.max_parallel_tools` caps read-only batches → `tools.max_parallel`; Subagent maxDepth/maxActive/enabled/allowedModels are enforced in `ServerSubagentRunner`; e2e "Agent loop Save … drives tools.max_parallel". Other namespaces are stored-only (§6). |
| **RV1-F6** Models draft lost on 409 | **Closed** (t16) | `ProviderEditor` is keyed by `provider.id`; a dirty draft survives 409 and applies after refresh; 2 e2e PASS. |
| **RV1-F7** Creator does not start a task | **Closed** (t16) | `/v1/agent-presets/creator` calls `start_turn` (orchestration preset) after creating the session; e2e PASS "Creator starts a real new Session task…". |
| **RV1-F8** no discovery in Custom provider | **Closed** (t16) | Custom AddProviderForm calls `/v1/config/providers/discover` (checkbox picker, Add selected, empty/error) and creates a real custom provider; e2e PASS. Residual UX nuance — §6. |
| **RV3-F1** cancel in final prose / commit fence | **Closed** (t18; RV3 round-2 PASS, t19) | `Err(LlmError::Cancelled)` → `end_turn(Cancelled)` + `AgentError::Cancelled`; `cancel.is_cancelled()` is re-checked before both Completed commits. Tests: agent `cancel_during_the_final_prose_request_commits_cancelled`, `a_cancel_before_the_completed_commit_records_cancelled_not_completed`; server `final_prose_cancel_emits_cancelled_and_turn_end_cancelled`; `turn_delivery` 3/3. |
| **RV3-F2** no structured attempt/retry/terminal logging | **Closed** (t18) | `BroadcastObserver` carries session_id and logs attempt/retry/retry_started/streaming/failed (session/attempt/max/code/delay/retry_after/idle_timeout) but never failure_message; `start_turn` logs terminal outcome/code/message_key. Test `turn_runtime::log_tests::attempt_progress_logs_carry_session_attempt_code_and_no_failure_text ... ok`. Residual caveat — §6. |
| **RV3-F3** idle tail outside the default budget | **Closed** (t18) | Defaults 20 s header / 30 s idle; `worst_case_terminal_budget` = 167.05 s ≤ 180 s (6×20 + 15.5×1.1 + 30), `max_retries=0` → 50 s, always → ∞; test `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget ... ok`; UI formulas/labels and formal docs updated. |
| **RV4** TLA+/I4 review | **PASS** (t10) | 10/10 pairs and 16+20 controls; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127; `Bug=` modes and witnesses are non-vacuous; F10–F14 dispositions verified in code; `quality_settings` 6/6. Non-blocking notes — §6. |
| **V1/V2 Settings findings** | **Closed** (t15/t17/t20) | Official dialog/nav, all tabs, Remote flow, Plugins pages, PTC/Minimal gating; the fresh e2e 490 re-exercises the closures. |
| **RV1 verdict / RV3 round-2 verdict** | **PASS**, re-bound to the current bytes by V2 (t20) | V2 checked `target/debug/dshr` sha256 `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b`; t11 rebuilt the release artifacts from the same HEAD + working tree (revision check below). |

No findings remain open after RV1–RV4. Non-blocking residuals are explicitly
listed in §6 and are not claimed as implemented.

## 3. Final tree

`git status --short` — 116 entries after t11 (113 before t11; no commit,
everything is in the working tree). Product paths are the same ones V2/t20
verified. t11 added only documentation and logs (t11 delta):

```text
 M CHANGELOG.en.md
 M CHANGELOG.md
 M docs/STATUS.en.md
 M docs/STATUS.md
?? docs/plans/2026-12-22-final-integration.en.md
?? docs/plans/2026-12-22-final-integration.md
?? docs/reports/2026-12-22-final-integration/
```

The remaining changed/new paths of the working tree (HEAD `514b7eb` + working
tree, 116 entries of `git status --short`): `crates/` (agent, server, llm, llm-deepseek, llm-openai, desktop, cli,
tui, acp, web, vendor assets, new `attempt.rs`, `agent_presets.rs`,
`chat_import.rs`, `host_settings.rs`, `reconcile.rs`, `remote_connection.rs`,
`settings-panels.js`, `ui-settings-general/`, `tests/turn_delivery.rs`),
`formal/` (`TurnDelivery`, `MarketInstall`, `SettingsWrite` + cfg,
`run_negative.sh`, `counterexamples/`, `witnesses/`, `tlc-env.sh`),
`scripts/web-e2e.py`, `CHANGELOG{,.en}.md`, `THIRD_PARTY_NOTICES{,.en}.md`,
`Cargo.lock`, `docs/` (formal, testing, STATUS, ATTRIBUTION, 2026-12-21/22
plans and reports). The full list is `git status --short`; no commit was
created.

Documentation updated in t11:

- `CHANGELOG.md` / `CHANGELOG.en.md` — five new Unreleased subsections: TLA+
  coverage, Settings parity, market, response latency/missing replies, final
  integration.
- `docs/STATUS.md` / `docs/STATUS.en.md` — snapshot as of 2026-12-22, a summary
  line and a "Recent acceptance" row linking to this report.
- `docs/plans/2026-12-22-final-integration.md` (+ `.en.md`) — this report.

## 4. Artifacts and installation

Before/after hashes —
[pre-state-sha256.txt](../reports/2026-12-22-final-integration/pre-state-sha256.txt),
[post-state-sha256.txt](../reports/2026-12-22-final-integration/post-state-sha256.txt).

| Artifact | Before (sha256) | After (sha256) | mtime (MSK) |
|---|---|---|---|
| `target/debug/dshr` | `d990cbb7…` | `d990cbb7…` (unchanged; `cargo build -p dshr-cli` — Finished 0.74 s, no sources newer than the binary) | 2026-12-21 18:24:07 |
| `target/release/dshr` | `e0f3e3f7…` | `a2980cb9…` | 18:47:39 |
| `target/release/dshr-desktop` | `8321753f…` | `487d04ba…` | 18:47:50 |
| `dist/dshr` | `e0f3e3f7…` | `a2980cb9…` (= `target/release/dshr`) | 18:47:57 |
| `dist/dshr.app/Contents/MacOS/dshr` | `3eb759b2…` | `02dcf9b1…` (ad-hoc signed) | 18:47:51 |
| `dist/dshr.app/Contents/MacOS/dshr-desktop` | `3e844387…` | `2ba61b76…` (ad-hoc signed) | 18:47:51 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` | `3eb759b2…` | `02dcf9b1…` | 18:47 |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr-desktop` | `3e844387…` | `2ba61b76…` | 18:47 |

- `cargo build -p dshr-cli` (debug) — `Finished dev profile … in 0.74s`, exit
  0: `target/debug/dshr` (18:24:07, sha `d990cbb7…`) already contained all
  t16/t18 fixes and matches the V2-verified bytes; after the build
  `find crates -type f … -newer target/debug/dshr` is empty
  ([cargo-build-debug.log](../reports/2026-12-22-final-integration/cargo-build-debug.log)).
- `./scripts/package-desktop.sh 0.1.0` — exit 0: release `dshr-cli` 57.97 s,
  release `dshr-desktop` 11.17 s, `dist/dshr.app` rebuilt (`Info.plist` — Dark
  Harness, `CFBundleIdentifier=dev.dshr.desktop`), ad-hoc
  `codesign --force --deep --sign -`, `codesign --verify --deep --strict` OK
  ([package-desktop.log](../reports/2026-12-22-final-integration/package-desktop.log)).
  The script only updates `dist/dshr.app`; `dist/dshr` was copied from
  `target/release/dshr` (hashes match: `a2980cb9…`).
- Installation: the old `/Applications/Dark Harness.app` (sha `3eb759b2…`) was
  saved to `/tmp/DarkHarness-app-old-3eb759b28455.app` (rollback), and
  `dist/dshr.app` was put in its place via `ditto`. `diff -rq dist/dshr.app
  "/Applications/Dark Harness.app"` — identical; `codesign --verify --deep
  --strict` — OK; no desktop process of the app was running during the swap.
- Freshness: `find crates … -newer target/release/dshr` and `… -newer
  dist/dshr.app/Contents/MacOS/dshr-desktop` are empty (product sources and
  assets are not newer than the rebuilt binaries).
- Markers (occurrence counts in `target/debug/dshr` / `dist/dshr` / the
  installed binary): `dshr-official-toolbar-inset` 2/2/2, `ui-settings-general`
  8/8/8, `settings-panels.js` 2/2/2, `config.revision.pending` 1/1/1,
  `deepseek-chat-import` 9/8/8 (the debug/release difference is `strings`
  line boundaries, not function coverage).
- `--version` of `target/debug/dshr`, `target/release/dshr`, `dist/dshr` and
  the installed binary — `dshr 0.3.0`.

## 5. Final checks

All runs are on the current tree (HEAD `514b7eb` + working copy) and the
rebuilt artifacts, 2026-12-21 18:46–18:52 MSK. Logs are in
[docs/reports/2026-12-22-final-integration](../reports/2026-12-22-final-integration/).

| Command | Exit | Result | Log |
|---|---:|---|---|
| `./formal/run_tlc.sh` | 0 | `all models checked`, 10/10 pairs; TurnDelivery 1891/1891, MarketInstall 7800/7800, SettingsWrite 4127; old counts 84100/9216/1369850/67/67 unchanged | [run_tlc.log](../reports/2026-12-22-final-integration/run_tlc.log) |
| `./formal/run_negative.sh` | 0 | 16 negative controls + 20 witnesses; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-final-integration/run_negative.log) |
| `cargo test -p dshr-server -p dshr-agent -p dshr-kernels -p dshr-llm-deepseek` | 0 | **318 passed, 0 failed, 1 ignored** (server 237, agent 51, kernels 8, deepseek 22 + 1 ignored) | [cargo-test-suite.log](../reports/2026-12-22-final-integration/cargo-test-suite.log) |
| `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warnings, 0 errors | [desktop-check.log](../reports/2026-12-22-final-integration/desktop-check.log) |
| `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed (in addition to the contracted desktop check) | [cargo-test-desktop.log](../reports/2026-12-22-final-integration/cargo-test-desktop.log) |
| `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **490/490 checks passed** | [web-e2e.log](../reports/2026-12-22-final-integration/web-e2e.log) |
| `python3 scripts/check-doc-pairs.py` | 0 | **158 pairs checked**, 0 problems | [check-doc-pairs.log](../reports/2026-12-22-final-integration/check-doc-pairs.log) |
| `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 of 74 reference ui), 35 owner decisions, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-final-integration/check-vendor-inventory.log) |
| `codesign --verify --deep --strict "/Applications/Dark Harness.app"`; `diff -rq dist/dshr.app "/Applications/Dark Harness.app"` | 0 | OK; bundle-identical | [post-state-sha256.txt](../reports/2026-12-22-final-integration/post-state-sha256.txt) |

`cargo test` ran with `DSHR_NODE=$(command -v node)` (Node v26.13.0): without
it `plugins_live.rs` looks for/downloads pinned Node (a known environment
constraint from earlier reports, not a code issue). The fresh t11 run — 318
passed, matching V2 (t20).

## 6. Residual limitations (non-blockers)

- **Discovery UX nuance (RV1-F8):** the Custom Add-provider picker is a
  checkbox list with Add selected/remove/empty/error; there is no search,
  Select all/Deselect all or monospace original model id from R0 §2.4. Full
  discovery polish is not claimed.
- **Logging nuance (RV3-F2):** `end_with_attempt` logs up to 400 characters of
  classified error text (`LlmError::Http` Display may carry a truncated
  provider body). Credentials are not composed into it; observer retry logs
  omit failure_message entirely (a unit test asserts this).
- **Stored-only namespaces:** runtime application was added for
  `tools.max_parallel`, `permission.defaultPreset` and Subagent
  maxDepth/maxActive/enabled/allowedModels. The remaining settings namespaces
  are stored settings without runtime claims (see
  [settings-parity](2026-12-22-settings-parity.en.md)).
- **Responses/Gemini adapters:** the UI offers the options; the Host returns a
  typed unsupported-protocol error. End-to-end support for these two protocols
  is neither implemented nor claimed.
- **i18n:** custom Dark Harness pages are en/ru with an English fallback for
  the other six languages; the official shell switches all eight live.
- **TLA+ boundaries (I4/F14):** time (20 s/30 s/1 s/180 s etc.), network,
  bytes, SSE transport, HTTP codes, npm/git downloads, JSON/YAML, fsync and
  process signals are not modelled — they are covered by timed tests and e2e;
  liveness is "eventually under fairness", not "within N seconds". Negative
  controls cover bug-relevant invariants (16), not every structural invariant
  one-for-one.
- **Desktop coverage:** t11 did not drive the Tauri Desktop window manually —
  it is covered by the live `desktop=1` shell, desktop tests (fresh t11 run:
  73+3 passed, exit 0) and e2e. Full UI draft retention on 409 is covered by
  e2e for Models; it is not claimed for other namespaces. There is no replay of 50+ `tool_result`
  (I3-09 relies on the agent progress test after `tool_result` + the e2e
  stall path).
- **Installed-check method:** the installed bundle was checked by a byte
  comparison with `dist/dshr.app`, codesign and `--version`; a separate e2e on
  the installed binary was not run in t11 (the full e2e is on
  `target/debug/dshr`, whose bytes match the V2-verified ones).
- **No commit was made** per the task: changes and new reports are in the
  working tree. The old installed build is in
  `/tmp/DarkHarness-app-old-3eb759b28455.app` (temporary rollback backup).
- Earlier accepted parity boundaries/limits are unchanged — see
  [STATUS](../STATUS.en.md) and earlier reports (in particular
  [filelink-integration](2026-12-21-filelink-integration.en.md),
  [parity-integration](2026-12-20-parity-integration.en.md)).

## 7. Evidence

Everything is in
[docs/reports/2026-12-22-final-integration](../reports/2026-12-22-final-integration/):

- `pre-state-sha256.txt`, `post-state-sha256.txt` — sha256/mtime/size of the
  artifacts before and after, source freshness check, codesign, bundle diff.
- `cargo-build-debug.log`, `package-desktop.log`, `desktop-check.log`,
  `cargo-test-desktop.log` — build/packaging, desktop check and desktop test
  logs (73+3).
- `cargo-test-suite.log` — `cargo test` of the four packages (318 passed /
  0 failed / 1 ignored).
- `run_tlc.log`, `run_negative.log` — TLC 10/10 and 16+20 controls.
- `web-e2e.log` — the full 490/490 run on `target/debug/dshr`.
- `check-doc-pairs.log` — 158 pairs; `check-vendor-inventory.log` — clean.

Related reports:
[R0 gap-requirements](2026-12-22-gap-requirements.en.md),
[I1 settings-parity](2026-12-22-settings-parity.en.md),
[I1 settings-implementation](2026-12-22-settings-implementation.en.md),
[I2 market-fix](2026-12-22-market-fix.en.md),
[I3 latency-fix](2026-12-22-latency-fix.en.md),
[I4 tla-coverage](2026-12-22-tla-coverage.en.md),
[V1/V2 post-repair-verification](2026-12-22-post-repair-verification.en.md).
