@echo off
chcp 65001 >nul
setlocal
set DSHR_REQUIRE_LIVE=1
set DSHR_NODE=C:\b8\d10\node-v24.21.0-win-x64\node.exe
set DSHR_RUNTIME_AUTO=0
set DSHR_SANDBOX_TIMING=1
set DSHR_CORDIS_TIMING=1
set DSHR_SANDBOX_SETUP_TIMEOUT_SECS=300
cd /d C:\b8\d10\b8test
echo ===B8-CORDIS-START
powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"
C:\b8\d10\b8test\windows_sandbox.exe --ignored --exact cordis_sidecar_starts_from_helper_only_aces --nocapture > C:\b8\d10\logs\b8-cordis.out 2>&1
echo b8-cordis-exit=%errorlevel%
powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"
type C:\b8\d10\logs\b8-cordis.out
echo ===B8-CORDIS-END
