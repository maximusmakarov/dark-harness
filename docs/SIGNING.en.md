[Русский](SIGNING.md) | English

# Code signing policy

Dark Harness release integrity is verified through `SHA256SUMS`, GitHub build provenance
(attestations) and building from source at the tagged commit. Code signing is a separate
layer: it removes the OS warning, but does not replace checksum verification. There are no signing blockers: `B1` was removed by the owner decision of
2026-12-17 (SignPath Foundation declined the application on 2026-12-16; a paid
subscription/certificate is not planned — personal use, unsigned build); `B2`
was removed by the owner decision of 2026-12-17 — Apple Developer
ID/notarization are not planned (personal use, ad-hoc).

## Current status

| Platform | Artifacts | Now | Blocker |
|---|---|---|---|
| Windows | `dshr.exe`, `dshr-desktop.exe`, `dshr-<version>-setup.exe` | unsigned (owner decision: Windows signing is not planned; SignPath Foundation declined on 2026-12-16, paid subscription/certificate not planned); SmartScreen warns; pipeline and dry-run stay optional | — (B1 removed) |
| macOS | `.app` in `dshr-<version>-macos.zip` and DMG | ad-hoc (`codesign --sign -`), no notarization; owner decision 2026-12-17: Developer ID/notarization not planned, pipeline stays optional | — (B2 removed) |

## Windows Authenticode

### What is already in place

- `scripts/sign-windows.ps1` reads a base64 `.pfx` from `WINDOWS_CERTIFICATE` and
  the password from `WINDOWS_CERTIFICATE_PASSWORD`, signs files with
  `signtool sign /fd SHA256` and a DigiCert timestamp, then verifies them with
  `signtool verify /pa /v`. Without a certificate the script is an explicit
  no-op; partial configuration (password without certificate, certificate
  without password) is an error, not a silent skip.
- `scripts/package-windows.ps1` signs the staged `dshr.exe`/`dshr-desktop.exe`
  and then the NSIS installer when `WINDOWS_CERTIFICATE` is set.
- `.github/workflows/release.yml`: the `build` job signs and verifies the Windows
  CLI; the `desktop-windows` job signs the exes/installer and checks
  `Get-AuthenticodeSignature` with status `Valid` for both exes and the
  installer in a dedicated step.
- `scripts/test-sign-windows.ps1` is a dry-run without external secrets: it
  creates a throwaway self-signed certificate, trusts it for the current user,
  signs a copy of a system PE (`whoami.exe`) and verifies the signature. CI runs
  it on `windows-latest`; `DSHR_SIGN_TIMESTAMP_URL=none` disables the timestamp
  for the dry-run, releases always timestamp.
- `B1` was removed by the owner decision (2026-12-17): SignPath Foundation
  declined the application on 2026-12-16 due to insufficient public visibility;
  a paid subscription/certificate is not planned (personal use), artifacts stay
  unsigned.

### Enablement checklist (B1, if the decision changes)

1. Obtain signing material by one of the routes:
   - **SignPath Foundation (free for OSS):** the application was declined on
     2026-12-16; reapplying or a paid SignPath subscription is only for a changed
     decision, then connect the GitHub App/action and issue a certificate;
   - **paid Authenticode certificate:** issue a code-signing certificate,
     export the `.pfx`, base64-encode it.
2. For the PFX route set repository secrets `WINDOWS_CERTIFICATE` (base64 `.pfx`)
   and `WINDOWS_CERTIFICATE_PASSWORD`. For the SignPath route use its documented
   secrets/variables; if SignPath performs the signing, keep the
   `Get-AuthenticodeSignature` check after the signing step and keep
   `sign-windows.ps1` for local builds and the PFX variant.
3. Run `release.yml` through `workflow_dispatch` with a version (a dry-run without
   publishing a release) on the candidate commit.
4. Check the “sign Windows ...” and “verify Windows signatures” steps in the log
   and that there are no errors; do not tag if red.
5. Download the dry-run artifacts and check:

```powershell
Get-AuthenticodeSignature .\dshr-<version>-setup.exe | Format-List Status, SignerCertificate
Get-AuthenticodeSignature .\dshr.exe | Format-List Status, SignerCertificate
```

6. Record the green run number, commit and version in `RELEASE.md`/the decision
   registry. SmartScreen should show the publisher instead of an unknown
   publisher.

### Verifying the signature

```powershell
$sig = Get-AuthenticodeSignature .\dshr-<version>-setup.exe
$sig.Status            # Valid
$sig.SignerCertificate.Subject
```

## macOS: ad-hoc and Developer ID

### Owner decision

Apple Developer ID and notarization are not planned (owner decision 2026-12-17):
the product is for personal use only. The `.app` is ad-hoc signed
(`scripts/package-desktop.sh`, `codesign --force --deep --sign -`) and not
notarized. The Developer ID/notarization pipeline remains in the repository as
an optional path if the decision changes; the checklist below is a contingency,
not a plan.

### What is already in place

- `scripts/package-desktop.sh` signs with Developer ID plus
  `--options runtime --timestamp` when `DSHR_CODESIGN_IDENTITY` is set,
  otherwise ad-hoc; in both cases it runs `codesign --verify --deep --strict`.
- `scripts/notarize-app.sh` signs, verifies, submits with `notarytool submit
  --wait`, runs `stapler staple`/`validate` and `spctl --assess`. The
  `--dry-run` mode checks that inputs are complete and prints the commands
  without contacting Apple; if any of `DSHR_CODESIGN_IDENTITY`/`APPLE_ID`/
  `APPLE_TEAM_ID`/`APPLE_APP_PASSWORD` is missing the script fails.
- `.github/workflows/release.yml`: the `desktop` job checks that signing secrets
  are all set or none are (partial configuration is an error), imports the
  `.p12`, notarizes when secrets exist and verifies that the signature is
  `Developer ID Application`.
- `scripts/test-signing.sh` is the macOS CI dry-run: script syntax, failure for
  each missing secret, and `--dry-run` with a complete environment and `.app`.
- `B2` was removed by the owner decision (2026-12-17): no paid certificate is
  bought and Developer ID/notarization are not planned.

### Enablement checklist (B2, if the decision changes)

1. Enroll in the Apple Developer Program and issue a `Developer ID Application`
   certificate; create an app-specific password for `notarytool`.
2. Export the certificate and key to a password-protected `.p12` and
   base64-encode it.
3. Set repository secrets: `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD`,
   `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`,
   `DSHR_CODESIGN_IDENTITY` (the exact identity name from
   `security find-identity -v -p codesigning`).
4. Run `release.yml` through `workflow_dispatch` on the candidate commit; check
   the “check signing inputs”, “import signing certificate”, “notarize” and
   “verify macOS signature” steps.
5. Download the `.app`/DMG from the dry-run and verify:

```bash
codesign --verify --deep --strict --verbose=2 dshr.app
codesign -dv --verbose=4 dshr.app 2>&1 | grep "Authority=Developer ID Application"
xcrun stapler validate dshr.app
spctl --assess --type execute --verbose=2 dshr.app
```

6. Record the run/commit and update the owner decision in the docs. With an
   ad-hoc build `spctl`/Gatekeeper may warn — that is expected behaviour.

## Verifying downloads

```bash
shasum -a 256 -c SHA256SUMS
gh attestation verify <artifact> --repo maximusmakarov/dark-harness
```

Report suspicious or compromised builds: maximus.makarov@mail.ru.
