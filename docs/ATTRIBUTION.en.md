[Русский](ATTRIBUTION.md) | English

# Attribution and project origin

**Dark Harness** is an independent Rust implementation of the DeepSeek Harness concept. The project historically grew as an idea-level clone and a clean-room reinterpretation of DeepSeek Harness: it is inspired by its architecture, user scenarios and public plugin contracts, but it is not a fork of the DSH source code and contains no copied DeepSeek Harness code.

The exception is the explicitly listed vendored UI and design-system components in [THIRD_PARTY_NOTICES](../THIRD_PARTY_NOTICES.en.md) (React, the official design system and the Cordis bundle), used under their MIT/BSD licenses; notices and license texts are kept next to the files.

The names **DeepSeek Harness** and **DeepSeek** belong to their owners. Dark Harness is not affiliated with or endorsed by DeepSeek; the name is used only to indicate the origin of the idea and compatibility.

The public product name is **Dark Harness** and the repository is `https://github.com/maximusmakarov/dark-harness`. The technical identifiers `dshr`, `dshr-*` crates, `DSHR_*` variables and the `~/.dshr` directory remain historical for backward compatibility.

The official DSH 0.3.0-rc.4 Settings shell is copied unmodified from the npm package `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4` (MIT; repository `deepseek-ai/deepseek-harness`, tag `dsh-v0.3.0-rc.4`, commit `22a53e17f6b4c38096bfa655da76c46f2f9887b3`, path `packages/client/ui-settings-general`) and lives in `crates/server/assets/vendor/ui-settings-general/` with its license. Dark Harness-specific Settings pages (`crates/server/assets/next/settings-panels.js`) are original code contributed through the same official slot ledger, not a copy of upstream packages.
