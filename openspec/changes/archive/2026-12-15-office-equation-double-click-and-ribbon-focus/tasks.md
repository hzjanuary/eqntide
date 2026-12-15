# Tasks

## 1. Bridge Host-Capability Endpoint (`eqntide-bridge`)

- [x] 1.1 Add a Windows-safe MathType OLE server detector in `crates/eqntide-bridge/` that resolves only verified absolute `%SystemRoot%\System32\reg.exe` (hidden window, zero `unsafe`, zero new crates), checks `HKCR\Equation.DSMT4\CLSID` -> `LocalServer32`/`InprocServer32` executable existence with a 60-second cache, and returns `false` on non-Windows platforms; verify with unit tests covering command-line path parsing, missing executables, cache behavior, and non-Windows return value (`cargo test -p eqntide-bridge`).
- [x] 1.2 Expose authenticated `GET /host/capabilities` in `crates/eqntide-bridge/src/server/` returning `{"mathtype_ole_installed": <bool>}` under the existing loopback `Host`/`Origin` and `X-EqnTide-Token` middleware without adding host details to `/health`; verify with HTTP server tests confirming HTTP `401` when unauthenticated and HTTP `200` with valid token (`cargo test -p eqntide-bridge`).

## 2. WPS Writer & WPS Presentation Ribbon Focus + Writer Double-Click (`addins/wps-docs`, `addins/wps-slides`)

- [x] 2.1 Remove automatic `TabEqnTide` activation (`scheduleEquationTab`, `equationTabSelectionKey`, `selectedEquationPicture` tab-switching state) from `addins/wps-docs/scripts/ribbon.js` and `addins/wps-docs/scripts/state.js` while keeping `validateActionOwner()` and `repairReopenedMathTypeFieldEndBaseline(selection)` in `onWindowSelectionChange`; verify with updated `tests/wps/test_wps_ribbon.js` confirming `ActivateTab` is never called on equation selection and baseline/ownership listeners still run (`node --test tests/wps/test_wps_ribbon.js tests/wps/test_baseline_ownership.js`).
- [x] 2.2 Remove automatic `TabEqnTide` activation from `addins/wps-slides/scripts/ribbon.js` and `addins/wps-slides/scripts/state.js` while keeping `validateActionOwner()` in `onWindowSelectionChange`; update `tests/wps/test_wps_slides.js` and `docs/KNOWN_ISSUES.md` (noting the WPP `libjswppapi` lack of `WindowBeforeDoubleClick`) and verify with `node --test tests/wps/test_wps_slides.js`.
- [x] 2.3 Add `WindowBeforeDoubleClick` interception and authenticated `/host/capabilities` caching (plus Windows cold-bridge fallback) to `addins/wps-docs/scripts/ribbon.js`, `bridge.js`, and `state.js` so single MathType OLE equations (when MathType is absent or on Linux) and standalone EMF equation pictures set `wps.ApiEvent.Cancel = true` and asynchronously invoke `EditEquation`, while native OMML, ordinary text/images, busy actions, and Windows MathType OLE when MathType is installed leave `Cancel` false; verify with mock host tests in `tests/wps/test_wps_ribbon.js` (`node --test tests/wps/test_wps_ribbon.js`).

## 3. Microsoft Word Double-Click & MathType Priority (`addins/word`, `addins/shared`)

- [x] 3.1 Add reusable MS-OVBA `ClassModule` support (`MODULETYPE = 0x0022`, `Class=<name>` in `PROJECT`) in `addins/shared/`, create `addins/word/EqnTideEvents.cls` (`Public WithEvents App As Application`), update `addins/word/build_dotm.py` (including updated MS-CFB RB-tree and `onLoad="RibbonOnLoad"` in `customUI14.xml`), and rebuild `addins/word/EqnTide.dotm`; verify via `python3 addins/word/build_dotm.py` and Python package/VBA extraction tests confirming `ThisDocument`, `EqnTideMacros`, and `EqnTideEvents` (`Class=EqnTideEvents`).
- [x] 3.2 Implement Word `RibbonOnLoad`/`AutoExec` event-sink initialization, read-only Windows Registry MathType OLE server detection with 60-second TTL cache + executable-exists validation (`WScript.Shell.RegRead` + `FileSystemObject.FileExists`), and `HandleWindowBeforeDoubleClick` in `addins/word/EqnTide.bas` deferring `EditEquationMacro` via `Application.OnTime` for eligible MathType OLE (when MathType absent) and standalone EMF equations while skipping OMML, prose, ordinary pictures, and busy states; rebuild `EqnTide.dotm` and verify with updated Word Python tests (`python3 -m unittest discover -s tests/python -p "test_word*.py"`).

## 4. Microsoft PowerPoint Double-Click (`addins/powerpoint`)

- [x] 4.1 Create `addins/powerpoint/EqnTideEvents.cls` (`Public WithEvents App As Application`), update `addins/powerpoint/build_ppam.py` (adding the class module to MS-OVBA/MS-CFB RB-tree and `onLoad="RibbonOnLoad"` in `customUI14.xml`), and rebuild `addins/powerpoint/EqnTide.ppam`; verify via `python3 addins/powerpoint/build_ppam.py` and Python package tests confirming `EqnTideMacros` and `EqnTideEvents` (`Class=EqnTideEvents`).
- [x] 4.2 Implement PowerPoint `RibbonOnLoad`/`Auto_Open` event-sink initialization, `HandleWindowBeforeDoubleClick` targeting single EqnTide-tagged `msoPicture` shapes only (yielding on MathType OLE, native OMML, ordinary pictures, groups, links, and text), and one-shot Win32 `SetTimer`/`KillTimer` deferred `EditEquationMacro` dispatch in `addins/powerpoint/EqnTide.bas`; rebuild `EqnTide.ppam` and verify with updated PowerPoint Python tests (`python3 -m unittest discover -s tests/python -p "test_powerpoint*.py"`).

## 5. Cross-Host Verification, Live Probes & Precommit Checks

- [x] 5.1 Run full automated workspace and add-in test suites with zero warnings: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --all-targets --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, plus all JS (`tests/wps/`) and Python (`tests/python/`) add-in test suites.
- [x] 5.2 Run live native host acceptance checks and record results in `docs/OFFICE_ADDIN_NATIVE_TESTS.md`:
  - Linux WPS Writer (`12.1.2.29182`): selecting EMF/OLE does not switch Ribbon tab; double-clicking `Equation.DSMT4` or standalone EMF cancels default error and opens EqnTide; double-clicking native OMML/text does not open EqnTide.
  - Linux WPS Presentation (`12.1.2.29182`): selecting equation picture does not switch Ribbon tab; run quick runtime probe confirming whether `WindowBeforeDoubleClick` fires on WPP.
  - Windows VM (Microsoft Word, Microsoft PowerPoint, WPS Writer, WPS Presentation): VBE `Debug -> Compile` succeeds for both `.dotm` and `.ppam`; double-click opens EqnTide when MathType is absent and yields to MathType when `Equation.DSMT4` server is installed; PowerPoint Normal View double-click edits EqnTide picture without stalling or intercepting OLE/OMML; WPS Writer & Slides preserve active Ribbon tab on selection.

## Workflow follow-up

- Archive the change with `openspec archive` once implementation and verification are complete.
