[Русский](README.md) | English

# Formal models and verification

The project verifies critical protocols with two independent formal
layers, and all other code — with tests:

1. **TLA+ / TLC** — concurrent protocols (approval gate, asset capability
   tickets, Cordis sidecar lifecycle). TLC checks invariants
   (safety) and, where meaningful, temporal properties (liveness).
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
./formal/run_tlc.sh            # все пары, локальный JDK 17+ и tla2tools.jar
TLA2TOOLS_JAR=/path/tla2tools.jar ./formal/run_tlc.sh
```

`run_tlc.sh` looks for `tla2tools.jar` in `formal/tools/`, `$TLA2TOOLS_JAR` and several
standard locations; `JAVA_HOME` or `/opt/homebrew/opt/openjdk@21` set the JDK.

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
- Anneal: Profile v1 supports only scalar/fieldless-enum functions without
  calls; `read_only_allowed_code` is deliberately call-free, while the full
  `decide_code` (`u8`/`bool`) and the thin wrapper `decide` with structs/strings
  are covered by tests and TLA. The Anneal lane proves safety/termination **and**
  the functional postcondition `read_only_guard` (round 249); `decide_code`
  remains out of scope.

## Results

All five TLC pairs pass without violations (`./formal/run_tlc.sh` → `all models
checked`); `CordisSupervisor.cfg` checks 84,100 reachable states.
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

## Relationship with tests

Each model action has a test case in
[`docs/testing/test-cases.en.md`](../testing/test-cases.en.md) (sections `SUP`, `REG`,
`CLI`, `AGT`). The model is the source of scenarios, the test is executable verification.
The exception is the abstractions listed above: for them the test checks the
implementation, while the model checks the protocol.
