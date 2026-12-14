[Русский](036-pwa-desktop.md) | English

# 036. Desktop via PWA, Tauri deferred

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

DSH Desktop is an Electron app. dshr needs a desktop scenario, but Tauri requires a separate GUI project and a system WebKit that headless CI does not have.

## Decision

1. The Web UI gets a **PWA manifest** and icons, `display: standalone`.
2. Installation is from the browser over `dshr serve`; there is no separate binary.
3. **Tauri** is not added to the workspace or CI; it is deferred until a GUI pipeline exists.

## Consequences

- The desktop scenario is available without Electron/Tauri.
- There is no offline mode, autostart or native menus.
- The PWA uses the same token/API as the Web UI.

## Alternatives

- Tauri — deferred: a separate project, WebKit in Linux CI.
- Electron — rejected: contradicts the goal of a lightweight Rust binary.
