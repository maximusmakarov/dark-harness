[Русский](README.md) | English

# Formal models and verification

The project verifies critical protocols with two independent formal
layers, and all other code — with tests:

1. **TLA+ / TLC** — concurrent protocols (approval gate, asset capability
   tickets, Cordis sidecar lifecycle, turn delivery and queue,
   `ask_user`/retry/cancel, plugin market, Settings writes with a revision
   fence). TLC checks invariants (safety) and, where meaningful, temporal
   properties (liveness).
2. **Anneal / Lean 4** — the scalar read-only allowlist of the approvals
   policy (`dshr-kernels::read_only_allowed_code`), for which we prove
   absence of faults, termination and the postcondition "returns `true` exactly
   when code ≤ 5" on MIR Profile v1. Anneal is an alpha tool:
   x86-64 Linux, selected functions, no references/structs/dependencies; see
   [`formal/anneal/README.en.md`](../../formal/anneal/README.en.md).
3. **Rust tests** — executable verification of each model action and
   exhaustive equivalence of the ported policy
   ([`docs/testing/test-cases.en.md`](../testing/test-cases.en.md)).

The coverage map, findings and honest boundaries are in
[`AUDIT.en.md`](AUDIT.en.md).

## TLA+

```sh
./formal/run_tlc.sh            # all positive pairs, JDK 17+ and tla2tools.jar
./formal/run_negative.sh       # 16 negative controls + 22 witness states
TLA2TOOLS_JAR=/path/tla2tools.jar ./formal/run_tlc.sh
```

`run_tlc.sh` looks for `tla2tools.jar` in `formal/tools/`, `$TLA2TOOLS_JAR` and several
standard locations; `JAVA_HOME` or `/opt/homebrew/opt/openjdk@21` set the JDK.
The shared JDK/jar lookup lives in `formal/tlc-env.sh`.
`run_negative.sh` runs `formal/counterexamples/*.cfg` (each must violate the
named invariant/property — mutation/negative controls) and
`formal/witnesses/*.cfg` (each must reach its target state — anti-vacuity).
Positive pairs in `run_tlc.sh` always use `Bug = "none"`.

## Anneal

```sh
# x86-64 Linux, JDK не нужен
cargo install cargo-anneal --version 0.2.0-alpha.16 --locked
cargo anneal setup
./scripts/formal-verify.sh --anneal --require-anneal
```

`scripts/formal-verify.sh` without arguments always runs TLA+, and Anneal —
only on x86-64 Linux; on macOS the lane is skipped with an explicit message (unless
`--require-anneal` is passed). In CI the heavy Anneal lane is moved to
`.github/workflows/formal.yml` (schedule/manual and push to `main` on formal/kernels changes), and TLA+ is in the same workflow:
it runs on push to `main`, on PRs touching `formal/**` or
`crates/kernels/**`, and on schedule.

## Models

| Model | What it formalizes | Configs | Invariants |
|---|---|---|---|
| `CordisSupervisor.tla` | sidecar lifecycle, zero-downtime reload and hot-swap of the tool registry (`CordisManager`, `ToolRegistry`) | safety (`AllowReload=TRUE`, `AllowFailure=TRUE`), liveness (`AllowReload=FALSE`, `AllowFailure=FALSE`) | `RegisteredImpliesStarted`, `StoppedHasNoTools`, `RunningGenerationMatches`, `GenerationSound`, `InflightSound`, `ReloadPreservesService`; liveness `<>[] enabled ~> <>[] running`, `<>[] disabled ~> <>[] stopped` |
| `ClientAssets.tla` | capability tickets for client-half assets | `MaxRequests=3`, `MaxTick=4`, `TTL=2` | `ServedIssued`, `ServedConfined`, `ServedWithinTTL`, `OutsideNeverAllowed`, `UnissuedNeverAllowed`, `LateNeverAllowed`, `OneTicketPerCapability`, `IssuedExactness` |
| `ApprovalGate.tla` | approval gate of the agent loop, including cancellation of pending decisions | safety (`Policy="ask"`), liveness (every pending decision is eventually decided) | `NoUnapprovedExecution`, `ExecutedNotDenied`, `ApprovalDecisionDisjoint`, `PendingUndecided`, `FinishedTurnClean`; liveness `PendingEventuallyDecided` |
| `TurnDelivery.tla` | turn delivery: user → attempt → stream → tool_use/approval/`ask_user` → tool_result → next step → terminal; persisted journal, FIFO queue, cancellation | safety (`MaxAttempts=2`, `MaxSteps=2`, `Prompts={p1,p2,p3}`), liveness (`Live.cfg`, `Fairness`) | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord`; liveness `AcceptedTurnTerminal`, `PendingQuestionResolved` |
| `MarketInstall.tla` | plugin market: index cache (positive/negative TTL, refresh), exact preview target, confirm, compatibility gate (advisory/unknown never block; a capability block requires an explicit `force`), lifecycle opt-in, honest install result | safety (`MaxTime=5`, `PositiveTtl=3`, `NegativeTtl=2`), liveness (`Live.cfg`, `Fairness`) | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `CapabilityBlockRequiresForce`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful`; liveness `RetryEventuallySucceeds`, `InstallEventuallyDecided` |
| `SettingsWrite.tla` | Settings write: read/stage/commit with `expected_revision`, 409, read-modify-write under lock, two renames `config.yaml`+`config.revision`, mirror | safety + `PROPERTY RevisionNeverDecreases` (`MaxRevision=4`) | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes`; temporal `RevisionNeverDecreases` |

## Functional subsystem coverage matrix

TLA+ is applied where there is concurrent shared state or a lifecycle with
races. Pure logic, network/IO, external processes and UI rendering are
deliberately not TLA-modelled — the table says what verifies them instead.

| Subsystem / protocol | TLA+ | Covered by (when not TLA) |
|---|---|---|
| Approval gate (pending/approved/denied/executed, cancel) | `ApprovalGate` (+`Live`) | AGT-05…AGT-09, `crates/agent/src/tests.rs` |
| Turn delivery: user → step → tool/ask_user → final/cancel, journal | `TurnDelivery` (`TerminalRecorded`, `NoLostTurnRecord`, liveness) | timed tests `crates/server/tests/turn_delivery.rs`, e2e I3-01…I3-10; seconds are not modelled |
| LLM attempts / retry / timeout / cancel | `TurnDelivery` (`ModelStart`, `StreamTimeout`, `RetryStart`, `CancelRequestedAction`, `CancelCommit`, `CancelMonotonic`) | unit tests `crates/llm*`, `crates/llm-deepseek`, `DSHR_LLM_*_TIMEOUT_MS`, e2e I3-01…I3-06; network/bytes not modelled |
| `ask_user` / pending question / approval | `TurnDelivery` (`AskUser`, `Answer`, `QuestionTimeout`, `CancelCommit`, `TerminalClean`) + `ApprovalGate` | `crates/server/tests/ask_user.rs`, `cancellation_clears_a_pending_question`, `cancel_clears_every_pending_question`, e2e |
| Persisted follow-up queue / busy exclusivity / FIFO drain | `TurnDelivery` (`QueueAdd`, `DrainNext`, `DrainJump` control, `QueueFIFO`, `BusyExclusive`) | `session_queue_persists_and_validates`, `a_drain_starts_the_queued_turn_through_the_self_endpoint`, e2e I3-07 |
| Session journal append / resume / reconcile | `TurnDelivery` (terminal record; `TurnDeliveryReachError/Done/Cancelled/MaxSteps`) | `crates/server/tests/turn_delivery.rs`, `reconcile` unit, `crates/session-jsonl` tests, e2e I3-10; fsync/files not modelled |
| LLM wire / SSE transport | — (network, byte stream, no shared protocol state) | mock/replay/wire tests `crates/llm*`, `crates/llm-deepseek`, `crates/llm-openai`, `scripts/web-e2e.py` |
| Client capability tickets | `ClientAssets` | CLI-10…CLI-14 |
| Cordis sidecar lifecycle / reload / generations | `CordisSupervisor` (+liveness) | SUP-01…SUP-13, `crates/cordis/tests/manager.rs`, plugin smoke |
| Market index cache/fetch / preview / confirm / install / lifecycle opt-in | `MarketInstall` (+`Live`) | `crates/server/tests/plugin_index.rs` (`transient_index_failure_is_not_sticky…`, `index_listing_reports…`, `failed_install_returns…`), `plugins_market.rs`, unit `plugin_index.rs`, e2e; npm/network/seconds not modelled |
| Plugin install/remove/toggle/update/reload, settings/proxy | partially `MarketInstall` (install/result) and `CordisSupervisor` (reload) | `crates/server/tests/plugins_live.rs` (29), `plugin_registry`/`plugin_control`/`plugin_proxy` unit, plugin smoke; toggle/remove are single file mutations without a concurrent invariant |
| Settings write / revision fence / mirror (`config.yaml`+`config.revision`) | `SettingsWrite` (`NoLostUpdate`, `ConfigRevisionAtomic`, `StaleRejected`, `MirrorConsistent`, `LockSerializes`) | `crates/server/tests/quality_settings.rs`, `ui_config.rs`, `provider_settings.rs`, `http.rs::host_settings_*`; host `settings.json` is one atomic rename (special case of the model) |
| Model/provider config apply & live reload | `SettingsWrite` (fence/write) | `crates/server/tests/live_reload.rs`, `model_config.rs`, `provider_settings.rs`; the network provider is not modelled |
| Account / credentials / token lifecycle | — (local files, external OAuth/balance) | `provider_settings.rs` (credentials), honest unsupported states I1, e2e |
| MCP startup/timeout/fallback | — (spawn/IO/timeouts, no shared protocol state) | unit `crates/mcp/src/lib.rs` (`mcp_startup_timeout_*`), `crates/cli/tests/cli.rs` (`mcp_failure_does_not_block_prompt`, `plugin_manager_adds_lists_and_removes_mcp_servers`), `windows_sandbox.rs` |
| Workspace files / file sidebar / limits / symlinks | — (path confinement is pure validation + I/O) | `crates/server/tests/workspace_files.rs` (11: session cwd, paging, limits, symlink outside, office, PDF), `http.rs::workspace_file_rejects_a_path_outside_the_workspace` |
| Slash commands (`/plan`, `/export`, `/compact`, `/feedback`, …) | — (dispatch/validation without shared state) | `crates/server/tests/slash_commands.rs` (10), e2e |
| Sessions API / rename / delete / export / attachments | — (CRUD + file I/O) | `http.rs` session tests, `crates/server/tests/ask_user.rs`, attachments tests, e2e |
| Subagent / team / workflow / schedule / jobs | — (async orchestration, task trees) | `crates/agent` tests (AGT-10 tree budget), `crates/team`, `crates/workflow`, `crates/jobs`, `crates/schedule` |
| Tools (`bash`, `read`, `write`, `edit`, `search`, `web_fetch`, `skills`, `prompt`, `compaction`) | partially `ApprovalGate` (policy) and `TurnDelivery` (`CompactionFail`) | unit/integration `crates/tools`, `crates/search`, `crates/compaction`, `crates/skills`; external processes not modelled |
| Sandbox / kernels policy | Anneal (Lean) + `ApprovalGate` (protocol) | matrix test (7,200 cases), `crates/kernels`, platform tests |
| LSP / browser / Office | — (external processes/formats) | `crates/lsp`, `crates/browser`, `crates/office`, `workspace_files.rs` office/pdf tests |
| Web UI (Settings modal, market, official packages, chat) | — (UI state/rendering, not a concurrent protocol) | `scripts/web-e2e.py` (437 checks I1–I3), `scripts/plugin-smoke.py`, `crates/web` unit |
| i18n / localization | — (string tables) | `crates/server/tests/localization.rs`, `crates/i18n` tests |
| Desktop / Tauri / updater | — (OS/UI) | `crates/desktop` tests, `cargo check --locked`, `desktop_update_reads_the_shell_state_file` |

## Abstractions and what is not modeled

- `CordisSupervisor`: a plugin's tool set is one atomic registry element
  (`registered[p]`); the registry itself is a set of such elements.
  `MaxGen` is a state budget, not an implementation limit (u64 generations do not
  overflow). A reload storm and process restart are not modeled:
  liveness is checked under a stable config with the reload trigger off.
  Zero-downtime reload is modeled by the `reloading` phase: old tools
  remain registered while the new sidecar connects, then
  `ConnectReload` atomically changes the generation; `FailReload` restores the old
  running generation. Actual sidecar death is noticed lazily (on a call error),
  so the `failed` phase is a recovery abstraction, not a separate
  supervisor state.
- `ClientAssets`: one plugin; `InsidePaths`/`OutsidePaths` are an abstraction of
  file membership in the package. Ticket cryptography is not modeled (the ticket is an
  opaque identifier; TTL and scope are modeled). TTL is strict:
  a ticket is valid when `now < expires`; `now == expires` is already expired.
- `ApprovalGate`: tools are atomic actions without arguments; policy
  `never` corresponds to `DangerFull` mode, `ask` — approvals in the UI. Policy
  `never` is a lower bound on "asking": code may ask for a write outside the
  workspace, but unknown/MCP tools no longer ask in Full access (R1, option A,
  20.12.2026); the read-only/preset/path guards are preserved. The safety
  contract `NoUnapprovedExecution` is checked for `ask`.
- `TurnDelivery`: one tool_use per step; tool arguments, several tool calls in
  one assistant message and texts are not modelled. Real seconds (20 s
  attempt, 30 s idle, 1 s heartbeat/cancel, 300 s `ask_user`, 600 s approval)
  are not expressible in TLA — they are timed tests
  (`crates/server/tests/turn_delivery.rs`, `scripts/web-e2e.py` I3-*).
  Liveness means "eventually under weak fairness of provider/user progress
  actions", not "within N seconds". Live attempt/retry/heartbeat are not
  journal tokens; `CompactionFail` goes through `end_with_attempt` after the
  I3/t4 fix.
- `MarketInstall`: one selected index, one plugin and two versions
  (`Versions={v1,v2}`, `CapabilityBlockedVersions={v1}`,
  `AdvisoryVersions={v2}`); `InstallRun` takes an explicit `forceRequested`:
  advisory/unknown targets (`AdvisoryVersions`) install without `force`, while
  capability-blocked ones (`CapabilityBlockedVersions`) install only with
  `force:true` (`CapabilityBlockRequiresForce`; witness `ReachAdvisoryRunning`
  proves the advisory path without force, `ReachBlockedForced` the explicit
  force bypass, and the negative control `MarketInstallBlockedNoForce.cfg`
  proves the block cannot be bypassed without force). TTLs are ticks
  (`PositiveTtl=3`, `NegativeTtl=2`), not 300/2 seconds. npm/git network, the
  180 s install timeout and HTTP codes are not modelled. Liveness
  `RetryEventuallySucceeds` assumes the upstream stays healthy
  (`[] upstream[selected] = "ok"` in the antecedent); an endlessly flapping
  upstream is outside this assumption (safety is checked for all behaviours).
  Preview/Select are disabled while an install is running (serialized install).
- `SettingsWrite`: two writers (`w1`→`e1`, `w2`→`e2`) and two fields; the model
  covers the in-process `settings_lock` and the `settings_api` revision fence.
  A `config.yaml` write by another process (CLI/desktop) is an external
  assumption, not modelled. The host `settings.json` stores revision and
  namespaces in one atomically renamed file and is covered as the special case
  of one rename (tests `http.rs::host_settings_*`). `Bug` modes are negative
  controls only.
- Anneal: Profile v1 supports only scalar/fieldless-enum functions without
  calls; `read_only_allowed_code` is deliberately call-free, while the full
  `decide_code` (`u8`/`bool`) and the thin wrapper `decide` with structs/strings
  are covered by tests and TLA. The Anneal lane proves safety/termination **and**
  the functional postcondition `read_only_guard` (round 249); `decide_code`
  remains out of scope.

## Results

All ten TLC pairs pass without violations (`./formal/run_tlc.sh` → `all models
checked`): `CordisSupervisor` 84,100, `CordisSupervisorLiveness` 9,216,
`ClientAssets` 1,369,850, `ApprovalGate`/`ApprovalGateLive` 67/67,
`TurnDelivery`/`TurnDeliveryLive` 1,891/1,891,
`MarketInstall`/`MarketInstallLive` 18,720/18,720, `SettingsWrite` 4,127 distinct
states. `./formal/run_negative.sh` reproduces 16 negative controls and 22
witness states (`all negative and witness controls reproduced`).
TLC warnings about fingerprint collisions in large runs are an artifact of
64-bit hashes, not a model error.

The Anneal lane (x86-64 Linux) checks `dshr-kernels::read_only_allowed_code` —
safety/termination and the `read_only_guard` postcondition; the receipt contains scope,
assumptions and input digests. On macOS the lane does not run —
this is a limitation of the alpha tool, not of the project.

Formalization defects found by the models (fixed in the models, not in the code):
`Start` without removing stale tools violated `RegisteredImpliesStarted`;
`Stop` with the desire enabled and `WF(Stop)` made liveness unreachable;
`Cancel` without clearing `pending` violated `FinishedTurnClean`.

The 09.12.2026 audit added: a code defect — turn cancellation did not clear pending
approval (F1); spec defects — the reload model diverged from the
zero-downtime implementation (F2), `Call`/`FinishCall` made `InflightSound`
vacuous (F3), TTL boundary `<=`/`<` (F4); a test-catalog defect — AGT-08 had no
test (F5). Details and statuses are in [`AUDIT.en.md`](AUDIT.en.md).

I4/t5 added `TurnDelivery`, `MarketInstall`, `SettingsWrite` and closed
findings F10–F13: historical turn-delivery (compaction without `turn_end`,
F10) and market (sticky negative cache / false "Installed", F11) defects are
reproduced by model counterexamples and were already fixed by I3/I2; newly
found and fixed are the `config.yaml`/`config.revision` crash window (F12,
durable `config.revision.pending`) and the model/search config write outside
the lock/fence (F13, lost update). Full report:
[`docs/plans/2026-12-22-tla-coverage.en.md`](../plans/2026-12-22-tla-coverage.en.md).

## Relationship with tests

Each model action has a test case in
[`docs/testing/test-cases.en.md`](../testing/test-cases.en.md) (sections `SUP`, `REG`,
`CLI`, `AGT`, `TD`, `MKT`, `SET`). The model is the source of scenarios, the test is
executable verification. The exception is the abstractions listed above: for them
the test checks the implementation, while the model checks the protocol. I2/I3/I1
tests reference the models in their headers (`plugin_index.rs`,
`turn_delivery.rs`, `quality_settings.rs`).
