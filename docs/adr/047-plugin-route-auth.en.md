[Русский](047-plugin-route-auth.md) | English

# 047. Authenticating plugin host routes: the loopback+origin boundary

- **Status:** Superseded by [052](052-plugin-route-auth.en.md)
- **Date:** 2026-12-08
- **Affects:** ARCHITECTURE (C1), PLUGINS, TECH-DEBT, ADR-040 §C1

## Context

The plugin client half lives in a sandboxed iframe without
`allow-same-origin`: it has an opaque origin, it cannot read cookies or add
`Authorization` to `fetch`. At the same time, the plugin host half registers
HTTP routes (`webServer.register`) that the browser half calls directly. The
dshr proxy (`plugin_http_proxy`) already checks:

- `Origin: null` (sandboxed frame) or the page's loopback origin;
- the server's loopback bind, otherwise an explicit `--allow-lan-plugin-routes` is required;
- exact/prefix allowlist and the same sidecar token on upstream.

Question: whether to add per-request authentication (capability token) to these
routes.

## Decision

Do not add it. The adopted boundary:

1. Routes are available only on a loopback bind; LAN exposure is an explicit opt-in, and in this mode routes remain without user-auth (as in the reference).
2. The request must come from an opaque origin (a frame) or from a loopback page; a cross-origin page is rejected.
3. The upstream request carries `x-dshr-sidecar-token`, so the sidecar cannot be reached directly.
4. The risk is limited to local processes/tabs on the same machine; for personal use this is acceptable.

A per-frame capability token was not chosen: plugins call `fetch` without a wrapper, so the token would have to be passed in the URL (leak into logs/Referer) or `window.fetch` would have to be patched in the frame (breaks third-party halves and does not cover native fetch).

## Consequences

- The origin check allows `Origin: null` (sandboxed plugin frames), so any web page can open an opaque-origin sandboxed iframe/WebSocket and reach these routes. The boundary is loopback plus the absence of user-auth secrets on the routes, not isolation from local tabs.
- `--allow-lan-plugin-routes` is a consciously insecure mode; documented.
- If external distribution or a multi-user server appears, a separate design is needed (per-frame token via URL + allowlist, or a separate auth-proxy) — that is a new ADR, not "forgotten work".
- In TECH-DEBT the "no authentication" row is reworded as an accepted boundary, not a P2 defect.
