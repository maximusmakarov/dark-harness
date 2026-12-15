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
in `SHA256SUMS` and has GitHub build provenance; `v0.2.1` and earlier releases
do not contain it — it arrives with the next tag.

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
  none is planned: the project is distributed freely for personal use.
  SmartScreen warns about an unknown publisher on first launch — that is
  expected; verify integrity via `SHA256SUMS`/provenance or build from source.
- There is no auto-update: a new release is installed over the old one by the
  installer.
- Installation is per-user only; there is no administrator all-users install
  into `Program Files`.
- Automated CI coverage is limited: building the installer, checking the PE
  header, and a silent install/uninstall that verifies files, shortcuts, the
  registry and PATH. The desktop application window itself is not launched on
  Windows in CI (see [LIMITATIONS.md](LIMITATIONS.en.md)).
