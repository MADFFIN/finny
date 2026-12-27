; Instalador de Finny. Lo crea `dist.ps1`, que le pasa la versión.
; Instala solo para este usuario: no pide administrador, y Finny puede guardar sus ajustes junto al .exe.
Unicode true
!include MUI2.nsh
!include FileFunc.nsh

!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Finny"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"

Name "Finny"
OutFile "Finny-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Finny"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Finny"
VIAddVersionKey "FileDescription" "Instalador de Finny"
VIAddVersionKey "CompanyName" "M4DFFIN"
VIAddVersionKey "LegalCopyright" "M4DFFIN"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

!define MUI_ICON "finny.ico"
!define MUI_UNICON "finny.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "installer.bmp"
!define MUI_FINISHPAGE_TITLE "$(READY)"
!define MUI_FINISHPAGE_TEXT "$(WHERE)"
!define MUI_FINISHPAGE_RUN "$INSTDIR\finny.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(OPEN)"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
; Sale en el idioma de Windows; si no es ninguno de los dos, en el primero.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
LangString READY ${LANG_ENGLISH} "Finny is ready"
LangString READY ${LANG_SPANISH} "Finny está listo"
LangString WHERE ${LANG_ENGLISH} "You'll find it in the Start menu. To change pets or start it with Windows, use its icon next to the clock."
LangString WHERE ${LANG_SPANISH} "Lo encontrarás en el menú Inicio. Para cambiar de mascota o que arranque con Windows, usa su icono junto al reloj."
LangString OPEN ${LANG_ENGLISH} "Open Finny"
LangString OPEN ${LANG_SPANISH} "Abrir Finny"

; Cierra Finny si está abierto, como desde la bandeja, y espera a que Windows suelte el archivo.
!macro CLOSE_FINNY
  FindWindow $0 "FinnyChrome" "Finny"
  ${If} $0 = 0
    FindWindow $0 "Finny" "Finny" ; hasta la 0.5.0
  ${EndIf}
  ${If} $0 <> 0
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=3000
  ${EndIf}
  ; Mientras siga abierto no se puede escribir en el .exe: hasta 10 segundos.
  ${For} $1 1 40
    ${IfNot} ${FileExists} "$INSTDIR\finny.exe"
      ${ExitFor}
    ${EndIf}
    ClearErrors
    FileOpen $0 "$INSTDIR\finny.exe" a
    ${IfNot} ${Errors}
      FileClose $0
      ${ExitFor}
    ${EndIf}
    Sleep 250
  ${Next}
!macroend

Section
  !insertmacro CLOSE_FINNY
  SetOutPath "$INSTDIR"
  ${If} ${Silent}
    ; No hay a quien preguntar: si no puede, deja la versión que había.
    ClearErrors
    SetOverwrite try
    File "target\release\finny.exe"
    ${If} ${Errors}
      Goto reopen
    ${EndIf}
    SetOverwrite on
  ${Else}
    File "target\release\finny.exe"
  ${EndIf}
  ; Al actualizar se conservan los ajustes.
  SetOverwrite off
  File "finny.toml"
  SetOverwrite on
  File "/oname=LICENSE.txt" "LICENSE"
  File "LICENCIAS-DE-TERCEROS.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Finny.lnk" "$INSTDIR\finny.exe"

  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Finny"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "M4DFFIN"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\finny.exe"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0

  reopen:
  ; Se ha actualizado solo: vuelve a abrirse.
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    Exec '"$INSTDIR\finny.exe"'
  ${EndIf}
SectionEnd

Section Uninstall
  !insertmacro CLOSE_FINNY
  ; Solo lo que es de Finny: si alguien guardó algo más en la carpeta, se queda.
  Delete "$INSTDIR\finny.exe"
  Delete "$INSTDIR\finny.toml"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\LICENCIAS-DE-TERCEROS.txt"
  Delete "$INSTDIR\name.txt"
  Delete "$INSTDIR\character.txt"
  Delete "$INSTDIR\birthday.txt"
  Delete "$INSTDIR\position.txt"
  Delete "$INSTDIR\twitch.txt"
  Delete "$INSTDIR\fullscreen_tip.txt"
  Delete "$INSTDIR\size.txt"
  Delete "$INSTDIR\language.txt"
  Delete "$INSTDIR\costumes_off.txt" ; de la 0.6.0
  Delete "$INSTDIR\phrases_off.txt" ; de la 0.2.0
  Delete "$INSTDIR\updates_off.txt"
  Delete "$INSTDIR\walk_off.txt"
  Delete "$INSTDIR\update.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Finny.lnk"
  ; El arranque con Windows, solo si es el de esta copia.
  ReadRegStr $0 HKCU "${RUN}" "Finny"
  ${If} $0 == '"$INSTDIR\finny.exe"'
    DeleteRegValue HKCU "${RUN}" "Finny"
  ${EndIf}
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
