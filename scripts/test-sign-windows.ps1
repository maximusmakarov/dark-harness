# Dry-run gate for scripts/sign-windows.ps1 without external secrets.
#
# Creates a throwaway self-signed code-signing certificate, trusts it in the
# current user's stores, signs a copy of a system PE file and verifies the
# signature. CI runs this on windows-latest so the signing path is exercised
# before a real certificate exists. It never reads the release secrets beyond
# the temporary certificate it creates and cleans everything up afterwards.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$signScript = Join-Path $PSScriptRoot 'sign-windows.ps1'
$tempRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$work = Join-Path $tempRoot ('dshr-sign-test-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $work | Out-Null
$subject = 'CN=DSHR Signing Dry Run'
$password = 'dshr-test-pfx-' + [Guid]::NewGuid().ToString('N')
$pfxPath = Join-Path $work 'test.pfx'
$cerPath = Join-Path $work 'test.cer'
$exe = Join-Path $work 'whoami.exe'
Copy-Item (Join-Path $env:SystemRoot 'System32\whoami.exe') $exe

$savedCert = $env:WINDOWS_CERTIFICATE
$savedPassword = $env:WINDOWS_CERTIFICATE_PASSWORD
$savedTimestamp = $env:DSHR_SIGN_TIMESTAMP_URL
$thumbprint = $null

try {
    # 1. Without a certificate the script is a documented no-op.
    Remove-Item Env:WINDOWS_CERTIFICATE -ErrorAction SilentlyContinue
    Remove-Item Env:WINDOWS_CERTIFICATE_PASSWORD -ErrorAction SilentlyContinue
    & pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File $signScript $exe
    if ($LASTEXITCODE -ne 0) {
        throw "sign-windows without a certificate must be a no-op (exit $LASTEXITCODE)"
    }

    # 2. A partial configuration is an error, not a silent skip.
    $env:WINDOWS_CERTIFICATE = 'AAAA'
    Remove-Item Env:WINDOWS_CERTIFICATE_PASSWORD -ErrorAction SilentlyContinue
    & pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File $signScript $exe 2>$null
    if ($LASTEXITCODE -eq 0) {
        throw 'sign-windows must fail when WINDOWS_CERTIFICATE_PASSWORD is missing'
    }
    Remove-Item Env:WINDOWS_CERTIFICATE -ErrorAction SilentlyContinue
    $env:WINDOWS_CERTIFICATE_PASSWORD = 'orphan-password'
    & pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File $signScript $exe 2>$null
    if ($LASTEXITCODE -eq 0) {
        throw 'sign-windows must fail when WINDOWS_CERTIFICATE_PASSWORD is set without WINDOWS_CERTIFICATE'
    }

    # 3. Sign a real PE with a throwaway certificate and verify it.
    Write-Host 'test-sign-windows: creating throwaway code-signing certificate'
    $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $subject `
        -CertStoreLocation 'Cert:\CurrentUser\My' -NotAfter (Get-Date).AddDays(1) `
        -KeyExportPolicy Exportable
    $thumbprint = $cert.Thumbprint
    $secure = ConvertTo-SecureString -String $password -AsPlainText -Force
    Export-PfxCertificate -Cert $cert -FilePath $pfxPath -Password $secure | Out-Null
    Export-Certificate -Cert $cert -FilePath $cerPath | Out-Null
    Write-Host 'test-sign-windows: trusting the throwaway certificate'
    # Import-Certificate uses the CryptUI trust path and can block on an
    # unreachable confirmation prompt on a headless runner. certutil's forced
    # store add is non-interactive.
    # Trust into the machine stores: the CI runner is elevated, and a
    # per-user Root add is rejected/non-interactive on Windows 11.
    & certutil.exe -f -addstore Root $cerPath | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "certutil failed to trust the throwaway root certificate (exit $LASTEXITCODE)"
    }
    & certutil.exe -f -addstore TrustedPublisher $cerPath | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "certutil failed to trust the throwaway publisher certificate (exit $LASTEXITCODE)"
    }
    Write-Host 'test-sign-windows: signing the copied PE'
    $env:WINDOWS_CERTIFICATE = [Convert]::ToBase64String([IO.File]::ReadAllBytes($pfxPath))
    $env:WINDOWS_CERTIFICATE_PASSWORD = $password
    # The dry-run is offline: no timestamp authority is contacted.
    $env:DSHR_SIGN_TIMESTAMP_URL = 'none'
    & pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File $signScript $exe
    if ($LASTEXITCODE -ne 0) {
        throw "sign-windows failed with a test certificate (exit $LASTEXITCODE)"
    }
    Write-Host 'test-sign-windows: verifying the Authenticode signature'
    $sig = Get-AuthenticodeSignature -FilePath $exe
    if ($sig.Status -ne 'Valid') {
        throw "signature status is $($sig.Status): $($sig.StatusMessage)"
    }
    Write-Host "test-sign-windows: signed and verified $exe with a throwaway certificate"
} finally {
    if ($thumbprint) {
        & certutil.exe -delstore Root $thumbprint | Out-Null
        & certutil.exe -delstore TrustedPublisher $thumbprint | Out-Null
        Remove-Item -Path (Join-Path 'Cert:\CurrentUser\My' $thumbprint) -Force -ErrorAction SilentlyContinue
    }
    foreach ($file in @($pfxPath, $cerPath, $exe)) {
        if (Test-Path $file) { Remove-Item -Force $file -ErrorAction SilentlyContinue }
    }
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
    if ($null -eq $savedCert) {
        Remove-Item Env:WINDOWS_CERTIFICATE -ErrorAction SilentlyContinue
    } else {
        $env:WINDOWS_CERTIFICATE = $savedCert
    }
    if ($null -eq $savedPassword) {
        Remove-Item Env:WINDOWS_CERTIFICATE_PASSWORD -ErrorAction SilentlyContinue
    } else {
        $env:WINDOWS_CERTIFICATE_PASSWORD = $savedPassword
    }
    if ($null -eq $savedTimestamp) {
        Remove-Item Env:DSHR_SIGN_TIMESTAMP_URL -ErrorAction SilentlyContinue
    } else {
        $env:DSHR_SIGN_TIMESTAMP_URL = $savedTimestamp
    }
}
