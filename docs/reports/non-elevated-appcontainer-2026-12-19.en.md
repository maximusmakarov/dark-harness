[Русский](non-elevated-appcontainer-2026-12-19.md) | English

# Non-elevated AppContainer: an unnamed window station (2026-12-19)

**Result: the defect is fixed and verified on D-10 under the standard `b8user`
account; the admin regression passes.** Strict B8 (helper-only ACE, Cordis
sidecar, default-30, repeat run) remains t3 — only the AppContainer spawn
blocker is closed here. QEMU/TCG is a diagnostic stand per §5.1.

## Cause

`vendor/sandboxrs-windows/src/backend/appcontainer/spawn.rs` →
`PrivateDesktop::create` called
`CreateWindowStationW("dshr-<pid>-<seq>", 0, WINSTA_ALL_ACCESS, &attributes)`.
Per MSDN only members of the Administrators group may specify a window station
name, so a standard user got `ERROR_ACCESS_DENIED (5)`. That was the
`dshr sandbox: I/O error: Access is denied. (os error 5)` at the `spawn()`
phase (`build`/`ancestors`/`hardening` had already passed).

Isolation (D-10, 19.12): under `b8user` the named station — err 5 in all three
SD variants; the unnamed `CreateWindowStationW(NULL, …)` — OK
(`Service-0x0-42e6c$`); under admin dshr the named form — OK.

## Fix mechanism

- `CreateWindowStationW(NULL, 0, WINSTA_ALL_ACCESS, &attributes)` — an unnamed
  station. The system derives the name from the logon session; the actual name
  is read back via `GetUserObjectInformationW(station, UOI_NAME, …)` and used
  in `STARTUPINFO.lpDesktop = "<station>\\<desktop>"`.
- The desktop is still created with the same `PipeSecurityDescriptor::desktop`
  (SDDL: current user + exact AppContainer SID + SY + BA + `ML;LW`), but with a
  unique name `dshr-<pid>-<seq>`: an unnamed station shares its name across the
  logon session, so a common `"Default"` could collide between concurrent
  helpers. `WINSTA_ALL_ACCESS` and the SD are not weakened; WinSta0 is not
  used.
- For non-interactive service sessions (OpenSSH in session 0) the unnamed form
  is denied even to an administrator (measured: err 5). Only there the old
  named form is kept as a compatibility branch: it works for Administrators
  only, a standard user gains nothing from it (both forms use the same
  unelevated token; there is no elevation fallback).
- Cleanup: `Drop`/error paths still close the desktop and the station;
  inherited handles (`PROC_THREAD_ATTRIBUTE_HANDLE_LIST`, stdio pipes) and
  `CreateProcessW` are unchanged.

File: `vendor/sandboxrs-windows/src/backend/appcontainer/spawn.rs`
(`PrivateDesktop::create`, new `window_station_name`).

## Before/after evidence (D-10, `b8user`, Medium, not admin)

| Scenario | Before (`dshr-a3.exe`, 19.12 ~11:40Z) | After (`dshr-fix.exe`, 12:03–12:07Z) |
|---|---|---|
| `__sandbox-exec --mode workspace-write` inside/outside | exit 125, `I/O error: Access is denied. (os error 5)`; no `inside.txt` | exit 1 (outside write denied), `inside.txt` present, outside file absent, stderr shows `Access is denied.` for the outside write |
| `__sandbox-exec … node.exe --version` | did not run | `v24.21.0`, exit 0 |
| `--read-scope protected` | exit 125 | exit 0; `env_read.txt` = 0 bytes, `ok_read.txt` = `ok` (the `.env` secret was not read) |
| `--mode read-only` | exit 125 | exit 1, `ro.txt` absent |
| `--network deny` (`curl https://example.com`) | exit 125 | exit 6 (DNS failure, no network) |
| `--network allow` | exit 125 (Access denied) | exit 125 + `network access is not supported by the Windows AppContainer backend` |
| workspace ACL after exit | no per-run ACE | no per-run ACE (`icacls`: base entries only) |
| two concurrent helpers (`0009-concurrency`) | — | both exit 0, both files inside the workspaces created (spawn 450 and 784 ms; wait 5.0 and 11.2 s) |

Timings after the fix (DSHR_SANDBOX_TIMING=1): `build 290ms → ancestors 13ms →
hardening 67ms → spawn 322ms → setup 9.9s → wait 215ms` (TCG, first warm-up);
later launches — setup ~1 s. Before the fix, after `hardening` it printed
`dshr sandbox: I/O error: Access is denied. (os error 5)`.

## Admin regression

- `dshr-fix.exe __sandbox-exec --mode workspace-write --workspace C:\b8\d10\ws-admin-fix --read-scope protected -- cmd /C "echo inside>inside.txt"` under `dshr` (admin, SSH, session 0): **exit 0**, `inside.txt` present, timing `spawn 250ms`.
- The named compatibility branch is used here (in session 0 the unnamed form gives err 5 even to an admin). This preserves the previous admin/CI behaviour.
- `cargo clippy -p sandboxrs-windows --target x86_64-pc-windows-gnu -- -D warnings` — OK;
  `cargo check -p dshr-cli --target x86_64-pc-windows-gnu` — OK; `rustfmt --check` of the changed file — OK.

## Build and artifacts

- `dshr-fix.exe`: `cargo build --release -p dshr-cli --target x86_64-pc-windows-gnu`,
  78 291 456 B, sha256 `0d881338a05737644a008d5f5519658842030a43c8df842e49ca7b227cb47ef2`
  (HEAD 3119e84 + uncommitted A-3 and this fix); the guest copy
  `C:\b8\d10\dshr-fix.exe` matched the sha256.
- Scripts/jobs: `scripts/windows-d10/` (`winsta-probe.ps1`,
  `winsta-probe2.ps1`, `winsta-probe3.ps1`, `conc1.cmd`, `conc2.cmd`,
  `jobs/0005…0009`).
- Local logs (outside git): `.vm/d10/artifacts/0007-fix-smoke.out.txt`,
  `0008-fix-smoke.out.txt`, `0009-concurrency.out.txt`, `guest-logs.txt`.
  In the guest VM: `C:\b8\d10\logs\*`, `C:\b8\d10\ws-smoke-fix\`.

## What remains

- Strict B8 on the final build (helper-only ACE, Cordis sidecar, default-30,
  cleanup/repeat/non-elevated) — t3; this report does not close B8.
- QEMU/TCG is diagnostics only (§5.1); acceptance B8 needs a native or
  self-hosted Windows x64 host with a standard user.
- The Windows live `windows_sandbox` tests (`--ignored`) were not run: the test
  exe embeds the host's absolute `CARGO_BIN_EXE_dshr`, so it has to be copied
  to the guest together with the debug binaries; the documented stand run
  above covers the same A scenarios instead.
