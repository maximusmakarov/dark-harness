[Русский](011-desktop.md) | English

# 011. Desktop — Tauri on top of `dshr serve`

- **Status:** Accepted (implemented 13.11.2026)
- **Date:** 2026-11-12

## Context

DSH Desktop is a thin Electron host; we do not drag Chromium along.

## Decision

The Tauri shell launches `dshr serve` on loopback and loads the same Web UI; desktop adds no second protocol and exposes no native APIs to the page.

## Consequences

Small size and a single protocol; dependence on the system webview and OS differences. The shell lives in `crates/desktop`, a loopback server with a random port and token, token in URL → `localStorage`; `--check` verifies startup without a window. Tray/auto-update/bundle are the next slice.

## Alternatives

- Keep as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
