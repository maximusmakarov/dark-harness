[Русский](051-formal-verification.md) | English

# ADR-051: Formal verification — two independent layers

**Status:** Accepted · **Date:** 09.12.2026

## Context

The project already has TLA+ models for three concurrent protocols
([`formal/`](../../formal/)), but there was no machine-checkable link to
functional decisions inside the Rust code. Anneal appeared — an alpha Rust
verifier in Lean 4 (MIR Profile v1: scalars, `bool`, fieldless enums, no
references, structs or dependencies). The full workspace (36 crates: async,
I/O, FFI, heap, `unsafe`) does not fit into this profile and will not fit
without changing the profile.

## Decision

1. Extract pure decision kernels into a separate `dshr-kernels` (no
   dependencies, `no_std`, `forbid(unsafe_code)`). Currently this is the
   approvals policy: `decide_code` returns `u8` so the MIR stays in Profile v1,
   while structs/strings remain in the thin `decide` wrapper.
2. Anneal verifies **safety/termination** of the selected scalar predicate
   `read_only_allowed_code` (`formal/anneal/`), not the postcondition of the
   whole policy. The functional protocol is checked by the TLA model
   `ApprovalGate`, and the decision table by an exhaustive Rust equivalence
   test against the old implementation.
3. Do not extend Anneal to crates with I/O/async/FFI and do not weaken
   `Specs.safety`/`property` for the sake of a green proof. Extension — only
   with an entry in AUDIT and a separate ADR.
4. The heavy Anneal lane (x86-64 Linux, ~900 MB toolchain) is a separate
   scheduled/manual CI job; TLA+ runs on every push/PR. On macOS, Anneal is
   skipped, not simulated.
5. Any new formal model must have a test case in
   `docs/testing/test-cases.md`; a mismatch between the model and the code is
   considered a specification defect and is fixed separately from the code.

## Consequences

- There is now a real, reproducible formal gate for one critical
  kernel and an honest coverage map for the rest of the code
  ([`docs/formal/AUDIT.md`](../formal/AUDIT.en.md)).
- Anneal alpha is unstable: pinning the version and toolchain is mandatory,
  the CLI and the capture binary must come from the same release.
- TLA+ models must be maintained when the protocol changes (example: moving to
  a zero-downtime reload required `reloading`/`ConnectReload`/`FailReload`).
- The functional contract of `decide_code` is not yet proven in Lean; this is
  recorded debt, not "proven". The scalar guard postcondition
  `read_only_allowed_code` was proven in round 249 (receipt without
  `trivial_property`, `axioms=[propext]`); `decide_code` remains
  covered by a matrix test and TLA, not a Lean theorem.
- The attempt on 09.12.2026 (round 240) confirmed the boundary: `decide_code`
  does not pass `AutoProve` even call-free, and the guard postcondition
  requires a manual `Executes`/`Runs` derivation (template — `annotated_id`
  google/anneal). The debt remains; `Specs.property` was not weakened.
