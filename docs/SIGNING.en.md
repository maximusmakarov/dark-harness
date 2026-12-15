[Русский](SIGNING.md) | English

# Code signing policy

Dark Harness release integrity is verified through `SHA256SUMS`, GitHub build provenance
(attestations) and building from source at the tagged commit.

## Windows

Windows binaries and the NSIS installer (`dshr-<version>-setup.exe`) are currently
distributed without an Authenticode signature: an application to the SignPath Foundation
(free signing for open-source projects) is pending. After approval, Windows artifacts will
be signed by SignPath.io with a SignPath Foundation certificate through GitHub Actions;
until then SmartScreen may warn about an unknown publisher.

## macOS

The `.app` is built with an ad-hoc signature and no notarization: a paid Apple Developer ID
is not used for the free project. The pipeline supports Developer ID signing and
notarization when the corresponding secrets are configured.

## Verification

```bash
shasum -a 256 -c SHA256SUMS
gh attestation verify <artifact> --repo maximusmakarov/dark-harness
```

Report suspicious or compromised builds: maximus.makarov@mail.ru.
