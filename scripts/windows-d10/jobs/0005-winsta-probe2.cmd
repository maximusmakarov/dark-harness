@echo off
chcp 65001 >nul
echo ===WINSTA-PROBE2
powershell -NoProfile -ExecutionPolicy Bypass -File C:\b8\d10\winsta-probe2.ps1
echo probe-exit=%errorlevel%
echo ===END
