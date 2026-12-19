[Русский](RELEASE.md) | English

# Releases

The `v<version>` tag triggers [release.yml](../.github/workflows/release.yml). The pipeline
builds five archives, attests them, merges checksums, signs them
(if a key is set), renders the binary Homebrew formula and creates a GitHub Release.

| Artifact | Purpose |
|---|---|
| `dshr-<version>-<target>.tar.gz` | binary + README + licenses |
| `SHA256SUMS` | checksums of all archives |
| `SHA256SUMS.sig` | Ed25519 signature of `SHA256SUMS` (if a key is present) |
| `SHA256SUMS.pub` | public signing key |
| `dshr.rb` | binary Homebrew formula with pinned `sha256` |
| `dshr-<version>-macos.zip` | `.app` (ad-hoc; Developer ID/notarization not planned) |
| `dshr-<version>.dmg` | installer DMG (`.app` + Applications) |
| `dshr--<version>.<tag>.bottle.tar.gz` | Homebrew bottle for macOS/Linux (GitHub Releases) |
| `dshr-<version>-linux-desktop.tar.gz` | `dshr` + `dshr-desktop` (WebKitGTK build) |
| `dshr_<version>_amd64.deb` | Debian package CLI+desktop (WebKitGTK depends) |
| `dshr-<version>-windows-desktop.zip` | `dshr.exe` + `dshr-desktop.exe` + `vcruntime140.dll` |
| `dshr-<version>-setup.exe` | per-user NSIS installer (desktop + CLI + `vcruntime140.dll` + licenses), see [WINDOWS.md](WINDOWS.en.md) |

Targets: `x86_64`/`aarch64-apple-darwin`, `x86_64`/`aarch64-unknown-linux-gnu`,
`x86_64-pc-windows-msvc`. Linux `aarch64` is built via `cross`. The macOS job
additionally builds `dshr.app` (`scripts/package-desktop.sh`) and puts it into the zip.

Windows archives carry an app-local `vcruntime140.dll` from `%SystemRoot%\System32`:
the MSVC binary links against the dynamic VC runtime, and on a clean Windows without
VC++ 2015-2022 the loader terminates the process without a single byte of output. Packaging
fails if the DLL is missing, and CI checks it inside the tar/zip — this was proven on a
Windows 11 VM (the copy from the application directory is loaded, not the system one).

## Release notes

Every release published to GitHub Releases or GitLab Releases must describe what
changed. The description is generated from the `CHANGELOG.en.md` section
whose heading is `## <version>` by `scripts/release-notes.sh`; a missing or
empty section fails the release instead of publishing without a description.
Before tagging, move the entries from `## Unreleased` to
`## <version> — YYYY-MM-DD`.

The generated description is used automatically by:

- `.github/workflows/release.yml` and `.github/workflows/publish-release.yml`
  for the GitHub Release;
- `.gitlab-ci.yml`, which on a `v<version>` tag creates a GitLab Release with
  the same change description. That job creates only the Release and its notes;
  asset building and delivery remain with the existing release pipeline.

For a manual GitLab Release, run `scripts/release-notes.sh <version>` and pass
the output as the description. The script is tested by
`scripts/test-release-notes.sh`.

## Desktop update (Windows/Linux)

The built-in updater (`crates/desktop/src/updates.rs`) checks GitHub Releases and
only notifies about a new version; download and installation are separate user
actions in the tray/Settings. On Windows it selects `dshr-<version>-setup.exe`:
after the application exits, the helper runs the installer with `/S` (per-user)
and opens `%LOCALAPPDATA%\dshr\dshr-desktop.exe`. On Linux a system installation
(`/usr/...`, `/opt/...` or a read-only directory) gets
`dshr_<version>_amd64.deb` and opens it via `xdg-open`; a portable installation
gets `dshr-<version>-linux-desktop.tar.gz`, and the helper replaces
`dshr-desktop` and `dshr` next to the current binary after exit and restarts it.
macOS still replaces the `.app`.

Before downloading, the updater requires `SHA256SUMS` and verifies the selected
asset with the built-in SHA-256. If the release has `SHA256SUMS.sig`, it is
verified against `SHA256SUMS.pub`; `DSHR_UPDATE_PUBLIC_KEY` (32-byte hex) makes the
signature mandatory and pins the key. Unsigned releases are allowed by owner
decision, but without a pinned key the signature from the same release is a
consistency check, not authenticity. Desktop assets must be listed in
`SHA256SUMS` and published in the same GitHub Release.

## Verification

```sh
shasum -a 256 -c SHA256SUMS                 # или sha256sum -c
dshr release verify SHA256SUMS \
  --signature SHA256SUMS.sig \
  --key "$(cat SHA256SUMS.pub)"
gh attestation verify dshr-<version>-<target>.tar.gz \
  --repo maximusmakarov/dark-harness
```

Signing is optional: if `DSHR_RELEASE_KEY` is not set, only checksums and
provenance are published. The absence of `.sig` is visible in the release and is not masked.

The Windows archive is built with `Compress-Archive` (a real zip, not `tar -a`), and the
`desktop-windows` job unpacks it before upload and checks PK magic and both
exes — a packaging break fails in CI, not for the user.

## Signing key

```sh
dshr release keygen --out release.key       # печатает публичный ключ
gh secret set DSHR_RELEASE_KEY < release.key
```

The private key is a 32-byte hex string; the file is created with `0600` permissions. The public
key of the first release should be duplicated in this document so it can be verified
before downloading the artifacts.

## Local archive build

```sh
cargo build --release -p dshr-cli
scripts/package-release.sh 0.1.0 aarch64-apple-darwin
scripts/render-formula.sh 0.1.0 SHA256SUMS dshr.rb   # нужны все 4 таргета
```

`scripts/install.sh` can install from a local directory:
`DSHR_RELEASE_BASE_URL=file://$PWD/dist DSHR_VERSION=0.1.0 DSHR_TARGET=... scripts/install.sh`.

## Dry-run (macOS)

Locally verified: deterministic tar.gz + sha256, bottle layout,
`bottle do` (ruby -c), installation via install.sh (file://) and `dshr --version`.

## Bottles and GHCR

The `build` jobs build Homebrew bottles (`dshr--<ver>.<tag>.bottle.tar.gz`) for
macOS/Linux, and the `bottles-ghcr` job publishes **all platforms of one version as a single
OCI index** `ghcr.io/<owner>/<repo>/dshr:<version>`. The index is addressed by the version
tag and overwritten on every push, so bottles are pushed in a single
call to `scripts/publish-bottle-ghcr.py`; a per-file push left only the last platform
in the index, and `brew install` broke on the others. The index
contains one child manifest per platform with annotations
`sh.brew.bottle.digest`, `sh.brew.tab` and `org.opencontainers.image.ref.name`.
`packages: write` and `GITHUB_TOKEN` are required.

What was verified:

- mock registry: `scripts/test-publish-bottle-ghcr.py` in CI — two platforms
  (`x86_64_linux`, `aarch64_linux`) land in one index, with no losses and no duplicates;
- real push and anonymous pull in GHCR: run `43585903547` from 14.11.2026
  (test tag `0.0.1`, one platform `x86_64_linux`);
- on 16.11.2026 anonymous `GET /v2/<owner>/<repo>/dshr/manifests/0.0.1` and
  `tags/list` were re-confirmed (`{"tags":["0.0.1"]}`), i.e. the package
  is public and readable without credentials;
- the generated formula passes `brew audit --strict` with no findings
  (Homebrew 7.0.13). Brew recognizes `root_url "https://ghcr.io/v2/<owner>/<repo>"`
  as GitHub Packages (`DownloadStrategyDetector` → `CurlGitHubPackagesDownloadStrategy`)
  and requests `…/<formula>/manifests/<version>` — exactly the path the publisher
  writes to. That is why the formula has no `version` line: brew scans it
  from the URL, and a redundant line is an audit finding. The `bottle do` block is sorted
  (ARM macOS → Intel macOS → ARM Linux → Intel Linux) and aligned to the
  longest tag, as the same audit requires.

The release run on the tag was verified on `v0.1.0` (16.11.2026):

- `Release` (run `43832256936`) passed in full: the release contains 17 assets,
  including `dshr_0.1.0_amd64.deb` (which `desktop-linux` lost until the round 115 fix),
  `dshr.rb`, `dshr-ghcr.rb` and `SHA256SUMS`;
- the index `ghcr.io/maximusmakarov/dark-harness/dshr:0.1.0` contains all
  four platforms (`arm64_sequoia`, `sonoma`, `aarch64_linux`, `x86_64_linux`) —
  the aggregated push was confirmed on a real release;
- `brew fetch maximusmakarov/dshr/dshr` downloaded the index manifest and the
  `arm64_sequoia` bottle from GHCR anonymously; the sha256 matched the formula and the release asset
  (`1f086b6a…`);
- `brew install maximusmakarov/dshr/dshr` on Apple Silicon poured from the bottle
  (`poured_from_bottle: true`, the receipt points to the `maximusmakarov/dshr` tap),
  `brew test dshr` and `dshr --version` pass — installation from GHCR is verified
  end-to-end, not just by fetch.

### Tap

The tap exists: public `maximusmakarov/homebrew-dshr`, formula `0.1.0`
added via
`scripts/sync-homebrew-tap.sh ../homebrew-dshr --formula dist/dshr-ghcr.rb --push`

Since 15.12.2026 the formula is synced automatically: the workflow
`.github/workflows/sync-formula.yml` in `maximusmakarov/homebrew-dshr` runs every
6 hours (and on `workflow_dispatch`), takes `dshr-ghcr.rb` from the latest
GitHub Release and commits `Formula/dshr.rb` when the version changed. The
manual `sync-homebrew-tap.sh` remains for local checks and emergency runs.
(the script checks `root_url`, bottle `sha256` and `ruby -c`, commits
`dshr <version>`).

Homebrew 7 refuses to load a formula from a third-party tap without explicit trust,
so installation starts with `brew trust`:

```sh
brew trust maximusmakarov/dshr
brew install maximusmakarov/dshr/dshr
brew test dshr
```

Without `brew trust` brew responds `Refusing to load formula … from untrusted tap`.
The GHCR package must remain public: an anonymous pull is the only way
brew fetches the blob.

## Release dry-run without a tag

`release.yml` also runs via `workflow_dispatch` with a mandatory `version`
input: archives, bottles and desktop artifacts are built (macOS `.app`/DMG,
Linux tar+deb, Windows zip), but `bottles-ghcr` and `publish` are skipped — no package
and no GitHub Release are created. This is the only way to run desktop jobs
without cutting a release. The 0.2.0 dry-run on `dc6b0e1` (14.12.2026) passed: `verify-version`, all five binary targets, and desktop macOS/Linux/Windows; bottles and publish were skipped as intended. The version is normalized by `scripts/release-version.sh`
(`v0.1.0` and `0.1.0` → `0.1.0`, garbage is rejected).

## Bottle packaging

`package-bottle.sh` creates the output directory before writing the archive; macOS/Linux
bottle builds are verified in Actions.

## Desktop CI

Linux/Windows desktop builds and packaging are verified in Actions (tar+deb, zip);
the Windows resource uses `crates/desktop/icons/icon.ico`, `window-vibrancy`
is connected only for macOS.

## Notarization (macOS)

Secrets `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD`, `APPLE_CERTIFICATE`,
`APPLE_CERTIFICATE_PASSWORD`, `DSHR_CODESIGN_IDENTITY` enable certificate import,
Developer ID signing and `notarytool submit --wait` + staple.
Without them, `.app` is signed ad-hoc. Partial secret configuration is an error
of the "check signing inputs" step, not a silent ad-hoc fallback. For Windows
the `WINDOWS_CERTIFICATE` (base64 `.pfx`) and `WINDOWS_CERTIFICATE_PASSWORD`
secrets enable Authenticode signing of `dshr.exe`, `dshr-desktop.exe` and the
NSIS installer. Without secrets the build stays ad-hoc/unsigned; integrity is
always verified via `SHA256SUMS`, provenance and building from source. Owner's
decision (08.12.2026, 15.12.2026): notarization is not required for personal
use (ad-hoc), and no paid certificate is bought; SignPath Foundation declined the
application on 2026-12-16 and Windows signing is not planned (B1 removed). The signing pipeline is
exercisable without secrets: `scripts/test-signing.sh` (macOS CI) and
`scripts/test-sign-windows.ps1` (Windows CI) run a dry-run with a throwaway
certificate (optional); optional Windows/Apple checklists (signing not planned — owner decisions, B1/B2 removed) are in
[SIGNING.md](SIGNING.en.md). Once the secrets exist, a `workflow_dispatch`
dry-run on the candidate commit checks the signature
(`Get-AuthenticodeSignature`/`codesign`) before a tag is pushed.

## Reproducibility

A build with `SOURCE_DATE_EPOCH=0`, `CARGO_INCREMENTAL=0` and
`RUSTFLAGS="--remap-path-prefix=$PWD=/dshr --remap-path-prefix=$PWD/target=/target -C debuginfo=0"`
produces a byte-identical binary with the same toolchain: the check
`scripts/check-reproducible.sh` compares two independent target directories.
CI uses these variables; the `cross` Linux aarch64 build may differ
in paths inside the container.

## Boundaries

- Archives are deterministic (same binary → same sha256), but the binaries themselves are
  not byte-reproducible: they depend on the toolchain and runner environment.
- `dshr.rb` (GitHub Releases) and `dshr-ghcr.rb` are binary formulas with
  `bottle do` blocks, not `brew bottle` outputs: bottles are built by
  `scripts/package-bottle.sh`, so they are not checked against `brew bottle --merge`.
- A release run on tag `v0.1.0` is verified (16.11.2026); starting with `0.2.0`
  the procedure is the same: green `main`, `workflow_dispatch` dry-run, then the tag on
  the same commit. Old tags and artifacts are not overwritten.
- There is one signing key; there is no key rotation or revocation.
- The public key of the first release (`SHA256SUMS.pub`) should be duplicated
  in this document after the first signed release; for now the secret
  `DSHR_RELEASE_KEY` may be unset and `.sig` absent — this is visible in the
  asset list and is not masked.
- Per the owner's decision, the macOS app is ad-hoc signed; Developer ID/notarization are not planned (2026-12-17), the optional `APPLE_*` pipeline stays for a decision change; it is not notarized
  (personal-use product). Windows binaries and the NSIS installer are not
  Authenticode-signed until the certificate secrets exist (the owner does not
  buy a paid certificate; SignPath Foundation declined on 2026-12-16 and Windows
  signing is not planned (B1 removed)), and SmartScreen warns about an unknown publisher. Building the
  installer from source is described in [WINDOWS.md](WINDOWS.en.md); the
  signing enablement procedure is in [SIGNING.md](SIGNING.en.md).

## Windows installer

`dshr-<version>-setup.exe` is built by `scripts/package-windows.ps1` — the same
script documented for self-building in [WINDOWS.md](WINDOWS.en.md). The
`desktop-windows` job in `release.yml` installs NSIS (Chocolatey), calls the
script, packages the zip from its staging folder and verifies both artifacts:
the zip (PK magic, two executables, `vcruntime140.dll`), the installer (PE
magic) and the flow "silent install `/S` → files, shortcuts, HKCU entry, PATH →
silent uninstall `/S` → clean". Both artifacts get GitHub build provenance; the
installer is part of `SHA256SUMS` and the release assets.

The installer is per-user (no administrator rights): `dshr.exe` +
`dshr-desktop.exe` + app-local `vcruntime140.dll` + licenses into
`%LOCALAPPDATA%\dshr`, Start Menu and desktop shortcuts, a "Programs and
Features" entry (HKCU), an optional user PATH addition; the uninstaller removes
the files, shortcuts, entry and PATH entry but **does not touch**
`%USERPROFILE%\.dshr`. The installer checks x64 and WebView2 (without it, it
offers the official download page and in silent mode exits with an error).
The installer is included since `v0.3.0`; `v0.2.1` and earlier have no installer.


### v0.2.0 (14.12.2026)

`v0.2.0` was published at commit `5e98943`: 17 assets and the GHCR index
`ghcr.io/maximusmakarov/dark-harness/dshr:0.2.0` with all four
platforms. During the tag run the `build (aarch64-apple-darwin)` job was
cancelled twice by GitHub under macOS runner capacity (15-minute queue limit).
The release was assembled by the recovery workflow
`.github/workflows/publish-release.yml` from the tag artifacts plus
`dist-aarch64-apple-darwin` from the successful dry-run `dc6b0e1` (same code,
documentation-only difference). The `maximusmakarov/homebrew-dshr` tap still
needs a manual `scripts/sync-homebrew-tap.sh`; the automation has no tap access.


### v0.2.1 (15.12.2026)

`v0.2.1` was published by the regular `release.yml` on tag `v0.2.1` (commit
`0ffd5d4`): 17 assets and the GHCR index
`ghcr.io/maximusmakarov/dark-harness/dshr:0.2.1` with four platforms.
`SHA256SUMS` is now generated from the release files themselves (14 lines, all
named) and verifies with `sha256sum -c`. The release contains the plugin-route
auth fix for `EventSource`/XHR/`sendBeacon`, the HTTP query token, stripping of
credential headers on upgrades, plus release-workflow fixes and a Chromium
launch retry.


### v0.3.0 (15.12.2026)

The first **Dark Harness** release (`maximusmakarov/dark-harness`): 18 assets,
including `dshr-0.3.0-setup.exe` and the `dshr-0.3.0-macos.zip` (ad-hoc signed,
not notarized), plus the GHCR index
`ghcr.io/maximusmakarov/dark-harness/dshr:0.3.0` with four platforms.
`SHA256SUMS` has 15 named lines. The Homebrew tap was updated automatically by
`sync-formula.yml` to 0.3.0. Windows AppContainer is the default; the Windows
Authenticode pipeline is ready, but without `WINDOWS_CERTIFICATE` the exe and
installer remain unsigned. Paid Apple signing/notarization is not used (ad-hoc);
SignPath Foundation declined on 2026-12-16; Windows signing is not planned (owner decision).
