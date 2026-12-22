[Русский](COMPATIBILITY.md) | English

> **Updated 2026-12-21 (t10 INT):** the vendor inventory is refreshed to 0.3.0-rc.4
> (74 reference packages; 38 vendored `ui-*` 0.3.0-rc.4; cordis 4.2.1; decisions:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). The 67-package / 0.2.3-alpha.4 numbers below describe
> the state before t10; the current state is `crates/server/assets/vendor/decisions.json`
> and the [t10 report](plans/2026-12-20-parity-integration.en.md).

# Compatibility with DSH

Capability matrix of the current `dshr` slice (0.3.0 + full-parity-hardening,
2026-12-18) against DSH Desktop/CLI. This is the single capability status sheet;
tech debt and accepted boundaries — [docs/TECH-DEBT.md](TECH-DEBT.en.md), gaps,
evidence and external blockers — [COMPATIBILITY-GAPS.md](COMPATIBILITY-GAPS.en.md),
the free-standing matrix — [FULL-PARITY-PLAN.md](history/FULL-PARITY-PLAN.en.md),
parity — [PARITY.md](PARITY.en.md), plugin details — [PLUGINS.md](PLUGINS.en.md),
the final report — [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).

| Area | dshr | Status |
|---|---|---|
| TUI | ratatui, streaming, tool cards, approvals | ✅ |
| Headless | `dshr run`, JSON output, cassettes | ✅ |
| HTTP/SSE + Web UI | axum, bearer, approvals, JSON-RPC, rate-limit; the official React shell on `/` and in desktop (Leptos is the `/legacy` fallback); Settings → Quality/General/Connection/Models/Plugins/Market | ✅ |
| Rust SDK | typed HTTP/SSE client | ✅ |
| ACP v1 | initialize/new/load/resume/close/prompt/cancel, permissions, fs, terminal, image/audio/resource, HTTP/stdio MCP; compaction from `config.agent.compaction` | ✅ |
| Sessions | JSONL, resume, fork/rewind/title/search, LLM titles, FTS5, DSH v4 import; `parent_session`/`origin`/`delegation_depth` for fork/subagent descendants | ✅ |
| Prompt/AGENTS/skills/compaction | deterministic, discovery, compaction; one merged config for CLI/ACP/server | ✅ |
| Tools | read/write/edit/apply_patch/glob/grep/bash/todo/ask_user/present | ✅ |
| MCP | stdio/HTTP tools/resources/prompts/sampling (GET-SSE), elicitation in stdio and HTTP | ✅ |
| Web | `web_fetch` SSRF, Brave search | ✅ |
| Jobs | background, output, kill | ✅ |
| Subagents/workflows/teams | spawn, DAG, durable board; subagent sessions are linked by lineage fields and `turn_outline` | ✅ |
| Schedules | cron, run-due, daemon, lock | ✅ |
| LSP | hover/definition/references/diagnostics | ✅ |
| Office | docx/xlsx/pptx read/create | ✅ |
| CUA/browser | Chrome navigate/screenshot/click/type/eval | ✅ |
| WASM plugins | wasmi core + wasmtime component/WIT, fuel, 64 MiB, sha256, Ed25519 under a signature policy; no key revocation/CT log and no hot reload — accepted boundary (AB-5) | ✅ |
| npm/Cordis plugins | sidecar (Node 24.21.0 automatically or system), own resolver + CAS/lock, npm aliases/workspace rewrite, `build-policy.json` lifecycle policy, native addons opt-in only, hot reload; host services/config/thread — equivalents with boundaries; design-system — 38 official ui packages (14 core + 24 feature), React 19.3.1, contract 1.2, conformance n=11 | ⚠️ partial |
| Plugin market | format-1 indexes (http(s) + git+https/git+ssh/git+file), preview + confirmation, filters/sorting/pagination/versions, `engines.dsh` is an advisory warning against the DSH API profile `0.3.0-rc.4` from `dsh-api-profiles.json` (not the dshr product version), absent `engines.dsh` is `unknown`; only known missing host capabilities really block (official catalog, explicit `dsh.capabilities` or legacy overlay) — `capability-blocked` with reason/missing/owner and an explicit `force:true`; official bundles/recommendations (30 entries, 1 compatible; re-verified 2026-12-18, other entries carry reason/missing/owner); no official DSH index; reviews are local + peer-to-peer `plugins.review_federation` feeds (no central service) | ⚠️ partial |
| Plugin host HTTP routes | exact/prefix/fallback/upgrade; SSE/chunked streaming; reference auth policy (`required`/`anonymous`/`deny`) + per-frame capability (ADR-052) | ✅ |
| DSH client runtime (C-full) | closed at the local owner-scope parity scope: 38 official ui packages (14 core + all 24 feature), React 19.3.1, shell-context v1, SlotMap/owner-renderer/store-seats, official shell is the stock shell on `/` and in desktop (t4), Leptos is the `/legacy` fallback; the remaining 29 reference packages carry owner decisions (28 equivalent-in-shell, 1 AB-2), builtin capture is implemented (t3), golden diffs are an accepted boundary | ⚠️ partial |
| OTel | OTLP/HTTP traces and metrics, GenAI semconv | ✅ |
| Sandbox | macOS Seatbelt; Linux Landlock ABI v3 + seccomp, fail-closed without ABI v3; on ABI v5+ `ioctl` is also mediated; read scope is `protected` by default (t10, PL-4), `unrestricted` is an explicit opt-out | ✅ |
| Windows sandbox | AppContainer by default, fail-closed when unavailable; network deny-only (`--network allow` is rejected), blocking CI step | ✅ |
| Desktop | Tauri v2 (loopback `dshr serve`) + PWA; macOS `.app`/DMG, Linux tar+deb, Windows zip + NSIS installer; native windows ru/en | ✅ |
| Distributions | archives for 5 targets, SHA256SUMS, optional Ed25519 signature, provenance, binary formula, bottles in GHCR + tap `homebrew-dshr` | ✅ unsigned: Windows Authenticode and Apple notarization are not planned (owner decisions, B1/B2 removed); integrity via SHA256SUMS/provenance |
| Windows installer | NSIS per-user installer `dshr-<version>-setup.exe` in the release; silent install/uninstall checked in CI; Windows signing is not planned (B1 removed), the optional pipeline remains if secrets appear | ✅ |
| i18n | TUI/CLI ru/en; the whole web UI is ru/en (shell, Models, Settings/Quality/Plugins/Market), switched in Settings → General without a reload; desktop — ru/en via `DSHR_DESKTOP_LANG`/locale; user-facing server errors are localized ru/en by `ui.language` (`message`/`message_key`/`code`, the English `error` kept); DSH's 8 languages are not supported; `DshrError`/`--json` are English by design | ⚠️ partial |
| MCP OAuth | client-credentials + token refresh | ✅ |
| Settings → Quality | merged config (defaults → bundles → profile → user), `revision` + `expected_revision` (409), live apply from the next turn; ACP compaction follows the config | ✅ |
| Thread model / `sessionProjections` | lineage, `turnOutline`, `sessionStats`/`tokenUsage`, projection-unit registry (`register`/`stateOf`/`readerFor`/`dispose`), persisted cache, `checkpoint`/`restore`/`hydrate`, `session.events`/`thread`/`fork`/`rewind` (side/rewind origins, stable TurnIds), synchronous `onChanged`/`onEventChanged` | ✅ works |

Legend: ✅ present, ⚠️ present with boundaries/partial, ❌ absent or not shipped.

Verification of real plugins (conformance — [CONFORMANCE.md](CONFORMANCE.en.md)): the
n=11 set (`@kt11/dsh-deepseek-balance`, `dsh-remote`, `@ruoyang/dsh-plugin-deepseek-balance`,
`dsh-genui`, `dsh-session-superagent`, `dsh-mnemon`, `@99galaxy/dsh-plugin-market`,
`dsh-plugin-codegraph-panel`, `@goodandready/dsh-plugin-notify`,
`dsh-plugin-debugging`, `dsh-plugin-studio`) passes smoke; `dshmarket@1.88.1`
installs and registers `cmd__dshmarket__find-plugin`;
`@nanmicoder/dsh-agent-teams@0.1.34` and `@local/dsh-session-status` require the
full DSH host-service set (in particular `connection` and a complete subagent
contract) that dshr does not have, and are skipped with a warning. This is a
C-full boundary, not a 0.2.x regression. The Market reports
`compatibility.status="capability-blocked"` (`blocking=true`, `compatible=false`,
`advisory=false`, `reason`, `missing`, `owner`); install is blocked by default,
but the user can press “Install anyway” (`confirm:true`, `force:true`) — this
does not add the missing host services. As of capability contract v1 the same
blocks are computed from explicit `dsh.capabilities` requirements (and the
legacy overlay) — see “Host capabilities v1” below. An `engines.dsh` mismatch is the
opposite: only an advisory warning, it does not block installation and never
requires `force`. The DSH API profile source is
`crates/server/assets/vendor/dsh-api-profiles.json` (profile `0.3.0-rc.4` from
the vendor reference); the dshr product version is not part of the `engines.dsh`
verdict and is reported separately as `dshrVersion`. Absent `engines.dsh` gives
`unknown`/`unverified`, never confirmed compatible.

### Adding a new DSH API profile

`dsh-api-profiles.json` is the only source of supported DSH API generations;
the product version and the official bundle catalog do not participate in it.
When refreshing the vendor reference:

1. Pin the new reference in `crates/server/assets/vendor/decisions.json`
   (`reference.repository`, `tag`, `version`, `commit`) together with the
   updated `reference-ui-packages.txt`.
2. Add a `profiles` entry to the `dsh-api-profiles.json` document (schema 1):
   a unique `id`, the reference `version`, and a `reference` block with the
   same `repository`/`tag`/`commit`. Older profiles may stay only while we
   explicitly keep accepting their `engines.dsh` ranges.
3. The highest-semver profile (the one reported as `runtimeVersion` and
   sorted first in `apiProfiles`) must equal `reference.version`,
   `reference.repository`, `reference.tag` and `reference.commit` from
   `decisions.json`. Do not change the product version for this and do not
   reuse the bundle catalog version (`0.3.0-rc.1`) as an API profile.
4. Run `cargo test -p dshr-server --test api_profiles` and
   `cargo test -p dshr-server plugin_index::tests::dsh_api_profiles_come_from_vendor_reference`
   (plus `python3 scripts/check-doc-pairs.py` when editing documentation).

### Host capabilities v1

Plugin-host compatibility is described by versioned capability contracts (not by
the product version or a DSH API profile). Authors declare requirements in
`package.json` → `dsh.capabilities` (schema 1, `requires: [{id, range}]`), and the
index publisher copies the block into `versions[].capabilities`; the Market gate
reads only the index copy. `schema` is required and must equal 1: a missing/future
schema, a non-array `requires`, an invalid id/range or `workspace:` are ignored
(valid siblings keep working), so “unknown” never blocks. Repeated ids are allowed
and all ranges for an id must hold.

The host advertises a closed `provided` set in the handshake
`{schema: 1, host: "dshr", provided: [{id, version, owner}]}`: `host.http-routes`,
`host.config-forms`, `host.sessions-snapshot`, `host.session-projections`,
`host.plugin-manager` (all `1.0.0`, owner `dshr-host`). The manifest is returned
as the top-level `hostCapabilities` field in `GET /v1/plugins/market/index` and
`POST /v1/plugins/market/preview`, in `GET /v1/internal/host-info`, and the
sidecar publishes a read-only `hostCapabilities` service
(`ctx.get('hostCapabilities').snapshot()`, `ctx.inject(['hostCapabilities'], ...)`;
without a host bridge `provided` is empty). This handshake advertises
capabilities; it is not a separate endpoint. The product version `dshrVersion`
and capability versions are never compared.

Verdict: the curated official block (O) is authoritative in v1; then explicit
requirements from the index (D) and the package-name legacy overlay (L) are
combined and evaluated against `provided`. An unknown id or a range mismatch with
the provided version is a known `capability-blocked` (`blocking: true`,
`compatible: false`, `advisory: false`, `reason`, `missing`, `owner`); `missing`
is deduplicated in source order. The legacy overlay supplies its stored
reason/owner; an explicit declaration gets a generated host reason
(`requires host capability <id>; dshr does not advertise it` /
`requires host capability <id> <range>; dshr advertises <version>`), and the owner
comes from the known-gap registry (fallback `dshr-host`). An empty `missing`
returns the normal `engines.dsh` verdict
(`declared-compatible`/`advisory-mismatch`/`unknown`). `force: true` bypasses only
a capability block and only it yields `forced: true` in a successful install; it
changes nothing for advisory/unknown/declared targets. The gate is
UX-compatibility, not a security boundary.

Existing plugins without declarations keep their previous verdict (L/O/`engines`);
the old static `host_service_incompatibility` list is replaced by legacy overlay
data (`connection`, `subagents` → `>=1.0.0`), which disappears automatically once
the host advertises those capabilities. The official catalog remains the curated
source of `reason/missing/owner`; an invariant test forbids advertising a
capability listed in `missing` of an incompatible official entry. Leptos/React/i18n
already render this shape unchanged; localization of capability names is
deferred. The mechanics live in `crates/server/src/host_capabilities.rs` and
`compatibility_for_plugin` in `crates/server/src/plugin_index.rs`.

Known boundaries of the current slice (full register with criteria and external
blockers — [COMPATIBILITY-GAPS.md](COMPATIBILITY-GAPS.en.md)):

- **C-full:** all 24 feature packages `@deepseek-ai/dsh-client-ui-*` are vendored
  (t2, 2026-12-17) together with the 14 core packages; the remaining 29 reference
  packages carry owner decisions in `crates/server/assets/vendor/decisions.json`
  (28 equivalent-in-shell, 1 external boundary AB-2); `/` and desktop serve the official React shell (t4),
  Leptos is the `/legacy` fallback; builtin capture is implemented (t3); automatic golden
  diffs are unsupported (accepted boundary); there is no shared React context
  between iframes (each has its own JS realm).
- **Cordis host:** the upstream pnpm manager is not ported — install/remove go
  through the CLI equivalent; `configEditor` is a mutating profile engine (layers,
  schemas, revisions, `<home>/cordis/profile.json` v2 migrations, revision fence and
  lock; a sidecar owns its module's rows); per-agent skill providers are not bridged;
  `credentials`/`approval` are fail-closed; `worker_threads`/`cluster`/`process.binding`
  are unavailable; `conversation`/`sessionPersistence`/`sessionQuery` are read-only.
- **Installation:** the own pnpm-compatible resolver installs registry/aliases,
  `workspace:` (a local monorepo and a rewrite), `file:`/`link:`/`portal:`/local
  `.tgz` and git specs, including transitive git dependencies; the legacy `npm`
  fallback remains only for `http(s)://…tgz` and a root `workspace:`. Lifecycle scripts run only after explicit approval (`build-policy.json`); native
  addons (`.node`/N-API) are blocked by default (`--no-addons`) and require
  `allow_native_addons`/`DSHR_ALLOW_NATIVE_ADDONS=1`.
- **Thread/projections:** an arbitrary projection-unit registry, persisted cache,
  full event-log/thread RPC (`side`/`rewind` origins, stable TurnIds) and
  synchronous `onChanged`/`onEventChanged` at event time are implemented; full
  prompts/messages/tool results never leave the server.
- **Market:** the DSH API profile source is
  `crates/server/assets/vendor/dsh-api-profiles.json` (`0.3.0-rc.4` from the
  vendor reference, not `CARGO_PKG_VERSION`); an `engines.dsh` mismatch is
  advisory, absence is `unknown`; only known missing host capabilities block
  (official catalog, explicit `dsh.capabilities` or legacy overlay;
  `capability-blocked` with reason/missing/owner, bypassed by `force:true`);
  there is no official DeepSeek index; reviews are local + peer-to-peer
  `plugins.review_federation` feeds (no central service); of 30 official
  entries one is compatible; http indexes only with
  `allow_insecure_market_indexes`; git indexes need a system `git`.
- **Platforms/security:** sandbox read scope is `protected` by default (t10:
  secrets denied, caches/tools/workspace readable; `unrestricted` is an explicit
  opt-out);
  Windows is network deny-only; Linux requires Landlock ABI v3, and on ABI v5+
  `ioctl` is mediated (on ABI v3/v4 it is a boundary); the Windows desktop window is
  checked by a GUI smoke (`scripts/windows-gui-smoke.ps1`, CI job `windows-gui`, VM
  report), tray/visuals remain a manual checklist; MCP servers and the Cordis sidecar
  run in the platform sandbox by default (trusted user code; residual boundaries in
  LIMITATIONS §2.3); `dsh.client.external` is unsupported by design.
- **Signing:** Windows Authenticode is not planned (B1 removed, personal use,
  unsigned; the optional pipeline remains); macOS is ad-hoc, Developer
  ID/notarization is not planned (B2 removed); pipelines and checklists are ready.
- **i18n:** the web UI shell is fully ru/en and switches live in Settings → General;
  user-facing server errors are localized ru/en by `ui.language` (HTTP/API, SSE
  turn errors, plugin/market; the English `error` and codes stay stable), the
  plugin-frame locale follows `ui.language` (t12); `DshrError`/`ToolError` and
  `--json` are English by design.
