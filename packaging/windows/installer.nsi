Unicode True
SetCompressor /SOLID lzma

!ifndef VERSION
  !define VERSION "0.72.0"
!endif
!ifndef OUTFILE
  !define OUTFILE "target\release\bundle\nsis\MarkSI_${VERSION}_x64-setup.exe"
!endif

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "packaging\windows\nsis-hooks.nsh"

Name "MarkSI"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\MarkSI"
InstallDirRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\MarkSI" "InstallLocation"
RequestExecutionLevel admin
ShowInstDetails show
ShowUninstDetails show

!define MUI_ABORTWARNING
!define MUI_ICON "assets\icons\icon.ico"
!define MUI_UNICON "assets\icons\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "packaging\windows\nsis-sidebar.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "packaging\windows\nsis-sidebar.bmp"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "TradChinese"

!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\MarkSI"

Function .onInit
  SetRegView 64
FunctionEnd

Section "MarkSI" SecMain
  SectionIn RO
  SetRegView 64
  !insertmacro NSIS_HOOK_PREINSTALL

  SetOutPath "$INSTDIR"
  File "target\release\marksi.exe"
  File "LICENSE"

  CreateDirectory "$SMPROGRAMS\MarkSI"
  CreateShortCut "$SMPROGRAMS\MarkSI\MarkSI.lnk" "$INSTDIR\marksi.exe"
  CreateShortCut "$SMPROGRAMS\MarkSI\Uninstall MarkSI.lnk" "$INSTDIR\uninstall.exe"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  WriteRegStr HKLM "${UNINST_KEY}" "DisplayName" "MarkSI"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINST_KEY}" "Publisher" "MarkSI contributors"
  WriteRegStr HKLM "${UNINST_KEY}" "URLInfoAbout" "https://github.com/fuzhengqu/marksi"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\marksi.exe,0"
  WriteRegStr HKLM "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoRepair" 1

  WriteRegStr HKLM "Software\Classes\MarkSI.Markdown" "" "Markdown Document"
  WriteRegStr HKLM "Software\Classes\MarkSI.Markdown\DefaultIcon" "" "$INSTDIR\marksi.exe,0"
  WriteRegStr HKLM "Software\Classes\MarkSI.Markdown\shell\open\command" "" '"$INSTDIR\marksi.exe" "%1"'
  WriteRegStr HKLM "Software\Classes\.md\OpenWithProgids" "MarkSI.Markdown" ""
  WriteRegStr HKLM "Software\Classes\.markdown\OpenWithProgids" "MarkSI.Markdown" ""
  WriteRegStr HKLM "Software\Classes\.mdown\OpenWithProgids" "MarkSI.Markdown" ""
  WriteRegStr HKLM "Software\Classes\.mkd\OpenWithProgids" "MarkSI.Markdown" ""
  WriteRegStr HKLM "Software\Classes\.mdwn\OpenWithProgids" "MarkSI.Markdown" ""
  WriteRegStr HKLM "Software\Classes\.mmd\OpenWithProgids" "MarkSI.Markdown" ""
  WriteRegStr HKLM "Software\Classes\.mdx\OpenWithProgids" "MarkSI.Markdown" ""
SectionEnd

Section "Uninstall"
  SetRegView 64
  Delete "$SMPROGRAMS\MarkSI\MarkSI.lnk"
  Delete "$SMPROGRAMS\MarkSI\Uninstall MarkSI.lnk"
  RMDir "$SMPROGRAMS\MarkSI"

  Delete "$INSTDIR\marksi.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKLM "${UNINST_KEY}"
  DeleteRegKey HKLM "Software\Classes\MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.md\OpenWithProgids" "MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.markdown\OpenWithProgids" "MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.mdown\OpenWithProgids" "MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.mkd\OpenWithProgids" "MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.mdwn\OpenWithProgids" "MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.mmd\OpenWithProgids" "MarkSI.Markdown"
  DeleteRegValue HKLM "Software\Classes\.mdx\OpenWithProgids" "MarkSI.Markdown"
SectionEnd
