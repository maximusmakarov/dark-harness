# Vendored `@deepseek-ai/dsh-client-ui-tool`

- **Package:** `@deepseek-ai/dsh-client-ui-tool`
- **Version:** `0.3.0-rc.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-tool-0.3.0-rc.4.tgz`
  (sha256 `4553824344bc332a0838fdd9d8383d2bbf098cc5798adf1bf5239a10dd1447c2`)
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` (the official client-half bundle, source-map comment
  removed).
- **Why vendored:** the official `ui-chat` emits keyed `tool-call` chat nodes;
  this package registers their call-tree renderer and the per-tool `toolview`
  rows. Without it every tool step falls back to the generic unknown-surface
  dump ("Unknown surface event: tool-call").
- **Runtime:** the bundle registers its module with the vendor loader
  (`window.__ModuleLoader__`). The shell mounts it through the official slot
  system; `scripts/vendor-ui-smoke.mjs` materializes the entry and checks its
  exports for every vendored package.
- **Locale:** translation keys live in the shared `conversation` namespace
  provided by `ui-conversation`; `client.js` has no separate translation table.
