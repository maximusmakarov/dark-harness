[Русский](018-sandbox-plugins.md) | English

# 018. Sandbox and plugins: M5 boundaries

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

M5 must constrain processes and provide extensibility. Full parity (Seatbelt + Landlock + seccomp + ACL, WASM components, hot reload) is several weeks; we need to define a deliverable slice.

## Decision

1. **Sandbox policy** (`dshr-sandbox`): `read-only`, `workspace-write`, `danger-full-access`; network denied by default; the policy applies to `bash` and background jobs.
2. **macOS Seatbelt** is fully implemented: the profile is generated from the policy, writes are allowed only in workspace/temp, network is denied. An escape test checks writes outside the workspace.
3. **Linux/Windows** still use `UnsupportedBackend`: in confined mode the command does not run (fail-closed) rather than degrading to unrestricted. Landlock/seccomp/ACL are the next slice.
4. **Plugins** in M5 mean managing MCP connectors: `dshr plugin add/list/remove` writes `mcp.servers` to the user config; profile/layer composition already exists.
5. **WASM/sidecar/hot reload/capability audit** are deferred: they need a separate ABI and trust model; MCP covers most external tools.

## Consequences

- On macOS the sandbox really constrains shell; on other OSes it is an honest refusal instead of false security.
- The plugin ecosystem is still limited to MCP; the WASM tier is not claimed as ready.
- `--danger` is the only way to bypass confinement; it is an explicit user action.

## Alternatives

- Landlock/seccomp/ACL right away — deferred: different kernels and CI runners, high risk of false failures.
- WASM on wasmtime with the component model — deferred: a heavy dependency and a separate ABI.
- Not doing the sandbox until T3 — rejected: the agent already has shell access.
