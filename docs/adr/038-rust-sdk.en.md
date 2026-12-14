[Русский](038-rust-sdk.md) | English

# 038. Typed Rust HTTP/SSE SDK

- **Status:** Accepted
- **Date:** 2026-11-13

## Decision

The `dshr-sdk` crate with `Client`: health, sessions, turn, cancel, approve and the SSE event stream. Errors are typed (`SdkError`), HTTP timeout 30 s. The test starts a real `dshr-server` with a mock provider.

## Boundaries

HTTP/SSE API only; the JSON-RPC SDK and the Leptos UI are not included.
