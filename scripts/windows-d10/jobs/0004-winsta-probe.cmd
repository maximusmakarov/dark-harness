@echo off
chcp 65001 >nul
echo ===WINSTA-PROBE
powershell -NoProfile -ExecutionPolicy Bypass -File C:\b8\d10\winsta-probe.ps1
echo probe-exit=%errorlevel%
echo ===END
