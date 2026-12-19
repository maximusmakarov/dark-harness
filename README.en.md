English | [Русский](README.md)

# Dark Harness — an independent Rust implementation of the DeepSeek Harness concept

**Current status — [docs/STATUS.en.md](docs/STATUS.en.md).** Version 0.3.0:
functional parity with DSH 0.2.2-rc.3 is closed, native B8 and the interactive
macOS GUI passed on 2026-12-19, and the latest confirmed CI main run is green.

Dark Harness is a local agent-coding harness written in Rust. It is not a model:
a provider is external (DeepSeek API, an OpenAI-compatible endpoint, or local
inference). The binary is `dshr`; historical identifiers `dshr-*`, `DSHR_*` and
`~/.dshr` are preserved. It is an independent implementation of the DeepSeek
Harness concept, not a port — see [IMPROVEMENTS](docs/IMPROVEMENTS.en.md) and
[ATTRIBUTION](docs/ATTRIBUTION.en.md).

## Capabilities

- Agent turn/step loop, approvals, subagents and a shared token budget.
- Session log: resume, fork, rewind, search, export and compaction.
- Tools: files, shell, web, MCP, LSP, Office, browser/CUA, worktrees.
- Sandbox: macOS Seatbelt, Linux Landlock + seccomp, Windows AppContainer.
- Cordis sidecar, WASM plugins, npm resolver, official bundles and market.
- Workflows, agent teams, durable schedules, HTTP/SSE API, ACP v1, SDK.
- TUI/CLI, Web UI with the official React shell, and a Tauri desktop shell.
- Bilingual ru/en UI; documentation is paired `*.md` and `*.en.md`.

## Quick start

```sh
cargo build
./target/debug/dshr --version
./target/debug/dshr doctor

# live run: needs DSH_DEEPSEEK_TOKEN or DEEPSEEK_API_KEY
./target/debug/dshr run "Explain the repository layout"

./target/debug/dshr tui
./target/debug/dshr serve --port 55678
```

Install and build — [docs/INSTALL.en.md](docs/INSTALL.en.md) and
[docs/DEVELOPMENT.en.md](docs/DEVELOPMENT.en.md). Desktop:
[docs/DESKTOP.en.md](docs/DESKTOP.en.md), Windows: [docs/WINDOWS.en.md](docs/WINDOWS.en.md).

## Documentation

- [docs/STATUS.en.md](docs/STATUS.en.md) — current status and latest evidence.
- [docs/LIMITATIONS.en.md](docs/LIMITATIONS.en.md) — applicability boundaries and risks.
- [docs/COMPATIBILITY-GAPS.en.md](docs/COMPATIBILITY-GAPS.en.md) — parity gaps and evidence.
- [docs/TECH-DEBT.en.md](docs/TECH-DEBT.en.md) — open boundaries and owner decisions.
- [docs/reports/](docs/reports/) — acceptance reports; [docs/adr/](docs/adr/README.en.md) — ADRs.
- [docs/history/README.en.md](docs/history/README.en.md) — archived plans, rounds and old reviews.
- [CHANGELOG.en.md](CHANGELOG.en.md) — changes by version.
- [SECURITY.en.md](SECURITY.en.md), [CONTRIBUTING.en.md](CONTRIBUTING.en.md), [LICENSE](LICENSE).

## Verification

`cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`
and the Python gates from [DEVELOPMENT.en.md](docs/DEVELOPMENT.en.md); the CI
matrix is in [.github/workflows/ci.yml](.github/workflows/ci.yml). The latest
acceptance reports are in [docs/reports/](docs/reports/); for history see
[CHANGELOG.en.md](CHANGELOG.en.md).

## Origin and license

The project grew as an independent rethinking of DeepSeek Harness; details —
[ATTRIBUTION](docs/ATTRIBUTION.en.md). Code is distributed under [MIT](LICENSE);
third-party licenses — [THIRD_PARTY_NOTICES.en.md](THIRD_PARTY_NOTICES.en.md).
