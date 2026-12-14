[Русский](032-wasm-plugins.md) | English

# 032. WASM plugins: wasmi and JSON ABI

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

We need a safe plugin tier without Node/WASI. The full component model/WIT on wasmtime is a heavy dependency and a separate toolchain; isolated compute tools are enough for M7.

## Decision

1. **Backends:** wasmi 2.0 for legacy core modules (pure Rust, fuel metering) and wasmtime 50 for the component model/WIT.
2. **ABI:** legacy `dshr.wasm.v1` (`list_tools() -> i64`, `call_tool(i32,i32) -> i64`, optional `alloc`, `ptr<<32|len`) and `dshr:plugin@1.0.0` (WIT: `list-tools`/`call-tool` with strings).
3. **Isolation:** core modules have no host imports; components get an empty WASI context (no preopens/args/env/network), fuel and a memory limit.
4. **Manifest** `*.yaml` with `name`, `wasm`, `enabled`; directories `~/.dshr/plugins` and `.dshr/plugins`.
5. **Sidecar** is MCP: `plugin add --command/--url`, no separate protocol.
6. **Boundaries:** fuel 10M, memory cap 64 MiB, instantiation per call, manifest `sha256`; Ed25519 signature (`dshr-wasm`, trust keys in `plugins.trusted_keys`); no hot reload.

## Consequences

- Plugins do not require wasmtime/WASI and work on all target OSes.
- No state between calls; stateful plugins need a sidecar.
- Hot reload and capability grants are deferred.
- Signatures do not solve key revocation and trust in the plugin source — that is the next layer.

## Alternatives

- wasmtime + WIT — deferred: size and toolchain.
- Full WASI — rejected: gives file/network access without a capability model.
- Separate sidecar protocol — rejected: MCP already covers it.
