# Spec Delta

## ADDED Requirements

### Requirement: PowerPoint LaTeX-to-picture snapshotting handles initial run boundaries without subscript errors
During single and batch LaTeX-to-picture Toggle operations in Microsoft PowerPoint, capturing uniform formatting runs and deduplicating run boundaries SHALL NOT evaluate out-of-bounds array indices. Valid delimited LaTeX spans SHALL convert to equation pictures while unsupported text effects and multiline bulleted targets SHALL produce their explicit preflight decline messages rather than VBA `Subscript out of range`.

#### Scenario: Single and batch delimited LaTeX convert to pictures in PowerPoint
- **WHEN** a user invokes Toggle LaTeX in PowerPoint on a textbox containing one or more delimited LaTeX formulas (including Unicode prose, escaped dollar signs, or an invalid formula alongside valid formulas)
- **THEN** all valid delimited LaTeX formulas convert to tagged equation pictures without raising `Subscript out of range`
- **AND** invalid formulas remain intact and are counted as skipped/errors

#### Scenario: Unsupported text effects and multiline bullets report preflight declines instead of subscript errors
- **WHEN** a user invokes Toggle LaTeX in PowerPoint on a textbox with Font2 Shadow/effects or multiline bullets
- **THEN** the add-in declines destructive replacement with the explicit text-effect or multiline-bullet safety notice
- **AND** does not fail with `Subscript out of range`
