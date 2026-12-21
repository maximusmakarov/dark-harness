# Vendored `@deepseek-ai/dsh-client-ui-subagent`

- **Package:** `@deepseek-ai/dsh-client-ui-subagent`
- **Version:** `0.3.0-rc.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-subagent-0.3.0-rc.4.tgz` (sha256 `449995390000d693567b95ff3a2e2077be2fb067e65c2c4a993ae1782de2debf`)
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` (the official client-half bundle, source-map comment
  removed).
- **Why vendored:** one of the 24 official feature `ui-*` packages missing from
  the design-system core; vendored from the pinned reference
  (`reference-ui-packages.txt`, 0.3.0-rc.4) so the shell can mount the complete
  official surface (FP-1, t2).
- **Runtime:** the bundle registers its module with the vendor loader
  (`window.__ModuleLoader__`). The shell mounts it through the official slot
  system; `scripts/vendor-ui-smoke.mjs` materializes the entry and checks its
  exports for every vendored package.
- **Locale:** the translation tables are embedded in `client.js`; the separate
  `locale/*.json` files in the tarball are host tooling and are not vendored.
