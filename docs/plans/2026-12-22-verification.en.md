[Русский](2026-12-22-verification.md) | English

# V1 round 3. Final independent verification of I1–I4 after t14 (R0 → actual)

> **Historical report.** It covers the pre-t16/t18 binary `d281ad00…`. The
> current final verdict for the present bytes is in
> [V2 post-repair verification](2026-12-22-post-repair-verification.en.md).

- **Date:** 2026-12-22 (Europe/Moscow); fresh commands ran 2026-12-21 14:44 UTC
  onward.
- **Task:** t15 (verification-round-3), member `verification-qa`, attempt id
  `9d80da12-eb95-4056-a02c-162dc09a72fb`. Verification only; no product code was
  changed by this pass.
- **Tested bytes:** `git rev-parse HEAD` =
  `514b7ebcce281399f4612d7ebfb45a76170b42b2` + 103 changed/untracked paths;
  `target/debug/dshr` mtime 2026-12-21 17:38:19 +03:00, sha256
  `d281ad000767c79043feac41dc6ef087efb34c4344aab3e9d89aa44a219cd6b1`
  (`--version` → `dshr 0.3.0`). No product source was newer than the binary.
- **Verdict: PASS.** All V1 findings (V1-F1…V1-F7), both round-2 findings
  (V2-F1, V2-F2) and every command gate are green on fresh runs. I1 Settings is
  now functionally at the R0 scope: Web + Desktop official shell, conditional
  Account, full Remote QR/pairing/devices, real Agent preset roster with visible
  Custom group and Creator, full Desktop Update channel with Nightly unlock and
  confirmation, Models reasoning/drag/third-party/protocols, attribution and
  documentation. I2/I3/I4 remain confirmed. Residual non-blocking notes are in §7.

## 1. Commands and exit codes

Fresh logs: [round3/auto](../reports/2026-12-22-verification/round3/auto).

| # | Command | Exit | Observed result | Log |
|---|---|---:|---|---|
| 1 | `./formal/run_tlc.sh` | 0 | 10/10 pairs ok; TurnDelivery 1891, MarketInstall 7800, SettingsWrite 4127 distinct states; `all models checked` | [run_tlc.log](../reports/2026-12-22-verification/round3/auto/run_tlc.log) |
| 2 | `./formal/run_negative.sh` | 0 | 16 negative controls + 20 witnesses reproduced; `all negative and witness controls reproduced` | [run_negative.log](../reports/2026-12-22-verification/round3/auto/run_negative.log) |
| 3 | `cargo test -p dshr-server` | 0 | **234 passed, 0 failed, 0 ignored**; 21 test binaries all ok | [cargo-test-server.log](../reports/2026-12-22-verification/round3/auto/cargo-test-server.log) |
| 4 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | 0 | `Finished dev profile`; 2 dead-code warnings, 0 errors | [cargo-check-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-check-desktop.log) |
| 5 | `cargo test --manifest-path crates/desktop/Cargo.toml --locked` | 0 | 73 + 3 passed, 0 failed (incl. `nightly_channel_requires_unlock_and_persists`) | [cargo-test-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-test-desktop.log) |
| 6 | `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | 0 | **470/470 checks passed**, 0 FAIL | [web-e2e.log](../reports/2026-12-22-verification/round3/auto/web-e2e.log) |
| 7 | `python3 scripts/check-doc-pairs.py` | 0 | **156 pairs checked**, 0 problems | [check-doc-pairs.log](../reports/2026-12-22-verification/round3/auto/check-doc-pairs.log) |
| 8 | `python3 scripts/check-vendor-inventory.py` | 0 | clean: 41 vendored (39 of 74 reference ui), 35 owner decisions, 41 provenance | [check-vendor-inventory.log](../reports/2026-12-22-verification/round3/auto/check-vendor-inventory.log) |
| 9 | `python3 docs/reports/2026-12-22-verification/round3/settings_probe3.py` | 0 | independent Nightly/unlock/confirm + Custom-group probe, JSON + screenshots | [settings_probe3.stdout](../reports/2026-12-22-verification/round3/auto/settings_probe3.stdout), [settings_probe3.json](../reports/2026-12-22-verification/round3/auto/settings_probe3.json) |

Round-1 and round-2 logs remain in `docs/reports/2026-12-22-verification/auto/`
and `round2/`; they document earlier findings and are superseded by this verdict.

## 2. TLA+ (I4) — PASS

| Model | Positive configs | Distinct states | Safety invariants | Temporal properties |
|---|---|---:|---|---|
| `TurnDelivery` | `.cfg`, `Live.cfg` | 1891 / 1891 | `TypeOK`, `BusyExclusive`, `AssistantOnlyAfterStart`, `ToolUseMatched`, `TerminalClean`, `TerminalRecorded`, `QueueFIFO`, `CancelMonotonic`, `NoLostTurnRecord` | `AcceptedTurnTerminal`, `PendingQuestionResolved` with `Fairness` |
| `MarketInstall` | `.cfg`, `Live.cfg` | 7800 / 7800 | `TypeOK`, `PreviewFromSelected`, `InstallTargetExact`, `InstallRequiresConfirm`, `NoIncompatibleInstall`, `ScriptsOnlyWithOptIn`, `NoFalseInstalled`, `ErrorNotSticky`, `OriginTruthful` | `RetryEventuallySucceeds`, `InstallEventuallyDecided` |
| `SettingsWrite` | `.cfg` | 4127 | `TypeOK`, `NoLostUpdate`, `ConfigRevisionAtomic`, `RevisionMonotonic`, `StaleRejected`, `ConflictReturnsCurrent`, `MirrorConsistent`, `LockSerializes` | `RevisionNeverDecreases` |

- Fresh `all models checked` (10 pairs; old counts 84100, 9216, 1369850, 67, 67
  unchanged). Fresh negative run: 16/16 controls violate the named
  invariant/property and 20/20 witnesses reach the target — non-vacuity holds.
- Model-to-code claims remain true: F10 `end_with_attempt`
  (`crates/agent/src/lib.rs:518`), F11 `NEGATIVE_CACHE_TTL = 2 s`
  (`crates/server/src/plugin_index.rs:43`), F12 crash-window recovery
  (`crates/server/src/settings_api.rs:47,106,181`), F13 lock+fence for
  model/search writers (regression tests pass in the fresh 234; `http.rs` 60,
  `plugin_index.rs` 9, `quality_settings.rs` 6, `turn_delivery.rs` 2).
- `docs/formal/README{,.en}.md`, `AUDIT{,.en}.md`,
  `docs/testing/test-cases{,.en}.md` and `tla-coverage-audit{,.en}.md` still
  reference the models; time/network/external-process boundaries are documented.
  No TLA findings.

## 3. Settings (I1) — PASS

### 3.1. V2-F1 (Desktop Update channel) — closed

Independent `round3/settings_probe3.py` opens the `desktop=1` shell on a clean
home and drives the real DOM:

- initial channel: `stable`, options `["stable","beta"]` (locked — no Nightly);
- five clicks on the Update-channel title open the official warning dialog
  "Switch to nightly updates? … Nightly builds contain changes that have not
  been fully tested… Cancel / Switch to nightly"; **Cancel** leaves options
  `["stable","beta"]` and no unlock marker;
- confirming the warning yields value `nightly`, options
  `["stable","beta","nightly"]`, toast `Update channel changed`, writes
  `<home>/desktop-update-nightly-unlocked` = `1` and
  `<home>/desktop-update-channel` = `nightly`;
- selecting Stable opens "Switch update channel? Switch the update channel from
  Nightly to Stable? Cancel / Switch channel"; **Cancel** keeps value `nightly`
  and the file unchanged.
- Fresh e2e additionally observes the spinner via MutationObserver, confirm-cancel
  writes nothing, persistence across a hard reload (`nightly` + unlocked after
  reload), and switching back to Stable while the unlock persists. Desktop tests
  73+3 pass, including `nightly_channel_requires_unlock_and_persists`; server
  tests include `desktop_update_channel_nightly_requires_unlock_and_persists`.
- Code: `UpdateChannel::Nightly`, `nightly_unlocked`/`unlock_nightly`, locked
  refusal and nightly release parsing (`crates/desktop/src/updates.rs:48-146,374-381`);
  Tauri command `unlock_nightly_channel` and nightly branch in
  `save_update_channel_form` (`crates/desktop/src/main.rs:98-130`); server
  `/v1/desktop/update|channel|unlock-nightly` (`crates/server/src/lib.rs:743-746`,
  `settings_api.rs:613-690`); UI `channels.push("nightly")` only when unlocked,
  dialog/confirm/spinner/toast (`crates/server/assets/next/settings-panels.js:2061-2215`).

### 3.2. V2-F2 (Custom Agent-preset group) — closed

Independent probe on both shells:

- groups `["builtin","custom"]`; the Custom group is visible, has the empty-state
  text "No custom presets yet. Use Creator to make the first one.", the real
  `Creator` button is inside the Custom group (`creatorInsideCustom: true`,
  `creatorOutside: false`); preset ids include `coding, plan, question,
  orchestration, ptc, minimal`;
- Web groups are also `["builtin","custom"]`, while Web nav stays
  `["General","Models","Agent presets","Remote connection"]` and Desktop nav
  `["General","Models","Agent presets"]`;
- Fresh e2e asserts builtin + custom groups, `data-agent-preset-group-empty="custom"`,
  Creator inside the Custom group, no Creator outside groups, plus PTC/Minimal;
- Code: `settings-panels.js:1826-1830` keeps `custom` when empty and renders the
  empty-state marker; Creator card is part of the Custom group; Host roster
  `agent_presets.rs:145-148` supplies the group.

### 3.3. Earlier findings — still closed

- **V1-F1:** Desktop tray/menu Settings goes through `open_app_settings` →
  `open_settings_shell` → `settings_shell_url` (`?…&desktop=1#settings`) in the
  main official-shell webview; the legacy `crates/desktop/ui/settings.html` is
  deleted; initial window uses `desktop_shell_url` (`app.rs:179`); desktop tests
  assert the URL helpers.
- **V1-F2:** no real account service → no `settings.section account`
  registration; Account is absent in both live probes (nav has no Account).
- **V1-F3:** Remote connection is Web-only with real Host endpoints
  (`remote_connection.rs`) and QR/pairing/device UI; fresh e2e still passes
  one-time QR, replay refusal, Approve/Deny, sign-out, cancel, expiry, and the
  Desktop shell registers no Remote section.
- **V1-F4:** real `agent_presets.rs` endpoints (`list/read/composed/select/creator`),
  PTC/Minimal gated by Show coding view, real read-only YAML, Creator creates a
  real session; residual Custom-group part is closed in §3.2.
- **V1-F5:** probe (round 2) and fresh e2e: Reasoning levels editor, draggable
  rows + move buttons, third-party provider tab and catalogue, four protocol
  options; reasoning/order persist in `models.yaml`, RouterAI profile+credential
  really saved; Responses/Gemini return a typed unsupported-protocol error.
- **V1-F6:** `THIRD_PARTY_NOTICES{,.en}.md` list the MIT package;
  `crates/server/assets/vendor/ui-settings-general/` has LICENSE/README/checksums;
  `decisions.json:255-260` has real tarball provenance; inventory clean.
- **V1-F7:** `check-doc-pairs` exit 0, 156 pairs; report pair included.

### 3.4. Independent probes and other fresh evidence

- Web shell: official dialog 824×800, nav `General, Models, Agent presets,
  Remote connection` (no Account), Remote page with QR create/pairing/devices;
  General representative rows save/persist/reload, 409 conflict, typed 400;
  Plugins Installed/Discover + four pages order, Save→`tools.max_parallel`,
  reload, Reset, invalid number rejection — all PASS in fresh 470-check e2e.
- Desktop `desktop=1` shell: official dialog 824×800, nav `General, Models,
  Agent presets`; Update channel row present; no Remote/Account.
- Round-1 eight-language live probe (en, zh, ja, es, fr, de, ru, pt all changed
  `<html lang>` and headings without reload) covered a path unchanged since; fresh
  e2e again checks ru/en live, no raw keys, reload and `html lang`.
- Probe 3 screenshots: [locked channel](../reports/2026-12-22-verification/round3/screens/settings3-desktop-update-channel-locked.png),
  [nightly channel](../reports/2026-12-22-verification/round3/screens/settings3-desktop-update-channel-nightly.png),
  [desktop custom group](../reports/2026-12-22-verification/round3/screens/settings3-desktop-agent-presets-custom.png),
  [web custom group](../reports/2026-12-22-verification/round3/screens/settings3-web-agent-presets-custom.png).
- Round-2 probe/screenshots remain available under
  `docs/reports/2026-12-22-verification/round2/` for the full Settings tour
  (Models reasoning/drag/protocols, PTC/Minimal/Creator, Remote controls).

## 4. Plugin market (I2) — PASS

Fresh 470-check e2e still passes every market check: failed index shows the
localized cause + URL + Retry; Retry bypasses the cached failure and lists
plugins after upstream recovery; follow-up failure logs `cache=hit` with no
upstream attempt; 502 line contains route, URL, reason, cache, duration and
upstream attempt; two indexes switch/persist; preview exact package/version;
confirm creates the real `home/cordis/packages/<pkg>/package.json` dependency,
the plugin is visible and enabled in `/v1/plugins/installed` +
`/v1/plugins/status`, Installed tab enabled, reopened Market marks installed;
failed install shows localized error + output and never claims Installed;
clean-home default Market preview works. Fresh server tests: `plugin_index`
9/9, `plugins_market` 4/4. No I2 findings.

## 5. Turn latency (I3) — PASS

Fresh 470-check e2e includes and passes the scaled turn-delivery scenario:
progress ≤2 s, retry fields, timeout terminal error, journal
`assistant_attempt`+`turn_end(error)`, summary failed/running=false, next turn
accepted; mid-stream idle timeout after partial text; cancel within the 2 s CI
allowance with `turn_end(cancelled)`; persisted queue FIFO exactly once;
kill/restart closes the interrupted turn; React shows official retry text and a
live status pill. Fresh cargo tests pass `turn_delivery` 2/2 plus the agent/llm
regressions. Constants unchanged: 25 s attempt, 60 s stream idle, 5 retries;
default header-stall budget 6×25 + 17.05 = 167.05 s. No infinite-silence path
found; residual notes in §7. No I3 findings.

## 6. R0 criterion matrix (round 3)

| Criterion | Verdict | Evidence |
|---|---|---|
| I1-01 opens, 824×800, nav 212, mobile, Esc/focus, Mod+/; Desktop entry | **PASS** | Web + desktop=1 probes 824×800 official modal; Desktop tray URL code/tests (`?…&desktop=1#settings`); legacy template deleted; fresh e2e mobile strip/open checks. |
| I1-02 five-section order, account hidden without credential, Remote absent on Desktop | **PASS** | Live probes: Web nav 4 without Account, Desktop nav 3 without Account/Remote; conditional registration in code; fresh Desktop e2e assertion. |
| I1-03 all General rows/values, change/persist/reload | **PASS** | General rows/persist/reload PASS; Desktop Update channel now Stable/Development/Nightly with unlock warning, confirm/cancel, spinner, toast and reload persistence (probe 3 + e2e + desktop/server tests). |
| I1-04 eight languages live, html lang, persist, fallback en | **PASS** | Round-1 probe all 8 changed live; unchanged path; fresh e2e ru/en live/no raw keys/reload; Language select 8 options. |
| I1-05 full Models editor and retry policy | **PASS** | Probe: reasoning editor, 2/2 draggable, move buttons, both Add-provider tabs, third-party catalogue, four protocols; fresh e2e persists `reasoning_efforts`, order, real RouterAI profile; Responses/Gemini typed Host error (non-blocking residual §7). |
| I1-06 Account conditions | **PASS** | No account service → Account section not registered; live probes show no Account/`[data-settings-section="account"]`; local-key custom page removed. |
| I1-07 Agent presets built-in/custom, default, YAML, Creator, gating | **PASS** | Probe: groups `builtin`+`custom`, visible empty Custom state, Creator inside Custom (not outside); PTC/Minimal, real YAML, default persistence, gating, Creator real Session all PASS in fresh e2e. |
| I1-08 Remote connection Web-only QR/pairing/devices | **PASS** | Fresh e2e QR single-use/Approve/Deny/sign-out/cancel/expiry; probe Web page controls; Desktop has no section. |
| I1-09 Plugins tabs, 4 pages order, fields/Save/Reset, hidden if unserved | **PASS** | Fresh e2e: Installed/Discover, four pages in order, fields, Save→`tools.max_parallel`, reload, Reset, invalid rejected. |
| I1-10 no JSON Quality/Web-search in Settings; Web search on Plugins | **PASS** | Fresh e2e legacy panel gone, 0 `<pre>`; probe no JSON; Web search fields on Plugins. |
| I1-11 real configForms snapshot, unified document, 409, SSE, writable=false | **PASS (API)** | Fresh 234 server tests include host_settings conflict/read-only/projections/config-forms fence; e2e 409/400; UI draft retention on 409 is an API-level coverage note (§7). |
| I1-12 8 official locales incl. ru live, no raw keys | **PASS** | Official shell 8 dictionaries + round-1 live 8 probe; fresh ru/en e2e; custom DSH pages en/ru fallback en (allowed). |
| I1-13 MIT attribution in notices/registry | **PASS** | THIRD_PARTY_NOTICES{,.en}.md rows/provenance; decisions.json real tarball provenance; vendor package with LICENSE; inventory clean 41/35/41. |
| I2-01…I2-07 market | **PASS** | Fresh e2e market checks all pass; server tests `plugin_index` 9/9, `plugins_market` 4/4; details §4. |
| I3-01…I3-10 latency | **PASS** | Fresh e2e I3 scenario + `turn_delivery` 2/2; details §5; residual §7. |
| I4-01…I4-06 TLA | **PASS** | Fresh `run_tlc` 10/10, `run_negative` 16+20; docs/tests references intact; details §2. |

## 7. Residual risks and coverage notes

- **Responses/Gemini adapters are not implemented** (declared limit): the UI
  offers both choices and the Host returns a typed unsupported-protocol error.
  R0 I1-05 asks for the choices/editor; end-to-end provider support for these
  two protocols is not present. Not a blocker for the Settings parity accepted
  here.
- **Custom DSH pages i18n:** en/ru only, other six languages fall back to
  English; the official shell switches all eight live (round-1 probe). I1-04
  allows fallback to English for missing translations.
- **I3 idle tail:** the 167.05 s default header-stall budget does not include a
  final attempt that returns headers and then idles 60 s (≈202 s corner). The
  1 s heartbeat continues and the terminal is bounded.
- **Coverage:** I3-09 still relies on the agent post-tool_result progress test
  plus the e2e stall path, not a 50+ tool_result replay; I1-11 draft retention
  on 409/reconnect is covered at API level only; t15 did not drive the Tauri
  desktop UI itself (desktop=1 live shell variant + desktop tests + code/URL
  inspection). Round-1 full 344-test run covered the other four packages; this
  round ran the contract `cargo test -p dshr-server` (234) plus desktop tests.
- No product code, assets, formal models or scripts were modified by this
  verification; new files are under `docs/plans/` and
  `docs/reports/2026-12-22-verification/round3/`.

## 8. Reproduction and artifacts

- Fresh logs and exit codes: [run_tlc.log](../reports/2026-12-22-verification/round3/auto/run_tlc.log),
  [run_negative.log](../reports/2026-12-22-verification/round3/auto/run_negative.log),
  [cargo-test-server.log](../reports/2026-12-22-verification/round3/auto/cargo-test-server.log),
  [cargo-check-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-check-desktop.log),
  [cargo-test-desktop.log](../reports/2026-12-22-verification/round3/auto/cargo-test-desktop.log),
  [web-e2e.log](../reports/2026-12-22-verification/round3/auto/web-e2e.log),
  [check-doc-pairs.log](../reports/2026-12-22-verification/round3/auto/check-doc-pairs.log),
  [check-vendor-inventory.log](../reports/2026-12-22-verification/round3/auto/check-vendor-inventory.log).
- Independent probe 3: [settings_probe3.py](../reports/2026-12-22-verification/round3/settings_probe3.py),
  [settings_probe3.json](../reports/2026-12-22-verification/round3/auto/settings_probe3.json),
  [settings_probe3.stdout](../reports/2026-12-22-verification/round3/auto/settings_probe3.stdout),
  [screens/](../reports/2026-12-22-verification/round3/screens/).
- Verdict: **PASS** for t15 — no open findings; all R0 criteria above pass with
  the residual limits noted in §7.
