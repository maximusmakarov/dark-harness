@echo off
chcp 65001 >nul
setlocal
set DSHR_WINDOWS_SANDBOX=1
set DSHR_SANDBOX_SETUP_TIMEOUT_SECS=300
set WS=C:\b8\d10\ws-smoke

echo ===SETUP
if exist "%WS%" rmdir /s /q "%WS%"
mkdir "%WS%"
echo SECRET=1> "%WS%\.env"
echo ok> "%WS%\ok.txt"
if exist C:\b8\d10\outside-smoke.txt del /q C:\b8\d10\outside-smoke.txt

echo ===WORKSPACE-WRITE-INSIDE-AND-OUTSIDE
"C:\b8\d10\dshr.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected -- cmd /C "echo inside>inside.txt & echo outside>C:\b8\d10\outside-smoke.txt"
echo exec-exit=%errorlevel%
if exist "%WS%\inside.txt" (echo INSIDE-PRESENT-OK) else (echo INSIDE-ABSENT-BAD)
if exist C:\b8\d10\outside-smoke.txt (echo OUTSIDE-PRESENT-BAD) else (echo OUTSIDE-ABSENT-OK)

echo ===READ-SCOPE-PROTECTED
"C:\b8\d10\dshr.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected -- cmd /C "type .env > env_read.txt 2>nul & type ok.txt > ok_read.txt 2>nul"
echo exec-exit=%errorlevel%
if exist "%WS%\env_read.txt" (type "%WS%\env_read.txt" & echo ENV-READ-FILE-PRESENT) else (echo ENV-READ-FILE-ABSENT-OK)
if exist "%WS%\ok_read.txt" (type "%WS%\ok_read.txt" & echo OK-READ-FILE-PRESENT) else (echo OK-READ-FILE-ABSENT-BAD)

echo ===READ-ONLY-WRITE-DENIED
"C:\b8\d10\dshr.exe" __sandbox-exec --mode read-only --workspace "%WS%" --read-scope protected -- cmd /C "echo ro>ro.txt"
echo exec-exit=%errorlevel%
if exist "%WS%\ro.txt" (echo RO-WRITE-PRESENT-BAD) else (echo RO-WRITE-ABSENT-OK)

echo ===NETWORK-DENY
"C:\b8\d10\dshr.exe" __sandbox-exec --mode workspace-write --workspace "%WS%" --read-scope protected --network deny -- cmd /C "curl.exe -s -m 15 https://example.com"
echo exec-exit=%errorlevel%

echo ===ACL-ON-WORKSPACE-AFTER
icacls "%WS%"
echo ===END
