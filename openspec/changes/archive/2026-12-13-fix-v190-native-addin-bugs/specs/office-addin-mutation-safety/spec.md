# Spec Delta

## ADDED Requirements

### Requirement: Word declines unsupported Flat OPC stories before deletion and falls back to text recovery
Before importing a Flat OPC MathType package via `InsertXML`, Microsoft Word SHALL decline stories where Word rejects Flat OPC insertion (including footnotes, endnotes, and text frames) before mutating or deleting source text. If an unexpected `InsertXML` failure occurs after text deletion and Flat OPC restoration also fails, recovery SHALL fall back to restoring the captured source text so the user's formula is not lost.

#### Scenario: Toggle LaTeX in a Word footnote, endnote, or textbox preserves source text
- **WHEN** a user invokes Toggle LaTeX on delimited LaTeX inside a Word footnote, endnote, or textbox shape
- **THEN** the add-in declines the unsupported story before deleting source text
- **AND** the original delimited LaTeX and any sibling textboxes or body sentinels remain intact

#### Scenario: InsertXML recovery falls back when Flat OPC restore is rejected
- **WHEN** Word deletes source text during an `InsertXML` failure and restoring the Flat OPC snapshot also throws
- **THEN** recovery restores the captured source text into the originating story range and reports the target as failed rather than leaving the source deleted

### Requirement: Word native OMML editing removes the OMath container cleanly before replacement
When replacing a native Word `OMath` equation during Edit Equation, Microsoft Word SHALL remove or unwrap the `OMath` container cleanly before inserting the replacement Flat OPC package so the edit does not fail with `Cannot edit Range`.

#### Scenario: Edit an inline native OMML equation and save as OMML
- **WHEN** a user selects an inline native Word OMML equation, invokes Edit Equation, modifies the formula, and saves back in OMML mode
- **THEN** the existing `OMath` is replaced cleanly with the updated OMML equation
- **AND** no `Cannot edit Range` recovery error or recovery export file is triggered

### Requirement: WPS Presentation declines linked pictures and multiline bulleted textboxes before mutation
Before modifying or converting targets in WPS Presentation (Windows and Linux), the add-in SHALL detect linked pictures whenever the host exposes link identity via shape type or link metadata (`LinkFormat`) before reading equation tags, and SHALL decline any LaTeX conversion inside a multiline bulleted textbox even when individual LaTeX spans do not themselves contain line breaks.

#### Scenario: Tagged linked picture is declined before conversion
- **WHEN** a user selects a linked picture (including a picture exposed with `Type = 13` and a non-empty `LinkFormat.SourceFullName`) carrying EqnTide tags and invokes Toggle LaTeX or Edit Equation in WPS Presentation
- **THEN** the add-in declines the target with the grouped/linked safety notice
- **AND** the linked picture remains intact on the slide

#### Scenario: Single-line LaTeX inside a multiline bulleted textbox is declined
- **WHEN** a user selects a multiline bulleted textbox containing single-line delimited LaTeX spans (such as `Item 1 $u_1$\rItem 2 $u_2$`) and invokes Toggle LaTeX in WPS Presentation
- **THEN** the add-in declines destructive replacement before removing text or adding equation pictures
- **AND** the original multiline bulleted textbox remains unchanged

### Requirement: WPS Writer clamps story-local prefix bounds to non-zero story start offsets
When WPS Writer exposes non-main stories (such as headers and footers) using global non-zero starting offsets, source capture, validation, mutation snapshots, and rollback SHALL clamp prefix bounds to the originating story's actual start offset (`getDocStart(doc)`) rather than assuming offset `0`, so header and footer conversions succeed in both directions without stepping back into the main document body.

#### Scenario: Toggle LaTeX in a WPS Writer header or footer with non-zero global offsets
- **WHEN** a user enters a WPS Writer header or footer whose story range starts at a non-zero global offset (such as `119..139`) and invokes Toggle LaTeX in either direction
- **THEN** prefix capture stays within the originating header or footer story and conversion succeeds in both directions
- **AND** other section headers and the main body remain untouched
