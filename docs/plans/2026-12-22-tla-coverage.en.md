[Русский](2026-12-22-tla-coverage.md) | English

# I4 — TLA+: functional protocol coverage, findings and fixes (t5)

**Date:** 22.12.2026 · **Scope:** `formal/`, `crates/server`, `crates/agent`,
`docs/formal`, `docs/testing`
**Verification:** `./formal/run_tlc.sh`, `./formal/run_negative.sh`,
`cargo test -p dshr-agent -p dshr-server -p dshr-kernels`

## 1. What was done

Before I4 `formal/` had 3 models / 5 configurations (`ApprovalGate`,
`ClientAssets`, `CordisSupervisor`). The 21.12.2026 audit
(`docs/plans/2026-12-21-tla-coverage-audit.en.md`) recorded that the turn loop,
LLM/SSE, queue, `ask_user`, Settings writes and the plugin market were outside
TLA.

Three models and five positive configurations were added; all are listed in
`pairs` in `formal/run_tlc.sh`:

| Model | Configurations | Safety | Liveness / temporal | Distinct states (TLC) |
|---|---|---|---|---|
| `TurnDelivery.tla` | `.cfg`, `Live.cfg` | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | `AcceptedTurnTerminal`, `PendingQuestionResolved` (`LiveSpec` with `Fairness`) | 1,891 / 1,891 |
| `MarketInstall.tla` | `.cfg`, `Live.cfg` | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` | 7,800 / 7,800 |
| `SettingsWrite.tla` | `.cfg` (safety + `PROPERTY RevisionNeverDecreases`) | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes` | temporal property `RevisionNeverDecreases` | 4,127 |

`./formal/run_tlc.sh` → **all models checked**, 0 FAILED; all 10 pairs (5 old +
5 new) pass. Old counts are unchanged: `CordisSupervisor` 84,100,
`CordisSupervisorLiveness` 9,216, `ClientAssets` 1,369,850, `ApprovalGate` 67,
`ApprovalGateLive` 67.

### 1.1. Negative controls and reachability

`formal/run_negative.sh` runs 16 negative controls
(`formal/counterexamples/*.cfg`; each must violate the named invariant or
temporal property) and 20 witness configurations (`formal/witnesses/*.cfg`;
each must reach its target state, proving the safety invariants are not
vacuous). The script ends with `all negative and witness controls reproduced`.

- TurnDelivery: 6 negative (`compaction_drop_end` → `TerminalRecorded`,
  `cancel_keeps_pending` → `TerminalClean`, `cancel_drops_result` →
  `ToolUseMatched`, `queue_jump` → `QueueFIFO`, `cancel_defers` →
  `CancelMonotonic`, no fairness → `AcceptedTurnTerminal` violated) and 8
  witness states (question, tool_pending, retry_wait, cancelled, error, done,
  max_steps, queue length 2).
- MarketInstall: 6 negative (`sticky_cache` → `ErrorNotSticky`, `unconfirmed` →
  `InstallRequiresConfirm`, `ignore_compat` → `NoIncompatibleInstall`,
  `scripts_always` → `ScriptsOnlyWithOptIn`, `false_ok` → `NoFalseInstalled`,
  `stale_target` → `InstallTargetExact`) and 8 witness states (preview, confirm,
  running, done, failed, error lookup, cached error hit, cached ok).
- SettingsWrite: 4 negative (`crash_window` → `ConfigRevisionAtomic`,
  `no_fence` → `StaleRejected`, `stale_write` → `NoLostUpdate`, `mirror_wrong`
  → `MirrorConsistent`) and 4 witness states (conflict, recovering, both fields
  committed, revision ≥ 2).

`Bug` is a model constant: positive configurations set `Bug = "none"`, negative
ones select a mode. This is the mutation/negative-control set: removing a guard
or restoring the historical behaviour makes TLC fail on the named invariant.

### 1.2. What the model does NOT prove

- **Time.** TLC does not express seconds. 20 s per attempt, 30 s idle, 1 s
  heartbeat/cancel, 180 s install, 300 s `ask_user`, 600 s approval, 300 s/2 s
  TTL are timed tests (`crates/server/tests/turn_delivery.rs`,
  `crates/server/src/plugin_index.rs` unit tests, `scripts/web-e2e.py` I3-*).
  Liveness means "eventually under fairness", not "within N seconds".
- **Network and bytes.** SSE transport, HTTP codes, npm/git fetch, JSON/YAML,
  fsync and process signals are not modelled; they are covered by
  unit/integration/e2e.
- **Fairness caveats.** `TurnDeliveryLive` assumes weak fairness of the
  provider/user progress actions. `MarketInstallLive!RetryEventuallySucceeds`
  requires the upstream to stay healthy (`[] upstream[selected] = "ok"` in the
  antecedent); an endlessly flapping upstream is outside this liveness
  assumption (safety is still checked for all behaviours). `SettingsWrite`
  models the in-process `settings_lock`; a `config.yaml` write by another
  process (CLI/desktop) is an external assumption, see §4.
- **Granularity.** TurnDelivery abstracts a step to one tool_use; tool
  arguments, several tool calls in one assistant message and real text are not
  modelled. MarketInstall covers one selected index and one plugin with two
  versions. SettingsWrite covers two writers and two fields.

## 2. Functional subsystem coverage matrix

The full table is in [`docs/formal/README.en.md`](../formal/README.en.md)
("Coverage matrix"). In short: TLA covers protocols with concurrent shared
state and lifecycle (approvals, turn delivery/queue/ask_user/cancel, capability
tickets, Cordis lifecycle, market cache/preview/install, settings fence); pure
logic, network/IO, external processes and UI rendering are deliberately not
TLA-modelled and are listed with concrete tests.

## 3. Findings

| ID | Where | Summary | Severity | Status |
|---|---|---|---|---|
| **F10** | `crates/agent/src/lib.rs:494-520` (R0 historical `AG:485-495`) | A `maybe_compact` error returned from `run_turn_impl` without `assistant_attempt`/`turn_end`: the turn stayed "accepted" in the journal forever. Model counterexample: `formal/counterexamples/TurnDeliveryCompactionDropEnd.cfg` (`Bug="compaction_drop_end"`) → `TerminalRecorded` violated. | High | Fixed in I3/t4: the branch goes through `end_with_attempt` (`lib.rs:518`); agent test `compaction_failure_closes_the_turn_with_attempt_and_turn_end` and `turn_delivery.rs`; `TurnDelivery.cfg` passes. |
| **F11** | `crates/server/src/plugin_index.rs:41-43,617-625,634-665,2225` | A failed index fetch was cached for `CACHE_TTL=300 s`, the UI ignored the `/indexes` error and still requested `/index`, and an install returned HTTP 200 `{ok:false}` while the UI rendered "Installed". Model counterexamples: `MarketInstallStickyCache.cfg` (`Bug="sticky_cache"`) → `ErrorNotSticky`; `MarketInstallFalseOk.cfg` → `NoFalseInstalled`. | High | Fixed in I2/t3: `NEGATIVE_CACHE_TTL=2 s`, `refresh=true` bypass, preview/install never accept a cached error (`fetch_index_with(&url, false, false)`), install failure → HTTP 500 `{ok:false,...}`. Tests: `plugin_index.rs:775,838,899`. `MarketInstall.cfg` passes. |
| **F12** | `crates/server/src/settings_api.rs:47,85-100,166-193` | `config.yaml` and `config.revision` are two independent renames. A crash between them leaves the new config under the old revision; a stale `expected_revision` passes the fence, and two different writes share one revision number. Counterexample: `SettingsWriteCrashWindow.cfg` (`Bug="crash_window"`) → `ConfigRevisionAtomic`. | High | Fixed here: a durable intent `config.revision.pending` is written before `config.yaml`; `read_config_revision` completes the pending bump before serving any reader/writer and removes the marker. Regression: `crates/server/tests/quality_settings.rs:366` (`a_pending_revision_marker_closes_the_config_revision_crash_window`). |
| **F13** | `crates/server/src/settings_api.rs:288-345,429-460` (old `write_user_config` without lock/fence); GET `527-545,773-785` | `set_model_config` and `set_search_config` wrote `config.yaml` without `settings_lock` and without bumping the revision: a concurrent Quality/UI save could lose a field (lost update), and a client with a stale `expected_revision` did not get 409. GET `ui`/`quality` also read config and revision outside the lock — a torn snapshot was possible. Found by comparing the `SettingsWrite` model with the code: the model requires every `config.yaml` writer to join the one locked/fenced protocol. | High | Fixed: both writers take `settings_lock` and write via `save_user_config_fenced(None)` (revision grows, other fields are preserved); `get_ui_config`/`get_quality_config` read the pair under the same lock. `POST /v1/config/model|search` responses now include `revision`. Regression: `quality_settings.rs:430` (`model_and_search_writes_share_the_revision_fence`). |
| **F14** | `formal/SettingsWrite.tla`, `formal/MarketInstall.tla`, `formal/TurnDelivery.tla` | Abstraction boundaries: cross-process `config.yaml` writers are outside the in-process lock (documented assumption); market liveness assumes a stably healthy upstream; real seconds are not expressible. | Boundary | Documented in README/AUDIT and model comments; timed/process tests cover the corresponding properties. |

Suspicions checked and **not** confirmed as bugs:

- `ToolUseMatched` on cancel: `CancelCommit` adds a synthetic `tool_result` and
  clears `toolOpen`; witness `TurnDeliveryReachCancelled` is reachable, and
  negative `cancel_drops_result` is caught.
- `PendingQuestion` after terminal: `TerminalClean` + `CancelCommit` clear
  `pendingQuestion`/`pendingApproval`; counterexample `cancel_keeps_pending` is
  caught.
- `MarketInstall` false-ok/incompatibility/scripts without opt-in are guarded
  in `InstallRun`/`InstallFail` and caught when the guard is removed.

## 4. Consistency with the I1–I3 implementation

- **TurnDelivery** mirrors the I3 protocol §3 of
  `docs/plans/2026-12-22-latency-fix.en.md`: the journal sees `turn_start` +
  `user_message`, `assistant_message`, `assistant_attempt`, `tool_result`
  (including synthetic cancel), `turn_end(Completed|Error|Cancelled|MaxSteps)`;
  live attempt/retry/heartbeat are not journal tokens and are not modelled as
  journal tokens. `CompactionFail` goes through `end_with_attempt` (t4).
  FIFO queue: `DrainNext` takes only `Head(queue)`; `DrainJump` is the negative
  control.
- **MarketInstall** mirrors the I2 fix: `ReadCached` with ok/error TTL,
  `FetchFresh`, `Refresh` (refresh=true), preview → exact target, confirm,
  compatibility, lifecycle opt-in, honest result. I2 UI modes (Retry, error
  panel) are covered by `plugin_index.rs` and `scripts/web-e2e.py`.
- **SettingsWrite** mirrors I1 Host settings and legacy `settings_api`:
  per-writer read/stage, `expected_revision` fence → 409, read-modify-write
  under `settings_lock`, two renames + pending marker,
  `settings/document-updated` mirror. The host `settings.json` stores revision
  and namespaces in one atomically renamed file (tests `http.rs::host_settings_*`),
  so the same model covers it as the special case of one atomic rename (the
  caveat is stated in README).

## 5. I4-01…I4-06

| ID | Evidence |
|---|---|
| I4-01 | `formal/run_tlc.sh`: 10 pairs, `all models checked`; state counts in §1 and README. |
| I4-02 | ≥3 substantive safety invariants per model (see §1); liveness in TurnDelivery (+ MarketInstall); 16 negative controls and 20 witness configurations in `formal/run_negative.sh`. |
| I4-03 | TurnDelivery: `TerminalClean`, `TerminalRecorded`, `AssistantOnlyAfterStart`, `ToolUseMatched` (synthetic cancel), `QueueFIFO`, `BusyExclusive`, `CancelMonotonic`, `NoLostTurnRecord`; liveness `AcceptedTurnTerminal`, `PendingQuestionResolved`; seconds caveat in model comment and README. |
| I4-04 | MarketInstall: `ErrorNotSticky` + `MarketInstallStickyCache.cfg` (pre-fix counterexample; after the fix `MarketInstall.cfg` passes); `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `PreviewFromSelected`, `OriginTruthful`; TTL/cache in ticks; compared with `plugin_index.rs:41-43,617-665,2225`. |
| I4-05 | SettingsWrite: `StaleRejected` (+`NoFence` control), `NoLostUpdate` (+`StaleWrite`), `RevisionMonotonic`/`RevisionNeverDecreases`, `ConflictReturnsCurrent`, `MirrorConsistent` (+`MirrorWrong`), `ConfigRevisionAtomic` (+`CrashWindow`); implementation `settings_api.rs:47-193,288-345,429-460`; tests `quality_settings.rs:366,430`. |
| I4-06 | `docs/formal/README{,.en}.md`, `docs/formal/AUDIT{,.en}.md`, `docs/testing/test-cases{,.en}.md`, `docs/plans/2026-12-21-tla-coverage-audit{,.en}.md` updated; I2/I3/I1 tests reference the models in their headers (`plugin_index.rs`, `turn_delivery.rs`, `quality_settings.rs`). |

## 6. Verification

```sh
./formal/run_tlc.sh          # all models checked (10 pairs; TurnDelivery 1891,
                             # MarketInstall 7800, SettingsWrite 4127 distinct states)
./formal/run_negative.sh     # all negative and witness controls reproduced
cargo test -p dshr-agent -p dshr-server -p dshr-kernels
```

Observed result (22.12.2026): `./formal/run_tlc.sh` → `all models checked`
(10 pairs, 0 FAILED); `./formal/run_negative.sh` → `all negative and witness
controls reproduced` (16 + 20); `cargo test -p dshr-agent -p dshr-server -p
dshr-kernels` → 25 test binaries, **288 passed, 0 failed, 0 ignored**
(including 2 new regression tests in `quality_settings.rs` and the new
`install_requires_confirmation_and_rejects_incompatible_versions` in
`plugin_index.rs`). Additionally: `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1
python3 scripts/web-e2e.py --binary target/debug/dshr` → `437/437 checks
passed` (I1+I2+I3 after the settings_api change).

## 7. Changed files

- `formal/TurnDelivery.tla`, `formal/TurnDelivery.cfg`,
  `formal/TurnDeliveryLive.cfg`
- `formal/MarketInstall.tla`, `formal/MarketInstall.cfg`,
  `formal/MarketInstallLive.cfg`
- `formal/SettingsWrite.tla`, `formal/SettingsWrite.cfg`
- `formal/counterexamples/*.cfg` (16), `formal/witnesses/*.cfg` (20)
- `formal/run_tlc.sh`, `formal/run_negative.sh`, `formal/tlc-env.sh`
- `crates/server/src/settings_api.rs`
- `crates/server/tests/quality_settings.rs`, `crates/server/tests/plugin_index.rs`,
  `crates/server/tests/turn_delivery.rs`
- `docs/formal/README{,.en}.md`, `docs/formal/AUDIT{,.en}.md`,
  `docs/testing/test-cases{,.en}.md`,
  `docs/plans/2026-12-21-tla-coverage-audit{,.en}.md`,
  `docs/plans/2026-12-22-tla-coverage{,.en}.md`
