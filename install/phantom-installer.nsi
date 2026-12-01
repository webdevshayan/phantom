; Phantom Windows installer: per-user install with an install directory
; page and a data directory page. The data directory is recorded in
; phantom.conf next to the executable (read by apps/desktop/src/infra/paths.rs)
; and mirrored in HKCU\Software\Phantom for reference.

Unicode true

!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "LogicLib.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef APP_EXE
  !define APP_EXE "phantom.exe"
!endif
!ifndef OUTFILE
  !define OUTFILE "phantom-desktop-installer.exe"
!endif

Name "Phantom ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\Phantom"
InstallDirRegKey HKCU "Software\Phantom" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

Var DataDir
Var DataDirText
Var DataDirBrowse

Function .onInit
  StrCpy $DataDir "$APPDATA\Phantom"
FunctionEnd

Function DataDirPageCreate
  !insertmacro MUI_HEADER_TEXT "Data directory" "Where Phantom keeps its state database and per-space files"
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateLabel} 0 0u 100% 28u "Phantom stores its state database and the per-space webview data in one directory. Choose it here; the default lives under your application data folder."
  Pop $1
  ${NSD_CreateText} 0 36u 76% 14u "$DataDir"
  Pop $DataDirText
  ${NSD_CreateBrowseButton} 78% 36u 22% 14u "Browse..."
  Pop $DataDirBrowse
  ${NSD_OnClick} $DataDirBrowse DataDirBrowseClick
  nsDialogs::Show
FunctionEnd

Function DataDirBrowseClick
  nsDialogs::SelectFolderDialog "Choose the Phantom data directory" "$DataDir"
  Pop $0
  ${If} $0 != "error"
    ${NSD_SetText} $DataDirText $0
  ${EndIf}
FunctionEnd

Function DataDirPageLeave
  ${NSD_GetText} $DataDirText $DataDir
FunctionEnd

!insertmacro MUI_PAGE_WELCOME
Page custom DataDirPageCreate DataDirPageLeave
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\phantom.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Phantom"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  SetOutPath "$INSTDIR"
  File "/oname=phantom.exe" "${APP_EXE}"

  ; Record the chosen data directory next to the executable; the shell
  ; reads it before falling back to the platform default.
  CreateDirectory "$DataDir"
  FileOpen $1 "$INSTDIR\phantom.conf" w
  FileWrite $1 "$DataDir"
  FileWrite $1 "$\r$\n"
  FileClose $1
  WriteRegStr HKCU "Software\Phantom" "DataDir" "$DataDir"
  WriteRegStr HKCU "Software\Phantom" "InstallDir" "$INSTDIR"

  ; Windows Settings app integration.
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "DisplayName" "Phantom"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "Publisher" "Phantom"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "DisplayIcon" "$INSTDIR\phantom.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\phantom.exe"
  Delete "$INSTDIR\phantom.conf"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Phantom"
  ; The data directory is intentionally kept: it holds the user's state.
  ReadRegStr $0 HKCU "Software\Phantom" "DataDir"
  DetailPrint "Data directory kept: $0"
SectionEnd
