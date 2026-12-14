[Русский](README.md) | English

# Anneal: verification of the approvals decision kernel

Anneal is Google's formal verifier for Rust: it compiles a selected
function to MIR, hands it to Lean 4 and checks a proof of conformance to the
specification. It is an alpha tool (`0.2.0-alpha.16`), and its profile is very
narrow; this directory records exactly what it checks and what it **does
not** check.

## What is verified

| | |
|---|---|
| Crate | `crates/kernels` (`dshr-kernels`, no dependencies, `#![no_std]`) |
| Function | `read_only_allowed_code` — scalar read-only allowlist of the approvals policy |
| Scope | `selected_unit`, MIR Profile v1 |
| Platform | x86-64 Linux (glibc), Rust/Lean from the pinned toolchain |
| Proven | absence of faults/UB and termination (`BodyVerified`) **and** the functional postcondition `read_only_guard`: the result is `true` exactly when `decodeScalar(code) ≤ 5`. Receipt: `selected_unit_verified`, `axioms=[propext]`, 0 sorry, without `trivial_property`, 1/59 required bodies |
| Not covered | full `decide_code` and the remaining 58 required bodies; their behavior is checked by the matrix test `kernel_matches_the_original_policy_matrix` and the TLA `ApprovalGate` |

The summary of the last run is [`receipt-summary.json`](receipt-summary.json) (the full
receipt is written by `scripts/formal-verify.sh`/CI; it is not committed to the repository because of absolute paths and digests).

`read_only_allowed_code` is deliberately **call-free** and accepts only `u8`:
Profile v1 rejects references, strings, structs and external calls, and enum arguments
are not part of the `AutoProve` abstract domain. The thin `decide` wrapper (structs `PolicyInputs`,
`PathState`, `Decision`) remains outside Anneal; its behavior is checked by the
exhaustive test `kernel_matches_the_original_policy_matrix` in
`crates/agent`, which compares the verdict and reason text with the old
implementation over the complete finite set of input classes.

The functional protocol contract (who can execute and when) is checked by the
TLA model [`formal/ApprovalGate.tla`](../ApprovalGate.tla). The Anneal lane
answers a different question: the policy kernel does not crash, does not loop,
has no undefined behavior **and** returns exactly the predicate
"code ≤ 5". The postcondition was proven by hand: the MIR steps are described with `Executes`, and the
`evalStep` wrapper with the local lemma `evalStep_of_single_frame`; the comparison
step goes through `Anneal.LoopInv.evalStatement_assign_binaryOp`.

## Running

Requires x86-64 Linux. On macOS the lane is honestly skipped (this is a limitation
of the alpha tool, not of the project).

```sh
cargo install cargo-anneal --version 0.2.0-alpha.16 --locked
cargo anneal setup

# из корня репозитория
./scripts/formal-verify.sh --anneal --require-anneal

# эквивалент с явным request:
cargo anneal verify --request formal/anneal/request.json
```

`scripts/formal-verify.sh` does not pass `--capture/--sysroot/--lean`: with a matching
`cargo-anneal` alpha.16 this allows using the prebuilt Lean cache. Explicit paths
are only needed to debug a non-standard installation. Variables:

- `ANNEAL_RECEIPT=/path/receipt.json` — write a Receipt Schema v3.
- `ANNEAL_ARTIFACTS=/path/artifacts` — keep capture/Lean artifacts
  (the directory must be new; the script removes it before running).

The CI job `.github/workflows/formal.yml` runs this lane on
`ubuntu-24.04` on a schedule, manually, and on push to `main` when
`formal/**`/`crates/kernels/**` change, with a `~/.cache/anneal` cache. On Ubuntu 24.04
an AppArmor profile is needed for `bwrap` (it is included in the workflow), otherwise `ExecSeal`
fails closed.

## Pinning

| Component | Value |
|---|---|
| `cargo-anneal` | `0.2.0-alpha.16` (crates.io) |
| Toolchain release | `anneal-toolchain-8e11dc48c59a-a9789be44093a2e1` |
| Archive | `anneal-toolchain-linux-x86_64.tar.zst` |
| Archive SHA-256 | `a9789be44093a2e13e6fc375b256c9c6d1cb09325784fdaa825f4bca9e41f87c` |

Do not substitute a newer `cargo-anneal` from `main`: the CLI and the capture
binary must come from the same release, otherwise capture fails on a flag mismatch
(verified: `main` passes `--allow-foreign-exports`, which is absent in
alpha.16). The `0.0.0-dev` build is also unsuitable: it generates
`Expected.claim` in terms of `UnitTheoremV2`/`CrateV2` and rejects v1
`Spec.lean` at spec-preflight. Check `cargo anneal --version` before
running.

## Structure

```
formal/anneal/
├── request.json   # что компилировать: crates/kernels, selected_unit read_only_allowed_code
├── Spec.lean      # Specs (safety=True, property=read_only_guard)
├── Proof.lean     # Executes-вывод: BodyVerified + функциональное постусловие
└── README.md
```

`Spec.lean` does not import `Anneal.*` (a spec-preflight requirement). In
`Proof.lean`, safety can still be closed via
`Anneal.AiPcc.MirPcc.AutoProve` (`read_only_allowed_code` is acyclic and call-free),
but `AutoProve` cannot prove the functional postcondition: it is proven by
`Executes` steps (helpers `write_i8`/`write_bool`,
`evalPrimitiveOperand_move`/`_const`) and the `evalStep_of_single_frame` bridge.
If the function stops being call-free, the safety proof will break —
this is an intentional guard, not an accident.

## What next

1. ~~Raise `Specs.property` to the guard postcondition~~ — done in round 249:
   `read_only_guard` is proven, the receipt has no `trivial_property`. The next
   functional milestone is `decide_code`: after inlining the guard,
   `AutoProve.autoVerifyAcyclic` is still not `true` (round 240), so
   a similar manual `Executes` derivation is needed for its branches (7 outcomes), or a
   decomposition into smaller call-free units.
2. Extend the profile to v2 for functions with `&str`/structs if Anneal
   stabilizes v2; for now it is experimental.
3. Do not weaken `Specs.safety`/`property` to pass the proof. Any
   weakening — a separate decision recorded in AUDIT.
