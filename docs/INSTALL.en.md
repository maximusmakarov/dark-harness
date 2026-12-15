[Русский](INSTALL.md) | English

# Installation

## Prebuilt binary

```sh
curl -fsSL https://raw.githubusercontent.com/maximusmakarov/deepseek_harness_rust/main/scripts/install.sh | bash
# или из клона:
scripts/install.sh
```

The installer downloads `dshr-<version>-<target>.tar.gz`, verifies `sha256` against `SHA256SUMS`, and puts the binary in `~/.local/bin` (`DSHR_INSTALL_DIR`). The version, target and base URL can be set via `DSHR_VERSION`, `DSHR_TARGET`, `DSHR_RELEASE_BASE_URL`. macOS (arm64/x86_64) and Linux (x86_64/aarch64) are supported. On Linux the sandbox needs Landlock ABI v3 (kernel 6.2+); on older kernels sandboxed `bash`/jobs fail closed.

Manual verification:

```sh
shasum -a 256 -c SHA256SUMS
dshr release verify SHA256SUMS --signature SHA256SUMS.sig --key "$(cat SHA256SUMS.pub)"
gh attestation verify dshr-<version>-<target>.tar.gz --repo maximusmakarov/deepseek_harness_rust
```

## Homebrew

The stable binary formula is published in every release as `dshr.rb`:

```sh
curl -fsSLO https://github.com/maximusmakarov/deepseek_harness_rust/releases/latest/download/dshr.rb
brew install ./dshr.rb
```

The formula installs the prebuilt binary from the archive with a pinned `sha256`.

Prebuilt bottles (macOS/Linux) are published to GHCR and installed from the tap:

```sh
brew trust maximusmakarov/dshr          # Homebrew 7: сторонний tap требует доверия
brew install maximusmakarov/dshr/dshr   # набирает бутылку из ghcr.io
```

Details and the release procedure — [RELEASE §Tap](RELEASE.en.md#tap).
The HEAD variant builds from `main`:

```sh
brew install --HEAD ./packaging/homebrew/Formula/dshr.rb
```

## Cargo

```sh
cargo install --git https://github.com/maximusmakarov/deepseek_harness_rust \
  --locked --package dshr-cli
```

or `scripts/install.sh --from-source`.

The full release process — [RELEASE.md](RELEASE.en.md).

## Windows

The `dshr-<version>-setup.exe` installer puts the desktop app and CLI into
`%LOCALAPPDATA%\dshr` without administrator rights; the release also carries a
portable zip. Requirements, SHA-256/attestation verification, silent modes and
building the installer from source — [WINDOWS.md](WINDOWS.en.md).

## Service

- systemd: `packaging/systemd/dshr.service` (substitute the user and token).
- launchd: `packaging/launchd/com.dshr.server.plist`.

Token: `DSHR_API_TOKEN`; without it the server generates a token at startup.

## Docker

```sh
docker build -t dshr .
docker run --rm -p 127.0.0.1:4317:55678 -e DSHR_API_TOKEN=... dshr
```

## PWA

`dshr serve`, open `http://127.0.0.1:4317`, install the app from the browser.
