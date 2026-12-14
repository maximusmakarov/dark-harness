[Русский](002-plugin-abi.md) | English

# 002. Plugin ABI: WASM + sidecar

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

Cordis plugins are TS in a shared process; Rust needs a safe and portable ABI.

## Decision

WASM components (wasmtime, WIT) with capability grants; sidecar over JSON-RPC for languages outside WASM; MCP for external servers. We do not use `libloading`.

## Consequences

Isolation, limits, language neutrality; the WASM tier itself does not give compatibility with npm/Cordis — a separate Cordis runtime provides it ([ADR-013](013-cordis-compat.en.md)).

> **Clarification (2026-11-12, per [ARCHITECTURE §13.4](../ARCHITECTURE.en.md#134-neighboring-projects-what-we-borrow)):** from production practice we adopt: a single dispatcher host import `call(op, payload)` instead of a set of imports; a grant cache with audit for all plugins, including built-in ones; `api_version` in the manifest, a compatibility matrix and an SDK crate with semver; a swappable runtime backend (wasmtime by default, wasmi as an option); `oci://` artifact addressing. Not adopted: env inheritance in WASI, protobuf over pipes, loading only at startup, distribution via Git and a custom ABI with trampolines. Adapters for third-party ABIs (proxy-wasm / http-wasm / Extism) — through the `host_api` seam, decision deferred until demand arises.

## Alternatives

- Keep it as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
