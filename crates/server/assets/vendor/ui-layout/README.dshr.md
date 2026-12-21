# Vendored `@deepseek-ai/dsh-client-ui-layout`

- **Package:** `@deepseek-ai/dsh-client-ui-layout@0.3.0-rc.4` (MIT).
- **Files:** `client.js` (the official application frame; source-map comment removed).
- **Runtime:** materialized after ui-slots/ui-renderer; the `/next?demo=layout`
  prototype applies it through a Cordis context with the required
  `theme`/`locale`/`shortcuts` services.

- **Width persistence (upstream 0.3.0-rc.4, D0-I1-4):** column widths persist in
  `localStorage['dsh.layout.widths']` (sidebar clamped 264–420, default 280;
  rightbar clamped ≥300 and ≤70% of the viewport, the first 45% default is not
  persisted); a drag without movement does not write a width. The official
  0.3.0-rc.4 bundle carries this behaviour, so the temporary in-place patch of
  the 0.2.3-alpha.4 bundle was dropped in the 2026-12-21 refresh (t10): the
  vendored `client.js` is the upstream file with only the source-map comment
  removed. Verified by the e2e width-persist and no-op-drag checks.
