# Vendored `@deepseek-ai/dsh-client-ui-agent-preset`

- **Package:** `@deepseek-ai/dsh-client-ui-agent-preset`
- **Version:** `0.2.3-alpha.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-agent-preset-0.2.3-alpha.4.tgz` (sha256 `56f18f029e200fb3ed9362e6078751660d643c1b92ae456c3cca743f70b45044`)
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
