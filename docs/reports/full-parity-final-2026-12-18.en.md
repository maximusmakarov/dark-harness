[Русский](full-parity-final-2026-12-18.md) | English

# Full-parity final report (t15, 2026-12-18)

t15 result: the documentation is refreshed from t2–t18 and the full t14
verification; all 21 rows of [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.en.md) are
closed or recorded as an owner decision/permanent boundary; no code row remains
open. The verification base is [full-parity-2026-12-18.json](full-parity-2026-12-18.json)
(t14: 36 gates, 35 green, 1 external stand blocker).

## 1. Matrix result FP-1…FP-21

| ID | Item | Result | Evidence/report |
|---|---|---|---|
| FP-1 | 24 feature `ui-*` packages | Closed by t2 | 38 of 67 reference packages vendored (14 core + 24 feature), `check-vendor-inventory.py`, `vendor-ui-smoke` |
| FP-2 | Leptos vs the official React shell | Closed by t4, t16, t18 | `/` and desktop serve the official shell; plugin frames/slots, chain/anchor/builtin capture; `/legacy` is the fallback |
| FP-3 | SlotCore, builtin-capture, mounted-model | Closed by t3, t18 | builtin capture, shadowing, event-driven mounted model; conformance 11/11 |
| FP-4 | Mutating `configEditor` | Closed by t5 | profile v2, layers/schemas/revisions/migrations, revision fence, lock; `config_editor_*` tests |
| FP-5 | Projection-unit registry, event log, thread RPC | Closed by t6 | unit registry, persisted cache, event-log/thread RPC, synchronous `onChanged` |
| FP-6 | pnpm manager, transitive git, top-level file/git | Closed by t8 | own pnpm-compatible resolver; legacy npm only for `http(s)://…tgz` and root `workspace:`; `dshr-npm` 27+18 |
| FP-7 | Native addons | Closed by t8 | `--no-addons` by default, opt-in with a warning; sidecar tests |
| FP-8 | Plugin-frame locale | Closed by t12 | `ctx.locale` follows `host-state.language` (ru/en, fallback en), live |
| FP-9 | Server error texts | Closed by t7 | `message`/`message_key`/`code` ru/en, English `error`/`--json` preserved; `localization` tests |
| FP-10 | MCP/Cordis outside the sandbox | Closed by t9, refined by t17 | Sandbox by default; Node/Cordis in AppContainer; residual B8 (QEMU stand) |
| FP-11 | Whole-disk read-scope | Closed by t10, confirmed by t14 | `read_scope: protected` by default, `unrestricted` opt-out; live macOS/Linux/Windows; t14 fix |
| FP-12 | Auto-update on Windows/Linux | Closed by t11 | setup.exe/`.deb`/portable tar, SHA256SUMS/signature, user-initiated; updater report |
| FP-13 | i18n of native windows and tray | Closed by t12 | `ui_lang()`: env → `ui.language` → system; live tray rebuild |
| FP-14 | Official bundles (1 of 30) | Closed by t13 | 1 compatible (badge), 29 with `reason`/`missing`/`owner`; official-bundles report |
| FP-15 | Plugin market: no official index | Recorded by t15 | OR-1; third-party DSH.SO by default, removable/replaceable |
| FP-16 | Plugin market: untrusted indexes | Recorded by t15 | preview + `confirm: true`, validator, `engines.dsh`; review federation |
| FP-17 | Plugin market: HTTP opt-in only | Recorded by t15 | `allow_insecure_market_indexes` false by default |
| FP-18 | Plugin market: git indexes | Closed/confirmed by t14 | `git+https`/`git+ssh`/`git+file`, `?path=&ref=`, limits/cache; live test |
| FP-19 | Plugin market: lifecycle opt-in only | Recorded by t15 | `npm_config_ignore_scripts=1`, `allow_lifecycle_scripts`/`approvedBuilds` |
| FP-20 | Signing: B1/B2 not planned | Recorded by t15 | Windows unsigned, Apple ad-hoc; optional pipeline and dry-run |
| FP-21 | Model keys | Recorded by t15 | external boundary; keys from env, not in cassettes/logs/repository |

## 2. Owner decisions and real residuals

Recorded in [FULL-PARITY-PLAN](../history/FULL-PARITY-PLAN.en.md) §2:
OR-1 — no official DeepSeek index exists; OR-2 — B1/B2 are not reopened;
OR-3 — HTTP indexes and lifecycle scripts require explicit opt-in only; OR-4 —
MCP/Cordis remain trusted code (the sandbox limits blast radius but is not a
boundary for untrusted code); OR-5 — read-scope is `protected` by default;
OR-6 — model keys are outside the harness.

Residual boundaries (not open code, but justified boundaries/external stand):

| ID | Boundary | Owner/what is needed |
|---|---|---|
| B8 | Full Cordis sidecar in Windows AppContainer on a QEMU/TCG VM: two t14 runs ended with the standard 30 s MCP timeout; Node 24.21.0 and Cordis `plugin.mjs` work in AppContainer | platform-engineer/QA: a stable hypervisor VM or an increased stand timeout; re-check helper ACEs and batch shims |
| AB-T14 | The Linux ABI v3 downgrade path does not switch live on kernel 7.0 (ABI v8); v5 `IOCTL_DEV` is verified live, the ABI mapping is covered by the t10 report and code | stand/environment; on ABI v3/v4 `ioctl` is not mediated — accepted boundary |
| Official bundles | 29 of 30 `compatible:false` with `reason`/`missing`/`owner` (`dshr-host`/`dshr-runtime`/`dshr-desktop`) | plugin-engineer; `dshr-host`/`dshr-runtime`/`dshr-desktop` are separate tasks when required |
| Plugin host | a chain slot with plugin candidates does not use a stock fallback when all decline; `panel`/dshr slots without an official region do not render | accepted t18 boundary (does not block default `/`) |
| Read-scope | new files in split Linux directories, skipped `node_modules`/`target`/`.git`, whole caches, Windows `unrestricted` does not open the disk; secrets under other names | accepted t10 boundary; use a VM/container for untrusted content |
| MCP/Cordis sandbox | `network: allow` on Unix is unrestricted; Windows is `deny-only`; trusted code OR-4; batch shims `npx.cmd`/`cmd /c` outside the workspace were not checked separately | accepted t9/t17 boundary; on failure use explicit `danger-full-access` |
| Updater | helper errors after the application exits do not reach the status; Windows portable is updated by installing into `%LOCALAPPDATA%`; Linux `.deb` needs `xdg-open`; no aarch64 `.deb` is published | accepted t11 boundary; [desktop-updater-2026-12-17.en.md](desktop-updater-2026-12-17.en.md) |
| B1/B2, market, model keys | signing is not planned; no official index; HTTP/lifecycle explicit opt-in only; model keys are external | owner decisions OR-1…OR-3, OR-6; not reopened |

## 3. List of all runs

Full t14 verification (36 gates; 35 green, 1 external blocker) is recorded in
[full-parity-2026-12-18.json](full-parity-2026-12-18.json):

- static: `cargo fmt --all -- --check`; fmt web/desktop; `cargo clippy --workspace --all-targets -- -D warnings`; clippy web; clippy desktop; `cargo deny check`; `check-platform-branches.py` (18 items); `audit-unwraps.py --check` (production=0, test=1318); `check-doc-pairs.py` (121 pairs); `repo-hygiene.py --check`; `check-vendor-inventory.py` (40 packages, 38/67, 29 decisions); `vendor-ui-smoke.mjs` (349 exports, 48 modules, 38 packages); `check-runtime-assets.sh`; `test-sync-homebrew-tap.sh`; `test-web-fetch-distill-gate.py`;
- tests: `cargo test --workspace` (841 passed, 0 failed, 116 suites); doctests (37 suites); web 74 + wasm32 check; desktop 63 unit + 3 single_instance; `dshr-cli` 96; `dshr-sandbox` 20; evals 10/10; targeted `plugin_index` (live), `plugins_market`, `reviews_federation`, `official_bundles`, `plugins_live`, `localization`, `dshr-i18n` 22, `dshr-config` 40, `dshr-prompt` 4, `dshr-agent` 42, `dshr-npm` 45;
- live/e2e: macOS Seatbelt 19/19; `web-e2e` 142/142; `plugin-smoke` 177/177; `approval-e2e` OK; `shell-approval-e2e` OK; perf budgets 1 test passed; conformance 11/11 (install=0/mount=0);
- stands: Linux Lima (Ubuntu 24.04, kernel 7.0.0-44, Landlock ABI v8): write/read-only/network/truncate/symlink/protected secrets/unrestricted/v5 IOCTL — all checks; Windows 11 VM: 13 live checks + doctor (AppContainer write/deny, network deny-only/allow fail-closed, protected `.env`/`credentials.json`/sub, ACL restore, Node 24.21.0 in AppContainer); Windows GUI smoke 7/7 ([windows-gui-smoke-2026-12-18.json](windows-gui-smoke-2026-12-18.json));
- cross-builds: `x86_64-pc-windows-gnu` CLI and desktop release, `x86_64-unknown-linux-gnu` CLI — passed;
- t15 (documents): `python3 scripts/check-doc-pairs.py` — 122 pairs (final run after the document refresh); `python3 scripts/repo-hygiene.py --check` — clean; `python3 scripts/audit-unwraps.py --check` — production=0; `python3 scripts/check-vendor-inventory.py` — clean (40 packages, 38/67, 29 decisions).

Additional track reports:
[official-bundles-2026-12-18.en.md](official-bundles-2026-12-18.en.md) (t13, 30 entries),
[desktop-updater-2026-12-17.en.md](desktop-updater-2026-12-17.en.md) (t11),
[mcp-cordis-sandbox-2026-12-17.en.md](mcp-cordis-sandbox-2026-12-17.en.md) (t9/t17),
[read-scope-2026-12-17.en.md](read-scope-2026-12-17.en.md) (t10),
[linux-landlock-2026-12-17.json](linux-landlock-2026-12-17.json) (t10).

## 4. What t15 changed

Documentation only (no code was changed):
[FULL-PARITY-PLAN.md](../history/FULL-PARITY-PLAN.en.md) and `.en.md`,
[COMPATIBILITY-GAPS.md](../COMPATIBILITY-GAPS.en.md) and `.en.md`,
[TECH-DEBT.md](../TECH-DEBT.en.md) and `.en.md`,
[PARITY.md](../PARITY.en.md) and `.en.md`,
[PLUGINS.md](../PLUGINS.en.md) and `.en.md`,
[LIMITATIONS.md](../LIMITATIONS.en.md) and `.en.md`,
[COMPATIBILITY.md](../COMPATIBILITY.en.md) and `.en.md`,
[DESKTOP.md](../DESKTOP.en.md) and `.en.md`,
[SECURITY.md](../../SECURITY.en.md) and `.en.md`,
[README.md](../../README.en.md) and `.en.md`,
[C-FULL-ACCEPTANCE.md](../C-FULL-ACCEPTANCE.en.md) and `.en.md`,
ADR-040/042 and this report.

## 5. Reproduction

```bash
python3 scripts/check-doc-pairs.py
python3 scripts/repo-hygiene.py --check
python3 scripts/audit-unwraps.py --check
python3 scripts/check-vendor-inventory.py
```

The documentation does not contradict code and tests: all 21 matrix rows are
closed or recorded as justified boundaries, the only external remainder is B8
(Windows Cordis AppContainer on QEMU/TCG), and the doc gates are green.
