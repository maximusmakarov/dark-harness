[Русский](024-linux-landlock.md) | English

# 024. Linux Landlock: helper and isolation boundaries

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

After M5, Linux remained fail-closed: `bash` and jobs refused to run because there was no backend. This broke the main scenario on Linux/CI and made autonomous schedules with shell useless.

## Decision

1. **Landlock through a helper process.** The backend replaces the command with the `dshr` binary itself using a hidden argument `__sandbox-exec`; the helper applies the ruleset and `exec`s the target command. This avoids `unsafe` `pre_exec` and works with a single binary.
2. **Rules (ABI V3):** read/execute `/`; for `workspace-write` — write to the workspace, `temp_dir` and `/dev/null`. `read-only` grants no writes except `/dev/null`.
3. **Fail-closed:** if Landlock is not fully enforced (ABI v3), the helper exits with code 125 and the command does not execute; partial enforcement is not allowed.
4. **Network is restricted by seccomp** ([ADR-027](027-linux-seccomp-network.en.md)); the Landlock filesystem policy is still fully enforced.
5. **Windows** remains fail-closed; ACL/Job Objects are a separate slice.

## Consequences

- Shell and jobs on Linux work within a restricted workspace; escape tests check writing outside the workspace and successful writing inside.
- One binary: the helper does not need to be installed separately.
- Network restrictions on Linux are still absent; they need a seccomp/network layer.

## Alternatives

- `pre_exec` with `landlock` in the child process — rejected: `unsafe` in the codebase.
- A separate `dshr-sandbox-exec` binary — rejected: breaks single-binary delivery.
- `bwrap` — rejected: external dependency, often unavailable in CI.

## Update (round 347)

Originally the helper requested `ABI::V1`. Now it requires ABI v3 rights
(REFER/TRUNCATE) and rejects `PartiallyEnforced`/`NotEnforced`: on kernels ≥ 6.2
`truncate(2)`/`ftruncate(2)` outside the workspace are forbidden (verified on Ubuntu 24.04,
kernel 6.8), on 5.13–6.1 the sandbox refuses fail-closed instead of silent
degradation. `ioctl` (ABI v5) is not covered; network is still on seccomp —
[ADR-027](027-linux-seccomp-network.en.md). Writing to `temp_dir` under
`workspace-write` is allowed intentionally, so the truncate test points
`TMPDIR` to a separate directory inside home.
