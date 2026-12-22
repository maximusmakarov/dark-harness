[Русский](2026-12-21-market-install-stall.md) | English

# Marketplace: `@nanmicoder/dsh-agent-teams` install stall (2026-12-21)

## Symptom

Pressing Install for `@nanmicoder/dsh-agent-teams@0.1.34` leaves the
“Installing …” notice without progress. In `~/.dshr/desktop.log`
(18:56–18:57Z) two parallel
`dshr plugin npm add … git+https://github.com/NanmiCoder/dsh-agent-teams.git#1a75…`
processes were started and stuck in `git … index-pack`; one request ended
HTTP 500 after 2.046 s with exit code 2, and an installer process was orphaned
after the app closed.

Network check: `git ls-remote` works, but a shallow git clone did not finish
in 120 s; codeload downloaded 8.7 MB in 120 s. npm 0.1.34 tarball: 5.4 MB in
0.6 s; `dshr plugin npm add '@nanmicoder/dsh-agent-teams@0.1.34'` in a temp
home exited 0 in about 3 s.

Separately, even after a successful npm install this plugin does not load in
Cordis: first it needs host modules `@deepseek-ai/dsh-session`, `dsh-subagent`,
`dsh-agent`; with minimal shims it then fails in `guardSubagentDelivery`:
“unsupported Harness subagent contract (cannot install complete retired-member
guard)”. This matches the `docs/COMPATIBILITY.md` C-full boundary.

## Fixes

1. `plugin_index::install_from_index`: for a git source, if the exact
   `name@version` exists in the npm registry, use it (fast path); otherwise
   keep the previous git spec.
2. UI: `market.installing`; the Install button becomes disabled / “Installing…”
   / `aria-busy`; Cancel is disabled during the request; `installing` resets on
   success/error.
3. Server: single-flight per `<home> + name + version` — a repeat click gets
   409 instead of a second `npm add`.
4. `compatibility_for_plugin`: preview reports `compatible:false` + reason for
   `@nanmicoder/dsh-agent-teams`; install returns 400 with that reason by
   default. The “Install anyway” button sends `confirm:true` + `force:true` and
   runs the install despite the warning (it does not add host services); the
   text is shown in `dshr-market-incompatible`.
5. Removed the `@nanmicoder/dsh-agent-teams` entry from `~/.dshr/config.yaml`;
   moved the partial `~/.dshr/cordis/packages/@nanmicoder/dsh-agent-teams` to
   `/tmp/dsh-agent-teams-partial-20261221-2217`; config backup is
   `~/.dshr/config.yaml.before-remove-broken-agent-teams.bak`.

## Verification

- `cargo test -p dshr-server` — 239 passed, 0 failed.
- `web-e2e` on `target/debug/dshr` — 490/490, exit 0.
- `check-doc-pairs.py` — 161 pairs.

Boundary: `dsh-agent-teams` stays unsupported (C-full) until dshr has the full
DSH subagent contract; other git-sourced plugins now use the fast npm registry
path when their version is published.
