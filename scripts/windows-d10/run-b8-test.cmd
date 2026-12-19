@echo off
setlocal
set DSHR_REQUIRE_LIVE=1
set DSHR_NODE=C:\b8\d10\node-v24.21.0-win-x64\node.exe
set DSHR_RUNTIME_AUTO=0
set DSHR_SANDBOX_TIMING=1
set DSHR_CORDIS_TIMING=1
set DSHR_SANDBOX_SETUP_TIMEOUT_SECS=300
cd /d C:\b8\d10\b8test
set T=%~1
echo ===TEST %T% start
powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"
"C:\b8\d10\b8test\windows_sandbox.exe" --ignored --exact %T% --nocapture > C:\b8\d10\logs\b8-%T%.out 2>&1
echo %T% exit=%errorlevel%
powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"
type C:\b8\d10\logs\b8-%T%.out
echo ===TEST %T% end
