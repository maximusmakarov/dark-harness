# Vendored `@deepseek-ai/dsh-client-ui-brand-official`

- **Package:** `@deepseek-ai/dsh-client-ui-brand-official`
- **Version:** `0.2.3-alpha.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-brand-official-0.2.3-alpha.4.tgz` (sha256 `47b2a4e06f4558d5ccf65633d4b87bb51b654ed7d7fcc5643d67855d1fd77f51`)
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` (the official client-half bundle, source-map comment
  removed) and ``assets/breach-atlas-43c5305a3d4d.webp`.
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
