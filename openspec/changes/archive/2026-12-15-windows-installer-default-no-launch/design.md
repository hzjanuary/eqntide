# Design

## Context

See `proposal.md` for motivation and `specs/release-packaging/spec.md` for observable requirements.

In `scripts/packaging/installer.nsi`, the Finish page currently defines `MUI_FINISHPAGE_RUN`, `MUI_FINISHPAGE_RUN_TEXT "Launch EqnTide now"`, and `MUI_FINISHPAGE_RUN_FUNCTION LaunchDesktopAsUser` immediately before `!insertmacro MUI_PAGE_FINISH`. NSIS Modern UI 2 (`Contrib/Modern UI 2/Pages/Finish.nsh`) sends `BM_SETCHECK` / `BST_CHECKED` to the Finish page checkbox unless `MUI_FINISHPAGE_RUN_NOTCHECKED` is defined prior to `!insertmacro MUI_PAGE_FINISH`, and automatically unsets all `MUI_FINISHPAGE_RUN*` macros at the end of `MUI_PAGEDECLARATION_FINISH`.

## Goals / Non-Goals

**Goals:**
- Leave the interactive Finish page **"Launch EqnTide now"** checkbox unchecked by default.
- Preserve opt-in non-elevated launch via `LaunchDesktopAsUser` (`explorer.exe`) when the user checks the box.
- Preserve silent `/S /RESTART` relaunch for in-app updates and silent `/S` non-launch behavior.
- Enforce the macro ordering invariant in automated packaging tests.

**Non-Goals:**
- Removing the Finish page launch checkbox altogether.
- Changing background bridge startup or per-user Office/WPS add-in installation during `SEC01`.
- Modifying `apps/desktop` update handoff arguments (`/S /RESTART /D=...`).

## Decisions

1. **Use `!define MUI_FINISHPAGE_RUN_NOTCHECKED` instead of removing the checkbox**
   - *Rationale:* Native MUI2 option that sets initial checkbox state to unchecked without losing the convenience of opting in to launch immediately, while keeping full compatibility with the existing `desktop-window-activation` spec (*"when the user selects the launch option"*).
   - *Alternative considered:* Removing `MUI_FINISHPAGE_RUN*` macros from the Finish page. Rejected because users who want to open EqnTide immediately after Setup would have to locate the shortcut manually, and it would require removing an existing requirement from `desktop-window-activation`.

2. **Place `!define MUI_FINISHPAGE_RUN_NOTCHECKED` immediately before `!insertmacro MUI_PAGE_FINISH`**
   - *Rationale:* `MUI_PAGE_FINISH` evaluates `MUI_FINISHPAGE_RUN_NOTCHECKED` during page declaration and unsets it afterward; placing it after the macro would silently have no effect.
   - *Verification:* `tests/python/test_native_integration.py` will assert both the presence of `!define MUI_FINISHPAGE_RUN_NOTCHECKED` and that it precedes `!insertmacro MUI_PAGE_FINISH`, alongside the existing `makensis -WX` compilation check.

## Risks / Trade-offs

- **Macro misplacement silently ignored by NSIS** → Mitigated by an ordering assertion in `tests/python/test_native_integration.py` verifying `!define MUI_FINISHPAGE_RUN_NOTCHECKED` appears before `!insertmacro MUI_PAGE_FINISH`.
- **Silent in-app update regression** → No risk because `/S /RESTART` invokes `LaunchDesktopAsUser` directly inside `SEC01` (`IfSilent`) and bypasses the Finish page entirely.
