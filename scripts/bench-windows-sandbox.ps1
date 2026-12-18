# Reproducible measurement of the Windows AppContainer setup cost.
#
#   pwsh -File scripts/bench-windows-sandbox.ps1 [-Binary target\release\dshr.exe] [-Files 2000]
#
# Creates a throwaway workspace with N files and runs the hidden sandbox helper
# with DSHR_SANDBOX_TIMING=1; the helper prints the build/spawn/wait phases and
# the script prints the wall time. Run with -Files 0 and -Files 2000 to
# reproduce the documented baseline (~0.2-0.4 s) and slope (~1.2-1.7 ms/file).
# For real repositories use `dshr sandbox create <repo>` instead of pointing
# the sandbox at a tree with target/ or node_modules/ (docs/WINDOWS.md).
[CmdletBinding()]
param(
    [string]$Binary = '',
    [int]$Files = 2000
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Binary) {
    $candidates = @(
        (Join-Path $root 'target\release\dshr.exe'),
        (Join-Path $root 'target\debug\dshr.exe')
    )
    $Binary = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $Binary -or -not (Test-Path $Binary)) {
    throw 'dshr.exe not found; build it (cargo build -p dshr-cli) or pass -Binary'
}
$Binary = (Resolve-Path $Binary).Path
$tempRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$workspace = Join-Path $tempRoot ('dshr-bench-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $workspace | Out-Null

try {
    if ($Files -gt 0) {
        for ($i = 0; $i -lt $Files; $i++) {
            $dir = Join-Path $workspace ('d' + ($i % 20))
            if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
            Set-Content -Path (Join-Path $dir ('f' + $i + '.txt')) -Value 'x' -Encoding Ascii
        }
    }
    $env:DSHR_SANDBOX_TIMING = '1'
    $env:DSHR_SANDBOX_SETUP_TIMEOUT_SECS = '300'
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $output = & $Binary '__sandbox-exec' '--mode' 'workspace-write' '--workspace' $workspace `
        '--network' 'deny' '--' 'cmd' '/C' 'exit 0' 2>&1
    $exit = $LASTEXITCODE
    $watch.Stop()
    $output | ForEach-Object { Write-Host $_ }
    if ($exit -ne 0) { throw "sandbox helper exited with $exit" }
    Write-Host ("bench: {0} files, wall {1:N0} ms" -f $Files, $watch.Elapsed.TotalMilliseconds)
} finally {
    Remove-Item Env:DSHR_SANDBOX_TIMING -ErrorAction SilentlyContinue
    Remove-Item Env:DSHR_SANDBOX_SETUP_TIMEOUT_SECS -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $workspace -ErrorAction SilentlyContinue
}
