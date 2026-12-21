[Русский](2026-12-22-post-repair-verification.md) | English

# V2. Final post-repair verification after t16/t18 — verdicts re-bound to current bytes

- **Date:** 2026-12-22 (Europe/Moscow); fresh commands ran 2026-12-21 15:41–15:45 UTC.
- **Task:** t20 (V2 final), member `verification-qa`, attempt id
  `267c13d1-b321-497f-9813-d7214a6c224a`. Verification only; no product code was
  changed by this pass.
- **Tested bytes:** `git rev-parse HEAD` =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` + 111 changed/untracked paths;
  `target/debug/dshr` mtime 2026-12-21 18:24:07 +03:00, sha256
  `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b`,
  `--version` → `dshr 0.3.0`. No product source was newer than the binary.
- **Verdict: PASS on the current bytes.** All fresh gates are green. RV1-F1…F8
  (t16) and RV3-F1…F3 (t18) are verified closed; the four permission-default
  regressions and the new permission test pass; V1/V2 Settings findings remain
  closed. This report **re-binds** the verdicts t15 (round 3), t7 (RV1), t9
  (RV3), t10 (RV4) and the t16/t18 repairs to the sha256 above. Earlier reports
  and logs remain as history and describe earlier bytes.

## 1. Commands and exit codes

Fresh logs: [round4/auto](../reports/2026-12-22-verification/round4/auto).

| # | Command | Exit | Observed result | Log |
|---|---|---:|---|---|
| 1 | `./formal/run_tlc.sh` | 0 | 10/10 pairs ok; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127 distinct states; `all models checked` | [run_tlc.log](../reports/2026-12-22-verification/round4/auto/run_tlc.log) |
| 2 | `./formal/run_negative.sh` | 0 | 16 negative controls + 20 witnesses reproduced; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-verification/round4/auto/run_negative.log) |
| 3 | `cargo test -p dshr-server -p dshr-agent -p dshr-llm-deepseek -p dshr-kernels` | 0 | **318 passed, 0 failed, 1 ignored** (server 237, agent 51, deepseek 22 + 1 ignored, kernels 8) | [cargo-test-suite.log](../reports/2026-12-22-verification/round4/auto/cargo-test-suite.log) |
| 4 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warnings, 0 errors | [cargo-check-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-check-desktop.log) |
| 5 | `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed | [cargo-test-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-test-desktop.log) |
| 6 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **490/490 checks passed**, 0 FAIL | [web-e2e.log](../reports/2026-12-22-verification/round4/auto/web-e2e.log) |
| 7 | `python3 scripts/check-doc-pairs.py` | 0 | **157 pairs checked** (156 before adding this report pair), 0 problems | [check-doc-pairs.log](../reports/2026-12-22-verification/round4/auto/check-doc-pairs.log) |
| 8 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 of 74 reference ui), 35 owner decisions, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-verification/round4/auto/check-vendor-inventory.log) |

## 2. TLA+ re-bind (I4) — PASS

| Model | Positive configs | Distinct states | Safety invariants | Temporal properties |
|---|---|---:|---|---|
| `TurnDelivery` | `.cfg`, `Live.cfg` | 1891 / 1891 | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | `AcceptedTurnTerminal`, `PendingQuestionResolved` with `Fairness` |
| `MarketInstall` | `.cfg`, `Live.cfg` | 7800 / 7800 | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` |
| `SettingsWrite` | `.cfg` | 4127 | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes` | `RevisionNeverDecreases` |

- Fresh `all models checked` (10 pairs; old counts 84100, 9216, 1369850, 67, 67
  unchanged). Fresh negative run: 16/16 controls violate the named
  invariant/property and 20/20 witnesses reach the target — non-vacuity holds.
- The RV3-F1 fix (cancel re-checked before both Completed commits) keeps
  `TurnDelivery` aligned: `CancelMonotonic` is now honoured at both completion
  fences; the timed cancel tests are in §4. F10–F13 fixes/tests remain in the
  fresh suite (`quality_settings` 6/6, `plugin_index` 9/9, http 64/64 including
  the permission regressions). No TLA findings.

## 3. RV1-F1…F8 closure (t16) — verified on current bytes

| Finding | Closure evidence (fresh) |
|---|---|
| **RV1-F1** link-opening row missing | `file-sidebar.js` now registers the official `browser` tab kind and renders a real browser tab (URL bar + sandboxed iframe); fresh e2e PASS "official ui-chat link-opening row registers because the browser sidebar tab type exists" and "link-opening row keeps both In-App Sidebar and Default Browser values across reloads". Code: `crates/server/assets/next/file-sidebar.js:611,2489,2582`. |
| **RV1-F2** deepseek-chat-import missing | New real `crates/server/src/chat_import.rs` with routes `/v1/deepseek-chat-import/{limits,upload,account}` (`crates/server/src/lib.rs:745-754`) and the General→Data row/dialog. Fresh e2e PASS import row registers, dialog offers From account / Upload ZIP + workspace picker, real deepseek_data ZIP imports into the workspace, row hides when namespace disabled. |
| **RV1-F3** permission default mismatch/inert | `host_settings.rs:72` default is official `workspace-write`; `permission_default_access` is applied at session creation. Fresh server test `permission_default_preset_is_official_and_applies_to_new_sessions ... ok`; fresh e2e PASS "permission.defaultPreset=read-only becomes the access of a newly created session". |
| **RV1-F4** Subagent allowed-models free text | Subagent page now loads `/v1/config/providers` and renders a catalog-backed multi-select with loading/retry/unavailable saved models/validation; fresh e2e PASS "Subagent allowed models come from the real /v1/config/providers catalog (multi-select)", "Subagent picker saves enabled + allowedModels through its namespace with validation", "removing the unavailable saved model persists and it stays gone after reload". Code `settings-panels.js:2447-2510`. |
| **RV1-F5** runtime projections inert | `AgentConfig.max_parallel_tools` (`crates/agent/src/lib.rs:315-316`) chunks read-only batches (`lib.rs:978-982`), wired from `host_settings::max_parallel_tool_calls`; subagent maxDepth/maxActive/enabled/allowedModels enforced in `ServerSubagentRunner`. Fresh e2e PASS "Agent loop Save persists the namespace and drives tools.max_parallel". Remaining namespaces are documented stored-only (see §6). |
| **RV1-F6** Models draft lost on 409 | `ProviderEditor` is keyed by `provider.id` (not revision), clean drafts adopt fresh snapshot while dirty drafts keep fields; 409 triggers provider refresh. Fresh e2e PASS "a 409 conflict keeps the dirty provider draft alive (not remounted/reset)" and "after 409 and an external revision refresh the same draft applies successfully". Code `settings-panels.js:1240-1261,1845-1870`. |
| **RV1-F7** Creator starts no task | `/v1/agent-presets/creator` now calls `start_turn` with orchestration preset after creating the session (`agent_presets.rs:342`); fresh e2e PASS "Creator starts a real new Session task through the Host (turn_start + user_message in its journal)". Roster is Standard/Chat/PTC/Minimal with PTC/Minimal gated. |
| **RV1-F8** Custom-provider discovery missing | AddProviderForm Custom tab now calls real `/v1/config/providers/discover` (credential reference first, checkbox picker, Add selected, empty/error), and sends discovered models on create. Fresh e2e PASS "Custom Add provider discovers models through /v1/config/providers/discover and offers a picker", "the discovered picker creates a real custom provider with the selected model", cleanup PASS. Code `settings-panels.js:1555,1712-1735`. |

## 4. RV3-F1…F3 closure (t18) — verified on current bytes

| Finding | Closure evidence (fresh) |
|---|---|
| **RV3-F1** cancel misclassified in final-prose / commit fence | Agent maps `Err(LlmError::Cancelled)` in the final-prose request to `end_turn(Cancelled)` + `AgentError::Cancelled` and re-checks `cancel.is_cancelled()` before both Completed commits. Fresh tests pass: agent `cancel_during_the_final_prose_request_commits_cancelled`, `a_cancel_before_the_completed_commit_records_cancelled_not_completed`; server `final_prose_cancel_emits_cancelled_and_turn_end_cancelled`; `turn_delivery` 3/3. |
| **RV3-F2** structured attempt/retry/terminal logging missing | `BroadcastObserver` carries session_id and logs attempt/retry/retry_started/streaming/failed with session/attempt/max/code/delay/retry-after/idle fields, never failure_message; `start_turn` logs terminal outcome/code/message_key. Fresh test `turn_runtime::log_tests::attempt_progress_logs_carry_session_attempt_code_and_no_failure_text ... ok`; latency docs corrected. Residual nuance in §6. |
| **RV3-F3** idle tail outside default budget | Defaults are now **20 s header / 30 s stream idle** (`crates/llm/src/attempt.rs:26,34`); `RetryPlan::worst_case_terminal_budget` includes the idle tail: default 6×20 + 15.5×1.1 + 30 = **167.05 s ≤ 180 s**, `max_retries=0` → 50 s, always → None. Fresh tests include `a_header_stall_followed_by_an_idle_tail_fits_the_terminal_budget ... ok`; UI budget formula/labels updated to 20 s + 30 s idle; formal/latency docs no longer show 25/60. The round-1/3 ~202 s idle-tail residual is closed. |

## 5. Permission-default regressions and fresh Settings/I2/I3 proof

The four server tests reported failing during t16's in-progress work now pass in
the fresh 318-test suite:

| Test | Fresh result |
|---|---|
| `agent_presets_roster_read_select_creator_and_coding_gate` | ok (log line 211) |
| `danger_full_does_not_bypass_read_only_server` | ok (line 190) |
| `permission_requires_ack_for_danger_full` | ok (line 221) |
| `session_permission_round_trips_and_validates` | ok (line 232) |
| `permission_default_preset_is_official_and_applies_to_new_sessions` | ok (line 227) |

Fresh 490-check e2e also re-exercises V1/V2 closures on the current binary:
Settings official dialog/nav, Web/Desktop nav, Remote QR/pairing/device flow,
Custom group + Creator, PTC/Minimal gating, Models reasoning/drag/third-party/4
protocols, Desktop Nightly unlock/confirm/spinner/toast/reload, General
save/persist/reload, 409 conflict, Plugins pages Save/Reset; market install to
installed/enabled and honest failure; I3 progress, retry, timeout, idle, cancel,
queue FIFO and restart reconciliation (22 I3 checks PASS). Server side:
`plugin_index` 9/9, `plugins_market` 4/4, `turn_delivery` 3/3, `http` 64/64.
No open findings.

## 6. Residual non-blocking limits and what was not verified

- **RV1-F8 discovery UX nuance:** the Custom Add-provider picker is a checkbox
  list with Add selected/remove/empty/error; it still lacks search, Select
  all/Deselect all and a monospace original model id from R0 §2.4. I1-05
  ("Fetch available models works on fixture") is met and e2e-covered; the full
  §2.4 discovery polish is not claimed.
- **RV3-F2 logging nuance:** `end_with_attempt` still logs up to 400 characters
  of the classified error text (`LlmError::Http` Display can include a truncated
  provider body). No credentials are composed into it, and observer retry logs
  omit failure_message entirely (unit test asserts the provider failure text is
  absent there).
- **Stored-only namespaces:** runtime enforcement was added for
  `tools.max_parallel`, `permission.defaultPreset` and Subagent
  maxDepth/maxActive/enabled/allowedModels. Other settings namespaces remain
  stored settings without runtime claims and are documented as such in
  `docs/plans/2026-12-22-settings-parity{,.en}.md`; this report does not claim
  effect for them.
- **Responses/Gemini adapters:** the UI offers the choices; the Host returns a
  typed unsupported-protocol error. End-to-end provider support for those two
  protocols is not implemented or claimed.
- **i18n:** custom Dark Harness pages are en/ru with English fallback for the
  other six languages; the official shell switches all eight live (round 1).
- **Coverage:** t20 did not manually drive the Tauri Desktop window — live
  `desktop=1` shell, desktop tests 73+3, and code/URL inspection cover it.
  `cargo test` was run for the four contract packages + desktop; other crates
  are not part of the t20 contract. There is still no 50+ tool_result replay
  (I3-09 relies on the agent post-tool_result test plus the e2e stall path).
  Full UI draft retention on 409 is now covered by e2e for Models; other
  namespaces are not claimed.
- No product code, assets, formal models or scripts were modified by this
  verification; new files are under `docs/plans/` and
  `docs/reports/2026-12-22-verification/round4/`.

## 7. Re-bind, artifacts, reproduction

- **Re-bound verdicts:** t15 (V1 round 3 PASS) was issued on the earlier
  `d281ad00…` binary; t7/t17 (RV1), t9/t19 (RV3), t10 (RV4) and t16/t18 repair
  results were on earlier revisions. This report's fresh runs on
  `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b` supersede
  them for the final tree. Earlier round logs remain as history.
- **Fresh artifacts:** [run_tlc.log](../reports/2026-12-22-verification/round4/auto/run_tlc.log),
  [run_negative.log](../reports/2026-12-22-verification/round4/auto/run_negative.log),
  [cargo-test-suite.log](../reports/2026-12-22-verification/round4/auto/cargo-test-suite.log),
  [cargo-check-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-check-desktop.log),
  [cargo-test-desktop.log](../reports/2026-12-22-verification/round4/auto/cargo-test-desktop.log),
  [web-e2e.log](../reports/2026-12-22-verification/round4/auto/web-e2e.log),
  [check-doc-pairs.log](../reports/2026-12-22-verification/round4/auto/check-doc-pairs.log),
  [check-vendor-inventory.log](../reports/2026-12-22-verification/round4/auto/check-vendor-inventory.log).
- Historical reports: [round-3 verification](2026-12-22-verification.en.md) and
  its logs under `round3/`; [latency fix](2026-12-22-latency-fix.en.md);
  [settings parity](2026-12-22-settings-parity.en.md).
- **Final verdict: PASS** for t20 — no open findings; residual limits listed in
  §6 are non-blocking and explicitly not claimed as implemented.
