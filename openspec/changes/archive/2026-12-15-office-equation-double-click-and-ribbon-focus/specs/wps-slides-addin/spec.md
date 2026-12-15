# Spec Delta

## REMOVED Requirements

### Requirement: Selecting an equation activates the EqnTide tab
**Reason**: Automatically switching the Ribbon to `TabEqnTide` whenever an EMF or MathType equation is selected disrupts slide layout and formatting workflows. Users want selection to leave the current Ribbon tab unchanged.
**Migration**: Users edit slide equations in WPS Presentation by clicking `Edit Equation` on `TabEqnTide` (or using `Toggle LaTeX`); selection no longer switches tabs automatically.

## ADDED Requirements

### Requirement: Selecting an equation in WPS Presentation preserves the active Ribbon tab
The WPS Slides add-in (`addins/wps-slides/`) SHALL NOT call `ribbon.ActivateTab("TabEqnTide")` on selection changes or load, while keeping `WindowSelectionChange` action-ownership validation active. Because WPP's JavaScript API (`libjswppapi`) does not expose `WindowBeforeDoubleClick`, the add-in SHALL NOT emulate double-click via `WindowSelectionChange`.

#### Scenario: Selecting an equation shape leaves the active Ribbon tab unchanged
- **WHEN** the user selects an EqnTide equation picture or MathType OLE shape in WPS Presentation on Linux or Windows
- **THEN** the add-in does not invoke `ribbon.ActivateTab("TabEqnTide")`
- **AND** active action ownership validation still runs on selection changes

#### Scenario: Repeated selection events do not trigger Edit Equation
- **WHEN** the user clicks or re-selects an EqnTide equation shape in WPS Presentation
- **THEN** `WindowSelectionChange` does not launch `EditEquation` automatically
