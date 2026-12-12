# C-full acceptance report

Status: **partial; the original C-full core is verified, the owner-expanded
parity scope is not complete.** This file records the evidence and the exact
remaining gaps; it does not claim completion.

## Verified evidence

- `vendor-ui-smoke.mjs`: 349 official primitives exports under React 19.
- `plugin-smoke`: **114/114** (conformance n=11, chain owner-renderer,
  `inputActions.setDraft`/`submit`, Shiki/KaTeX, security probes).
- `audit-unwraps.py`: production=0; `repo-hygiene.py`: clean; `check-runtime-assets.sh`: OK.
- Loader: DSH-compatible `__ModuleLoader__`, `require.async`, `deps`, lazy
  Shiki grammar chunks; no hand-written primitives shim in the runtime.
- Runtime: official `@deepseek-ai/dsh-client-ui-react` (React 19),
  `ui-primitives`, `ui-theme` (CSS + runtime), `ui-slots`, `ui-renderer`,
  `ui-session`, `ui-layout`, `ui-sidebar`, `ui-context-menu`, `ui-shortcuts`,
  `ui-responsive`, `ui-workspace` (probe), `ui-conversation` (probe) — all
  vendored with LICENSE/checksums and `THIRD_PARTY_NOTICES.md`.
- Runtime split: plugin frames get the base tier; `/next` gets the shell
  tier; the conversation probe has its own `/probe-runtime.js`.
- Official shell probes: layout + conversation engine mount; the isolated
  workspace and conversation services are provided.
- Security: Host `X-Frame-Options: DENY`, plugin `frame-ancestors 'self'`,
  `'unsafe-eval'` only behind `--allow-unsafe-eval`, same-origin assets,
  official MarkdownText sanitization.

## Owner answers (Q1–Q14) status

| Q | Answer | Status |
|---|---|---|
| Q1 | all `ui-*` | **partial**: most design-system/ui packages vendored and applied; `ui-chat`, `ui-session-status`, full sidebar/workspace in the shell pending |
| Q2 | visual parity | **partial**: official layout/sidebar/theme/conversation; no screenshot parity gate; `ui-chat` missing |
| Q5 | React 19 | **done** (official `ui-react`) |
| Q6 | host services as DSH | **partial**: sessions/theme/locale/shortcuts/contextMenus/responsive/workspace/conversation; `connection`/`remote`/`sidebarRight`/`fileDrag`/`sessionStatus` stubs |
| Q7 | config/thread parity | **not done** |
| Q8 | Tauri 2 platforms | documented; loader uses no Chromium-only API |
| Q9 | security | done: XFO/frame-ancestors, opt-in unsafe-eval, same-origin, sanitization |
| Q10 | budgets | guardrail documented; frame runtime split implemented |
| Q11 | acceptance | plugin-smoke 114/114 + conformance; visual smoke non-blocking |
| Q12 | licenses | `THIRD_PARTY_NOTICES.md`; MIT licenses vendored |
| Q13 | i18n/themes | light/dark tokens done; English locale |
| Q14 | order | A/B done; C partially (conversation/workspace probes); E pending |

## Remaining work (ordered)

1. `ui-chat` apply: resolve the apply ordering/`connection.state` and register
   the chat view; then sidebar/workspace in the official shell.
2. `ui-session-status` (needs the API gateway client) and the remaining host
   services (`connection`, `remote`, `sidebarRight`, `fileDrag`).
3. Sidebar/workspace integration in the official shell (inject/scope).
4. Config engine / thread model parity (E).
5. Full visual parity and an optional screenshot gate.

## How to verify

```bash
cargo test -p dshr-cordis --test bridge
python3 scripts/plugin-smoke.py --binary target/debug/dshr
bash scripts/check-runtime-assets.sh
python3 scripts/audit-unwraps.py --check
python3 scripts/repo-hygiene.py --check
```

## Final verification (round 58)

```
plugin-smoke                    114/114
cargo test -p dshr-cordis --test bridge   ok
vendor-ui-smoke.mjs             349 exports, exit 0
test-web-fetch-distill-gate.py  OK
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

The original C-full core is verified. The owner-expanded parity
(Q1/Q2/Q6/Q7) remains a separate track: the official `ui-chat` apply still
fails (fiber state 3 with every inject satisfied), `ui-session-status` needs
the API-gateway client, sidebar/workspace in the shell needs the inject/scope
fix, and config/thread parity is not started.

Per the reviewer's Q14, cutting parity must not cut the loader or SlotMap:
those remain the verified foundation above.
