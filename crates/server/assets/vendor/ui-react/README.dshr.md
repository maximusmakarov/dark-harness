# Vendored `@deepseek-ai/dsh-client-ui-react`

- **Package:** `@deepseek-ai/dsh-client-ui-react`
- **Version:** `0.2.3-alpha.4` (the reference pin)
- **Source:** npm tarball `dsh-client-ui-react-0.2.3-alpha.4.tgz`
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` and its `client.*.js` chunks (React 19, ReactDOM,
  jsx-runtime, react-dom/client and `@tanstack/react-virtual`); source-map
  comments removed.
- **Why vendored:** DSH Desktop uses React 19 and this package is the official
  immediate-tier runtime that provides the shared module ids. The bridge loads
  it before the official primitives so the design system runs on the same
  React version.
- **Runtime:** the vendor loader collects the registrations; the activation
  materializes the entry, resolves its `provides` map into
  `window.__DSHR_MODULES__`, and sets `window.React`/`window.ReactDOM` for
  legacy bundles.
