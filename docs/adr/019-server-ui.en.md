[Русский](019-server-ui.md) | English

# 019. Server, Web UI, and SDK: M6 boundaries

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

M6 must provide remote access to the agent and a browser interface. The full set (WS, OpenAPI, Leptos, SDKs in several languages, cargo-dist) is a separate frontend/release project.

## Decision

1. **HTTP/SSE on axum.** REST for sessions and turns, SSE for events (`text`, `tool_*`, `approval`, `done`, `error`). No WebSocket is added: SSE covers the one-way stream, while actions go through regular POST requests.
2. **Authentication** — bearer token; for `EventSource`, `?token=` is allowed because the browser API does not let you set a header.
3. **Approvals via API:** the turn pauses on a `oneshot`, the server emits an `approval` event with an id, `POST .../approvals/{id}` allows or denies.
4. **Web UI — built-in vanilla JS** with no build step: sessions, chat, streaming, tool cards, approvals. The Leptos version is deferred: for M6 a working e2e loop matters more than the stack.
5. **SDK** — a JSON-RPC subset (`session.list/get/create`) on `/v1/rpc`; full clients and the remaining methods are deferred.
6. **Packaging** — Dockerfile; cargo-dist/brew and signing are deferred.

## Consequences

- A single binary serves the API and the UI; CORS is open for local development.
- No rate-limit and no OpenAPI contract — that is the next slice.
- Browser e2e (Playwright) is not part of CI; HTTP/SSE are checked by integration tests.

## Alternatives

- WebSocket — deferred: SSE + POST is simpler and sufficient.
- Leptos right away — was deferred; on 13.11.2026 Leptos CSR was implemented (`crates/web`).
- SDK in Python/TS in M6 — deferred: a stable HTTP contract first.
