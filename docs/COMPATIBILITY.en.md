[Русский](COMPATIBILITY.md) | English

# Compatibility with DSH

Feature matrix of the current `dshr` slice (0.2.1) against DSH Desktop/CLI.
This is the single feature-status sheet; tech debt and accepted boundaries are in
[docs/TECH-DEBT.md](TECH-DEBT.en.md), parity in [docs/PARITY.md](PARITY.en.md),
plugin details in [docs/PLUGINS.md](PLUGINS.en.md).

| Area | dshr | Status |
|---|---|---|
| TUI | ratatui, streaming, tool cards, approvals | ✅ |
| Headless | `dshr run`, JSON output, cassettes | ✅ |
| HTTP/SSE + Web UI | axum, bearer, approvals, JSON-RPC, rate-limit, Leptos CSR | ✅ |
| Rust SDK | typed HTTP/SSE client | ✅ |
| ACP v1 | initialize/new/load/resume/close/prompt/cancel, permissions, fs, terminal, image/audio/resource, HTTP/stdio MCP | ✅ |
| Sessions | JSONL, resume, fork/rewind/title/search, LLM titles, FTS5, DSH v4 import | ✅ |
| Prompt/AGENTS/skills/compaction | deterministic, discovery, compaction | ✅ |
| Tools | read/write/edit/apply_patch/glob/grep/bash/todo/ask_user/present | ✅ |
| MCP | stdio/HTTP tools/resources/prompts/sampling (GET-SSE), elicitation in stdio and HTTP | ✅ |
| Web | `web_fetch` SSRF, Brave search | ✅ |
| Jobs | background, output, kill | ✅ |
| Subagents/workflows/teams | spawn, DAG, durable board | ✅ |
| Schedules | cron, run-due, daemon, lock | ✅ |
| LSP | hover/definition/references/diagnostics | ✅ |
| Office | docx/xlsx/pptx read/create | ✅ |
| CUA/browser | Chrome navigate/screenshot/click/type/eval | ✅ |
| WASM plugins | wasmi core + wasmtime component/WIT, fuel, 64 MiB, sha256, Ed25519 when signature policy | ✅ |
| npm/Cordis plugins | sidecar (system Node or runtime pack), host half, client half in sandboxed iframe; official design-system and React 19.3.1 vendored; conformance n=11 | ⚠️ partial |
| Host HTTP plugin routes | exact/prefix/fallback/upgrade; reference auth policy (`required`/`anonymous`/`deny`) + per-frame capability (ADR-052) | ✅ |
| OTel | OTLP/HTTP traces and metrics, GenAI semconv | ✅ |
| Sandbox | macOS Seatbelt; Linux Landlock ABI v3 + seccomp, fail-closed without ABI v3 | ✅ |
| Windows sandbox | fail-closed by default; AppContainer opt-in (`DSHR_WINDOWS_SANDBOX`), CI step blocking | ⚠️ opt-in |
| Desktop | Tauri v2 (loopback `dshr serve`) + PWA; macOS `.app`/DMG, Linux tar+deb, Windows zip + NSIS installer | ✅ |
| Distributions | archives for 5 targets, SHA256SUMS, optional Ed25519 signature, provenance, binary formula, bottles in GHCR + `homebrew-dshr` tap | ⚠️ signing/notarization is owner's decision (personal use) |
| Windows installer | the NSIS per-user `dshr-<version>-setup.exe` ships in the release; a silent install/uninstall is verified in CI; no Authenticode signature | ✅ |
| i18n | TUI/CLI ru/en; web UI — Models section and part of the shell; the rest in English | ⚠️ partial |
| MCP OAuth | client-credentials + token refresh | ✅ |

Legend: ✅ available, ⚠️ available with boundaries/partial, ❌ absent or not shipped.

Known boundaries of 0.2.0: Cordis client plugin compatibility is incomplete
(C-full deferred), some host services are missing; plugin routes without
authentication; MCP/sidecar are not sandboxed; npm lifecycle scripts of plugins are not
silenced; sandbox read-scope is the entire disk; `--allow-unsafe-eval` weakens the CSP
of opt-in frames; Windows AppContainer opt-in; large trees on Windows require
`dshr sandbox create`. Details — [LIMITATIONS](LIMITATIONS.en.md) and
[TECH-DEBT](TECH-DEBT.en.md).
