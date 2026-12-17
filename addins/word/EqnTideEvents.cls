Attribute VB_Name = "EqnTideEvents"
Attribute VB_Base = "0{FCFB3D2A-A0FA-1068-A738-08002B3371B5}"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = False
Attribute VB_Exposed = False
Attribute VB_TemplateDerived = False
Attribute VB_Customizable = False
Option Explicit

Public WithEvents App As Application
Attribute App.VB_VarHelpID = -1

Private Sub App_WindowBeforeDoubleClick(ByVal Sel As Selection, Cancel As Boolean)
    EqnTideMacros.HandleWindowBeforeDoubleClick Sel, Cancel
End Sub

Private Sub App_WindowActivate(ByVal Doc As Document, ByVal Wn As Window)
    EqnTideMacros.RefreshInsertShortcut
End Sub
