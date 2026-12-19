[Русский](b8-non-elevated-2026-12-19.md) | English

# B8: strict run on the non-elevated D-10 stand (2026-12-19)

> **Native acceptance (2026-12-19): final `b8_verdict: passed`.** This report
> remains historical for the QEMU/TCG diagnostics; the acceptance run on native
> Windows Server 2019 x64 is [b8-native-2026-12-19.en.md](b8-native-2026-12-19.en.md).

> **Retest t17 (2026-12-19, after t15/t16, final tree):** rebuilt `dshr.exe`
> sha256 `6c6b97e1…c796` (78 304 768 B) and test exe `d753e9cc…aa1d`; guest
> hashes matched; baseline cleaned again (`manual_aces_before=[]`).
> 1) strict Cordis `cordis_sidecar_starts_from_helper_only_aces` — **PASSED**
> (105.96 s): `acl_restored_after_run=true`, `acl_restored_after_repeat=true`,
> `profile_cleanup` asserted (exact DACL restored, per-run ACE removed,
> journal/state clean), marker `outside=DENIED secret=DENIED node=v24.21.0`,
> repeat_ok=true, `startup_timeout_secs=30` without override; `acl_before==acl_after` (icacls).
> 2) A-3 ACL live — **7/7 passed** (job 0032, all exit=0: 26.09/11.52/42.85/
> 35.62/41.13/17.86/27.68 s).
> 3) `npx_cmd_shim_is_executable`: as-is — FAILED on TCG (85.97 s, `:1326`,
> 60 s test-level `DSHR_SANDBOX_TIMEOUT_SECS`); diagnostic run with that timeout
> set to 240 (test only, production 30 s defaults untouched) — **PASSED**
> (47.74 s) → TCG timing, not a product defect.
> Outcome: `b8_verdict: blocked_external` — the only remaining boundary is that
> QEMU/TCG is not an acceptance stand per §5.1 (a native/self-hosted Windows x64
> non-elevated run is required). The sections below are the historical first run t3.


> **Update t15 (2026-12-19):** after the A-3 fixes all 7 live ACL tests passed on
> the same stand (non-elevated `b8user`): [a3-acl-live-2026-12-19.en.md](a3-acl-live-2026-12-19.en.md).
> The "A-3 ACL live tests: 0/7" section below is the historical first run; the B8
> verdict (`blocked_external`, QEMU/TCG is not an acceptance stand) is unchanged.

**`b8_verdict: blocked_external` — B8 is NOT closed.** The strict test
`cordis_sidecar_starts_from_helper_only_aces` passed under the standard `b8user`
(`test_verdict: passed`), but the §5.1 acceptance conditions are not met: the
stand is QEMU/TCG (diagnostics only); after `dshr prompt` the secret stays
hardened (`acl_restored_after_run=false`, `acl_restored_after_repeat=false`);
all 7 Windows live ACL tests for A-3 failed. Machine-readable manifest:
[b8-non-elevated-2026-12-19.json](b8-non-elevated-2026-12-19.json).

## Who, where, when

- D-10 stand: QEMU 11.1.4, TCG (multi-threaded), Windows 11 Enterprise
  Evaluation 24H2 **10.0.26100.10251** x64 (UBR grew from 1742 after Windows
  Update while the VM was idle). Image `.vm/win11.qcow2` (mutable, sha256 not
  computed); ISO sha256 `755a90d4…622ae`.
- User: `DESKTOP-SUFJGS1\b8user`, SID `…-1002`, `Users` only, Medium integrity,
  `IsAdmin=False`, interactive console session 1 (`WinSta0`,
  `UserInteractive=True`), task `dshr-d10-agent` (AtLogOn, InteractiveToken,
  Limited). Same non-elevated logon as in D-10.
- Node exactly `v24.21.0`: `C:\b8\d10\node-v24.21.0-win-x64\node.exe`
  (sha256 `ba4e6d11…c6c32`), absolute `DSHR_NODE`, `DSHR_RUNTIME_AUTO=0`.
- Binary: release `x86_64-pc-windows-gnu` `dshr.exe`, 78 291 456 B,
  sha256 `764e9a9691ad1b123595801b0c25317ed93a96bffd8951e80a07041dc18341a0`
  (HEAD `3119e84` + uncommitted A-3/t12 etc., built 19:00 local). It was placed
  at the `CARGO_BIN_EXE_dshr` path embedded in the test exe:
  `C:\Users\maksim\DeepSeekHarnessRust\target\x86_64-pc-windows-gnu\debug\dshr.exe`.
- Test exe `windows_sandbox.exe` (build `0f5b5412…`, sha256 `15c47462…88d01`) was
  run from `C:\b8\d10\b8test` via `scripts/windows-d10/run-b8-test.cmd` jobs
  `0010…0014` in the b8user session.
- Run time: strict B8 — `16:18:53Z–16:22:24Z` (135.88 s); other batches —
  `16:24Z–16:31Z`. Manifest — `2026-12-19T16:32:08Z`.

## Baseline ACL before the run

Before the strict test `manual_aces_before=[]`. To get there, the S-1-15-2-2
metadata ACEs (`0x100080`) left on ancestors by earlier helper rounds were
removed (`C:\`, `C:\Users`, `C:\Users\b8user\AppData\Local\Temp` and parents,
`C:\b8`, `C:\b8\d10`); after cleanup every ancestor reports S-1-15-2-2=0
(`scripts/windows-d10/clean-baseline*.ps1`). No other ACL change was made.
After the run the helper itself added S-1-15-2-2 to the expected ancestors
(`manual_aces_after`: the Temp chain, `C:\b8\d10`, `C:\b8`, `C:\`, etc.).

## Strict B8 (cordis): what passed

`windows_sandbox.exe --ignored --exact cordis_sidecar_starts_from_helper_only_aces --nocapture`,
`DSHR_REQUIRE_LIVE=1`, default policy, `startup_timeout_secs=30` (no override,
asserted by the test; `startup_timeout_overridden=false`):

- `cordis__probe__probe` registered; `bootstrap.mjs` written;
- marker: `outside=DENIED secret=DENIED node=v24.21.0`; no outside file;
- B-repeat: the second `dshr prompt` also succeeds (`repeat_ok=true`);
- helper-only ACE: `manual_aces_before=[]`, the grants were added by the helper;
- `dshr cordis timing: mcp-startup 12.806s`, `ready 12.809s`;
  helper: `build 6.27s`, `hardening 46ms`, `spawn 209ms`, `setup 7.54s`
  (under TCG the first node-dir grant takes 5.47 s);
- `test result: ok. 1 passed; 0 failed; finished in 135.88s`.

## Strict B8: what is NOT met

- **ACL not restored after exit**: `acl_restored_after_run=false` and
  `acl_restored_after_repeat=false`. After the prompt `.env` has
  `b8user:(F) Administrators:(F) SYSTEM:(F)` — inheritance disabled.
  The helper is killed when the long-lived MCP client is dropped
  (`kill_on_drop`), so its post-wait restore does not run; the prompt flow does
  not call `dshr sandbox repair`. The journal allows restoration (repair / next
  `begin`), but §5.1 requires the ACL restored after exit.
- **The stand is not acceptance-eligible**: QEMU/TCG is diagnostics only per
  §5.1; there is no native non-elevated Windows x64 / self-hosted runner here.
- **A-3 live tests**: 0/7 passed (below).
- `npx_cmd_shim_is_executable` failed (below).

## Other targeted tests (D-10, b8user)

| Test | Class | Result |
|---|---|---|
| `cordis_sidecar_starts_from_helper_only_aces` | B8 | passed, 135.88 s (but see "not met") |
| `direct_node_plugin_in_appcontainer` | A | passed, 13.52 s |
| `mcp_cmd_shim_outside_workspace` | C | passed, 10.45 s |
| `npx_cmd_shim_is_executable` | C | **failed**, 95.60 s — assert `windows_sandbox.rs:1256`: "npx failed without an explicit network/cache error"; output was only the helper timing line (looks like the 60 s `DSHR_SANDBOX_TIMEOUT_SECS` hit under TCG; re-check on native) |
| `setup_timeout_does_not_kill_long_lived_child` | F1 | passed, 8.60 s |
| `setup_failure_stays_fail_closed` | F1 | passed, 1.02 s |
| `mcp_sidecar_survives_past_setup_timeout` | F1 | passed, 22.21 s |
| `persistent_shell_survives_setup_timeout_and_dies_with_session` | F1 | passed, 7.58 s |
| `appcontainer_protected_read_scope_denies_workspace_secrets` | AppContainer | passed, 3.85 s |
| `appcontainer_allows_workspace_write_and_denies_outside` | AppContainer | passed, 2.72 s |
| `the_helper_rejects_network_allow` | AppContainer | passed, 0.25 s |

## A-3 ACL live tests: 0/7 passed (findings)

| Test | Failure / line |
|---|---|
| `acl_journal_restores_original_dacl_after_normal_exit` | `:1564` icacls of `.env` after exit != before: after has `(I)` on SYSTEM/Administrators/b8user, before had none; exact-original-DACL restore did not match |
| `acl_journal_records_run_sid_roots_sddls_and_phase` | `:1627` `journal["sid"]` does not start with `S-1-15-2-1-` |
| `acl_kill_helper_journal_is_repaired_idempotently` | `:1471` 30 s timeout: hardened secret never observed while the helper was alive |
| `acl_hardening_failure_rolls_back_and_keeps_secret_closed` | `:1844` helper exit `Some(1)`, expected `Some(125)` for the injected hardening failure |
| `acl_concurrent_helpers_keep_secret_hardened_until_last_exit` | `:1471` 30 s timeout: first helper never became active |
| `acl_secret_created_during_run_is_not_hardened_boundary` | `:2018` `per_run_ace_present(workspace)=false` while the helper was active |
| `acl_explicit_home_flag_is_shared_with_repair_and_doctor` | `:1471` 30 s timeout: no journal under the explicit `--home` |

These are the first live executions of these tests (on macOS there were only
host unit tests and the Windows-GNU check). Some timeouts may be amplified by
TCG slowness (30 s `wait_until`), but `:1564`, `:1627`, `:1844`, `:2018` are
functional mismatches that must be analysed and fixed before B8.

## Artifacts and what remains

- In the repository: this report + `.en.md`, [JSON manifest](b8-non-elevated-2026-12-19.json),
  `scripts/windows-d10/run-b8-test.cmd`, `jobs/0010…0014`, `clean-baseline*.ps1`.
- Locally (`.vm/d10/artifacts/`, outside git): `b8-cordis-run.txt` (full strict
  test output + the `cordis-sidecar.json` artifact), `cordis-sidecar.json`,
  `0011-strict-ac.out.txt`, `0012-f1.out.txt`, `0013-acl.out.txt`,
  `0014-appcontainer.out.txt`, `b8-npx_cmd_shim_is_executable.out.txt`,
  `b8-acl-normal-exit.out.txt`, `baseline-before.txt`, `baseline-after2.txt`.
- In the guest VM: `C:\b8\d10\logs\b8-*.out`, `0010…0014-*.out`,
  `C:\Users\maksim\DeepSeekHarnessRust\target\x86_64-pc-windows-gnu\tmp\windows-b8\cordis-sidecar.json`.

**Remaining:** (1) fix the A-3 live failures (`:1564`, `:1627`, `:1844`, `:2018`,
then the timeouts); (2) make the prompt flow restore hardened ACLs and remove
per-run ACEs after `dshr prompt` (invoke repair/finish in prompt-flow or wait
for graceful helper exit); (3) re-check `npx_cmd_shim_is_executable` on native;
(4) repeat strict B8 on native/self-hosted Windows x64 under a standard user —
only then can `b8_verdict: passed` be recorded. The QEMU/TCG run remains
diagnostic evidence.
