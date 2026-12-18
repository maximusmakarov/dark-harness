# Sign Windows PE files with an Authenticode certificate from the environment.
#
#   $env:WINDOWS_CERTIFICATE = '<base64 .pfx>'
#   $env:WINDOWS_CERTIFICATE_PASSWORD = '<password>'
#   pwsh -File scripts/sign-windows.ps1 path\to\file.exe [more.exe ...]
#
# When WINDOWS_CERTIFICATE is absent the script is a no-op, so local builds and
# CI without signing secrets keep working; the release workflow treats an
# explicitly configured but broken certificate as an error.
#
# DSHR_SIGN_TIMESTAMP_URL overrides the RFC 3161 timestamp server; the value
# `none` omits the timestamp for the offline dry-run in
# scripts/test-sign-windows.ps1 (production releases always timestamp).
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)]
    [string[]]$Path
)

$ErrorActionPreference = 'Stop'

if (-not $env:WINDOWS_CERTIFICATE) {
    if ($env:WINDOWS_CERTIFICATE_PASSWORD) {
        throw 'WINDOWS_CERTIFICATE_PASSWORD is set but WINDOWS_CERTIFICATE is missing'
    }
    Write-Host 'sign-windows: WINDOWS_CERTIFICATE not set; skipping Authenticode signing'
    exit 0
}
if (-not $env:WINDOWS_CERTIFICATE_PASSWORD) {
    throw 'WINDOWS_CERTIFICATE is set but WINDOWS_CERTIFICATE_PASSWORD is missing'
}
$files = @()
foreach ($candidate in $Path) {
    if (-not (Test-Path $candidate)) { throw "sign-windows: file not found: $candidate" }
    $files += (Resolve-Path $candidate).Path
}
if ($files.Count -eq 0) { throw 'sign-windows: no files to sign' }

$signtool = $null
$cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
if ($cmd) { $signtool = $cmd.Source }
if (-not $signtool) {
    $kits = @()
    $pf86 = [Environment]::GetEnvironmentVariable('ProgramFiles(x86)')
    if ($pf86) { $kits += (Join-Path $pf86 'Windows Kits\10\bin') }
    if ($env:ProgramFiles) { $kits += (Join-Path $env:ProgramFiles 'Windows Kits\10\bin') }
    foreach ($kit in $kits) {
        if (-not (Test-Path $kit)) { continue }
        $found = Get-ChildItem -Path $kit -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
            Sort-Object FullName -Descending |
            Select-Object -First 1
        if ($found) { $signtool = $found.FullName; break }
    }
}
if (-not $signtool) {
    throw 'sign-windows: signtool.exe not found; install the Windows SDK or add it to PATH'
}

$tempRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$pfx = Join-Path $tempRoot ("dshr-signing-" + [Guid]::NewGuid().ToString('N') + '.pfx')
$timestamp = if ($env:DSHR_SIGN_TIMESTAMP_URL) { $env:DSHR_SIGN_TIMESTAMP_URL } else { 'http://timestamp.digicert.com' }
try {
    [IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_CERTIFICATE))
    $signArgs = @('sign', '/f', $pfx, '/p', $env:WINDOWS_CERTIFICATE_PASSWORD, '/fd', 'SHA256')
    if ($timestamp -ne 'none') {
        $signArgs += @('/tr', $timestamp, '/td', 'SHA256')
    }
    $signArgs += $files
    & $signtool @signArgs
    if ($LASTEXITCODE -ne 0) { throw "sign-windows: signtool failed with exit code $LASTEXITCODE" }
    & $signtool verify /pa /v @files
    if ($LASTEXITCODE -ne 0) { throw "sign-windows: signtool verify failed with exit code $LASTEXITCODE" }
} finally {
    if (Test-Path $pfx) { Remove-Item -Force $pfx }
    Write-Host "sign-windows: signed $($files.Count) file(s)"
}
