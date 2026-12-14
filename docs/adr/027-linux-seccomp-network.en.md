[Русский](027-linux-seccomp-network.md) | English

# 027. Linux seccomp: network isolation

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

Landlock ABI V1 restricts only filesystem effects; `network: deny` on Linux was effectively
inactive. For shell/jobs, a barrier on network syscalls is needed that does not break
the filesystem sandbox.

## Decision

1. **seccomp-bpf via `seccompiler`.** In the Linux helper, after Landlock, a filter is installed:
   the listed network syscalls return `EPERM`, all others are allowed.
2. **List:** `socket`, `socketpair`, `connect`, `bind`, `listen`, `accept`, `accept4`, `sendto`, `recvfrom`, `sendmsg`, `recvmsg`, `sendmmsg`, `recvmmsg`, `getsockname`, `getpeername`, `setsockopt`, `getsockopt`, `shutdown`; also `io_uring_setup`, `io_uring_enter`, `io_uring_register` — io_uring can issue socket/connect operations through SQEs and bypass the network syscall filter.
3. **Order:** Landlock → seccomp → `exec`. `PR_SET_NO_NEW_PRIVS` is set by `seccompiler`.
4. **Enforcement:** Linux is now `Full` (FS + network when `deny`); Windows remains `Partial` (AppContainer without a network guarantee).
5. **Boundaries:** Unix sockets are blocked too (`socketpair`); network guarantees do not extend to Windows.

## Consequences

- `network: deny` actually forbids the network in the Linux shell; a test calls `socket()` and checks for `EPERM`.
- Some programs using Unix sockets may break — this is deliberate strictness.
- seccomp is not a complete syscall filter; it closes the network vector.

## Alternatives

- Landlock ABI V4 network — deferred: covers only TCP bind/connect, not UDP/DNS.
- A complete syscall allowlist — deferred: high risk of breaking the shell.
- `bwrap` — rejected: an external dependency.
