[Русский](desktop-updater-2026-12-17.md) | English

# Report t11: user-initiated desktop updates for Windows/Linux

Date: 2026-12-17. Closes FP-12: the `dshr-desktop` updater checks GitHub
Releases, but download and installation remain separate user actions
(tray/Settings); there is no automatic file replacement. Code:
`crates/desktop/src/updates.rs`, `crates/desktop/src/main.rs`,
`crates/desktop/Cargo.toml`.

## What changed

- `parse_release` selects platform assets:
  `dshr-<version>-setup.exe` (Windows), `dshr-<version>-linux-desktop.tar.gz`
  and `dshr_<version>_amd64.deb`/`_arm64.deb` (Linux), plus `SHA256SUMS`,
  `SHA256SUMS.sig` and `SHA256SUMS.pub`.
- `choose_asset`: macOS — zip; Windows — `setup.exe`; Linux — `.deb` for a
  system installation (`/usr/...`, `/opt/...` or a directory without write
  permission) and the portable tar otherwise; a missing suitable asset is an
  `asset` error. For `aarch64` the `_arm64.deb` is selected when published.
- `SHA256SUMS` is mandatory; SHA-256 is computed with built-in `ring` (no
  external `shasum`/`sha256sum`). If the release has `SHA256SUMS.sig`, the
  signature is checked against `SHA256SUMS.pub`. `DSHR_UPDATE_PUBLIC_KEY`
  (32-byte hex) enables strict mode: the signature is mandatory and must match
  the pinned key. Unsigned releases are allowed (owner decision); without a
  pinned key the signature from the same release is a consistency check, not
  authenticity.
- **Windows:** `download_update` saves `setup.exe` without unpacking it.
  `install_downloaded_update` writes `install-update.cmd`, which waits for the
  app PID, runs `setup.exe /S` (per-user NSIS) and opens
  `%LOCALAPPDATA%\dshr\dshr-desktop.exe` (or the current exe).
- **Linux:** `install_downloaded_update` launches `xdg-open` for a `.deb`
  (the user confirms installation in the package manager); for the portable tar
  the `install-update.sh` helper waits for the app to exit, replaces
  `dshr-desktop` and `dshr` next to the current binary and restarts it. A
  system directory without write permission returns an `install` error.
- Settings (`update_install`) exits the app 500 ms after a successful `Install`
  so the helper can replace files; on an error the window stays open with the
  typed status. The tray button already exited the app.
- `classify_update_error` is extended: `signature` is a new kind, `asset`
  understands Windows/Linux assets, `install` covers helper/directory/`xdg-open`
  failures.
- Free space: `df -k` on macOS/Linux, PowerShell `Get-PSDrive` on Windows;
  minimum 250 MiB, error `disk`.
- The background check in `app.rs` still only notifies; download and install
  require an explicit user action.

## Verification

- `cargo test --manifest-path crates/desktop/Cargo.toml` — 63 unit + 3
  `single_instance`; new tests: `selects_update_assets_and_checksums`,
  `selects_platform_specific_assets`, `verifies_checksums_and_signatures`,
  `fetches_and_verifies_the_release_signature`,
  `linux_install_helper_replaces_binaries_and_restarts`,
  `install_helpers_wait_for_exit_and_are_user_initiated`,
  `finds_platform_update_artifacts`.
- `cargo clippy --manifest-path crates/desktop/Cargo.toml --all-targets --locked -- -D warnings`
  and `cargo fmt --manifest-path crates/desktop/Cargo.toml -- --check` are clean.
- **Linux helper simulation** (on the macOS host, `#[cfg(unix)]` test): a stage
  with `dshr-desktop` (writes a marker on start) and `dshr`; the helper with a
  nonexistent PID replaces the target and `dshr`, the marker appears; the new
  binary is verified to be launched.
- **Windows VM simulation** (Windows 11 24H2 QEMU): the
  `WINDOWS_INSTALL_SCRIPT` was copied as `C:\work\t11\install-update.cmd`;
  `target.cmd` writes a marker; the setup used was
  `C:\Windows\System32\where.exe` (exits quickly, exit 2) with `/S`; the helper
  ran with a nonexistent PID and `LOCALAPPDATA=C:\work\t11\local`. Result:
  `RAN:0`, `MARKERYES` — the script took the setup branch and launched the
  target.
- Signature download test: `fetches_and_verifies_the_release_signature` reads
  `SHA256SUMS.sig`/`.pub` via `file://` (local fixture, no network); the
  signature is generated with `dshr_sign::keygen`; a tampered signature is
  rejected.

## Residual boundaries

- No delta updates: the full asset is downloaded again; `updates/` is not
  cleaned automatically.
- Helper failures after the application exits (locked file, installer refusal,
  missing `.deb` handler) are not recorded in `desktop-update-state.json`; the
  status shows the last known state until the next start.
- Windows updates a portable build by installing into `%LOCALAPPDATA%` rather
  than replacing the old files; Linux `.deb` requires a graphical `xdg-open`
  handler and user confirmation; there is no desktop package for `aarch64`
  (only the `amd64` `.deb` and the generic tar).
- Without `DSHR_UPDATE_PUBLIC_KEY` the signature from the same release does not
  provide authenticity; unsigned builds are allowed by owner decision. The
  full list is in [LIMITATIONS.en.md](../LIMITATIONS.en.md) §2.9.
