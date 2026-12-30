; Hooks into Tauri's NSIS installer (bundle.windows.nsis.installerHooks).

; The app was called "Gavia" until it became "Gavia AI". The installer keys
; everything on the product name (install folder, Start menu entry, Add/Remove
; Programs entry), so the new name installs beside the old one rather than
; over it, and an update would leave two copies. Remove the old one quietly
; before installing.
;
; Its uninstaller deletes the files it installed by name and removes the folder
; only if that leaves it empty. That folder, %LOCALAPPDATA%\Gavia, is also
; where saved history lives, so history is never touched. The sample files in
; tests\ are the exception: they were copied there under the same names as the
; installed ones, so they are moved out of the uninstaller's reach and back.
!macro NSIS_HOOK_PREINSTALL
  Push $0
  Push $1
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Gavia" "UninstallString"
  ; Where the old installer put itself, unquoted (InstallLocation is quoted).
  ReadRegStr $1 HKCU "Software\Humanitarians AI\Gavia" ""
  ${If} $0 != ""
  ${AndIf} $1 != ""
  ${AndIf} ${FileExists} "$1\uninstall.exe"
    DetailPrint "Removing Gavia, the previous name of ${PRODUCTNAME}"
    Rename "$1\tests" "$1\tests.keep"
    ; _?= runs the uninstaller in place and waits for it, instead of letting it
    ; copy itself to a temp folder and return at once. It then can't delete
    ; itself, so that is done here.
    ExecWait '"$1\uninstall.exe" /S _?=$1'
    Rename "$1\tests.keep" "$1\tests"
    Delete "$1\uninstall.exe"
    RMDir "$1"
  ${EndIf}
  Pop $1
  Pop $0
!macroend
