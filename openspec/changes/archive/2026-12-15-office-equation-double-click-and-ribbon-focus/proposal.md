# Proposal

## Why

Editing an equation in WPS Office or Microsoft Office currently requires selecting the equation and clicking `Edit Equation` on the EqnTide Ribbon tab, while WPS Writer and WPS Presentation also automatically jump focus to `TabEqnTide` whenever an EMF or MathType equation is selected. Automatic tab switching disrupts normal layout and formatting workflows, and users expect to double-click MathType OLE or EMF equation pictures to open them directly when MathType itself is not handling those objects.

## What Changes

- **Disable automatic Ribbon tab switching in WPS Writer and WPS Presentation (`addins/wps-docs`, `addins/wps-slides`):** Stop calling `ribbon.ActivateTab("TabEqnTide")` on selection changes or add-in load across Linux and Windows, while keeping selection-safety ownership checks and Writer field-end baseline repair active.
- **Add double-click-to-edit interception on all supporting hosts:**
  - **WPS Writer (`addins/wps-docs`, Linux & Windows):** Listen for `WindowBeforeDoubleClick` via `wps.ApiEvent`, cancel default host activation (`wps.ApiEvent.Cancel = true`), and asynchronously launch `EditEquation` for supported MathType OLE and standalone EMF equation pictures.
  - **Microsoft Word (`addins/word`, Windows):** Package a VBA Class Module event sink (`WithEvents App As Application`) in `EqnTide.dotm` that intercepts `WindowBeforeDoubleClick` for MathType OLE and standalone EMF equation pictures and defers `EditEquationMacro`.
  - **Microsoft PowerPoint (`addins/powerpoint`, Windows):** Package a VBA Class Module event sink (`WithEvents App As Application`) in `EqnTide.ppam` that intercepts `WindowBeforeDoubleClick` for EqnTide-tagged equation pictures without affecting MathType OLE objects or native OMML.
  - **WPS Presentation (`addins/wps-slides`, Linux & Windows):** Verify and document the host JS API limitation (`libjswppapi` does not expose `WindowBeforeDoubleClick`) while keeping automatic tab focus disabled.
- **Restrict double-click scope and enforce MathType priority:**
  - Intercept only MathType OLE (`Equation.*` / `MathType*`) and standalone EMF/tagged equation pictures; leave native OMML, ordinary pictures, and prose untouched.
  - When a local MathType OLE server is installed on Windows, yield double-clicks on MathType OLE objects (`Cancel = False`) so MathType remains the primary double-click handler; open EqnTide on double-click only when MathType is absent (or for standalone EMF/tagged pictures that have no MathType OLE server).
- **Add authenticated host-capability reporting in `eqntide-bridge`:** Expose an authenticated `GET /host/capabilities` endpoint reporting whether a local MathType OLE server is installed on Windows (always `false` on Linux/macOS) so WPS Writer on Windows can synchronously respect MathType priority without modifying system registry state.

## Capabilities

### New Capabilities
- `office-equation-double-click`: Cross-host double-click-to-edit equation interception for MathType OLE and EMF/picture equations, native OMML exclusion, MathType coexistence priority on Windows, authenticated bridge capability probing, and WPS Writer non-focusing selection behavior.

### Modified Capabilities
- `wps-slides-addin`: Remove the requirement that selecting an equation automatically activates `TabEqnTide`, and require selection changes to preserve the active Ribbon tab while documenting the host JS API double-click limitation.
- `powerpoint-macro-addin`: Extend `.ppam` VBA packaging and macro behavior to include an application event Class Module (`WithEvents`) supporting double-click editing of EqnTide-tagged picture equations.
- `bridge-and-parser-security`: Extend authenticated route and verified-binary-path security requirements to cover `GET /host/capabilities` and Windows registry lookup via verified absolute system executable paths.

## Impact

- **Add-ins:** `addins/wps-docs/` (`ribbon.js`, `state.js`, `bridge.js`), `addins/wps-slides/` (`ribbon.js`, `state.js`), `addins/word/` (`EqnTide.bas`, new `EqnTideEvents.cls`, `build_dotm.py`, rebuilt `EqnTide.dotm`), `addins/powerpoint/` (`EqnTide.bas`, new `EqnTideEvents.cls`, `build_ppam.py`, rebuilt `EqnTide.ppam`).
- **Bridge (`crates/eqntide-bridge/`):** New authenticated `GET /host/capabilities` route and Windows MathType OLE detection helper (zero `unsafe`, zero new Cargo dependencies).
- **Tests & Docs:** Updated JS/Python/Rust automated test suites (`tests/wps/test_wps_ribbon.js`, `tests/wps/test_wps_slides.js`, Word/PowerPoint package tests, bridge server tests) plus live acceptance checks in `docs/OFFICE_ADDIN_NATIVE_TESTS.md` and limitation note in `docs/KNOWN_ISSUES.md`.
- **No breaking changes to equation formats or MathType installation:** Windows Registry (`HKCR\Equation.DSMT4`) is read-only; MathType remains completely unmodified.
