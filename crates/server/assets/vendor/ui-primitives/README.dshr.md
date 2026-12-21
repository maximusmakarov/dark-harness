# Vendored `@deepseek-ai/dsh-client-ui-primitives`

- **Package:** `@deepseek-ai/dsh-client-ui-primitives`
- **Version:** `0.3.0-rc.4` (the reference pin `deepseek-harness@22a53e1`)
- **Source:** npm tarball `dsh-client-ui-primitives-0.3.0-rc.4.tgz`
- **License:** MIT (see `LICENSE` in this directory)
- **Files:** `client.js` (the built client bundle; the unused `sourceMappingURL`
  comment was removed and the `FishLogo` block carries the DSHr branding override
  below), `assets/` (KaTeX fonts and logos referenced from the compiled styles),
  and `chunks/` (all 59 lazy Shiki grammar chunks served by
  `/v1/runtime/ui-primitives/client.<lang>.js`).
- **Why vendored:** the official package is public on npm under MIT and is
  built for the DSH module loader. It is the design-system source of truth, so
  C-full does not reverse-engineer the components.
- **Runtime:** `crates/server/assets/runtime/vendor-ui-loader.js` collects the
  module registrations from `client.js`, and `vendor-ui-activate.js`
  materializes the entry, installs its stylesheets, and publishes it as
  `@deepseek-ai/dsh-client-ui-primitives/vendor` in `window.__DSHR_MODULES__`
  (the default id stays on the hand-written shim until the conformance
  assertions are updated for the official DOM). The
  hand-written `primitives.js` remains as a fallback when activation fails.
- **Refresh (2026-12-21, t10 INT):** `client.js`, `chunks/` and `assets/` were
  refreshed from npm `@deepseek-ai/dsh-client-ui-primitives@0.3.0-rc.4`; the
  DSHr branding block was re-applied to the new bundle (same replacement of the
  `FISH_LOGO_VIEWBOX`/`FISH_LOGO_PATH`/`FishLogo` block, 44×44 gear + woven H).
- **DSHr branding override (2026-12-20):** `FishLogo` is the compact
  Rust-edition gear + woven H mark: a 44×44 optical-size glyph, 16-tooth
  `currentColor` cog and H bars with the `#D34516` crossbar. `FISH_LOGO_PATH`
  holds the cog outline, `FISH_LOGO_VIEWBOX` is 44×44, and the exported
  `FishLogo` name is kept for the vendor API. `client.js` checksum updated.
- **Update procedure:** download the tarball for the desired version, replace
  `client.js`/`assets`, keep `LICENSE`, strip `sourceMappingURL`, run the
  vendor smoke test, and re-run the conformance suite.
