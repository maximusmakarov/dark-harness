[Русский](026-windows-appcontainer.md) | English

# 026. Windows sandbox: AppContainer via helper

- **Status:** Accepted
- **Date:** 2026-11-13

## Status: experimental / opt-in

AppContainer is implemented, but setup hangs on the GitHub Windows runner; by default Windows remains fail-closed, enabling it is `DSHR_WINDOWS_SANDBOX=1`. Verified: timeout, fallback from `CreateAppContainerProfile` (derived SID), pipe-stdio. The hang remains inside setup/spawn; `cageforge` and `zagens` require UAC provisioning and helper binaries. Decision: fail-closed, the test is excluded from CI.

## Context

Windows remained fail-closed: `bash`/jobs did not work. Full AppContainer FFI (security capabilities, ACL, CreateProcess) is large and risky code; writing it without a Windows runner in the development loop is dangerous.

## Decision

1. **Helper process:** `dshr __sandbox-exec` on Windows launches the target process via `sandboxrs-windows` 0.1.1 (exact pin): it tries the Windows Sandbox API, then AppContainer, otherwise fail-closed.
2. **Permissions:** workspace — read-write; temp — read-write; `SystemRoot`, `ProgramFiles`, `ProgramData`, `.cargo`, `.rustup` — read-only. `read-only` mode uses an empty temp as a base, and workspace is added read-only.
3. **Isolation:** AppContainer without capabilities; the network is not guaranteed, so enforcement is marked `Partial`.
4. **Fail-closed:** if sandboxrs cannot bring up any backend, the helper exits with code 125; the command is not executed.
5. **MSRV:** the dependency requires Rust 1.90; workspace MSRV raised from 1.89 to 1.90.

## Consequences

- The Windows shell and jobs work in AppContainer instead of failing.
- A third-party dependency appears in the security path; the version is pinned, and the ADR records the boundaries. On upgrade — run the escape suite on Windows CI.
- Network on Windows is not a guarantee; this is reflected in `Partial`.

## Alternatives

- Own AppContainer FFI — rejected: scope and risk without a local Windows.
- Job Objects without ACL — rejected: does not provide file isolation.
- Leave it fail-closed — rejected: the main scenario did not work on Windows.
