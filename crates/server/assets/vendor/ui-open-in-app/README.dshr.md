# Vendored `@deepseek-ai/dsh-client-ui-open-in-app`

- **Package:** `@deepseek-ai/dsh-client-ui-open-in-app`
- **Version:** `0.2.3-alpha.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-open-in-app-0.2.3-alpha.4.tgz` (sha256 `9984b040c4b42cf1fc1b9285695edfb45ad2e1dd484ba8eaf524715ef982131e`)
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
