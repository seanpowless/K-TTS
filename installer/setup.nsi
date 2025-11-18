; Kemosabe STT Windows Service Installer
; NSIS Script for creating Windows installer

!define PRODUCT_NAME "Kemosabe STT"
!define PRODUCT_VERSION "1.0.0"
!define PRODUCT_PUBLISHER "Kemosabe STT Team"
!define PRODUCT_WEB_SITE "https://github.com/kemosabe-stt"
!define SERVICE_NAME "KemosabeSTT"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

; MUI Settings
!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"

; Welcome page
!insertmacro MUI_PAGE_WELCOME

; License page (if you have a license file)
; !insertmacro MUI_PAGE_LICENSE "LICENSE.txt"

; Directory page
!insertmacro MUI_PAGE_DIRECTORY

; Instfiles page
!insertmacro MUI_PAGE_INSTFILES

; Finish page
!define MUI_FINISHPAGE_RUN "$INSTDIR\kemosabe-stt.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Kemosabe STT Service"
!define MUI_FINISHPAGE_RUN_PARAMETERS "--service"
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_INSTFILES

; Language
!insertmacro MUI_LANGUAGE "English"

; Installer attributes
Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "KemosabeSTT-Setup-${PRODUCT_VERSION}.exe"
InstallDir "$PROGRAMFILES64\KemosabeSTT"
InstallDirRegKey HKLM "Software\${PRODUCT_NAME}" "InstallDir"
ShowInstDetails show
ShowUnInstDetails show
RequestExecutionLevel admin

; Version Info
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "${PRODUCT_NAME}"
VIAddVersionKey "FileVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "ProductVersion" "${PRODUCT_VERSION}"
VIAddVersionKey "CompanyName" "${PRODUCT_PUBLISHER}"
VIAddVersionKey "FileDescription" "Kemosabe STT Service Installer"

Section "MainSection" SEC01
  SetOutPath "$INSTDIR"
  SetOverwrite on

  ; Install main executable
  File "..\target\release\kemosabe-stt.exe"

  ; Install CLI tool
  File "..\target\release\kemosabe-cli.exe"

  ; Create data directory
  CreateDirectory "$APPDATA\KemosabeSTT"
  CreateDirectory "$APPDATA\KemosabeSTT\logs"
  CreateDirectory "$APPDATA\KemosabeSTT\models"

  ; Create default config
  FileOpen $0 "$APPDATA\KemosabeSTT\config.json" w
  FileWrite $0 '{"server":{"host":"127.0.0.1","port":9876,"enable_cors":false,"max_concurrent_requests":4},"model":{"name":"parakeet-v2-int8","path":"$APPDATA\\KemosabeSTT\\models\\parakeet-tdt-0.6b-v2-int8","load_on_startup":true},"audio":{"sample_rate":16000,"channels":1,"device":"default","vad_threshold":0.5,"silence_duration_ms":1500,"pre_speech_buffer_ms":300,"post_speech_buffer_ms":300},"logging":{"level":"info","log_to_file":true,"log_file":"$APPDATA\\KemosabeSTT\\logs\\kemosabe-stt.log","log_to_event_log":false}}'
  FileClose $0

  ; Create uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Registry entries
  WriteRegStr HKLM "Software\${PRODUCT_NAME}" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\${PRODUCT_NAME}" "Version" "${PRODUCT_VERSION}"

  ; Uninstall registry entries
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}" "NoRepair" 1

  ; Create Start Menu shortcuts
  CreateDirectory "$SMPROGRAMS\Kemosabe STT"
  CreateShortCut "$SMPROGRAMS\Kemosabe STT\Kemosabe CLI.lnk" "$INSTDIR\kemosabe-cli.exe"
  CreateShortCut "$SMPROGRAMS\Kemosabe STT\Uninstall.lnk" "$INSTDIR\uninstall.exe"

  ; Install Windows Service
  DetailPrint "Installing Windows Service..."
  nsExec::ExecToLog 'sc create ${SERVICE_NAME} binPath= "$INSTDIR\kemosabe-stt.exe --service" start= auto DisplayName= "Kemosabe STT Speech Service"'
  Pop $0
  ${If} $0 != 0
    DetailPrint "Warning: Service installation failed (error $0). You may need to install manually."
  ${Else}
    DetailPrint "Service installed successfully"

    ; Configure service description
    nsExec::ExecToLog 'sc description ${SERVICE_NAME} "Provides speech-to-text transcription via HTTP API using Parakeet V2 model"'

    ; Start the service
    DetailPrint "Starting service..."
    nsExec::ExecToLog 'sc start ${SERVICE_NAME}'
    Pop $0
    ${If} $0 != 0
      DetailPrint "Warning: Service failed to start (error $0). Start it manually from Services."
    ${Else}
      DetailPrint "Service started successfully"
    ${EndIf}
  ${EndIf}

  ; Add firewall rule (optional, for localhost it's usually not needed)
  ; nsExec::ExecToLog 'netsh advfirewall firewall add rule name="Kemosabe STT" dir=in action=allow protocol=TCP localport=9876'

  MessageBox MB_OK "Installation complete!$\n$\nThe Kemosabe STT service is now running.$\n$\nAccess it at: http://localhost:9876$\n$\nUse kemosabe-cli.exe for testing."
SectionEnd

Section "Uninstall"
  ; Stop and remove service
  DetailPrint "Stopping service..."
  nsExec::ExecToLog 'sc stop ${SERVICE_NAME}'
  Sleep 2000

  DetailPrint "Removing service..."
  nsExec::ExecToLog 'sc delete ${SERVICE_NAME}'

  ; Remove firewall rule (if added)
  ; nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Kemosabe STT"'

  ; Remove files
  Delete "$INSTDIR\kemosabe-stt.exe"
  Delete "$INSTDIR\kemosabe-cli.exe"
  Delete "$INSTDIR\uninstall.exe"

  ; Remove shortcuts
  RMDir /r "$SMPROGRAMS\Kemosabe STT"

  ; Remove installation directory
  RMDir "$INSTDIR"

  ; Ask about data directory
  MessageBox MB_YESNO "Do you want to remove all data including logs and configuration?" IDYES RemoveData IDNO KeepData

  RemoveData:
    RMDir /r "$APPDATA\KemosabeSTT"
    Goto AfterData

  KeepData:
    DetailPrint "Keeping data directory: $APPDATA\KemosabeSTT"

  AfterData:

  ; Remove registry entries
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"
  DeleteRegKey HKLM "Software\${PRODUCT_NAME}"

  MessageBox MB_OK "Kemosabe STT has been uninstalled."
SectionEnd
