[Русский](052-plugin-route-auth.md) | English

# 052. Plugin route authentication as in the reference: auth policy and a per-frame capability

- **Status:** Accepted
- **Date:** 2026-12-14
- **Affects:** PLUGINS, SECURITY, TECH-DEBT, ADR-047

## Context

[ADR-047](047-plugin-route-auth.en.md) accepted plugin routes without
per-request authentication: the boundary was loopback and an `Origin` check.
A sandboxed plugin frame has an opaque origin (`Origin: null`), so that boundary
could not tell the frame from a sandboxed iframe of any website. The original
harness works differently: `WebServer` requires an authenticated Peer by default
(`auth: 'required'`), a route may declare `auth: 'anonymous'` or `auth: 'deny'`,
and the browser receives a signed cookie after exchanging the launch token. The
owner decided to bring dshr plugin routes to that model.

## Decision

1. **The route policy comes from registration.** The sidecar keeps the `auth`
   of `webServer.register`/`registerUpgrade`/`registerFallback`: `required`
   (the default), `anonymous` or `deny`. A function selector cannot cross the
   sidecar boundary and is treated as `required` (fail-closed). The policy is
   included in `__dshr_routes`; plugin status still lists only paths.
2. **The proxy checks auth after resolving the route.** `anonymous` passes
   without credentials; `deny` always gets 403; `required` accepts either the
   shell's normal credentials (bearer or cookie) or a frame-capability token.
   The `OPTIONS` preflight is handled before the check.
3. **Per-frame capability.** When a frame's host page is served, the server
   mints a random 30-day token bound to the plugin name and puts it into
   `__DSHR_FRAME__.routeToken` (not into the URL). The frame bridge adds it to
   same-origin `fetch`/`XMLHttpRequest` as the `x-dshr-frame-token` header and to
   same-origin `WebSocket`/`EventSource`/`sendBeacon` as the
   `__dshr_frame_token` query parameter. The proxy accepts the token only for
   this plugin's routes and strips the parameter before the sidecar; upgrade
   requests never receive browser `Authorization`/`Cookie`/`x-dshr-frame-token`
   headers. The token dies with the server process, like the reference launch
   token. Fetch inside a blob Worker created by the plugin is not wrapped — the
   plugin must use an anonymous route or forward the token itself.
4. **Request source.** A foreign origin still gets 403
   `cross-origin plugin request`; the loopback-only policy and
   `--allow-lan-plugin-routes` remain. An `Origin: null` request without a
   capability now gets 401.
5. **ADR-047** is kept as history and marked superseded.

## Consequences

- No web page can reach `required` plugin routes through a sandboxed iframe
  anymore: it needs the secret per-frame token, which only the server-issued
  host page gets.
- Real plugins that register routes without `auth` keep working: the bridge adds
  the capability to their same-origin requests automatically.
- Routes with `auth: 'anonymous'` remain available without a token (the plugin's
  choice), including from a sandboxed iframe of any web page (`Origin: null`):
  that is what `anonymous` means; do not put secrets there.
- A local process on the same machine without a bearer/cookie/token now gets 401
  instead of access based on loopback alone.
- The capability is bound to the plugin and lives until the server restarts or
  30 days pass; a reloaded frame gets a new token and the old one expires.
