# Vendored `@deepseek-ai/cordis` browser bundle

- **Package:** `@deepseek-ai/cordis@4.2.0-alpha.3` (MIT) + `@deepseek-ai/cosmokit` (MIT).
- **Files:** `cordis.js` — esbuild IIFE bundle that publishes the package
  exports as `window.__DSHR_MODULES__["@deepseek-ai/cordis"]`.
- **Why:** the official `ui-renderer`/feature packages require the real Cordis
  context; the dshr bridge only had a simplified facade.
