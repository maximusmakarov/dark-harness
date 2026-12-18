[Русский](official-bundles-2026-12-18.md) | English

# Official DSH bundles: compatibility re-evaluation (t13, 2026-12-18)

Catalog source: `@deepseek-ai/dsh-official-bundles` **0.3.0-rc.1** (30 entries).
The review ran after t2 (UI packages), t4/t16/t18 (official shell, plugin
frames/slots), t5 (configEditor), t6 (projections/thread), t8 (pnpm-compatible
resolver), t9 (sandbox) and t12 (i18n) were closed.

## Result

- **1 of 30 is compatible and was really verified**: `@deepseek-ai/dsh-experimental-badge-skill-bundle`
  → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`.
- **29 of 30 remain `compatible: false`**; every entry carries a concrete
  reason, a `missing` list and an `owner` (`dshr-host` — Cordis sidecar and
  host services, `dshr-runtime` — native/external runtimes, `dshr-desktop` —
  desktop-only frame forwarding).
- **There is no false `compatible: true`**: the catalog test requires a
  non-empty install target for a compatible entry and `reason` + `missing` +
  `owner` for an incompatible one, and rejects the stale "needs the client UI
  runtime (C-full)" explanation.
- The client UI is no longer a compatibility blocker: the official shell and
  plugin frames/slots work on `/` and in Desktop (t4/t16/t18). Reasons now name
  the actual residue: host services/session writes/`connection`, bundle-patch
  composition, native runtimes and desktop-only frame forwarding.

## Live verification

1. `dshr --home <temp> plugin npm add @deepseek-ai/dsh-skill-badge@0.3.0-rc.1`
   installed 28 packages; `serve` started its sidecar (`running: true`, no
   `error`).
2. An MCP call to the sidecar's `__dshr_skills {action: "list"}` returned the
   `dsh-badge` skill (provider `dsh-badge`, `modelInvocable: true`) — a smoke of
   the real official runtime package, not just an API answer.
3. `@deepseek-ai/dsh-timeline@0.3.0-rc.1` installs and, with the host adapters,
   reaches `apply`, but fails at `ctx.tools.guard`; even with that added, its
   host half needs plugin-record writes/`sessions.flush` and `connection` RPC,
   which dshr does not have (`sessionPersistence` is read-only, `connection` is
   explicitly unsupported). The entry stays `compatible: false`.
4. For the other 28 entries, the metadata and entry code of the pinned
   0.3.0-rc.1 npm tarballs were inspected: `dsh.bundle.patch`,
   `dsh.client.inject`, peer dependencies and actual `ctx.get`/`ctx.inject`
   calls. The blockers are summarized below.

The registry sometimes skipped optional dependencies (observed for
`@deepseek-ai/dsh-scope`); after the full package set was installed, the smoke
was repeated successfully. That is an unstable-network property of the stand,
not a compatibility decision.

## Host adapters added for the honest re-evaluation

`crates/cordis/src/bootstrap.mjs`:

- when an installed `@deepseek-ai/dsh-*` package exists, its real export is
  preferred; the compact shims remain a fallback for host packages the sidecar
  does not install;
- the `dsh-brand` shim exports `brandNumber` (needed by `dsh-session`
  0.3.0-rc.1);
- `@deepseek-ai/cordis` `Service` is mapped to the single-plugin sidecar
  context (`ctx.provide`/`ctx.reflect.provide`), so real host packages import
  without a full Cordis application;
- `loader.entries()` returns a read-only list (for plugin conflict checks).

Adapter checks: `cargo test -p dshr-cordis` (31 passed),
`python3 scripts/conformance.py` (11/11), full `dshr-server`/`dshr-cli` and
`plugin-smoke` (177/177) below. These adapters do not make incompatible bundles
installable: they let the review reach the real blocker.

## All 30 entries

| Package | Kind | Status | Owner | Missing |
|---|---|---|---|---|
| `@deepseek-ai/dsh-cua-bundle` | optional | incompatible | dshr-runtime | native-computer-use, app-cast, frame-forwarding |
| `@deepseek-ai/dsh-cua-mcp` | optional | incompatible | dshr-runtime | native-computer-use, app-boot-profile |
| `@deepseek-ai/dsh-timeline` | optional | incompatible | dshr-host | session-write, tools-guard, connection |
| `@deepseek-ai/dsh-office-frame-forwarding-bundle` | optional | incompatible | dshr-desktop | frame-forwarding, shared-texture, office-kit, desktop-only |
| `@deepseek-ai/dsh-experimental-session-search` | optional | incompatible | dshr-host | session-query-backend, session-write, bundle-patch |
| `@deepseek-ai/dsh-experimental-ralph-bundle` | optional | incompatible | dshr-host | bundle-patch, workflow-ptc, ptc-runtime |
| `@deepseek-ai/dsh-experimental-terminal-bundle` | optional | incompatible | dshr-host | bundle-patch, terminals, terminal-controller, subprocess |
| `@deepseek-ai/dsh-experimental-badge-skill-bundle` | optional | **compatible** | — | — |
| `@deepseek-ai/dsh-experimental-session-titles-bundle` | optional | incompatible | dshr-host | session-title, session-title-llm |
| `@deepseek-ai/dsh-experimental-voice-input-bundle` | optional | incompatible | dshr-host | speech-to-text, speech-providers, subprocess |
| `@deepseek-ai/dsh-read-aloud-bundle` | optional | incompatible | dshr-host | text-to-speech, speech-providers |
| `@deepseek-ai/dsh-experimental-cot-translation-bundle` | optional | incompatible | dshr-host | credentials, session-write, launch-environment, connection |
| `@deepseek-ai/dsh-experimental-auto-review` | optional | incompatible | dshr-host | permission-presets, approval-integration |
| `@deepseek-ai/dsh-experimental-inspector-profile` | optional | incompatible | dshr-host | bundle-patch, inspector, cmdline-args, connection |
| `@deepseek-ai/dsh-experimental-liveshare` | optional | incompatible | dshr-host | remote-access, remote-session, typert, client-modules |
| `@deepseek-ai/dsh-experimental-plugin-market-bundle` | optional | incompatible | dshr-host | bundle-patch, plugin-market-host-packages, subprocess, connection |
| `@deepseek-ai/dsh-experimental-tool-worktree` | optional | incompatible | dshr-host | worktrees, worktree-host-packages |
| `@deepseek-ai/dsh-experimental-forge-bundle` | optional | incompatible | dshr-host | bundle-patch, forge, worktrees, subprocess, remote-access |
| `@deepseek-ai/dsh-session-auto-resume` | optional | incompatible | dshr-host | remote-access, storage-domain, session-controller, bundle-patch |
| `@deepseek-ai/dsh-client-ui-connectors` | optional | incompatible | dshr-host | mcp-accounts, mcp-manager, credentials |
| `@deepseek-ai/dsh-client-ui-exec-host` | optional | incompatible | dshr-host | exec-host, subprocess, remote-access, bundle-patch |
| `@deepseek-ai/dsh-subagent-claude-code` | on-demand | incompatible | dshr-runtime | bundle-patch, subagent-runtime, claude-agent-sdk |
| `@deepseek-ai/dsh-subagent-codex` | on-demand | incompatible | dshr-runtime | bundle-patch, subagent-runtime, codex-app-server |
| `@deepseek-ai/dsh-feishu` | connector | incompatible | dshr-host | cli-accounts, subprocess, upstream-skills, feishu-cli |
| `@deepseek-ai/dsh-wecom` | connector | incompatible | dshr-host | cli-accounts, upstream-skills, wecom-cli |
| `@deepseek-ai/dsh-dingtalk` | connector | incompatible | dshr-host | cli-accounts, subprocess, upstream-skills, dingtalk-cli |
| `@deepseek-ai/dsh-tencent-meeting` | connector | incompatible | dshr-host | cli-accounts, upstream-skills, tencent-meeting-cli |
| `@deepseek-ai/dsh-notion` | connector | incompatible | dshr-host | mcp-manager, mcp-accounts |
| `@deepseek-ai/dsh-tencent-docs` | connector | incompatible | dshr-host | mcp-manager, mcp-accounts |
| `@deepseek-ai/dsh-linear` | connector | incompatible | dshr-host | mcp-manager, mcp-accounts |

Full reasons live in `crates/server/src/official_bundles.json`; the API
`GET /v1/plugins/official` returns `verified`, `verified_against`, `owner`,
`missing`, `reason` and `installable` only when an install target exists.

## Verification

- `cargo test -p dshr-server --test official_bundles` (invariants for all 30
  entries, refused install with reason and owner).
- `cargo test -p dshr-server` (unit + integration).
- `cargo test -p dshr-cordis`; `python3 scripts/conformance.py`.
- `python3 scripts/plugin-smoke.py --binary target/debug/dshr`;
  `cargo test -p dshr-server --test plugins_live`.
- `cargo test -p dshr-i18n`; `cargo test --manifest-path crates/web/Cargo.toml`;
  `python3 scripts/check-doc-pairs.py`.

## Residual risk

The catalog is static and pinned to 0.3.0-rc.1; a new official set requires a
new review. The one compatible entry is live-verified; all others intentionally
do not install and are refused on all three paths (`official/install`, generic
install, market). `owner` names a dshr component, not an external account: the
connectors additionally need an authorized external CLI/account, which is
reflected in `missing`/`reason`.
