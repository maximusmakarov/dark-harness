[Русский](2026-12-22-post-int-verification.md) | English

# V3. Post-INT final verification — verdicts re-bound to current artifact bytes

- **Date:** 2026-12-22 (Europe/Moscow); fresh commands ran 2026-12-21 15:53–15:57 UTC.
- **Task:** t21 (V3 post-INT final), member `verification-qa`, attempt id
  `407c3203-6b8c-476e-89f0-256660049182`. Verification only; no product code was
  changed by this pass.
- **Git state:** `HEAD` = `514b7ebcce281399f4612d7ebfb45a76170b42b2` + 116
  changed/untracked paths. No file under `crates/`, `formal/` or `scripts/` is
  newer than `target/debug/dshr`.
- **Verdict: PASS on the current bytes and on the installed application.** All
  fresh gates are green; the fresh 490-check e2e re-exercises Settings, market
  and I3; the debug, release, dist and installed artifacts are identified by
  sha256 below. This report **re-binds** t8, t10, t15, t17, t19 and t20 (and the
  t11 integration) to these bytes and replaces their earlier byte bindings.
  No open findings; non-blocking residuals are in §5.

## 1. Artifact identity (sha256) and installed application

All hashes were computed fresh. Logs:
[artifact-sha256.log](../reports/2026-12-22-post-int-verification/auto/artifact-sha256.log),
[app-bundles.log](../reports/2026-12-22-post-int-verification/auto/app-bundles.log),
[bundle-versions.log](../reports/2026-12-22-post-int-verification/auto/bundle-versions.log).

| Artifact | SHA256 | Version / check |
|---|---|---|
| `target/debug/dshr` (262,894,552 bytes, mtime 2026-12-21 18:24:07 +03:00) | `d990cbb74abe9fa46662997fb050755a1023feabc184544e33942c4bbff7ba4b` | `--version` → `dshr 0.3.0` (exit 0); same bytes as V2-verified debug binary |
| `target/release/dshr` (70,332,560 bytes, mtime 18:47:39) | `a2980cb937e6457082462b5965996bc7650eeca2b3bea2ad14354461fd2c86f1` | `--version` → `dshr 0.3.0` (exit 0) |
| `dist/dshr` (70,332,560 bytes, mtime 18:47:57) | `a2980cb937e6457082462b5965996bc7650eeca2b3bea2ad14354461fd2c86f1` | identical to `target/release/dshr` (`diff -q` exit 0); `--version` → `dshr 0.3.0` |
| `dist/dshr.app/Contents/MacOS/dshr` | `02dcf9b151ffdd3abb85c76c7057d0fd0fd8b426fc34bd7e94fc8066b9ef2b46` | bundled CLI `--version` → `dshr 0.3.0` (exit 0) |
| `dist/dshr.app/Contents/MacOS/dshr-desktop` | `2ba61b762f73c2a8e11de3150380aeb5216140afd379b02049273b3849d5c1a6` | GUI executable hash; not launched by t21 |
| `dist/dshr.app/Contents/Info.plist` | `5a058b2be1bbe2aeab5726b1b87cf91f6202480a483a56fa86149295e44bfc45` | `CFBundleShortVersionString` remains `0.1.0` (pre-existing; see §5) |
| `dist/dshr.app/Contents/Resources/dshr.icns` | `4b67078e2eb86ed52b4cacd1ccd8139a515c39c2447928abcc3af3e0f2459668` | bundle resource |
| `dist/dshr.app/Contents/_CodeSignature/CodeResources` | `ae30f657c12509a10b37a2bc3f36c141bea6990b61695676c51351ce362004b9` | bundle signature resource |
| `/Applications/Dark Harness.app` (all five files above) | same five hashes as `dist/dshr.app` | `diff -qr dist/dshr.app "/Applications/Dark Harness.app"` → exit 0 (no differences); codesign valid for both |
| `/Applications/Dark Harness.app/Contents/MacOS/dshr` | `02dcf9b151ffdd3abb85c76c7057d0fd0fd8b426fc34bd7e94fc8066b9ef2b46` | `--version` → `dshr 0.3.0` (exit 0) |

- `codesign --verify --deep --strict --verbose=2 dist/dshr.app` → exit 0
  ("valid on disk", "satisfies its Designated Requirement").
- `codesign --verify --deep --strict --verbose=2 "/Applications/Dark Harness.app"`
  → exit 0 (same result).
- Installed bundle and rebuilt dist are byte-identical file-for-file (5 files,
  `diff -qr` exit 0). The installed CLI binary starts and reports `dshr 0.3.0`.
- `target/debug/dshr` is the binary exercised by the full e2e (490/490); its
  sha256 is the same one V2 verified after t16/t18.

## 2. Commands and exit codes

Fresh logs: [docs/reports/2026-12-22-post-int-verification/auto](../reports/2026-12-22-post-int-verification/auto).

| # | Command | Exit | Observed result | Log |
|---|---|---:|---|---|
| 1 | `./formal/run_tlc.sh` | 0 | 10/10 pairs ok; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127 distinct states; `all models checked` | [run_tlc.log](../reports/2026-12-22-post-int-verification/auto/run_tlc.log) |
| 2 | `./formal/run_negative.sh` | 0 | 16 negative controls + 20 witnesses reproduced; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-post-int-verification/auto/run_negative.log) |
| 3 | `cargo test -p dshr-server -p dshr-agent -p dshr-llm-deepseek -p dshr-kernels` | 0 | **318 passed, 0 failed, 1 ignored** (server 237, agent 51, deepseek 22 + 1 ignored, kernels 8) | [cargo-test-suite.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-suite.log) |
| 4 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warnings, 0 errors | [cargo-check-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-check-desktop.log) |
| 5 | `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed | [cargo-test-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-desktop.log) |
| 6 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **490/490 checks passed**, 0 FAIL | [web-e2e.log](../reports/2026-12-22-post-int-verification/auto/web-e2e.log) |
| 7 | `python3 scripts/check-doc-pairs.py` | 0 | **159 pairs checked** (158 before adding this report pair), 0 problems | [check-doc-pairs.log](../reports/2026-12-22-post-int-verification/auto/check-doc-pairs.log) |
| 8 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 of 74 reference ui), 35 owner decisions, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-post-int-verification/auto/check-vendor-inventory.log) |

Notes: the fresh `plugins_live` binary took 145.79 s because its temporary home
downloaded the Node runtime from nodejs.org (the test passed 29/29). The fresh
web-e2e was 490/490 with 0 FAIL; the fresh cargo suite still includes
`turn_delivery` 3/3, `plugin_index` 9/9, `quality_settings` 6/6, `http` 64/64
and the permission regressions (all passed). No command was skipped.

## 3. Re-binding of prior verdicts

| Prior verdict | Previous binding | Re-bound on current bytes |
|---|---|---|
| **t8** RV2 market review PASS | earlier plugin/settings revision | **PASS re-bound**: fresh e2e 490 includes market Retry/cache=hit/honest install-failure/real install to installed+enabled, and the fresh suite includes `plugin_index`/`plugins_market`. |
| **t10** RV4 TLA+ review PASS | earlier tree | **PASS re-bound**: fresh `run_tlc.sh` 10/10 and `run_negative.sh` 16+20; same state counts. |
| **t15** V1 round-3 verification PASS | debug binary `d281ad00…` (pre-t16/t18) | **PASS re-bound** to `d990cbb7…` debug binary and the fresh 318/490 gates; earlier round-3 report/logs remain history. |
| **t17** RV1 round-2 Settings review PASS | t16 tree | **PASS re-bound**: fresh e2e 490 includes the RV1 closures (browser tab/link-opening, real ZIP import, workspace-write default, Subagent multi-select, max_parallel, 409 draft, Creator turn, discovery create). |
| **t19** RV3 round-2 I3 review PASS | t18 tree | **PASS re-bound**: fresh suite runs the final-prose cancel tests, the no-failure-text log test and the idle-tail budget test; fresh e2e includes 22 I3 checks. |
| **t20** V2 post-repair verification PASS | debug binary `d990cbb7…` (no artifact identity for the other outputs) | **PASS re-bound and extended**: same debug sha256, plus fresh hashes for release, dist, dist app and installed app; all fresh gates repeated here. |

The t11 INT report (docs-only changes, fresh artifact rebuild/install) is
confirmed by the hashes in §1 and the fresh gates in §2. The RV1-F1…F8,
RV3-F1…F3 and earlier V1/V2 findings remain closed; **no open findings remain**.
This report supersedes the old byte bindings for final acceptance; earlier
reports stay as history.

## 4. Functional evidence on the current bytes

- **Settings/market/latency:** fresh web-e2e 490/490 covers the official
  Settings shell (Web and `desktop=1`), Custom group + Creator, PTC/Minimal
  gating, Models reasoning/drag/third-party/protocols, Desktop Nightly unlock
  and confirmation, Remote QR/pairing/devices, Plugins Save/Reset, market real
  install and failure branches, and I3 progress/retry/timeout/idle/cancel/
  queue/restart. The fresh 318-test suite includes the four permission
  regressions and `permission_default_preset_is_official_and_applies_to_new_sessions`
  (all ok), the final-prose cancel tests, the no-failure-text log test, and the
  header-stall + idle-tail budget test.
- **TLA+:** fresh `run_tlc.sh` 10/10 pairs and `run_negative.sh` 16 negative +
  20 witness controls; state counts unchanged (TurnDelivery 1891/1891,
  MarketInstall 7800/7800, SettingsWrite 4127, old models unchanged).
- **Installation:** installed app is byte-identical to dist (diff exit 0),
  codesign valid on both, installed CLI `--version` prints `dshr 0.3.0`, exit 0.
- No product code, assets, formal models or scripts were changed by t21; only
  docs/reports were added.

## 5. Residual non-blocking limitations (not re-claimed as implemented)

- **Discovery UX nuance (RV1-F8):** Custom Add-provider picker is a checkbox
  list with Add selected/remove/empty/error; no search, Select all/Deselect all
  or monospace original model id from R0 §2.4. Full discovery polish is not
  claimed.
- **Logging nuance (RV3-F2):** `end_with_attempt` can log up to 400 characters
  of classified error text; credentials are not composed into it, and observer
  retry logs omit failure_message entirely (unit-tested).
- **Stored-only namespaces:** runtime application exists for
  `tools.max_parallel`, `permission.defaultPreset` and Subagent
  maxDepth/maxActive/enabled/allowedModels; remaining namespaces are stored
  settings without runtime claims.
- **Responses/Gemini adapters:** UI exposes the choices; Host returns a typed
  unsupported-protocol error; no end-to-end support is claimed.
- **i18n:** custom Dark Harness pages are en/ru with English fallback; the
  official shell switches all eight live.
- **TLA+ boundaries:** seconds, network, bytes, SSE/HTTP codes, npm/git
  downloads, JSON/YAML, fsync and process signals are not modelled; liveness is
  eventual under fairness. The 16 negative controls cover bug-relevant
  invariants, not every structural invariant one-for-one.
- **Desktop/coverage:** t21 did not launch the Tauri GUI or drive it manually;
  coverage is the live `desktop=1` shell, desktop tests 73+3, `--version` on the
  bundled CLI, codesign and the bundle comparison. The full 490-check e2e ran
  on `target/debug/dshr` (`d990cbb7…`), not on the release/installed binary.
  There is no replay of 50+ `tool_result`; I3-09 relies on the agent
  post-tool_result test plus the e2e stall path. Full UI draft retention on 409
  is claimed only for Models (e2e).
- **Packaging label:** `dist/dshr.app` and installed
  `Contents/Info.plist` still declare `CFBundleShortVersionString = 0.1.0`
  (pre-existing); the CLI binaries report `dshr 0.3.0`. This is recorded, not
  claimed as a 0.3.0 bundle-version change.
- **No commit was made:** t11/t20/t21 changes and reports remain in the working
  tree; an older app backup is in `/tmp/DarkHarness-app-old-3eb759b28455.app`.
  Earlier accepted parity boundaries (STATUS, filelink/parity reports) are
  unchanged.

## 6. Artifacts, reproduction and final verdict

- Fresh logs: [run_tlc.log](../reports/2026-12-22-post-int-verification/auto/run_tlc.log),
  [run_negative.log](../reports/2026-12-22-post-int-verification/auto/run_negative.log),
  [cargo-test-suite.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-suite.log),
  [cargo-check-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-check-desktop.log),
  [cargo-test-desktop.log](../reports/2026-12-22-post-int-verification/auto/cargo-test-desktop.log),
  [web-e2e.log](../reports/2026-12-22-post-int-verification/auto/web-e2e.log),
  [check-doc-pairs.log](../reports/2026-12-22-post-int-verification/auto/check-doc-pairs.log),
  [check-vendor-inventory.log](../reports/2026-12-22-post-int-verification/auto/check-vendor-inventory.log),
  [artifact-sha256.log](../reports/2026-12-22-post-int-verification/auto/artifact-sha256.log),
  [app-bundles.log](../reports/2026-12-22-post-int-verification/auto/app-bundles.log),
  [bundle-versions.log](../reports/2026-12-22-post-int-verification/auto/bundle-versions.log).
- Prior reports: [V2 post-repair](2026-12-22-post-repair-verification.en.md),
  [V1 round 3](2026-12-22-verification.en.md),
  [final integration](2026-12-22-final-integration.en.md),
  [latency fix](2026-12-22-latency-fix.en.md),
  [settings parity](2026-12-22-settings-parity.en.md).
- **Final verdict: PASS** for t21 — all fresh gates green on the current bytes,
  installed app identical to rebuilt dist and its CLI reports `dshr 0.3.0`, all
  prior verdicts re-bound here, no open findings; §5 lists what is not claimed.
