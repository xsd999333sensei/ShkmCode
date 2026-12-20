Unicode true
!include "MUI2.nsh"

!define PRODUCT_NAME "ShkmCode"
!define PRODUCT_VERSION "0.5.0"
!define PRODUCT_PUBLISHER "ShkmCode"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ShkmCode"

Name "${PRODUCT_NAME}"
OutFile "..\dist-installer\ShkmCode-Setup-${PRODUCT_VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\ShkmCode"
InstallDirRegKey HKCU "Software\ShkmCode" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "..\dsh-app\resources\tray.ico"
!define MUI_UNICON "..\dsh-app\resources\tray.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ShkmCode.exe"
!define MUI_FINISHPAGE_RUN_TEXT "启动 ShkmCode（DeepSeek Harness UI）"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Section "ShkmCode" SecMain
  SetOutPath "$INSTDIR"
  File /r "..\dsh-app\*.*"
  WriteUninstaller "$INSTDIR\Uninstall ShkmCode.exe"
  WriteRegStr HKCU "Software\ShkmCode" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\ShkmCode.exe,0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall ShkmCode.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "NoModify" "1"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "NoRepair" "1"
  CreateShortCut "$DESKTOP\ShkmCode.lnk" "$INSTDIR\ShkmCode.exe"
  CreateDirectory "$SMPROGRAMS\ShkmCode"
  CreateShortCut "$SMPROGRAMS\ShkmCode\ShkmCode.lnk" "$INSTDIR\ShkmCode.exe"
  CreateShortCut "$SMPROGRAMS\ShkmCode\卸载 ShkmCode.lnk" "$INSTDIR\Uninstall ShkmCode.exe"
SectionEnd

Section "Uninstall"
  RMDir /r "$INSTDIR"
  Delete "$DESKTOP\ShkmCode.lnk"
  RMDir /r "$SMPROGRAMS\ShkmCode"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\ShkmCode"
SectionEnd
