# D-10 session agent (b8user stand).
# Runs inside b8user's interactive logon session via the AtLogOn scheduled task
# "dshr-d10-agent" (principal b8user, LogonType Interactive, RunLevel Limited).
# It polls C:\b8\d10\jobs\*.cmd, runs each job with cmd.exe /d /c, and writes
# <base>.out / <base>.err / <base>.exit into C:\b8\d10\logs. No elevation is
# requested anywhere; the agent processes inherit b8user's filtered (Medium)
# token and its interactive window station.
$ErrorActionPreference = 'Continue'
$root = 'C:\b8\d10'
$jobs = Join-Path $root 'jobs'
$done = Join-Path $root 'done'
$logs = Join-Path $root 'logs'
$logfile = Join-Path $logs 'agent.log'

function Write-AgentLog([string]$msg) {
  $line = "{0} {1}" -f (Get-Date).ToUniversalTime().ToString('o'), $msg
  Add-Content -LiteralPath $logfile -Value $line -Encoding UTF8
}

try {
  $id = [Security.Principal.WindowsIdentity]::GetCurrent()
  $pr = New-Object Security.Principal.WindowsPrincipal($id)
  $sid = (Get-Process -Id $PID).SessionId
  Write-AgentLog ("agent-start user={0} admin={1} session={2} userinteractive={3} pid={4}" -f $id.Name, $pr.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator), $sid, [Environment]::UserInteractive, $PID)

  Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class D10WinSta {
  [DllImport("user32.dll", SetLastError=true)] public static extern IntPtr GetProcessWindowStation();
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  public static extern bool GetUserObjectInformationW(IntPtr hObj, int nIndex, StringBuilder pvInfo, int nLength, out int lpnLengthNeeded);
  [DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  public static extern IntPtr CreateWindowStationW(string lpwinsta, uint dwFlags, uint dwDesiredAccess, IntPtr lpvSecurity);
  [DllImport("user32.dll", SetLastError=true)] public static extern bool CloseWindowStation(IntPtr hWinSta);
  public static string Name() {
    var sb = new StringBuilder(256); int n;
    if (!GetUserObjectInformationW(GetProcessWindowStation(), 2, sb, sb.Capacity * 2, out n)) return "<err " + Marshal.GetLastWin32Error() + ">";
    return sb.ToString();
  }
  public static string Probe() {
    IntPtr h = CreateWindowStationW(null, 0, 0x000F0000, IntPtr.Zero);
    int err = Marshal.GetLastWin32Error();
    if (h != IntPtr.Zero) { CloseWindowStation(h); return "CreateWindowStationW ok"; }
    return "CreateWindowStationW failed err=" + err;
  }
}
'@
  Write-AgentLog ("winsta name={0}; probe={1}" -f [D10WinSta]::Name(), [D10WinSta]::Probe())
} catch {
  Write-AgentLog ("startup-probe-error: " + $_.Exception.Message)
}

while ($true) {
  try {
    $files = @(Get-ChildItem -LiteralPath $jobs -Filter '*.cmd' -File -ErrorAction SilentlyContinue | Sort-Object Name)
    foreach ($f in $files) {
      $base = [IO.Path]::GetFileNameWithoutExtension($f.Name)
      $out = Join-Path $logs ($base + '.out')
      $errf = Join-Path $logs ($base + '.err')
      $exitf = Join-Path $logs ($base + '.exit')
      Remove-Item -LiteralPath $out,$errf,$exitf -Force -ErrorAction SilentlyContinue
      Write-AgentLog ("run " + $f.Name)
      $code = -999
      try {
        $p = Start-Process -FilePath $env:ComSpec -ArgumentList ("/d /c `"" + $f.FullName + "`"") -WorkingDirectory $root -NoNewWindow -PassThru -RedirectStandardOutput $out -RedirectStandardError $errf
        $p.WaitForExit()
        $code = $p.ExitCode
      } catch {
        $code = -998
        Add-Content -LiteralPath $errf -Value ("agent spawn error: " + $_.Exception.Message) -Encoding UTF8
      }
      Set-Content -LiteralPath $exitf -Value $code -Encoding ASCII
      Move-Item -LiteralPath $f.FullName -Destination (Join-Path $done $f.Name) -Force
      Write-AgentLog ("done " + $f.Name + " exit=" + $code)
    }
  } catch {
    Write-AgentLog ("loop-error: " + $_.Exception.Message)
  }
  Start-Sleep -Seconds 2
}
