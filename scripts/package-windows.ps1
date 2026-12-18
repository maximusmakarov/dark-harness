# Builds the dshr Windows binaries and the NSIS per-user installer from source.
#
#   powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1
#   powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1 -SkipBuild
#   powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1 -Version 0.2.1
#
# The release workflow runs this same script, so building the installer with it
# is the supported way to get a setup.exe without trusting a published binary.
# See docs\WINDOWS.md.
#
# Requires: 64-bit Windows, Visual Studio Build Tools (MSVC + Windows SDK),
# Rust stable through rustup, NSIS 3.x. Node.js is not needed: the web UI
# bundle is committed under crates\web\dist.
[CmdletBinding()]
param(
    [string]$Version = '',
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

if (-not [Environment]::Is64BitOperatingSystem) {
    throw 'dshr builds and installers target 64-bit Windows (x64) only.'
}

$root = Split-Path -Parent $PSScriptRoot
$targetDir = Join-Path $root 'target'
$releaseDir = Join-Path $targetDir 'release'
$distDir = Join-Path $root 'dist'

if ($env:WINDOWS_CERTIFICATE -and -not $env:WINDOWS_CERTIFICATE_PASSWORD) {
    throw 'WINDOWS_CERTIFICATE is set but WINDOWS_CERTIFICATE_PASSWORD is missing'
}
if ($env:WINDOWS_CERTIFICATE_PASSWORD -and -not $env:WINDOWS_CERTIFICATE) {
    throw 'WINDOWS_CERTIFICATE_PASSWORD is set but WINDOWS_CERTIFICATE is missing'
}

if (-not $Version) {
    $line = Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "([^"]+)"' |
        Select-Object -First 1
    if (-not $line) { throw 'cannot read the workspace version from Cargo.toml; pass -Version' }
    $Version = $line.Matches[0].Groups[1].Value
}
$numeric = ($Version -split '[-+]')[0]
if ($numeric -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') {
    throw "invalid version '$Version': expected <major>.<minor>.<patch>"
}
$versionNums = "$numeric.0"

if (-not $SkipBuild) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'cargo not found: install Rust from https://rustup.rs and open a new terminal.'
    }
    $env:CARGO_TARGET_DIR = $targetDir
    Push-Location $root
    try {
        & cargo build --release --locked -p dshr-cli
        if ($LASTEXITCODE -ne 0) { throw "cargo build (dshr-cli) failed with exit code $LASTEXITCODE" }
        & cargo build --release --locked --manifest-path (Join-Path $root 'crates\desktop\Cargo.toml')
        if ($LASTEXITCODE -ne 0) { throw "cargo build (dshr-desktop) failed with exit code $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
}

$stage = Join-Path $distDir "stage\dshr-$Version-windows-desktop"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

$runtime = Join-Path $env:SystemRoot 'System32\vcruntime140.dll'
if (-not (Test-Path $runtime)) {
    throw "vcruntime140.dll not found at $runtime; install 'Microsoft Visual C++ 2015-2022 Redistributable (x64)' and rerun."
}

$payload = @(
    @{ Source = (Join-Path $releaseDir 'dshr.exe'); Name = 'dshr.exe' },
    @{ Source = (Join-Path $releaseDir 'dshr-desktop.exe'); Name = 'dshr-desktop.exe' },
    @{ Source = $runtime; Name = 'vcruntime140.dll' },
    @{ Source = (Join-Path $root 'README.md'); Name = 'README.md' },
    @{ Source = (Join-Path $root 'LICENSE'); Name = 'LICENSE' },
    @{ Source = (Join-Path $root 'LICENSE-MIT'); Name = 'LICENSE-MIT' },
    @{ Source = (Join-Path $root 'LICENSE-APACHE'); Name = 'LICENSE-APACHE' }
)
foreach ($item in $payload) {
    if (-not (Test-Path $item.Source)) {
        if ($item.Name -in @('dshr.exe', 'dshr-desktop.exe')) {
            throw "$($item.Source) is missing; build the binaries first (omit -SkipBuild)"
        }
        throw "required packaging input is missing: $($item.Source)"
    }
    Copy-Item -Path $item.Source -Destination (Join-Path $stage $item.Name) -Force
}

if ($env:WINDOWS_CERTIFICATE) {
    & (Join-Path $PSScriptRoot 'sign-windows.ps1') `
        (Join-Path $stage 'dshr.exe') (Join-Path $stage 'dshr-desktop.exe')
    if ($LASTEXITCODE -ne 0) { throw "Authenticode signing of staged binaries failed with exit code $LASTEXITCODE" }
}

$makensis = $null
$cmd = Get-Command makensis -ErrorAction SilentlyContinue
if ($cmd) { $makensis = $cmd.Source }
if (-not $makensis) {
    $candidates = @()
    $pf86 = [Environment]::GetEnvironmentVariable('ProgramFiles(x86)')
    if ($pf86) { $candidates += (Join-Path $pf86 'NSIS\makensis.exe') }
    if ($env:ProgramFiles) { $candidates += (Join-Path $env:ProgramFiles 'NSIS\makensis.exe') }
    foreach ($candidate in $candidates) {
        if (Test-Path $candidate) { $makensis = $candidate; break }
    }
}
if (-not $makensis) {
    throw 'makensis not found: install NSIS 3.x from https://nsis.sourceforge.io/Download (or "choco install nsis") and rerun.'
}

New-Item -ItemType Directory -Force -Path $distDir | Out-Null
$icon = Join-Path $root 'crates\desktop\icons\icon.ico'
$nsis = Join-Path $root 'packaging\windows\dshr.nsi'
$makensisArgs = @(
    "/DVERSION=$Version",
    "/DVERSIONNUMS=$versionNums",
    "/DSOURCE=$stage",
    "/DOUT=$distDir",
    "/DICON=$icon",
    $nsis
)
& $makensis @makensisArgs
if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }

$installer = Join-Path $distDir "dshr-$Version-setup.exe"
if (-not (Test-Path $installer)) { throw "installer was not produced: $installer" }
if ($env:WINDOWS_CERTIFICATE) {
    & (Join-Path $PSScriptRoot 'sign-windows.ps1') $installer
    if ($LASTEXITCODE -ne 0) { throw "Authenticode signing of the installer failed with exit code $LASTEXITCODE" }
}
$hash = (Get-FileHash -Algorithm SHA256 -Path $installer).Hash.ToLower()
Set-Content -Path "$installer.sha256" -Value "$hash  dshr-$Version-setup.exe" -Encoding Ascii

Write-Host "installer: $installer"
Write-Host "sha256:    $hash"
Write-Host "stage:     $stage"
