; The installer remembers the folder it installed to under the publisher's name,
; which up to beta 6 was "github" (taken from the identifier). What it knew there
; is carried over first of all: the offered folder is still the user's own, not a
; second avalon, and the version before can still be uninstalled on the way.
!define FORMERLY "Software\github\avalon"
!define MUI_CUSTOMFUNCTION_GUIINIT CarryOver

Function CarryOver
  Push $0
  ReadRegStr $0 HKCU "Software\mandiclab\avalon" ""
  ${If} $0 == ""
    ReadRegStr $0 HKCU "${FORMERLY}" ""
    ${If} $0 != ""
      WriteRegStr HKCU "Software\mandiclab\avalon" "" $0
      ; But for one chosen now, with /D=.
      ${If} $INSTDIR == "$LOCALAPPDATA\avalon"
        StrCpy $INSTDIR $0
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $0
FunctionEnd

; With no window (/S) nothing has called it yet.
!macro NSIS_HOOK_PREINSTALL
  ${If} ${Silent}
    Call CarryOver
    SetOutPath $INSTDIR
    ${If} $INSTDIR != "$LOCALAPPDATA\avalon"
      RMDir "$LOCALAPPDATA\avalon"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  DeleteRegKey HKCU "${FORMERLY}"
  DeleteRegKey /ifempty HKCU "Software\github"
!macroend
