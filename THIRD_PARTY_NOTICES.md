Русский | [English](THIRD_PARTY_NOTICES.en.md)

# Third-party notices

This product includes software from the DeepSeek Harness client design system
and its runtime dependencies. Each vendored package keeps its upstream MIT
license next to the files; the full texts are under
`crates/server/assets/vendor/*/LICENSE` and
`crates/server/assets/vendor/cordis/LICENSE*`.

| Component | Version | License | Location |
|---|---|---|---|
| `@deepseek-ai/dsh-client-ui-primitives` | 0.2.3-alpha.4 | MIT | `crates/server/assets/vendor/ui-primitives` |
| `@deepseek-ai/dsh-client-ui-react` (React 19 + ReactDOM + jsx-runtime + `@tanstack/react-virtual`) | 0.2.3-alpha.4 | MIT | `crates/server/assets/vendor/ui-react` |
| `@deepseek-ai/dsh-client-ui-theme` (styles) | 0.2.3-alpha.4 | MIT | `crates/server/assets/vendor/ui-theme` |
| `@deepseek-ai/dsh-client-ui-slots` | 0.2.3-alpha.4 | MIT | `crates/server/assets/vendor/ui-slots` |
| `@deepseek-ai/dsh-client-ui-renderer` | 0.2.3-alpha.4 | MIT | `crates/server/assets/vendor/ui-renderer` |
| `@deepseek-ai/dsh-client-ui-layout` | 0.2.3-alpha.4 | MIT | `crates/server/assets/vendor/ui-layout` |
| `@deepseek-ai/cordis` | 4.2.0-alpha.3 | MIT | `crates/server/assets/vendor/cordis` |
| `@deepseek-ai/cosmokit` (bundled into the Cordis browser build) | 1.10.0 | MIT | `crates/server/assets/vendor/cordis` |
| KaTeX (fonts only) | — | MIT | `crates/server/assets/vendor/ui-primitives/assets/vendor/katex` |
| Shiki and grammar chunks | — | MIT | `crates/server/assets/vendor/ui-primitives/chunks` |

React and ReactDOM are distributed inside `@deepseek-ai/dsh-client-ui-react`;
their MIT license is covered by that package's `LICENSE`. No upstream code is
relicensed; modifications are limited to removing source-map comments and, for
Cordis, producing a browser bundle.
