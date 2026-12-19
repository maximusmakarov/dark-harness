@echo off
chcp 65001 >nul
set DSHR_WINDOWS_SANDBOX=1
set DSHR_SANDBOX_SETUP_TIMEOUT_SECS=300
set DSHR_SANDBOX_TIMING=1
"C:\b8\d10\dshr-fix.exe" __sandbox-exec --mode workspace-write --workspace C:\b8\d10\ws-conc-2 --read-scope protected -- cmd /C "ping -n 5 127.0.0.1 >nul & echo two>two.txt"
echo conc2-exit=%errorlevel%
if exist C:\b8\d10\ws-conc-2\two.txt (echo CONC2-INSIDE-OK) else (echo CONC2-INSIDE-ABSENT)
