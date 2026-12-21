# Vendored `@deepseek-ai/cordis` browser bundle

- **Package:** `@deepseek-ai/cordis@4.2.1` (MIT) + `@deepseek-ai/cosmokit@1.10.1` (MIT).
- **Files:** `cordis.js` — esbuild IIFE bundle that publishes the package
  exports as `window.__DSHR_MODULES__["@deepseek-ai/cordis"]`.
- **Why:** the official `ui-renderer`/feature packages require the real Cordis
  context; the dshr bridge only had a simplified facade.

- **Refresh (2026-12-21, t10 INT):** rebuilt from the npm tarballs
  `@deepseek-ai/cordis@4.2.1` (sha256 `45b08bbc4ecdc78a7b78260dbedefd1c82d338720fb64eef9db2502fd07060ec` — see
  `decisions.json`) and `@deepseek-ai/cosmokit@1.10.1` with esbuild (`--bundle
  --format=iife`, CJS entry assigning `window.__DSHR_MODULES__["@deepseek-ai/cordis"]`).
  The exported names are unchanged (26). The previous bundle was 4.2.0-alpha.3.
