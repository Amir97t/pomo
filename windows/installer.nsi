Unicode true
Name "Pomo"
OutFile "Pomo-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Pomo"
RequestExecutionLevel user
Icon "assets\icon.ico"
UninstallIcon "assets\icon.ico"
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section
  SetOutPath "$INSTDIR"
  File "target\x86_64-pc-windows-gnu\release\pomo.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Pomo.lnk" "$INSTDIR\pomo.exe"
  CreateShortcut "$DESKTOP\Pomo.lnk" "$INSTDIR\pomo.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pomo" "DisplayName" "Pomo"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pomo" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\pomo.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Pomo.lnk"
  Delete "$DESKTOP\Pomo.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pomo"
SectionEnd
