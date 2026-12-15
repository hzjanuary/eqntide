# Spec Delta

## ADDED Requirements

### Requirement: PowerPoint deferred double-click Win32 timer traps errors and cleans up on unload
The PowerPoint add-in SHALL cancel any pending Win32 deferred double-click timer (`m_DeferredEditTimerId`) and release its application event sink in `Auto_Close` before unload, and SHALL guard the entire `DeferredDoubleClickEditTimer` Win32 `TIMERPROC` callback with active VBA error trapping so no runtime error can unwind across `user32`.

#### Scenario: Add-in unload cancels any pending deferred edit timer
- **WHEN** `Auto_Close` runs while `m_DeferredEditTimerId` is non-zero
- **THEN** the add-in invokes `KillWinTimer` for `m_DeferredEditTimerId`, resets `m_DeferredEditTimerId` to `0`, and clears `m_AppEvents`

#### Scenario: Win32 timer callback never re-enables unhandled error propagation
- **WHEN** `DeferredDoubleClickEditTimer` executes after `SetWinTimer` fires
- **THEN** the callback clears the timer and invokes `EditEquationMacro` under an active `On Error GoTo` handler without calling `On Error GoTo 0` inside the `TIMERPROC`
