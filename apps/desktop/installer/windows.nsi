; Less Launcher Windows installer (NSIS, per-user install).
;
; Build arguments:
;   /DVERSION=v0.0.1            Display version (release tag)
;   /DFILE_VERSION=0.0.1.0      Numeric four-part version for file metadata
;   /DSOURCE_DIR=C:\...         Directory containing less-launcher.exe
;   /DLICENSE_FILE=C:\...\LICENSE
;   /DNOTICES_FILE=C:\...\THIRD_PARTY_NOTICES.md
;   /DOUTFILE=C:\...\setup.exe  Output installer path
;
; The installer targets %LOCALAPPDATA%\Programs so it needs no elevation and the launcher's
; in-place auto-updater can replace the executable without admin rights.

Unicode True
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "FileFunc.nsh"

!define APP_NAME "Less Launcher"
!define APP_EXE "less-launcher.exe"
!define APP_ID "LessLauncher"
!define APP_PUBLISHER "PlayerNguyen"
!define APP_DATA_DIR "LessLauncher"
!define REG_UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}"

!ifndef VERSION
  !error "VERSION define is required"
!endif
!ifndef FILE_VERSION
  !error "FILE_VERSION define is required"
!endif
!ifndef SOURCE_DIR
  !error "SOURCE_DIR define is required"
!endif
!ifndef LICENSE_FILE
  !error "LICENSE_FILE define is required"
!endif
!ifndef NOTICES_FILE
  !error "NOTICES_FILE define is required"
!endif
!ifndef OUTFILE
  !error "OUTFILE define is required"
!endif

Name "${APP_NAME} ${VERSION}"
OutFile "${OUTFILE}"
BrandingText "${APP_NAME} ${VERSION}"
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "${REG_UNINSTALL}" "InstallLocation"
RequestExecutionLevel user

VIProductVersion "${FILE_VERSION}"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "FileDescription" "${APP_NAME} Setup"
VIAddVersionKey /LANG=1033 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 Less Launcher contributors"

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!define MUI_FINISHPAGE_LINK "Project homepage"
!define MUI_FINISHPAGE_LINK_LOCATION "https://github.com/PlayerNguyen/less-launcher-rust"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Force-closes a running launcher so its executable can be replaced. taskkill returns 0 when a
; process was closed and 128 when none was running; either way installation continues.
Function CloseRunningLauncher
  nsExec::ExecToStack 'taskkill /F /IM ${APP_EXE}'
  Pop $0
  Pop $1
FunctionEnd

Function un.CloseRunningLauncher
  nsExec::ExecToStack 'taskkill /F /IM ${APP_EXE}'
  Pop $0
  Pop $1
FunctionEnd

Section "${APP_NAME} (required)" SecApp
  SectionIn RO

  SetOutPath "$INSTDIR"
  Call CloseRunningLauncher

  File "/oname=${APP_EXE}" "${SOURCE_DIR}\${APP_EXE}"
  File "/oname=LICENSE" "${LICENSE_FILE}"
  File "/oname=THIRD_PARTY_NOTICES.md" "${NOTICES_FILE}"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\uninstall.exe"

  ; Add/Remove Programs entry (per-user, HKCU).
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${REG_UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REG_UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${REG_UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoRepair" 1

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${REG_UNINSTALL}" "EstimatedSize" "$0"
SectionEnd

Section "Desktop shortcut" SecDesktop
  CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
SectionEnd

LangString DESC_SecApp ${LANG_ENGLISH} "Install ${APP_NAME} and its Start Menu shortcuts."
LangString DESC_SecDesktop ${LANG_ENGLISH} "Create a shortcut to ${APP_NAME} on the desktop."

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecApp} $(DESC_SecApp)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  Call un.CloseRunningLauncher

  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"
  Delete "$DESKTOP\${APP_NAME}.lnk"

  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\${APP_EXE}.old"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${REG_UNINSTALL}"

  ; User data in %APPDATA%\${APP_DATA_DIR} is intentionally preserved.
SectionEnd
