[Русский](003-ui-stack.md) | English

# 003. TUI now, Web on Leptos, Tauri later

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

Three surfaces are needed without duplicating logic and without Electron.

## Decision

TUI on ratatui in T1; HTTP/WS API on axum; Web UI on Leptos in T2; desktop — a thin Tauri shell over `dshr serve` in T3.

## Consequences

Mono-Rust and shared types; fewer ready-made UI components, and Leptos maturity is tested in M6.

## Alternatives

- Keep it like DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
