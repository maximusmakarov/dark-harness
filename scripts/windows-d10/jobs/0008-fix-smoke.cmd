@echo off
chcp 65001 >nul
setlocal
set DSHR_WINDOWS_SANDBOX=1
set DSHR_SANDBOX_SETUP_TIMEOUT_SECS=300
set DSHR_SANDBOX_TIMING=1
set DSHR_NODE=C:\b8\d10\node-v24.21.0-win-x64\node.exe
set WS=C:\b8\d10\ws-smoke-fix
set ACLLOG=C:\b8\d10\acl-fix-smoke

echo ===TIMESTAMP-UTC
powershell -NoProfile -Command "[DateTime]::UtcNow.ToString('o')"
echo ===WHOAMI
whoami
echo ===EXEC-FIX-WORKSPACE-WRITE
if exist "%WS%" rmdir /s /q "%WS%"
if exist "%ACLLOG%" rmdir /s /q "%ACLLOG%"
mkdir "%WS%"
mkdir "%ACLLOG%"
echo SECRET=1> "%WS%\.env"
echo ok> "%WS%\ok.txt"
set DSHR_SANDBOX_ACL_DIR=%ACLLOG%
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected -- cmd /C "echo inside>inside.txt & echo outside>C:\b8\d10\outside-fix-smoke.txt"
echo exec-exit=%errorlevel%
if exist "%WS%\inside.txt" (echo INSIDE-PRESENT-OK) else (echo INSIDE-ABSENT-BAD)
if exist C:\b8\d10\outside-fix-smoke.txt (echo OUTSIDE-PRESENT-BAD) else (echo OUTSIDE-ABSENT-OK)

echo ===EXEC-FIX-NODE-VERSION
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected -- "C:\b8\d10\node-v24.21.0-win-x64\node.exe" --version
echo exec-exit=%errorlevel%

echo ===EXEC-FIX-PROTECTED-READ
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected -- cmd /C "type .env > env_read.txt 2>nul & type ok.txt > ok_read.txt 2>nul"
echo exec-exit=%errorlevel%
if exist "%WS%\env_read.txt" (type "%WS%\env_read.txt" & echo ENV-READ-FILE-PRESENT-BAD) else (echo ENV-READ-FILE-ABSENT-OK)
if exist "%WS%\ok_read.txt" (echo OK-READ-FILE-PRESENT) else (echo OK-READ-FILE-ABSENT-BAD)

echo ===EXEC-FIX-READONLY
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode read-only --workspace "%WS%" --read-scope protected -- cmd /C "echo ro>ro.txt"
echo exec-exit=%errorlevel%
if exist "%WS%\ro.txt" (echo RO-WRITE-PRESENT-BAD) else (echo RO-WRITE-ABSENT-OK)

echo ===EXEC-FIX-NETWORK-DENY
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected --network deny -- cmd /C "curl.exe -s -m 15 https://example.com"
echo exec-exit=%errorlevel%

echo ===EXEC-FIX-NETWORK-ALLOW
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected --network allow -- cmd /C "echo x"
echo exec-exit=%errorlevel%

echo ===ACL-AFTER
icacls "%WS%"
echo ===JOURNAL
dir /s /b "%ACLLOG%" 2>nul
echo ===END
