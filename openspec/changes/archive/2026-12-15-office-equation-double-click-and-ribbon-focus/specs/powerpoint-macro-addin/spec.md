# Spec Delta

## MODIFIED Requirements

### Requirement: PowerPoint global add-in packages valid PresentationML, Ribbon UI, and VBA modules
The repository SHALL generate `addins/powerpoint/EqnTide.ppam` containing valid PresentationML parts, `customUI/customUI14.xml` defining the `EqnTideTab` Ribbon tab (including `onLoad` initialization), and an MS-OVBA compliant `ppt/vbaProject.bin` containing the standard macro module (`EqnTideMacros`) and application event class module (`EqnTideEvents`) whose project name (`EqnTide`) differs from its module names to avoid VBE namespace collisions.

#### Scenario: Generated PPAM passes structural and Ribbon callback validation
- **WHEN** `addins/powerpoint/build_ppam.py` builds `EqnTide.ppam` from `addins/powerpoint/EqnTide.bas` and `addins/powerpoint/EqnTideEvents.cls`
- **THEN** the archive contains `ppt/presentation.xml`, `ppt/vbaProject.bin`, and `customUI/customUI14.xml`
- **AND** `ppt/vbaProject.bin` extracts both `EqnTideMacros` and the `EqnTideEvents` class module with `Class=EqnTideEvents` in the `PROJECT` stream
- **AND** every Ribbon callback (`RibbonOnLoad`, `RibbonInsertEquation`, `RibbonEditEquation`, `RibbonToggleLatex`, `RibbonBatchConverter`) resolves to a matching `Public Sub` in `EqnTideMacros`

## ADDED Requirements

### Requirement: PowerPoint intercepts double-clicks on EqnTide picture equations only
The PowerPoint add-in SHALL initialize its application event sink on `Auto_Open` and `RibbonOnLoad` and intercept `WindowBeforeDoubleClick` for single selected EqnTide-tagged picture shapes (`msoPicture` with valid EqnTide metadata). It SHALL cancel PowerPoint's default double-click action and launch `EditEquationMacro` while leaving MathType OLE objects, native OMML shapes, ordinary pictures, grouped/linked shapes, and text selections untouched (`Cancel = False`).

#### Scenario: Double-clicking an EqnTide picture shape opens EqnTide Desktop
- **WHEN** the user double-clicks a single EqnTide-tagged equation picture in PowerPoint Normal View
- **THEN** the event handler sets `Cancel = True` and invokes `EditEquationMacro` to edit the selected equation in EqnTide Desktop

#### Scenario: Double-clicking a MathType OLE object or ordinary shape yields to PowerPoint
- **WHEN** the user double-clicks a MathType OLE shape (`Equation.DSMT4`), native OMML textbox, ordinary picture, or grouped shape in PowerPoint
- **THEN** the event handler leaves `Cancel = False` so PowerPoint or MathType handles the double-click natively
