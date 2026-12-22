[Русский](AUDIT.md) | English

# Audit of the implementation against formal specifications

**Date:** 09.12.2026, updated 22.12.2026 (I4/t5) · **Scope:** the entire `dshr` workspace (36 crates) + desktop
**Tools:** TLC 2.19 (TLA+), Anneal 0.2.0-alpha.16 (Lean 4), Rust 1.100
**Status:** audit complete, found defects fixed, checks re-run.

The document answers three questions: what exactly was formally verified, where the
specification disagreed with the implementation, and what remains outside formal
verification. It does not replace the Anneal report: the machine-checkable result is
the receipt, while this is a coverage map and a log of findings.

## 1. Method

The verification ran in three independent layers:

1. **TLA+ (TLC).** Ten positive `.tla`/`.cfg` pairs in [`formal/`](../../formal/)
   verify safety and liveness of six protocols: approval-gate, capability tickets
   for client assets, the Cordis sidecar lifecycle, turn delivery/queue/`ask_user`,
   the plugin market and Settings writes with a revision fence. 16 negative
   controls and 22 witness states live in `formal/counterexamples`,
   `formal/witnesses`, `./formal/run_negative.sh`.
2. **Anneal (Lean 4).** The dedicated pure core of the approvals policy
   (`dshr-kernels::read_only_allowed_code`) is verified for absence of faults and
   termination for all inputs of the MIR Profile v1 profile. This is the only
   area of the workspace that fits Anneal's alpha profile
   (x86-64 Linux, no references/structs/external dependencies; arguments — `bool`/`u8` codes).
3. **Rust tests.** For each action of a TLA model there is an executable test
   ([`docs/testing/test-cases.md`](../testing/test-cases.en.md)); for the policy port
   into the kernel, a matrix equivalence test was added (4 modes × 5 access ×
   5 presets × 18 names × 4 `path` forms = 7,200 cases) plus a separate test
   for a non-normalized workspace.

## 2. Findings

| ID | Where | Essence | Severity | Status |
|---|---|---|---|---|
| **F1** | `crates/agent`, `crates/server` | Cancelling a turn while waiting for approval did not wake the waiting `Approver`: `cancel_turn` only cancelled the token, while `check()` waited on a oneshot. The turn could hang until the UI answered; `HttpApprover` left an entry in `approvals`. TLA `ApprovalGate!Cancel` requires `pending` to be cleared. | **High** | Fixed: `check()` uses `biased select!` with `cancel.cancelled()`, re-checks the token before starting the tool, `cancel_turn` drains approvals and questions, `HttpApprover` removes the slot with an RAII guard, `ask_user` waits for an answer via `select!` with the token, and cancellation writes a synthetic `ToolResult{cancelled}` + `TurnEnd{Cancelled}`. Tests: agent `cancellation_clears_a_pending_approval`, `cancellation_wins_a_race_with_a_ready_approval`, server `cancel_denies_every_pending_approval`, `dropping_a_pending_http_approval_removes_its_slot`. |
| **F2** | `formal/CordisSupervisor.tla` | The model described reload as "remove tools → connect", while the code does a zero-downtime swap: old tools remain registered while the new sidecar connects, then `replace_prefix` swaps them atomically; on error the old generation is restored. The invariant `RegisteredImpliesStarted` forbade `registered` in `starting`, i.e. the model rejected the real (safer) behavior. | **High (spec)** | Model rewritten: `reloading` phase, `Retry`/`ConnectReload`/`FailReload` actions, `ReloadPreservesService` invariant. TLC: 84,100 reachable states, safety + liveness pass. |
| **F3** | `formal/CordisSupervisor.tla` | `Call` and `FinishCall` simultaneously assigned `inflight'` and included `inflight` in `UNCHANGED`. Both actions were unexecutable: `inflight` was always empty, and `InflightSound` was vacuous. The model "proved" a property that checked no calls at all. | **High (spec)** | `inflight` removed from `UNCHANGED`; `Call`/`FinishCall` satisfiable, TLC explores 84,100 states. |
| **F4** | `formal/ClientAssets.tla` | TTL boundary: the code accepts a ticket when `expires > now`, the model when `now <= Expiry`; `LateNeverAllowed` caught only `at > Expiry`. At the boundary `now == expires` the model allowed what the code forbids. | **Medium (spec)** | Model aligned to strict `<`; a comment added that equality means "already expired". |
| **F5** | `docs/testing/test-cases.md` | AGT-08 ("cancellation with a pending approval clears waiters") was marked ✅ without an automated test. | **Medium (docs)** | Two tests added (F1), status confirmed. |
| **F6** | `formal/ApprovalGate.tla` | The `never` policy in the model allows everything, while `DangerFull` in the code still asks for writes outside the workspace. Unknown/MCP tools no longer ask in `DangerFull` (R1, option A, 20.12.2026: `decide_code` turns `OUTCOME_ASK_UNKNOWN` into `OUTCOME_ALLOW`; the read-only/preset/path guards are preserved). The model is a lower bound of "asking", not an exact trace. | Low | Documented in the abstractions section; the safety property `NoUnapprovedExecution` is checked only for `Policy="ask"`, which is the contract. The unknown/MCP gap is closed. |
| **F7** | `crates/cordis` | The model has an explicit `failed`/`Crash` phase, while the implementation notices sidecar death lazily (on a call error) and does not set a phase. This is an abstraction, not a safety violation: tools remain registered, calls fail, reload recovers. | Low | Documented; the model's `Retry` models recovery from such a failure. |
| **F8** | `formal/anneal` | Anneal alpha verifies only `dshr-kernels::read_only_allowed_code` (Profile v1): safety/termination **and** its functional postcondition `read_only_guard`; the full `decide_code` policy remains out of scope. The functional part of the policy is covered by TLA and the matrix equivalence test. | Boundary | `Spec.lean`/README record the boundary; receipt (round 249) without `trivial_property`. |
| **F9** | `formal/anneal` | An attempt to close the functional contract (round 240) exposed the tool's boundary: `decide_code` does not pass `AutoProve` even after inlining the scalar guard (`autoVerifyAcyclic` is not equal to `true`), and the `read_only_allowed_code` postcondition requires a manual `Executes` derivation. | Closed (round 249) | `Specs.property = read_only_guard` proven (`evalStep_of_single_frame` + `Anneal.LoopInv.evalStatement_assign_binaryOp`); receipt without `trivial_property`. `decide_code` remains out of scope. |

| **F10** | `crates/agent/src/lib.rs:494-520` | A `maybe_compact` error returned from `run_turn_impl` without `assistant_attempt`/`turn_end`: the turn stayed "accepted" forever. Counterexample `formal/counterexamples/TurnDeliveryCompactionDropEnd.cfg` → `TerminalRecorded`. | **High** | Fixed in I3/t4 (`end_with_attempt`, `lib.rs:518`); tests `compaction_failure_closes_the_turn_with_attempt_and_turn_end`, `turn_delivery.rs`; `TurnDelivery.cfg` passes. |
| **F11** | `crates/server/src/plugin_index.rs:41-43,617-625,634-665,2225` | A failed fetch was cached for 300 s, the UI ignored the `/indexes` error, and install returned HTTP 200 `{ok:false}` while the UI said "Installed". Counterexamples `MarketInstallStickyCache.cfg` → `ErrorNotSticky`, `MarketInstallFalseOk.cfg` → `NoFalseInstalled`. | **High** | Fixed in I2/t3 (`NEGATIVE_CACHE_TTL=2 s`, refresh bypass, honest 500/504); tests `plugin_index.rs:775,838,899`; `MarketInstall.cfg` passes. |
| **F12** | `crates/server/src/settings_api.rs:47,85-100,166-193` | `config.yaml` and `config.revision` are two independent renames: a crash between them leaves the new config under the old revision and a stale writer passes the fence. Counterexample `SettingsWriteCrashWindow.cfg` → `ConfigRevisionAtomic`. | **High** | Fixed in I4/t5: durable intent `config.revision.pending` + recovery in `read_config_revision` before serving; regression `quality_settings.rs:366`. |
| **F13** | `crates/server/src/settings_api.rs:288-345,429-460,527-545,773-785` | `set_model_config`/`set_search_config` wrote `config.yaml` without `settings_lock` or a revision bump → lost update with a concurrent Quality/UI save; GET `ui`/`quality` read config+revision outside the lock (torn snapshot). Found by comparing `SettingsWrite` with the code. | **High** | Fixed in I4/t5: lock + `save_user_config_fenced(None)`, GET under the same lock, `revision` in responses; regression `quality_settings.rs:430`. |
| **F14** | `formal/*` | Abstraction boundaries: cross-process `config.yaml` writers are outside the in-process lock; market liveness requires a stably healthy upstream; real seconds are not expressible in TLA. | Boundary | Documented in README/AUDIT and model comments; timed/process tests cover the corresponding properties. |

## 3. What was formally verified

### TLA+ (TLC)

| Model | Verifies | Result |
|---|---|---|
| `ApprovalGate.cfg` | `NoUnapprovedExecution`, `ExecutedNotDenied`, `ApprovalDecisionDisjoint`, `PendingUndecided`, `FinishedTurnClean` | ✅ |
| `ApprovalGateLive.cfg` | `PendingEventuallyDecided` | ✅ |
| `ClientAssets.cfg` | `ServedIssued`, `ServedConfined`, `ServedWithinTTL`, `OutsideNeverAllowed`, `UnissuedNeverAllowed`, `LateNeverAllowed`, `OneTicketPerCapability`, `IssuedExactness` | ✅ |
| `CordisSupervisor.cfg` | `RegisteredImpliesStarted`, `StoppedHasNoTools`, `RunningGenerationMatches`, `GenerationSound`, `InflightSound`, `ReloadPreservesService` | ✅ 84,100 states |
| `CordisSupervisorLiveness.cfg` | `<>[] enabled ~> <>[] running`, `<>[] disabled ~> <>[] stopped` | ✅ |
| `TurnDelivery.cfg` | `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | ✅ 1,891 states |
| `TurnDeliveryLive.cfg` | `AcceptedTurnTerminal`, `PendingQuestionResolved` (fairness) | ✅ |
| `MarketInstall.cfg` | `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `CapabilityBlockRequiresForce` (only a capability block requires an explicit `force`; advisory/unknown install without force), `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful`; witnesses `ReachAdvisoryRunning`/`ReachBlockedForced` | ✅ 18,720 states |
| `MarketInstallLive.cfg` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` | ✅ |
| `SettingsWrite.cfg` | `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes`; `PROPERTY RevisionNeverDecreases` | ✅ 4,127 states |

### Anneal (Lean 4)

- Target: `crates/kernels/src/lib.rs`, `selected_unit` `read_only_allowed_code`.
- Profile: MIR Profile v1, x86-64 Linux, no `unsafe`, no calls.
- Proven: `BodyVerified` (no faults/UB), termination of the predicate for all
  valid inputs **and** the functional postcondition `read_only_guard`
  (`true` ⇔ `decodeScalar(code) ≤ 5`). The full `decide_code` is still
  checked by the matrix test and TLA.
- Receipt: `status = selected_unit_verified`, `scope.roots =
  ["read_only_allowed_code"]`, `axioms = [propext]`, `0 sorry`,
  2,037 replay'ed kernel declarations, `spec_warnings = []`. This is **not** "the whole crate": 1 of 59
  required bodies verified, 117 bodies/owners remained unverified; the receipt
  contains the anti-vacuity warning `trivial_property` (property `True`) and
  assumptions about the pinned compiler/pointer-free MIR/Tier 2 containment. Summary —
  [`formal/anneal/receipt-summary.json`](../../formal/anneal/receipt-summary.json).
- Limitation: `cargo-anneal` and the toolchain are alpha; on macOS the lane
  is skipped, the CI job `formal.yml` runs it on `ubuntu-24.04`.

### Rust tests

- `kernel_matches_the_original_policy_matrix` — 7,200 combinations
  (4 modes × 5 access × 5 presets × 18 names × 4 `path` forms, including
  `mcp__atlassian-internal__jira_search_jql`): verdict and reason text match the
  old implementation.
- `full_access_skips_approval_for_unknown_and_mcp_tools`,
  `unknown_and_mcp_tools_still_ask_outside_full_access`,
  `unregistered_mcp_tool_is_a_registry_error_in_full_access` — R1 option A:
  `DangerFull` does not request approval for unknown/MCP, other modes still ask,
  and an unregistered name comes back as a registry error
  (`invalid arguments: unknown tool '<name>'`) without executing. The kernel
  unit tests `mode_matrix_for_unknown_and_mcp_tools`,
  `full_access_preserves_hard_guards_for_unknown_tools` and
  `orchestration_tools_are_allowed_in_full_access_without_approval` pin the mode
  matrix and the preserved guards.
- `cancellation_clears_a_pending_approval` — cancellation does not execute the tool,
  adds a paired `ToolResult{cancelled}` and writes `TurnEnd{Cancelled}`.
- `cancellation_clears_a_pending_question` — cancellation during `ask_user`
  frees the turn and leaves no question. The server test
  `cancel_clears_every_pending_question` clears `questions`.
- `cancellation_wins_a_race_with_a_ready_approval` — a ready approval does not
  outrun cancellation: the file is not created.
- `dropping_a_pending_http_approval_removes_its_slot` — the slot is removed when
  the approval future is dropped.
- `cancel_denies_every_pending_approval` — the server denies all pending
  approvals.
- Full `cargo test --workspace` — 577 tests, 0 failures (see section 6).

## 4. Coverage by crate

"A formal model" — TLA+ or Anneal; "tests" — unit/integration/e2e.
A dash in the formal column means "outside the profile of the current models", not
"not verified at all".

| Group | Crates | Formal model | Tests |
|---|---|---|---|
| Policy core | `kernels` | **Anneal**: safety/termination of `read_only_allowed_code`; TLA `ApprovalGate` for the protocol | equivalence + invariants |
| Agent | `agent` | TLA `ApprovalGate` (approvals, cancel) | AGT-01…AGT-11 |
| Cordis/plugins | `cordis`, `npm` | TLA `CordisSupervisor` (reload, crash, generations) | SUP/REG + runtime/npm |
| Server/assets | `server` | TLA `ClientAssets` (scope/TTL/capability) | CLI/SRV + HTTP/SSE |
| Tools | `tools`, `search`, `jobs`, `schedule`, `team`, `workflow`, `skills`, `prompt`, `compaction` | — (I/O, async, external processes) | unit/integration |
| LLM | `llm`, `llm-deepseek`, `llm-openai`, `llm-mock` | attempt/retry/cancel protocol — TLA `TurnDelivery`; network/SSE — — | wire/replay/mock, `crates/server/tests/turn_delivery.rs`, e2e I3-* |
| Sessions | `session`, `session-jsonl` | terminal record — TLA `TurnDelivery`; files/fsync — — | append/resume/fork, `reconcile`, e2e I3-10 |
| Settings | `server` (`settings_api`, `host_settings`), `config` | TLA `SettingsWrite` (fence, crash recovery, mirror); host `settings.json` is one atomic rename (special case) | `quality_settings.rs`, `ui_config.rs`, `provider_settings.rs`, `http.rs::host_settings_*` |
| Plugin market | `server` (`plugin_index`) | TLA `MarketInstall` (cache/preview/confirm/install) | `plugin_index.rs`, `plugins_market.rs`, unit, e2e |
| Sandbox/OS | `sandbox` | — (`unsafe`/syscalls; outside Profile v1) | platform tests |
| MCP/ACP/SDK | `mcp`, `acp`, `sdk` | — (protocols/network) | integration |
| Editor/browser/Office | `lsp`, `browser`, `office` | — (external processes/formats) | integration/e2e |
| WASM/signing/build | `wasm`, `sign`, `perf`, `attachment`, `config`, `core`, `i18n` | — | unit |
| Interfaces | `tui`, `cli` | — | unit/e2e |
| Desktop | `crates/desktop` | — (Tauri/OS) | 38 tests |

## 5. What was not verified (honestly)

- **The functional contract of `decide_code` is not proven.** The Anneal lane checks
  only the scalar predicate `read_only_allowed_code` (safety/termination);
  the full policy is checked by the matrix test and TLA, not by a Lean theorem about the
  return value. The guard postcondition was proven in round 249
  (`true` ⇔ `decodeScalar(code) ≤ 5`), receipt `selected_unit_verified` without
  `trivial_property`. `decide_code` (call-free after inlining) does not pass
  `AutoProve`; attempting to prove `decide_code` itself via
  `AutoProve` returns `false` already at block 1 (prefix check
  `checkAllBlocksCert`; AutoProve does not report the exact reason), so in
  Anneal the scalar predicate is extracted; the full function is a recorded debt,
  not "proven".
- **Anneal covers 35 of 36 crates.** Reasons: dependencies, references,
  strings, heap, async, FFI, `unsafe`; Profile v1 rejects them. Extension —
  Profile v2 / staged specs, not "running the whole workspace".
- **TLA models are abstract.** `ClientAssets` does not model cryptography or
  UUID collisions; `CordisSupervisor` — the real Node sidecar and timings;
  `ApprovalGate` — string tool arguments and the UI. The model checks
  the protocol, not bytes.
- **TLC liveness** was checked for the stable config (`AllowReload=FALSE` in
  the liveness config); reload storms and process crashes are not part of liveness.
- **TurnDelivery** does not model real seconds (20 s attempt, 30 s idle, 1 s
  heartbeat/cancel, 300 s `ask_user`, 600 s approval): these are timed tests
  `crates/server/tests/turn_delivery.rs` and e2e I3-*. Liveness means "eventually
  under weak fairness", not "within N seconds".
- **MarketInstall** liveness assumes a stably healthy upstream
  (`[] upstream[selected] = "ok"`); npm/git network, the 180 s timeout and HTTP
  codes are not modelled; TTLs are ticks, not seconds.
- **SettingsWrite** models the in-process `settings_lock` and the `settings_api`
  fence; a `config.yaml` write by another process is an external assumption. The
  host `settings.json` is one atomic rename (covered as a special case).
- **Not TLA:** MCP startup/timeout (spawn/IO), workspace files (path confinement
  + I/O), slash commands (dispatch), agents/team/workflow/jobs, tools,
  LSP/browser/Office, desktop, i18n, web UI — listed with tests in the matrix of
  [`README.en.md`](README.en.md).
- **Anneal platform.** Locally on macOS the lane does not run; the result was
  obtained on an x86-64 Linux VM. The CI job `formal.yml` is scheduled/manual and runs on push to `main` when formal/kernels change,
  so as not to download 900 MB on every PR.

## 6. Reproduction

```sh
# TLA+ (JDK 17+ и tla2tools.jar; путь можно задать TLA2TOOLS_JAR)
./formal/run_tlc.sh
./formal/run_negative.sh   # 16 negative controls + 22 witness states

# Anneal: x86-64 Linux, cargo-anneal 0.2.0-alpha.16
cargo install cargo-anneal --version 0.2.0-alpha.16 --locked
cargo anneal setup
./scripts/formal-verify.sh --anneal --require-anneal

# Оба слоя; на macOS Anneal честно пропускается (если не --require-anneal)
./scripts/formal-verify.sh
```

Full run of Rust checks:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 7. History of model changes

The previous version of `CordisSupervisor.tla` had already found formalization defects
(`Start` without removing stale tools, `Stop`/`WF(Stop)`, `Cancel` without
clearing `pending`) — they were fixed in the model, not in the code. This audit added
F1–F5: one code defect (F1), three specification defects (F2–F4), and one test catalog
defect (F5).

I4/t5 (22.12.2026) added the `TurnDelivery`, `MarketInstall`, `SettingsWrite`
models, negative controls and witness states. F10–F11 (historical I3/I2 bugs,
reproduced by counterexamples and already fixed) are closed; F12 (the
`config.yaml`/`config.revision` crash window) and F13 (model/search writers
outside the lock/fence) were found and fixed. Report:
[`docs/plans/2026-12-22-tla-coverage.en.md`](../plans/2026-12-22-tla-coverage.en.md).
