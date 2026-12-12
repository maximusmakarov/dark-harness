# Vendored `@deepseek-ai/dsh-client-ui-theme` styles

- **Package:** `@deepseek-ai/dsh-client-ui-theme@0.2.3-alpha.4` (source pin)
- **License:** MIT (see `LICENSE`)
- **Files:** `styles/design-platform.css` and `styles/base.css` from
  `packages/client/ui-theme/src/styles` at the reference commit.
- **Why:** plugin frames now carry the official `--dsw-*` tokens instead of the
  earlier hand-ported copy; the Leptos shell keeps its own tokens.css.
- **Runtime:** the server concatenates the two stylesheets into
  `PageRuntime.tokens`, which the host page inlines.
