[Русский](WINDOWS.md) | English

# Windows

## What the release ships

| Artifact | Contents |
|---|---|
| `dshr-<version>-setup.exe` | NSIS installer: `dshr.exe`, `dshr-desktop.exe`, app-local `vcruntime140.dll`, licenses, README; shortcuts, a "Programs and Features" entry (HKCU), an optional user PATH entry and an uninstaller |
| `dshr-<version>-windows-desktop.zip` | the same `dshr.exe` + `dshr-desktop.exe` + `vcruntime140.dll` without an installer (portable) |

The installer is **per-user**: everything goes to `%LOCALAPPDATA%\dshr`, no
administrator rights are needed and nothing is written to the machine-wide
registry. User data in `%USERPROFILE%\.dshr` (sessions, config, keys) is
**never touched** by the installer or the uninstaller. The installer is listed
in `SHA256SUMS` and has GitHub build provenance; it is shipped since `v0.3.0`; `v0.2.1` and earlier releases do not contain it.

## Requirements

- Windows 10/11 x64.
- Microsoft Edge WebView2 Runtime for the desktop window (present on Windows
  11 and usually installed with Edge on Windows 10). If it is missing, the
  installer offers to open the official download page; in silent mode (`/S`)
  it exits with an error without installing anything.
- VC++ 2015–2022 x64 is not needed to run the **shipped** binaries: the
  installer and the zip place `vcruntime140.dll` next to the executables. It is
  needed only for a local build from source (see below).

## Install and uninstall

Run `dshr-<version>-setup.exe` and follow the wizard. Checksum and provenance
verification is in the "Verify the download" section.

Silent modes:

```powershell
.\dshr-<version>-setup.exe /S
# uninstall:
& "$env:LOCALAPPDATA\dshr\uninstall.exe" /S
```

The usual uninstall is "Settings → Apps → Installed apps" or `uninstall.exe`.
The uninstaller removes the files, shortcuts, registry entry and the PATH entry
it added itself, but keeps `%USERPROFILE%\.dshr`. The "Add dshr to PATH (user)"
section is checked by default in the wizard; clear it if you do not need the
CLI on PATH.

Verified on Windows 11 24H2 (VM, x64): a silent install, running the installed
`dshr.exe --version` with the app-local `vcruntime140.dll`, and a silent
uninstall. After the uninstall the files, shortcuts, registry entry and PATH
entry are gone while the file in `%USERPROFILE%\.dshr` remains. CI on
`windows-latest` runs the same check on every release.

## Verify the download

Every release file is listed in `SHA256SUMS`; the installer additionally has
GitHub build provenance (attestation).

```powershell
$setup = "dshr-<version>-setup.exe"
(Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
Select-String -Path SHA256SUMS -Pattern "dshr-<version>-setup.exe"
gh attestation verify $setup --repo maximusmakarov/dark-harness
```

The hash from `Get-FileHash` must match the line in `SHA256SUMS`. The
`SHA256SUMS.sig` signature (when present in the release) is verified with the
commands in [RELEASE.md](RELEASE.en.md). Windows binaries and the installer are
**signed with Authenticode when `WINDOWS_CERTIFICATE` secrets are configured; otherwise unsigned**: SmartScreen will warn about an unknown publisher,
and a checksum/attestation check does not remove that warning. If you do not
trust even that, build the installer yourself — see the next section.

## Build the installer from source

This is the supported way to get a `setup.exe` without trusting a published
binary: you build it from the same source and with the same script CI runs.

### What you need

- Windows 10/11 x64 and Git.
- Rust stable through [rustup](https://rustup.rs) (the workspace requires
  `rust-version = 1.97` from `Cargo.toml`).
- Visual Studio Build Tools 2022 with the "Desktop development with C++"
  workload (MSVC and the Windows SDK). A full Visual Studio is not needed.
- NSIS 3.x ([nsis.sourceforge.io](https://nsis.sourceforge.io/Download) or
  `choco install nsis`).
- `vcruntime140.dll` in `%SystemRoot%\System32` — installed by Visual Studio
  Build Tools or "Microsoft Visual C++ 2015-2022 Redistributable (x64)".
- Node.js is not needed: the built web UI is committed to the repository
  (`crates/web/dist`).

### Commands

```powershell
git clone https://github.com/maximusmakarov/dark-harness.git
cd dark-harness
git checkout v<version>
powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1
```

The script builds `dshr-cli` and `dshr-desktop` in release, stages both
executables, `vcruntime140.dll`, the licenses and README in
`dist\stage\dshr-<version>-windows-desktop`, runs `makensis` and prints the
SHA-256 of the result:

```text
installer: ...\dist\dshr-<version>-setup.exe
sha256:    <hex>
stage:     ...\dist\stage\dshr-<version>-windows-desktop
```

`dshr-<version>-setup.exe.sha256` appears next to it. If the binaries are
already built, add `-SkipBuild`; pass `-Version <version>` to set the version
explicitly.

### The same by hand

```powershell
cargo build --release --locked -p dshr-cli
$env:CARGO_TARGET_DIR = "$PWD\target"
cargo build --release --locked --manifest-path crates\desktop\Cargo.toml
$stage = "dist\stage\dshr-<version>-windows-desktop"
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item target\release\dshr.exe, target\release\dshr-desktop.exe, "$env:SystemRoot\System32\vcruntime140.dll", README.md, LICENSE, LICENSE-MIT, LICENSE-APACHE $stage
makensis /DVERSION=<version> /DSOURCE=$stage /DOUT=dist packaging\windows\dshr.nsi
```

`makensis` is looked up on `PATH`, then in `Program Files\NSIS` and
`Program Files (x86)\NSIS`. The `scripts\package-windows.ps1` script is the
same path with input checks; CI (`.github/workflows/release.yml`, the
`desktop-windows` job) calls exactly that script.

### What this guarantees and what it does not

- `--locked` keeps the dependencies pinned: versions and checksums are fixed in
  `Cargo.lock`.
- The script and the `.nsi` are the same files CI uses; the repository at the
  tag is the code the release was built from. Compare `git rev-parse HEAD` with
  the tag commit named in the release description.
- The SHA-256 of **your** build generally differs from the SHA-256 of the
  published installer: paths, timestamps and the toolchain version differ.
  Matching the release hash is not the goal — the trust comes from building
  from audited source.
- The build still needs the network: rustup/rustc, crates.io crates (their
  integrity is checked by `Cargo.lock`), MSVC components and NSIS. Get them
  from official sources.

## Limitations

- Authenticode signing of the executables and installer is enabled by the
  `WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD` secrets. Without them
  SmartScreen warns about an unknown publisher on first launch; verify
  integrity via `SHA256SUMS`/provenance or build from source. Current status,
  the enablement checklist and the dry-run are in [SIGNING.md](SIGNING.en.md).
- There is no automatic replacement: the background check only notifies. In the
  desktop app (tray/Settings → Updates) the user manually downloads
  `dshr-<version>-setup.exe` and starts the installation; `SHA256SUMS` is
  verified first (plus `SHA256SUMS.sig` when present; `DSHR_UPDATE_PUBLIC_KEY`
  pins the Ed25519 key). The helper waits for the application to exit, runs the
  installer with `/S` (per-user) and opens `%LOCALAPPDATA%\dshr\dshr-desktop.exe`;
  details — [DESKTOP.en.md](DESKTOP.en.md).
- Installation is per-user only; there is no administrator all-users install
  into `Program Files`.
- Automated CI coverage: building the installer, checking the PE header, a
  silent install/uninstall that verifies files, shortcuts, the registry and
  PATH, and a GUI smoke of the desktop window through WebView2/CDP (`windows-gui`).
  The tray icon and visual details remain a manual checklist (see
  [LIMITATIONS.md](LIMITATIONS.en.md)).

## Sandbox (AppContainer)

- AppContainer is enabled by default. Writing inside the workspace is allowed,
  outside — `Access is denied`; `read-only` forbids writes; the network is
  closed.
- **Network is deny-only (owner decision 16.12.2026).** `--network allow` is
  rejected fail-closed before the container is built (`network access is not
  supported ...`, exit 125): AppContainer is created without the
  `internetClient` capability. `dshr doctor` prints `appcontainer (network:
  deny-only; --network allow is rejected)`. The shared
  `ensure_network_supported` check is covered by a host test, the helper
  refusal by `the_helper_rejects_network_allow` in Windows CI. Enabling allow
  requires a Windows-host check and a separate decision.
- **ACL cost (accepted boundary).** Setup — 0.2–0.4 s on an empty workspace and
  ~1.2–1.7 ms/file on the inherited ACL. For real repositories use
  `dshr sandbox create <repo>` (a clone or copy without
  `target/`/`node_modules/`) and run the session there. Reproducible
  measurement: `pwsh -File scripts\bench-windows-sandbox.ps1 -Files 0` and
  `-Files 2000`.
- Read scope is the whole disk, as on the other OSes: see
  [LIMITATIONS.md](LIMITATIONS.en.md) §2.3.
- `start /b` may inherit console handles and append a line to the pipe; for
  background work use `jobs` or redirect to a file (the marker and the next
  call stay intact, see
  `windows_tests::background_output_does_not_leak_into_the_next_call`).

Live verification of a HEAD build on the Windows 11 VM (2026-12-17): [windows-live-2026-12-17.json](reports/windows-live-2026-12-17.json) — `doctor` reports `appcontainer (network: deny-only; --network allow is rejected)`, workspace write allowed, outside `Access is denied`, network deny cannot resolve DNS, `--network allow` is rejected with exit 125, read-only forbids writing. The GNU build was used as a verification vehicle; releases are built with MSVC.

## Node runtime pack

The Cordis sidecar provisions Node on Windows itself: `ensure_node` downloads
the pinned Node **24.21.0** (`win-x64.zip`/`win-arm64.zip`, sha256 from
`crates/cordis/src/runtime/mod.rs`), unpacks it into
`<home>/runtimes/node/24.21.0` and takes `node.exe` from the pack root.
Selection order: `DSHR_NODE` → installed pack → `node` from PATH.
`DSHR_RUNTIME_AUTO=0` disables auto-download; without `curl`, a network or a
download failure the sidecar warns and falls back to the system `node`. Without
Node and without a network the sidecar does not start and suggests installing
a pack manually:
`dshr runtime install node@24.21.0 --from <zip> --sha256 <hex>`. Pins for both
Windows platforms are checked by `pinned_node_covers_desktop_platforms`.

## Automated GUI smoke (B3 / PL-8)

`scripts\windows-gui-smoke.ps1` starts `dshr serve` in a temporary home and
`dshr-desktop.exe` in attach mode with
`DSHR_DESKTOP_WEBVIEW_ARGS=--remote-debugging-port=…`, then verifies through
CDP: the window process and WebView2 (visibility/size), Web UI load (`New
session`, hero), Settings and Plugins dialogs, session creation through the UI,
and relaunch. The report is JSON (`-ReportPath`), with logs kept next to it.

The CI job `windows-gui` (`.github/workflows/ci.yml`) builds `dshr.exe` and
`dshr-desktop.exe` and runs the script on `windows-latest`, uploading the
report. The recorded report from the local Windows 11 VM (`.vm/`, GNU build as
a verification vehicle): [windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json)
— 7/7 checks (window `1028×749`, `visibility=visible`, Web UI, Settings,
Plugins, session `count=1`, relaunch).

The tray icon and visual quality still need a manual check on a Windows
host/VM:

1. Install the release `dshr-<version>-setup.exe` (or build with
   `scripts\package-windows.ps1` and run `dshr-desktop.exe`).
2. Make sure WebView2 Runtime is installed; launch `dshr` from the Start menu.
3. Check the tray icon and menu, sending a message with a real model,
   close/relaunch, and visual details (theme/scale).
4. Attach the Windows version, `dshr` version, commit, result and a screenshot
   to the release issue/PR.

## Signing

Current status and the enablement checklist: [SIGNING.md](SIGNING.en.md). The
pipeline signs and verifies the signature when secrets are present; without
them builds stay unsigned (SmartScreen warns). The signing dry-run is
`scripts/test-sign-windows.ps1` in Windows CI.
