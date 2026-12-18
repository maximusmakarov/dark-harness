# Windows desktop GUI smoke (B3 / PL-8).
#
# Starts an embedded dshr server in attach mode, launches dshr-desktop.exe with
# WebView2 remote debugging enabled, and verifies the window, the Web UI, the
# Settings and Plugins dialogs, session creation and relaunch through CDP.
# Runs on a Windows host or a Windows 11 VM; GitHub's windows-latest runner is
# used by the optional CI job. Exit code 0 means every automated check passed.
param(
    [string]$ServerExe = "",
    [string]$DesktopExe = "",
    [int]$CdpPort = 0,
    [int]$TimeoutSec = 120,
    [string]$ReportPath = "",
    [switch]$KeepArtifacts
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$stamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")

if (-not $ServerExe) {
    $candidates = @(
        (Join-Path $root "target\release\dshr.exe"),
        (Join-Path $root "target\debug\dshr.exe")
    )
    if ($DesktopExe) {
        $candidates = @(Join-Path (Split-Path -Parent $DesktopExe) "dshr.exe") + $candidates
    }
    $ServerExe = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $DesktopExe) {
    $candidates = @(
        (Join-Path $root "target\release\dshr-desktop.exe"),
        (Join-Path $root "target\debug\dshr-desktop.exe"),
        (Join-Path $root "crates\desktop\target\release\dshr-desktop.exe"),
        (Join-Path $root "crates\desktop\target\debug\dshr-desktop.exe")
    )
    $DesktopExe = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}
if (-not $ServerExe -or -not (Test-Path $ServerExe)) {
    Write-Error "dshr.exe not found; pass -ServerExe or build dshr-cli"
}
if (-not $DesktopExe -or -not (Test-Path $DesktopExe)) {
    Write-Error "dshr-desktop.exe not found; pass -DesktopExe or build crates/desktop"
}
$ServerExe = (Resolve-Path $ServerExe).Path
$DesktopExe = (Resolve-Path $DesktopExe).Path
if (-not $ReportPath) {
    $ReportPath = Join-Path $root "target\windows-gui-smoke\report.json"
}
$reportDir = Split-Path -Parent $ReportPath
if (-not (Test-Path $reportDir)) { New-Item -ItemType Directory -Path $reportDir -Force | Out-Null }

function Get-FreePort {
    $listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $port = $listener.LocalEndpoint.Port
    $listener.Stop()
    return $port
}


function Invoke-CdpEval([string]$WsUrl, [string]$Expression) {
    $ws = New-Object System.Net.WebSockets.ClientWebSocket
    try {
        $ws.ConnectAsync([Uri]$WsUrl, [Threading.CancellationToken]::None).Wait()
        $payload = @{
            id = 1
            method = "Runtime.evaluate"
            params = @{ expression = $Expression; returnByValue = $true; awaitPromise = $true }
        } | ConvertTo-Json -Depth 10 -Compress
        $bytes = [Text.Encoding]::UTF8.GetBytes($payload)
        $ws.SendAsync([System.ArraySegment[byte]]::new($bytes), [System.Net.WebSockets.WebSocketMessageType]::Text, $true, [Threading.CancellationToken]::None).Wait()
        $buffer = New-Object byte[] 65536
        $segment = [System.ArraySegment[byte]]::new($buffer)
        while ($true) {
            $ms = New-Object System.IO.MemoryStream
            do {
                $result = $ws.ReceiveAsync($segment, [Threading.CancellationToken]::None).Result
                $ms.Write($buffer, 0, $result.Count)
            } while (-not $result.EndOfMessage)
            $message = [Text.Encoding]::UTF8.GetString($ms.ToArray()) | ConvertFrom-Json
            if ($message.id -eq 1) {
                if ($message.error) { throw "CDP error: $($message.error.message)" }
                if ($message.result.exceptionDetails) { throw "JS error: $($message.result.exceptionDetails.text)" }
                return $message.result.result.value
            }
        }
    }
    finally {
        try { $ws.Dispose() } catch { }
    }
}

function Wait-Until([scriptblock]$Body, [int]$Seconds, [string]$Label) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    $last = $null
    while ((Get-Date) -lt $deadline) {
        try {
            $value = & $Body
            if ($value) { return $value }
        }
        catch { $last = $_.Exception.Message }
        Start-Sleep -Milliseconds 300
    }
    throw "timed out waiting for $Label ($last)"
}

function Get-Health([string]$Base, [string]$Token) {
    return Invoke-RestMethod -Uri "$Base/v1/health" -Headers @{ Authorization = "Bearer $Token" } -TimeoutSec 5
}

$checks = New-Object System.Collections.ArrayList
function Add-Check([string]$Name, [bool]$Ok, [string]$Detail) {
    [void]$checks.Add(@{ name = $Name; passed = $Ok; detail = $Detail })
    if ($Ok) { Write-Host "PASS $Name" } else { Write-Host "FAIL $Name -- $Detail" }
}

$homeDir = Join-Path $reportDir ("run-" + [guid]::NewGuid().ToString("N"))
$workspace = Join-Path $homeDir "workspace"
New-Item -ItemType Directory -Path $workspace -Force | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $homeDir "config.yaml"), "version: 1`nui:`n  language: en`n", $utf8)
# The official shell starts a session in a known workspace; without one
# "New session" only clears the main view and opens the workspace picker.
$workspaces = @{ workspaces = @(@{ path = $workspace }) } | ConvertTo-Json -Depth 5
[IO.File]::WriteAllText((Join-Path $homeDir "workspaces.json"), $workspaces, $utf8)

if ($CdpPort -eq 0) { $CdpPort = Get-FreePort }
$serverPort = Get-FreePort
$token = "gui-smoke-" + [guid]::NewGuid().ToString("N")
$base = "http://127.0.0.1:$serverPort"
$serverOut = Join-Path $homeDir "server.out.log"
$serverErr = Join-Path $homeDir "server.err.log"
$desktopOut = Join-Path $homeDir "desktop.out.log"
$desktopErr = Join-Path $homeDir "desktop.err.log"
$server = $null
$desktop = $null
$failures = New-Object System.Collections.ArrayList

try {
    $os = Get-CimInstance Win32_OperatingSystem
    $pwsh = $PSVersionTable.PSVersion.ToString()

    # The standalone server needs a credential to start; the smoke does not
    # send an LLM turn, so a placeholder is enough.
    $env:DEEPSEEK_API_KEY = "sk-gui-smoke"
    $env:DSH_HOME = $homeDir
    $env:DSHR_DESKTOP = "1"
    $env:DSHR_DESKTOP_LANG = "en"
    $env:DSHR_DESKTOP_SERVER_URL = $base
    $env:DSHR_DESKTOP_TOKEN = $token

    $server = Start-Process -FilePath $ServerExe -ArgumentList @(
        "--home", $homeDir, "--profile", "default", "serve",
        "--bind", "127.0.0.1", "--port", "$serverPort", "--token", $token
    ) -RedirectStandardOutput $serverOut -RedirectStandardError $serverErr -WindowStyle Hidden -PassThru

    Wait-Until { try { (Invoke-WebRequest -UseBasicParsing -Uri "$base/v1/health" -TimeoutSec 2).StatusCode -eq 200 } catch { $false } } 30 "server health" | Out-Null
    Add-Check "server-health" $true $base

    # Attach mode: the desktop owns no server lifecycle and needs no provider.
    $serverSettings = @{ mode = "attach"; url = $base; token = $token } | ConvertTo-Json -Compress
    [IO.File]::WriteAllText((Join-Path $homeDir "desktop-server.json"), $serverSettings, $utf8)

    $env:DSHR_DESKTOP_WEBVIEW_ARGS = "--remote-allow-origins=* --remote-debugging-port=$CdpPort"
    $desktop = Start-Process -FilePath $DesktopExe -RedirectStandardOutput $desktopOut -RedirectStandardError $desktopErr -PassThru

    $target = Wait-Until {
        $list = Invoke-RestMethod -Uri "http://127.0.0.1:$CdpPort/json/list" -TimeoutSec 2
        $list | Where-Object { $_.type -eq "page" -and $_.url -like "$base*" } | Select-Object -First 1
    } $TimeoutSec "WebView2 CDP page"
    $wsUrl = $target.webSocketDebuggerUrl

    Wait-Until { Invoke-CdpEval $wsUrl "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'" } $TimeoutSec "web UI shell" | Out-Null
    $windowInfo = Invoke-CdpEval $wsUrl "JSON.stringify({visibility: document.visibilityState, width: window.outerWidth, height: window.outerHeight, title: document.title})" | ConvertFrom-Json
    $processAlive = $null -ne (Get-Process -Id $desktop.Id -ErrorAction SilentlyContinue)
    Add-Check "window-open" ($processAlive -and $windowInfo.width -gt 0 -and $windowInfo.height -gt 0) "process=$processAlive title='$($windowInfo.title)' $($windowInfo.width)x$($windowInfo.height) visibility=$($windowInfo.visibility)"

    $shell = Invoke-CdpEval $wsUrl "JSON.stringify((() => { const root=document.getElementById('next-official-shell'); return {ready: root?.dataset.nextShell === 'ready', sidebar: !!root?.querySelector('[data-sidebar-scrollport], [data-sidebar-toggle]'), composer: !!root && [...root.querySelectorAll('[data-slot]')].some(x => x.getAttribute('data-slot') === 'conversation.composer.bar'), toolbar: ['settings','plugins','market'].every(n => !!document.getElementById('dshr-open-' + n)), newButton: [...document.querySelectorAll('button')].some(x => x.getAttribute('aria-label') === 'New session')}; })())" | ConvertFrom-Json
    Add-Check "web-ui-loaded" ($shell.ready -and $shell.sidebar -and $shell.composer -and $shell.toolbar -and $shell.newButton) "ready=$($shell.ready) sidebar=$($shell.sidebar) composer=$($shell.composer) toolbar=$($shell.toolbar) newButton=$($shell.newButton)"

    Invoke-CdpEval $wsUrl "document.getElementById('dshr-open-settings').click(); true" | Out-Null
    Wait-Until { Invoke-CdpEval $wsUrl "!!document.getElementById('dshr-settings-panel')" } 30 "settings dialog" | Out-Null
    Wait-Until { Invoke-CdpEval $wsUrl "document.getElementById('dshr-settings-language')?.value === 'en'" } 30 "settings data" | Out-Null
    $settingsPanel = Invoke-CdpEval $wsUrl "document.getElementById('dshr-official-panel')?.dataset.panel || ''"
    Add-Check "settings-dialog" ($settingsPanel -eq "settings") "panel='$settingsPanel'"
    Invoke-CdpEval $wsUrl "document.getElementById('dshr-panel-close')?.click()" | Out-Null
    Wait-Until { Invoke-CdpEval $wsUrl "!document.getElementById('dshr-settings-panel')" } 15 "settings closed" | Out-Null

    Invoke-CdpEval $wsUrl "document.getElementById('dshr-open-plugins').click(); true" | Out-Null
    Wait-Until { Invoke-CdpEval $wsUrl "!!document.getElementById('dshr-plugins-panel')" } 30 "plugins dialog" | Out-Null
    $plugins = Invoke-CdpEval $wsUrl "JSON.stringify({panel: document.getElementById('dshr-official-panel')?.dataset.panel || '', list: !!document.getElementById('dshr-plugins-list'), clients: !!document.getElementById('dshr-plugins-clients')})" | ConvertFrom-Json
    Add-Check "plugins-dialog" ($plugins.panel -eq "plugins" -and $plugins.list -and $plugins.clients) "panel='$($plugins.panel)' list=$($plugins.list) clients=$($plugins.clients)"
    Invoke-CdpEval $wsUrl "document.getElementById('dshr-panel-close')?.click()" | Out-Null

    # "New session" opens a blank session in the most recent workspace; the
    # workspace and session lists load asynchronously after the shell mounts.
    Wait-Until { Invoke-CdpEval $wsUrl "(() => { const c = window.__nextShellContext; if (!c) return false; const w = c.get('workspaces')?.list.getSnapshot(); return w?.phase === 'ready' && Array.isArray(w.items) && w.items.length > 0; })()" } 30 "shell data" | Out-Null
    Invoke-CdpEval $wsUrl "(() => { const b=[...document.querySelectorAll('button')].find(x => x.getAttribute('aria-label') === 'New session'); if(!b) return false; b.click(); return true; })()" | Out-Null
    Wait-Until {
        try {
            $sessions = Invoke-RestMethod -Uri "$base/v1/sessions" -Headers @{ Authorization = "Bearer $token" } -TimeoutSec 5
            @($sessions.sessions).Count -ge 1
        }
        catch { $false }
    } 60 "session row" | Out-Null
    $sessions = Invoke-RestMethod -Uri "$base/v1/sessions" -Headers @{ Authorization = "Bearer $token" } -TimeoutSec 5
    $sessionCount = @($sessions.sessions).Count
    Add-Check "session-created" ($sessionCount -ge 1) "count=$sessionCount"

    Stop-Process -Id $desktop.Id -Force -ErrorAction SilentlyContinue
    Wait-Process -Id $desktop.Id -Timeout 10 -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
    $desktop = Start-Process -FilePath $DesktopExe -RedirectStandardOutput $desktopOut -RedirectStandardError $desktopErr -PassThru
    Wait-Until {
        try {
            $list = Invoke-RestMethod -Uri "http://127.0.0.1:$CdpPort/json/list" -TimeoutSec 2
            $t = $list | Where-Object { $_.type -eq "page" -and $_.url -like "$base*" } | Select-Object -First 1
            if ($t) { return $t.webSocketDebuggerUrl } else { return $null }
        }
        catch { return $null }
    } $TimeoutSec "relaunched WebView2" | Out-Null
    $relaunchWs = (Invoke-RestMethod -Uri "http://127.0.0.1:$CdpPort/json/list" -TimeoutSec 2 | Where-Object { $_.type -eq "page" -and $_.url -like "$base*" } | Select-Object -First 1).webSocketDebuggerUrl
    Wait-Until { Invoke-CdpEval $relaunchWs "document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'" } $TimeoutSec "relaunched shell" | Out-Null
    $relaunch = Invoke-CdpEval $relaunchWs "JSON.stringify({ready: document.getElementById('next-official-shell')?.dataset.nextShell === 'ready', newButton: [...document.querySelectorAll('button')].some(x => x.getAttribute('aria-label') === 'New session')})" | ConvertFrom-Json
    Add-Check "relaunch-window" ($relaunch.ready -and $relaunch.newButton) "ready=$($relaunch.ready) newButton=$($relaunch.newButton)"

    $report = @{
        generated_at = $stamp
        os = "$($os.Caption) $($os.Version) build $($os.BuildNumber)"
        powershell = $pwsh
        server_exe = $ServerExe
        desktop_exe = $DesktopExe
        server_sha256 = (Get-FileHash $ServerExe -Algorithm SHA256).Hash.ToLower()
        desktop_sha256 = (Get-FileHash $DesktopExe -Algorithm SHA256).Hash.ToLower()
        checks = $checks
        tray_icon = "manual: verify the tray icon and menu on the desktop (not automated by CDP)"
        passed = (@($checks | Where-Object { -not $_.passed }).Count -eq 0)
    }
    $reportJson = $report | ConvertTo-Json -Depth 8
    [IO.File]::WriteAllText($ReportPath, $reportJson, $utf8)
    Write-Host "report: $ReportPath"
    if (-not $report.passed) {
        foreach ($c in $checks) { if (-not $c.passed) { [void]$failures.Add($c.name) } }
        throw "GUI smoke failed: $($failures -join ', ')"
    }
}
catch {
    Write-Host "FAIL $($_.Exception.Message)"
    $report = @{
        generated_at = $stamp
        error = $_.Exception.Message
        checks = $checks
        passed = $false
    }
    [IO.File]::WriteAllText($ReportPath, ($report | ConvertTo-Json -Depth 8), $utf8)
    exit 1
}
finally {
    if ($desktop) { Stop-Process -Id $desktop.Id -Force -ErrorAction SilentlyContinue }
    if ($server) { Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue }
    Remove-Item Env:DSHR_DESKTOP_WEBVIEW_ARGS -ErrorAction SilentlyContinue
    if (-not $KeepArtifacts) {
        Remove-Item -Recurse -Force $homeDir -ErrorAction SilentlyContinue
    } else {
        Write-Host "artifacts kept in $homeDir"
    }
}
