# Vendored `@deepseek-ai/dsh-client-ui-connector-account`

- **Package:** `@deepseek-ai/dsh-client-ui-connector-account`
- **Version:** `0.2.3-alpha.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-connector-account-0.2.3-alpha.4.tgz` (sha256 `e928c2cd326c5dd16499c3bd8ba1a1ea1ed5987eaa2aeb9580ded6dcf43e9c56`)
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` (the official client-half bundle, source-map comment
  removed).
- **Why vendored:** one of the 24 official feature `ui-*` packages missing from
  the design-system core; vendored from the pinned reference
  (`reference-ui-packages.txt`, 0.2.3-alpha.4) so the shell can mount the complete
  official surface (FP-1, t2).
- **Runtime:** the bundle registers its module with the vendor loader
  (`window.__ModuleLoader__`). The shell mounts it through the official slot
  system; `scripts/vendor-ui-smoke.mjs` materializes the entry and checks its
  exports for every vendored package.
- **Locale:** the translation tables are embedded in `client.js`; the separate
  `locale/*.json` files in the tarball are host tooling and are not vendored.
