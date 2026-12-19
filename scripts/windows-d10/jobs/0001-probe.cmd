@echo off
chcp 65001 >nul
setlocal
set DSHR_WINDOWS_SANDBOX=1
set DSHR_SANDBOX_SETUP_TIMEOUT_SECS=300
set DSHR_NODE=C:\b8\d10\node-v24.21.0-win-x64\node.exe
set DSH_HOME=C:\b8\d10\home-smoke

echo ===TIMESTAMP-UTC
powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"
echo ===WHOAMI
whoami
whoami /user
echo ===GROUPS
whoami /groups
echo ===SESSION
powershell -NoProfile -Command "$p=Get-Process -Id $PID; 'SessionId='+$p.SessionId; 'UserInteractive='+[Environment]::UserInteractive; 'IsAdmin='+(New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)"
echo ===NET-SESSION-NONADMIN-PROBE
net session >nul 2>&1
echo net-session-exit=%errorlevel%
echo ===NODE
"C:\b8\d10\node-v24.21.0-win-x64\node.exe" --version
"C:\b8\d10\node-v24.21.0-win-x64\node.exe" -p "process.version + ' | ' + process.execPath + ' | ' + process.arch"
echo ===DSHR-VERSION
"C:\b8\d10\dshr.exe" --version
echo ===DOCTOR
if not exist C:\b8\d10\home-smoke mkdir C:\b8\d10\home-smoke
"C:\b8\d10\dshr.exe" --home C:\b8\d10\home-smoke doctor --json > C:\b8\d10\logs\doctor-json.txt 2>&1
echo doctor-exit=%errorlevel%
type C:\b8\d10\logs\doctor-json.txt
echo ===END
