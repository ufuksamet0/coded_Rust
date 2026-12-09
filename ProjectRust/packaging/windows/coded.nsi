Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "Coded"
BrandingText "Coded"
VIProductVersion "${VERSION_NUMERIC}"
VIAddVersionKey /LANG=1033 "ProductName" "Coded"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "FileDescription" "Coded installer"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2024 Coded Contributors"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\Coded"
InstallDirRegKey HKCU "Software\Coded" "Install_Dir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ABORTWARNING
!define MUI_ICON "${ASSETS_DIR}\icon.ico"
!define MUI_UNICON "${ASSETS_DIR}\icon.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${LICENSE_FILE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Turkish"

Function .onInit
  SetShellVarContext current
!if "${ARCH}" == "x64"
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "This Coded installer requires 64-bit Windows."
    Abort
  ${EndIf}
  SetRegView 64
!endif
FunctionEnd

Section "Coded" Main
  SetOutPath "$INSTDIR"
  File /oname=CodedDesktop.exe "${BINARY_DIR}\coded-desktop.exe"
  File /oname=coded.exe "${BINARY_DIR}\coded.exe"
  File /oname=LICENSE.txt "${LICENSE_FILE}"
  File /oname=THIRD_PARTY_NOTICES.txt "${NOTICES_FILE}"
  File /oname=icon.ico "${ASSETS_DIR}\icon.ico"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Coded"
  CreateShortCut "$SMPROGRAMS\Coded\Coded.lnk" "$INSTDIR\CodedDesktop.exe"
  CreateShortCut "$SMPROGRAMS\Coded\Uninstall.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Coded" "Install_Dir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded" "DisplayName" "Coded"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded" "DisplayIcon" "$INSTDIR\CodedDesktop.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded" "UninstallString" '$"$INSTDIR\Uninstall.exe$"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
!if "${ARCH}" == "x64"
  SetRegView 64
!endif
  Delete "$SMPROGRAMS\Coded\Coded.lnk"
  Delete "$SMPROGRAMS\Coded\Uninstall.lnk"
  RMDir "$SMPROGRAMS\Coded"
  Delete "$INSTDIR\CodedDesktop.exe"
  Delete "$INSTDIR\coded.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.txt"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Coded"
  DeleteRegKey HKCU "Software\Coded"
  ; Existing ~/.coded and application preferences are deliberately preserved.
SectionEnd
