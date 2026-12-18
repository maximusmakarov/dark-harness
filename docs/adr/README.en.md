[Русский](README.md) | English

# Architecture Decision Records

Decisions that affect more than one crate or a public contract. New ADRs are added here and to the table below.

| ADR | Decision | Status |
|---|---|---|
| [001](001-session-format.en.md) | Own session format | Accepted |
| [002](002-plugin-abi.en.md) | Plugin ABI: WASM + sidecar | Accepted, refined by [013](013-cordis-compat.en.md) |
| [003](003-ui-stack.en.md) | TUI now, Web on Leptos, Tauri later | Accepted |
| [004](004-storage.en.md) | JSONL is truth, SQLite is the index | Accepted |
| [005](005-concurrency.en.md) | tokio + mpsc journal actor | Accepted |
| [006](006-schemas.en.md) | schemars + jsonschema | Accepted |
| [007](007-naming-license.en.md) | Name and license | Accepted |
| [008](008-token-meter.en.md) | Token counter | Accepted |
| [009](009-sandbox-scope.en.md) | Network and exec in the sandbox policy | Accepted |
| [010](010-deepseek-wire.en.md) | DeepSeek official — Anthropic Messages | Accepted |
| [011](011-desktop.en.md) | Desktop — Tauri over `dshr serve` | Accepted (implemented) |
| [012](012-yaml-parser.en.md) | YAML parser: serde-saphyr | Accepted |
| [013](013-cordis-compat.en.md) | Compatibility with npm/Cordis plugins alongside WASM | Accepted |
| [014](014-tool-approvals.en.md) | Tools, approvals and the agent loop | Accepted |
| [015](015-context-management.en.md) | Prompt, AGENTS.md, skills and compaction | Accepted |
| [016](016-search-backend.en.md) | Search: scan now, index by gate | Accepted |
| [017](017-external-tools.en.md) | MCP, web, jobs and subagents: M4 boundaries | Accepted |
| [018](018-sandbox-plugins.en.md) | Sandbox and plugins: M5 boundaries | Accepted |
| [019](019-server-ui.en.md) | Server, Web UI and SDK: M6 boundaries | Accepted |
| [020](020-workflows-worktrees.en.md) | Workflows and worktrees: first M7 slice | Accepted |
| [021](021-agent-teams.en.md) | Agent teams: board, ownership, dependencies | Accepted |
| [022](022-schedules.en.md) | Schedules: durable cron and autonomous runs | Accepted |
| [023](023-lsp.en.md) | LSP: minimal client and tools | Accepted |
| [024](024-linux-landlock.en.md) | Linux Landlock: helper and isolation boundaries | Accepted |
| [025](025-guardrails.en.md) | Tree budget, tool allowlist, scheduler lock | Accepted |
| [026](026-windows-appcontainer.en.md) | Windows AppContainer via helper | Accepted |
| [027](027-linux-seccomp-network.en.md) | Linux seccomp: network isolation | Accepted |
| [028](028-mcp-http-resources.en.md) | MCP: HTTP transport and resources | Accepted |
| [029](029-durable-teams-retries.en.md) | Durable teams and workflow retries | Accepted |
| [030](030-office.en.md) | Office: docx, xlsx, pptx | Accepted |
| [031](031-browser-cua.en.md) | Browser/CUA: headless Chrome | Accepted |
| [032](032-wasm-plugins.en.md) | WASM plugins: wasmi and JSON ABI | Accepted |
| [033](033-opentelemetry.en.md) | OpenTelemetry: OTLP/HTTP traces | Accepted |
| [034](034-acp.en.md) | ACP v1 server | Accepted |
| [035](035-tui-i18n.en.md) | TUI i18n ru/en | Accepted |
| [036](036-pwa-desktop.en.md) | Desktop via PWA, Tauri deferred | Accepted |
| [037](037-http-rate-limit.en.md) | HTTP rate limit per token | Accepted |
| [038](038-rust-sdk.en.md) | Typed Rust HTTP/SSE SDK | Accepted |
| [039](039-release-artifacts.en.md) | Releases: archives, SHA256SUMS, Ed25519 signature, provenance | Accepted |
| [040](040-react-client-half.en.md) | React compatibility for the client half: plugin-shipped runtime and path B → C | Proposed (C-lite/C1/C1.1/C2 implemented) |
| [041](041-c-full-decision.en.md) | C-full: decision on full React compatibility (deferred, targeted increments) | Superseded by 042 (C-full — separate phase) |
| [042](042-c-full-phase.en.md) | C-full as a separate phase: core renderer semantics, mounted session model, host services | Accepted; phase closed 16.11.2026 |
| [043](043-reasoning-effort-wire.en.md) | Reasoning effort on the wire: connection config, not request | Accepted |
| [044](044-live-provider-reload.en.md) | Live provider reload without restart | Accepted |
| [045](045-journal-group-commit.en.md) | Session journal group commit | Accepted |
| [046](046-auto-review.en.md) | Auto review: reviewer instead of a human at the `auto_review` level | Accepted |
| [047](047-plugin-route-auth.en.md) | Plugin host routes: loopback+origin boundary instead of per-request auth | Superseded by 052 |
| [048](048-server-executed-queue.en.md) | Persisted follow-up queue executed by the server via self-POST | Accepted |
| [049](049-slot-store-persistence.en.md) | `persist` slot-store is stored in the shell's page storage, not in the frame | Accepted |
| [050](050-plugin-skill-providers.en.md) | Plugin skill providers via the sidecar control tool | Accepted |
| [051](051-formal-verification.en.md) | Formal verification: TLA+ for protocols, Anneal for the pure approvals kernel | Accepted |
| [052](052-plugin-route-auth.en.md) | Plugin route authentication as in the reference: auth policy and a per-frame capability | Accepted |
| [053](053-doctor-readiness.en.md) | `dshr doctor` readiness: `ready`, `validated` and exit codes (D-7) | Accepted |
| [054](054-full-access-ack.en.md) | Full access: server-side ack, audit and visible dangerous modes (D-4) | Accepted |

Template: [000-template.md](000-template.en.md).
