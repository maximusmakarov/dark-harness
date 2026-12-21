English | [Русский](STATUS.md)

# Current status

**Snapshot: 2026-12-22.** This is the single current-status page. Historical
plans, the round ledger and old reviews are in
[history/README.en.md](history/README.en.md); they are not the current state.

## Summary

- Version **0.3.0**. A Rust implementation of an agent-coding harness: CLI/TUI,
  HTTP/SSE Web UI, desktop and ACP; the model is external.
- Functional parity with DSH 0.2.2-rc.3 in the main scenarios is closed; C-full
  is accepted at the local owner-scope parity scope. **2026-12-21:** UX parity
  with DSH 0.3.0-rc.4 for R1 (file right sidebar and previews, "/" menu, Full
  access/unknown/MCP) is accepted — [t10 report](plans/2026-12-20-parity-integration.en.md).
  Details: [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md), [PARITY](PARITY.en.md).
- **2026-12-21:** a single click on chat file links opens the file in the right
  sidebar, and closing the sidebar is no longer intercepted by the fixed
  toolbar — [t5 report](plans/2026-12-21-filelink-integration.en.md).
- **2026-12-22:** TLA+ covers TurnDelivery, MarketInstall and SettingsWrite
  (10 pairs, 16 negative controls + 20 witnesses, fixes F10–F13); the Settings
  tab reproduces the official DSH 0.3.0-rc.4 shell; the plugin market
  (negative cache/Retry/honest install) and response latency/missing replies
  (budget 167.05 s ≤ 180 s, cancel, heartbeat, turn_end on every path) are
  fixed — [t11 report](plans/2026-12-22-final-integration.en.md).
- No code rows remain open. Accepted boundaries and owner decisions remain —
  [LIMITATIONS](LIMITATIONS.en.md), [TECH-DEBT](TECH-DEBT.en.md).
- Latest confirmed green code CI — run `50533105292` on `ca67ccc`, 10/10 jobs.
  Docs-only commits do not change this status.

## Recent acceptance

| Date | Check | Result |
|---|---|---|
| 2026-12-22 | Final integration (t11 INT): TLA+, Settings as DSH 0.3.0-rc.4, market, response latency | **PASS**; TLC 10/10, negative 16+20, cargo 318 passed/0 failed, desktop check exit 0, e2e 490/490, doc pairs 158, vendor clean; `dist/dshr`, `dist/dshr.app`, `target/debug/dshr` rebuilt, `/Applications/Dark Harness.app` installed — [report](plans/2026-12-22-final-integration.en.md) |
| 2026-12-21 | Single click on chat file links (t5 INT): file opens in the right sidebar, sidebar closes | **PASS**; e2e 392/392, server 213, desktop check, installed probe 9/9, doc pairs 148 — [report](plans/2026-12-21-filelink-integration.en.md) |
| 2026-12-21 | DSH 0.3.0-rc.4 parity (t10 INT): right sidebar and formats, "/" menu, Full access | **PASS**; server 213 + kernels 46 + agent 8, e2e 352/352, desktop check — [report](plans/2026-12-20-parity-integration.en.md) |
| 2026-12-19 | Interactive macOS Desktop GUI via CUA | **15/15**; the language-change crash was found and fixed — [report](reports/macos-gui-2026-12-19.en.md) |
| 2026-12-19 | B8: Windows Server 2019 x64, non-elevated | **passed**; 18/18 Windows sandbox — [report](reports/b8-native-2026-12-19.en.md) |
| 2026-11-12–2026-12-14 | live DeepSeek provider and OAuth | [PROVIDER-VERIFICATION](PROVIDER-VERIFICATION.en.md), [DESKTOP](DESKTOP.en.md) |

## macOS GUI scope

An isolated debug `dshr-desktop` build was checked in a clean temp `DSH_HOME`:
RU/EN onboarding, Settings, Plugins, Market, the access chip, the Full access
risk gate + acknowledgment + persistent banner + revert, live RU↔EN.
Not covered: a model chat turn (no key was entered), the full tray-menu command
set and the DevTools console. Details and limits —
[report](reports/macos-gui-2026-12-19.en.md). This check closes the
`macOS interactive GUI` boundary but does not replace a full live run of every
desktop feature.

## Known boundaries

- Low G1 (`doctor` stale with a foreign per-run ACE) — a non-blocking residual.
- Accepted C-full/compat-hardening boundaries, deferred items and owner
  decisions — [TECH-DEBT](TECH-DEBT.en.md), [LIMITATIONS](LIMITATIONS.en.md).
- External blockers and subsystem evidence — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md).

## Where to look

- [README](../README.en.md) — entry point and quick start.
- [DESKTOP](DESKTOP.en.md), [WINDOWS](WINDOWS.en.md), [INSTALL](INSTALL.en.md),
  [CONFIG](CONFIG.en.md) — working guides.
- [reports/](reports/) — acceptance and live-run reports.
- [CHANGELOG](../CHANGELOG.en.md) — changes by version.
- [history/README.en.md](history/README.en.md) — archived plans, rounds and reviews.
