Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef ARCH
  !define ARCH "x64"
!endif
!ifndef SRC_DIR
  !error "SRC_DIR define is required"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "AwuRedactor-setup.exe"
!endif

Name "阿悟文件脱敏工具 ${VERSION} (${ARCH})"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\AwuRedactor"
InstallDirRegKey HKCU "Software\AwuRedactor" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\awu-redactor-gui.exe"
!define MUI_FINISHPAGE_RUN_TEXT "运行 阿悟文件脱敏工具"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

Section "阿悟文件脱敏工具" SecMain
  SetOutPath "$INSTDIR"
  File /r "${SRC_DIR}\*.*"
  WriteRegStr HKCU "Software\AwuRedactor" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\阿悟文件脱敏工具"
  CreateShortcut "$SMPROGRAMS\阿悟文件脱敏工具\阿悟文件脱敏工具.lnk" "$INSTDIR\awu-redactor-gui.exe"
  CreateShortcut "$SMPROGRAMS\阿悟文件脱敏工具\卸载 阿悟文件脱敏工具.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\阿悟文件脱敏工具.lnk" "$INSTDIR\awu-redactor-gui.exe"

  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "DisplayName" "阿悟文件脱敏工具"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "Publisher" "成都悟啊科技有限公司（阿悟工坊）"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\阿悟文件脱敏工具.lnk"
  RMDir /r "$SMPROGRAMS\阿悟文件脱敏工具"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AwuRedactor"
  DeleteRegKey HKCU "Software\AwuRedactor"
  RMDir /r "$INSTDIR"
SectionEnd
