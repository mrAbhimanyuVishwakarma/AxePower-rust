!include "MUI2.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "2.1.6"
!endif

Name "AxePower ${APP_VERSION}"
OutFile "..\..\dist\AxePower-v${APP_VERSION}-Windows-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\AxePower"
InstallDirRegKey HKCU "Software\AxePower" "InstallDir"
RequestExecutionLevel user
Unicode True

!define MUI_ABORTWARNING
!define MUI_ICON "..\..\assets\AxePower_white.ico"
!define MUI_UNICON "..\..\assets\AxePower_white.ico"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\AxePower.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch AxePower"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "AxePower (required)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "..\..\target\x86_64-pc-windows-gnu\release\AxePower.exe"
  File "..\..\target\x86_64-pc-windows-gnu\release\axepower-update-signing.exe"
  File "..\..\LICENSE"

  SetOutPath "$INSTDIR\skins"
  File /r "..\..\skins\*.*"

  SetOutPath "$INSTDIR\Profiles"
  File /r "..\..\Profiles\*.*"

  WriteRegStr HKCU "Software\AxePower" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AxePower" "DisplayName" "AxePower (Rust)"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AxePower" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AxePower" "Publisher" "Abhimanyu Vishwakarma"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AxePower" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AxePower" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\AxePower"
  CreateShortcut "$SMPROGRAMS\AxePower\AxePower.lnk" "$INSTDIR\AxePower.exe"
  CreateShortcut "$SMPROGRAMS\AxePower\Uninstall AxePower.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\AxePower.lnk" "$INSTDIR\AxePower.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\AxePower.exe"
  Delete "$INSTDIR\axepower-update-signing.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /r "$INSTDIR\skins"
  RMDir /r "$INSTDIR\Profiles"
  RMDir "$INSTDIR"

  Delete "$DESKTOP\AxePower.lnk"
  RMDir /r "$SMPROGRAMS\AxePower"
  DeleteRegKey HKCU "Software\AxePower"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AxePower"
SectionEnd
