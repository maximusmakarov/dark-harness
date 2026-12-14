[Русский](039-release-artifacts.md) | English

# 039. Release artifacts: archives, checksums and signature

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

The HEAD formula, systemd/launchd and the Dockerfile covered installation from sources, but did not provide stable binary artifacts, checksums and a verifiable signature. Without that, the user either builds everything themselves or trusts a downloaded binary without verification.

## Decision

1. **Deterministic archives:** file sorting, mtime/uid/gid = 0, gzip header with zero time; the same binary yields the same `.tar.gz` and sha256. Binary reproducibility of the build is not separately guaranteed.
2. **Archives on tag `v*`:** `dshr-<version>-<target>.tar.gz` for `x86_64/aarch64-apple-darwin`, `x86_64/aarch64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`; inside the binary, README and licenses.
3. **`SHA256SUMS`** merges the sums of all archives and is published in the release; the installer `scripts/install.sh` verifies the sum before unpacking.
4. **Ed25519 signature** `SHA256SUMS.sig` and public key `SHA256SUMS.pub`, if `DSHR_RELEASE_KEY` is set in the repository. The signature is detached, not embedded into archives; verification: `dshr release verify`.
5. **Provenance:** each archive is attested by GitHub `actions/attest-build-provenance` (Sigstore/OIDC), verification — `gh attestation verify <archive> --repo <owner>/<repo>`.
6. **The binary Homebrew formula** is rendered from `SHA256SUMS` (`scripts/render-formula.sh`) and published as `dshr.rb`; this is not a ghcr bottle, but installation comes from a signed release with a pinned `sha256`.
7. **Keys:** the private key lives only in a GitHub Secret; `keygen` writes a file with `0600` permissions. The release public key is published next to `SHA256SUMS`.

## Consequences

- Installation without Rust: download the archive or apply `dshr.rb`, verify the sum.
- The signature does not solve the bootstrap problem: it must be verified by an already trusted binary or an independent Ed25519 implementation.
- The archives are deterministic; the release build uses `SOURCE_DATE_EPOCH=0`, `CARGO_INCREMENTAL=0` and path remapping, so the binary is reproducible with the same toolchain (verified by `scripts/check-reproducible.sh`). Homebrew bottles are published as release assets with `bottle do` (root_url — GitHub Releases); there are no ghcr bottles.

## Alternatives

- Only `cargo install` — rejected: requires Rust and does not provide a stable binary.
- minisign/cosign instead of our own signature — possible later; now Ed25519 is already in the project and adds no external toolchain.
- ghcr bottles via `brew test-bot` — deferred: a separate Homebrew CI loop is needed.
