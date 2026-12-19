# D-10 stand setup (runs once as the administrator bootstrap account dshr over SSH).
# - extracts pinned Node 24.21.0 under C:\b8\d10
# - (re)sets the b8user test password, enables autologon for b8user
# - registers the AtLogOn session agent task as b8user (Interactive, Limited)
# Nothing here is used at runtime by the agent: the agent itself runs non-elevated.
#
# The b8user password is never stored in this repository. The caller passes it
# as a mandatory parameter, for example from a secret store:
#   powershell -NoProfile -ExecutionPolicy Bypass -File setup-stand.ps1 -B8UserPassword '<from your secret store>'
# The value is not echoed or logged.
param(
  [Parameter(Mandatory = $true, HelpMessage = 'Password for the local b8user test account (supplied by the caller)')]
  [string]$B8UserPassword
)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($B8UserPassword)) { throw 'B8UserPassword must not be empty' }
$root = 'C:\b8\d10'
$user = 'DESKTOP-SUFJGS1\b8user'
$securePassword = ConvertTo-SecureString -String $B8UserPassword -AsPlainText -Force

'== expand node'
$nodeDir = Join-Path $root 'node-v24.21.0-win-x64'
if (-not (Test-Path (Join-Path $nodeDir 'node.exe'))) {
  Expand-Archive -Path (Join-Path $root 'node-v24.21.0-win-x64.zip') -DestinationPath $root -Force
}
& (Join-Path $nodeDir 'node.exe') --version
'node.exe sha256=' + (Get-FileHash (Join-Path $nodeDir 'node.exe') -Algorithm SHA256).Hash

'== b8user password/autologon'
Set-LocalUser -Name 'b8user' -Password $securePassword -PasswordNeverExpires $true
Enable-LocalUser -Name 'b8user'
$wl = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
Set-ItemProperty -Path $wl -Name AutoAdminLogon -Value '1' -Type String
Set-ItemProperty -Path $wl -Name DefaultUserName -Value 'b8user' -Type String
# AutoAdminLogon needs the plaintext value in Winlogon; it stays only in the
# guest registry. Convert from the SecureString for this single property and
# never print it.
$bstr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($securePassword)
try {
  $autoLogonPassword = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($bstr)
  Set-ItemProperty -Path $wl -Name DefaultPassword -Value $autoLogonPassword -Type String
} finally {
  [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($bstr)
  $autoLogonPassword = $null
}
Set-ItemProperty -Path $wl -Name DefaultDomainName -Value 'DESKTOP-SUFJGS1' -Type String
Set-ItemProperty -Path $wl -Name ForceAutoLogon -Value '1' -Type String
Get-ItemProperty -Path $wl | Select-Object AutoAdminLogon,DefaultUserName,DefaultDomainName,ForceAutoLogon | Format-List | Out-String

'== register AtLogOn agent task'
$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument '-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File C:\b8\d10\agent.ps1'
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $user
$principal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew -StartWhenAvailable
Register-ScheduledTask -TaskName 'dshr-d10-agent' -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force | Select-Object TaskName,State | Format-Table | Out-String
(Export-ScheduledTask -TaskName 'dshr-d10-agent')
'== done'
