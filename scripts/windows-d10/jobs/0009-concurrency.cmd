@echo off
chcp 65001 >nul
setlocal
if exist C:\b8\d10\ws-conc-1 rmdir /s /q C:\b8\d10\ws-conc-1
if exist C:\b8\d10\ws-conc-2 rmdir /s /q C:\b8\d10\ws-conc-2
mkdir C:\b8\d10\ws-conc-1
mkdir C:\b8\d10\ws-conc-2
del /q C:\b8\d10\logs\conc1.out C:\b8\d10\logs\conc1.err C:\b8\d10\logs\conc2.out C:\b8\d10\logs\conc2.err 2>nul
echo ===START
start "" /b cmd /c "C:\b8\d10\conc1.cmd > C:\b8\d10\logs\conc1.out 2> C:\b8\d10\logs\conc1.err"
start "" /b cmd /c "C:\b8\d10\conc2.cmd > C:\b8\d10\logs\conc2.out 2> C:\b8\d10\logs\conc2.err"
ping -n 40 127.0.0.1 >nul
echo ===CONC1OUT & type C:\b8\d10\logs\conc1.out 2>nul
echo ===CONC1ERR & type C:\b8\d10\logs\conc1.err 2>nul
echo ===CONC2OUT & type C:\b8\d10\logs\conc2.out 2>nul
echo ===CONC2ERR & type C:\b8\d10\logs\conc2.err 2>nul
if exist C:\b8\d10\ws-conc-1\one.txt (echo CONC1-FILE-OK) else (echo CONC1-FILE-ABSENT)
if exist C:\b8\d10\ws-conc-2\two.txt (echo CONC2-FILE-OK) else (echo CONC2-FILE-ABSENT)
echo ===END
