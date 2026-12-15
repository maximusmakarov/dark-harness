; dshr Windows installer.
;
; Build from the repository root on Windows:
;   powershell -ExecutionPolicy Bypass -File scripts\package-windows.ps1
;
; That script builds both binaries, copies the app-local VC runtime and the
; license files into a staging folder and runs makensis. To run makensis by
; hand on an already prepared SOURCE folder:
;   makensis /DVERSION=0.2.1 /DSOURCE=dist\stage\dshr-0.2.1-windows-desktop ^
;            /DOUT=dist /DICON=crates\desktop\icons\icon.ico packaging\windows\dshr.nsi
;
; SOURCE must contain dshr.exe, dshr-desktop.exe, vcruntime140.dll, README.md
; and the three LICENSE files, and is required to be present at compile time:
; a missing file fails the build instead of producing a broken installer.
;
; Per-user install in %LOCALAPPDATA%\dshr: no administrator rights, no
; machine-wide registry writes, and %USERPROFILE%\.dshr user data is never
; touched by the uninstaller.

Unicode true
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "StrFunc.nsh"
${Using:StrFunc} StrStr
${Using:StrFunc} UnStrStr

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
; Four numeric fields for the PE version resource. Pre-release versions are
; rejected by VIProductVersion, so the caller passes the numeric part; the
; string keys below keep the full version.
!ifndef VERSIONNUMS
  !define VERSIONNUMS "${VERSION}.0"
!endif
!ifndef SOURCE
  !define SOURCE "target\release"
!endif
!ifndef OUT
  !define OUT "dist"
!endif
!ifndef ICON
  !define ICON "crates\desktop\icons\icon.ico"
!endif

!define APP_NAME "dshr"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\dshr"
!define WEBVIEW2_GUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define WEBVIEW2_URL "https://developer.microsoft.com/microsoft-edge/webview2/"

Name "${APP_NAME} ${VERSION}"
OutFile "${OUT}\dshr-${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\dshr"
; Remember a custom directory across upgrades (the key is written below and
; removed by the uninstaller).
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
BrandingText "${APP_NAME} ${VERSION}"

VIProductVersion "${VERSIONNUMS}"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${APP_NAME} per-user installer"
VIAddVersionKey "CompanyName" "${APP_NAME}"
VIAddVersionKey "LegalCopyright" "MIT OR Apache-2.0"
VIAddVersionKey "URLInfoAbout" "https://github.com/maximusmakarov/deepseek_harness_rust"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\dshr-desktop.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

Section "dshr (desktop + CLI)" SEC_MAIN
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${SOURCE}\dshr.exe"
  File "${SOURCE}\dshr-desktop.exe"
  ; The MSVC binaries link the dynamic VC runtime, and a clean Windows has no
  ; vcruntime140.dll; ship it app-local like the release zip does.
  File "${SOURCE}\vcruntime140.dll"
  File "${SOURCE}\README.md"
  File "${SOURCE}\LICENSE"
  File "${SOURCE}\LICENSE-MIT"
  File "${SOURCE}\LICENSE-APACHE"

  CreateDirectory "$SMPROGRAMS\dshr"
  CreateShortCut "$SMPROGRAMS\dshr\dshr.lnk" "$INSTDIR\dshr-desktop.exe"
  CreateShortCut "$SMPROGRAMS\dshr\Uninstall dshr.lnk" "$INSTDIR\uninstall.exe"
  CreateShortCut "$DESKTOP\dshr.lnk" "$INSTDIR\dshr-desktop.exe"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\dshr-desktop.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "https://github.com/maximusmakarov/deepseek_harness_rust"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Add dshr to PATH (user)" SEC_PATH
  ; Append once; the uninstaller removes exactly this entry.
  ReadRegStr $0 HKCU "Environment" "Path"
  StrCmp $0 "" path_write_only
  ${StrStr} $1 "$0" "$INSTDIR"
  StrCmp $1 "" 0 path_notify
    WriteRegExpandStr HKCU "Environment" "Path" "$0;$INSTDIR"
    Goto path_notify
  path_write_only:
    WriteRegExpandStr HKCU "Environment" "Path" "$INSTDIR"
  path_notify:
  SendMessage ${HWND_BROADCAST} ${WM_WININICHANGE} 0 "STR:Environment" /TIMEOUT=5000
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\dshr.exe"
  Delete "$INSTDIR\dshr-desktop.exe"
  Delete "$INSTDIR\vcruntime140.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\LICENSE-MIT"
  Delete "$INSTDIR\LICENSE-APACHE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\dshr\dshr.lnk"
  Delete "$SMPROGRAMS\dshr\Uninstall dshr.lnk"
  RMDir "$SMPROGRAMS\dshr"
  Delete "$DESKTOP\dshr.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"

  ; Drop the PATH entry we added, if present. Remove the value entirely when
  ; nothing is left, instead of leaving an empty HKCU Path behind.
  ReadRegStr $0 HKCU "Environment" "Path"
  ${UnStrStr} $1 "$0" "$INSTDIR"
  StrCmp $1 "" done
    ${WordReplace} "$0" ";$INSTDIR" "" "+" $0
    ${WordReplace} "$0" "$INSTDIR;" "" "+" $0
    ${WordReplace} "$0" "$INSTDIR" "" "+" $0
    StrCmp $0 "" 0 write
      DeleteRegValue HKCU "Environment" "Path"
      Goto notify
    write:
      WriteRegExpandStr HKCU "Environment" "Path" "$0"
    notify:
    SendMessage ${HWND_BROADCAST} ${WM_WININICHANGE} 0 "STR:Environment" /TIMEOUT=5000
  done:
  ; `%USERPROFILE%\.dshr` (sessions, config, keys) is intentionally kept.
SectionEnd

Function .onInit
  SetShellVarContext current

  ${IfNot} ${RunningX64}
    IfSilent x64_abort
    MessageBox MB_ICONSTOP "dshr requires 64-bit Windows (x64)."
    x64_abort:
    Abort
  ${EndIf}

  ; Tauri renders with the Microsoft Edge WebView2 runtime. Windows 11 ships
  ; it, Windows 10 usually has it through Edge, but a stripped image may not.
  ; Detect it in the documented per-machine and per-user locations and send
  ; the user to the official installer when it is missing.
  SetRegView 64
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_GUID}" "pv"
  StrCmp $0 "" check_x64_view
  StrCmp $0 "0.0.0.0" check_x64_view
  Goto webview2_ok
  check_x64_view:
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_GUID}" "pv"
  SetRegView 32
  StrCmp $0 "" check_user
  StrCmp $0 "0.0.0.0" check_user
  Goto webview2_ok
  check_user:
  ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\${WEBVIEW2_GUID}" "pv"
  StrCmp $0 "" webview2_missing
  StrCmp $0 "0.0.0.0" webview2_missing
  Goto webview2_ok

  webview2_missing:
  IfSilent webview2_abort
  MessageBox MB_ICONEXCLAMATION|MB_OKCANCEL "dshr needs the Microsoft Edge WebView2 Runtime. Open the official download page now?" IDOK webview2_download
  Goto webview2_abort
  webview2_download:
  ExecShell "open" "${WEBVIEW2_URL}"
  webview2_abort:
  Abort
  webview2_ok:
FunctionEnd

Function un.onInit
  SetShellVarContext current
FunctionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_MAIN} "Copies dshr and dshr-desktop (with the VC runtime and licenses) and registers an uninstaller."
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_PATH} "Adds the install folder to the user PATH (for the dshr CLI)."
!insertmacro MUI_FUNCTION_DESCRIPTION_END
