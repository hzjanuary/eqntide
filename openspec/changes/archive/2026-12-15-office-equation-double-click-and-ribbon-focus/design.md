# Design

## Context

See `proposal.md` for user motivation and scope. Current add-in state across the four hosts:

- **WPS Writer (`addins/wps-docs/`)** and **WPS Presentation (`addins/wps-slides/`)** listen to `WindowSelectionChange` and call `ribbon.ActivateTab("TabEqnTide")` whenever an equation picture/OLE shape is selected. Inspection of the native WPS 12.1 libraries on Linux shows `libjswpsapi.so` exposes `WindowBeforeDoubleClick` and `libksojscore.so` exposes `ApiEvent.Cancel`, whereas `libjswppapi.so` exposes only `WindowSelectionChange` (no double-click event in the WPP JS bridge).
- **Microsoft Word (`addins/word/EqnTide.dotm`)** and **Microsoft PowerPoint (`addins/powerpoint/EqnTide.ppam`)** are generated programmatically by `build_dotm.py` and `build_ppam.py` using `ms_ovba` and a custom MS-CFB v3 packager (`build_vba_ole2`). Both currently package only standard/document modules (`ThisDocument` + `EqnTideMacros` in Word; `EqnTideMacros` in PowerPoint) and do not currently attach `WithEvents` application listeners.
- **EqnTide Bridge (`crates/eqntide-bridge/`)** runs on loopback (`127.0.0.1:17890`) under `#![forbid(unsafe_code)]`, with zero platform-specific registry crates in `Cargo.toml`. Per-user bridge supervisors auto-start on login on both Windows and Linux.

## Goals / Non-Goals

**Goals:**
- Stop automatic `TabEqnTide` Ribbon activation on selection in both WPS Writer and WPS Presentation across Linux and Windows.
- Intercept double-clicks cleanly for MathType OLE and standalone EMF/tagged picture equations on WPS Writer (Linux & Windows), Microsoft Word (Windows), and Microsoft PowerPoint (Windows).
- Defer edit session launch out of synchronous mouse event handlers so host UI threads never deadlock and `Cancel = True` takes effect before long-polling the bridge.
- Yield MathType OLE double-clicks to MathType whenever a working local MathType COM/OLE server is installed on Windows, without writing to or altering Windows Registry keys.
- Preserve `#![forbid(unsafe_code)]`, zero new Cargo dependencies, and verified absolute binary paths in `eqntide-bridge`.

**Non-Goals:**
- Intercepting double-clicks on native OMML equations (users keep native inline editing; `Edit Equation` on the Ribbon remains available).
- Emulating double-clicks on WPS Presentation via `WindowSelectionChange` or OS-level global mouse hooks (unreliable and blocked under Linux Wayland).
- Modifying `HKCR\Equation.DSMT4` or overriding MathType's COM registration.
- Adding UI toggles for overriding MathType priority (the confirmed policy is automatic MathType-first priority on Windows).

## Decisions

### 1. Remove automatic `TabEqnTide` focus while keeping selection-safety listeners
- **Decision:** Delete `scheduleEquationTab`, `equationTabSelectionKey`, `selectedEquationPicture` tab-activation logic, and associated timer/state variables (`g_equationTabTimer`, `g_lastEquationTabSelection`, `g_activatingEquationTab`, `EQUATION_TAB_SETTLE_MS`) from `addins/wps-docs/scripts/ribbon.js`, `addins/wps-slides/scripts/ribbon.js`, and their `state.js` files. Keep `WindowSelectionChange` listeners registered in both add-ins so `validateActionOwner()` and `repairReopenedMathTypeFieldEndBaseline(selection)` continue functioning identically.
- **Alternatives considered:** Making auto-focus configurable via a Ribbon toggle. Rejected because removing auto-focus unconditionally matches Microsoft Word/PowerPoint and directly satisfies user expectations.

### 2. Double-click architecture per host

```text
+--------------------+-----------------------------+-------------------------------+---------------------------+
| Host               | Event Registration          | Target Classification         | Deferred Edit Dispatch    |
+--------------------+-----------------------------+-------------------------------+---------------------------+
| WPS Writer         | wps.ApiEvent                | Single InlineShape:           | wps.ApiEvent.Cancel=true  |
| (Linux & Windows)  | .AddApiEventListener(       | - OLE Equation.*/MathType*    | -> captureWriterAction    |
|                    |   "WindowBeforeDoubleClick")|   (if !mathTypeInstalled)     |    Target                 |
|                    |                             | - Standalone EMF picture      | -> setTimeout(..., 0)     |
|                    |                             |   (alt or AppsMFCC)           |    EditEquation(action)   |
+--------------------+-----------------------------+-------------------------------+---------------------------+
| MS Word            | Class Module EqnTideEvents  | Single InlineShape:           | Cancel = True             |
| (Windows .dotm)    | WithEvents App As           | - OLE Equation.*/MathType*    | -> Application.OnTime     |
|                    | Application (init in        |   (if !IsMathTypeServerReady) |    Now, "EqnTideMacros    |
|                    | AutoExec & RibbonOnLoad)    | - Standalone EMF picture      |    .EditEquationMacro"    |
+--------------------+-----------------------------+-------------------------------+---------------------------+
| MS PowerPoint      | Class Module EqnTideEvents  | Single Shape (msoPicture):    | Cancel = True             |
| (Windows .ppam)    | WithEvents App As           | - TryReadEqnTidePicture       | -> Win32 SetTimer one-shot|
|                    | Application (init in        |   Metadata (mode != "omml")   |    callback (0-10ms) to   |
|                    | Auto_Open & RibbonOnLoad)   | - Ignore OLE/OMML/group/link  |    EditEquationMacro      |
+--------------------+-----------------------------+-------------------------------+---------------------------+
| WPS Presentation   | None (libjswppapi lacks     | N/A                           | N/A (document limitation  |
| (Linux & Windows)  | WindowBeforeDoubleClick)    |                               | after 1 live host probe)  |
+--------------------+-----------------------------+-------------------------------+---------------------------+
```

- **Fast-path guard for non-equations:** On every `WindowBeforeDoubleClick`, immediately bail out (`Cancel` untouched) if an action is busy (`officeActionIsBusy()` / `m_ActionBusy`), if the selection is an `OMaths` range, or if `InlineShapes.Count <> 1` (Writer/Word) or `Sel.Type <> ppSelectionShapes` / `ShapeRange.Count <> 1` (PowerPoint). Never read `WordOpenXML` when double-clicking plain text or ordinary non-picture shapes.
- **Why defer edit dispatch out of `WindowBeforeDoubleClick`?**
  - `Cancel = True` only takes effect once the event handler returns. Calling the synchronous bridge wait loop directly inside a VBA mouse handler can stall PowerPoint/Word message dispatch or let the native Format Picture pane race with the edit session.
  - Word provides built-in `Application.OnTime Now, "EqnTideMacros.EditEquationMacro"`.
  - PowerPoint lacks `Application.OnTime`, so a lightweight one-shot Win32 `SetTimer` / `KillTimer` (`Declare PtrSafe` in `EqnTideMacros`, using `AddressOf DeferredDoubleClickEditTimer`) lets `WindowBeforeDoubleClick` return `Cancel = True` cleanly and triggers `EditEquationMacro` on the next UI message tick (with `KillTimer` called first inside the callback to guarantee one-shot execution and guard against re-entrancy).
  - WPS Writer uses `setTimeout(..., 0)`, matching the proven `hostOnAction` pattern that avoids WPS Linux UI-thread deadlocks.

### 3. Packaging VBA Class Modules (`EqnTideEvents.cls`) in `build_dotm.py` and `build_ppam.py`
- **Decision:** Add a dedicated `EqnTideEvents.cls` in both `addins/word/` and `addins/powerpoint/`, packaged as an MS-OVBA procedural class module (`MODULETYPE = 0x0022`, `Class=EqnTideEvents` in the `PROJECT` stream, including the internal MS-OVBA class stream attributes `Attribute VB_Base = "0{FCFB3D2A-A0FA-1068-A738-08002B3371B5}"`, `Attribute VB_TemplateDerived = False`, `Attribute VB_Customizable = False`, and `Attribute App.VB_VarHelpID = -1` required by VBA7).
- **MS-OVBA / MS-CFB details:**
  - Introduce a minimal `ClassModule` entity helper in `addins/shared/` (subclassing `ms_ovba.Models.Entities.module_base.ModuleBase` with `self.type = "Document"` so `DirStream` emits `MODULETYPE = 0x0022`, while `to_project_module_string()` returns `f"Class={self.modName.value}"` — matching the MS-OVBA specification section 2.3.1.11).
  - Update the deterministic MS-CFB Red-Black tree in `build_dotm.py` and `build_ppam.py` to include the `VBA/EqnTideEvents` stream sorted strictly by `(len(name), name.upper())` per MS-CFB 2.6.4, and keep `olefile`/`oletools` round-trip assertions verifying all streams including `EqnTideEvents`.
  - Add `onLoad="RibbonOnLoad"` to `customUI14.xml` in both templates so the `WithEvents` sink is initialized both at startup (`AutoExec`/`Auto_Open`) and lazily whenever the Ribbon loads or after a VBE state reset.
- **Alternative considered:** Relying only on `AutoExec` / `Auto_Open`. Rejected because VBA state resets or late template activation can clear module-level object references (`m_AppEvents`); hooking both startup and `RibbonOnLoad` (plus lazy re-init on any Ribbon click) keeps the sink alive reliably.

### 4. MathType OLE detection & coexistence priority
- **Decision:** Determine MathType availability strictly by verifying whether a registered COM server for the equation's `ProgID` (e.g., `Equation.DSMT4`) resolves to an existing executable on disk:
  1. Look up `HKCR\<ProgID>\CLSID` (default value -> `{CLSID}`).
  2. Look up `HKCR\CLSID\{CLSID}\LocalServer32` (and fallback `InprocServer32` / `WOW6432Node` view where applicable).
  3. Extract the executable path from the command string (handling quoted paths `"C:\...\MathType.exe" /automation` and unquoted paths with arguments) and verify the file exists on disk.
- **Per-host implementation:**
  - **MS Word (Windows VBA):** Perform the read-only lookup directly via `WScript.Shell.RegRead` + `Scripting.FileSystemObject.FileExists`, cached per `ProgID` for 60 seconds in memory. Works offline even if `eqntide-bridge` is not running yet.
  - **WPS Writer (Linux):** Non-Windows host (`!isWindowsHost()`) immediately returns `false` without any network or filesystem lookup.
  - **WPS Writer (Windows):** Because WPS JS Add-ins lack direct Registry access, `eqntide-bridge` exposes authenticated `GET /host/capabilities` returning `{"mathtype_ole_installed": <bool>}`.
    - Inside `crates/eqntide-bridge`, on `#[cfg(windows)]`, resolve `%SystemRoot%\System32\reg.exe` as a verified existing absolute path (never searching `PATH` or CWD), run `reg query` with `CREATE_NO_WINDOW` (`0x08000000`) via `CommandExt::creation_flags` (safe stdlib API, zero `unsafe`, zero new crates), parse the CLSID and `LocalServer32` executable path, verify `Path::is_file()`, and cache for 60 seconds. On non-Windows targets, return `false` directly.
    - `addins/wps-docs/` fetches `GET /host/capabilities` asynchronously on `hostOnAddinLoad` and refreshes on `WindowActivate` when the cache TTL (60 s) expires, storing `g_mathTypeOleInstalled` (`true`, `false`, or `null`).
    - **Cold-bridge fallback on Windows:** If a user double-clicks a MathType OLE equation in WPS Writer on Windows before the async capability fetch has succeeded (`g_mathTypeOleInstalled === null`), check conservatively for a loaded MathType add-in in `wps.Application.AddIns` or standard MathType executables via `wps.FileSystem.Exists` (`C:\Program Files (x86)\MathType\MathType.exe`, `C:\Program Files\MathType\MathType.exe`). Standalone EMF pictures (no `OLEFormat`) bypass this check completely and always open EqnTide.
- **Alternatives considered:**
  - Adding the `winreg` crate to `eqntide-bridge`. Rejected to avoid introducing a new external dependency when a read-only 60-second cached query via verified `%SystemRoot%\System32\reg.exe` satisfies all security and `#![forbid(unsafe_code)]` constraints.
  - Exposing `mathtype_ole_installed` on public `/health`. Rejected to avoid leaking local software inventory to unauthenticated loopback callers.

## Risks / Trade-offs

- **[Risk] `WindowBeforeDoubleClick` + `Cancel = True` on OLE `Equation.DSMT4` may race with OLE verb activation in some Word or WPS builds** → Mitigation: Run live native verification on both WPS Writer (Linux & Windows) and Microsoft Word (Windows VM, both without MathType and with a simulated/real `Equation.DSMT4` COM registration) before finalizing. Document any host-build caveats in `docs/KNOWN_ISSUES.md` if observed.
- **[Risk] PowerPoint Normal View double-click quirk (clicking picture interior vs border or flashing Format Picture pane)** → Mitigation: Verify live on PowerPoint LTSC 2408 (Windows VM); use deferred Win32 `SetTimer` so `Cancel = True` returns immediately before `EditEquationMacro` runs, and validate `Sel.Type = ppSelectionShapes` + `ShapeRange.Count = 1` + `msoPicture` defensively.
- **[Risk] MS-OVBA Class Module packaging regression causing "Compile error in hidden module"** → Mitigation: Validate generated `.dotm` and `.ppam` with automated `olefile`/`oletools` structural tests AND mandatory VBE `Debug -> Compile` + live event firing check on Windows Word and PowerPoint.
- **[Risk] WPS Presentation (`wpp`) might route `WindowBeforeDoubleClick` dynamically even though `libjswppapi.so` lacks the string** → Mitigation: Include a dedicated quick live probe on WPS Presentation Linux/Windows during verification; keep the spec honest based on observed runtime behavior.
- **[Risk] Windows WPS Writer double-click during cold start with MathType installed at a non-standard path while bridge is offline** → Mitigation: The per-user bridge supervisor starts at Windows login (`install-bridge-startup.ps1`), so `GET /host/capabilities` is populated at `OnAddinLoad` in normal sessions; the offline fallback covers standard MathType install paths and loaded `AddIns`.
