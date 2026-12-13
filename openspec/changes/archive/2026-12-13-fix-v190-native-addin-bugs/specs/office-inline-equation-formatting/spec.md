# Spec Delta

## ADDED Requirements

### Requirement: WPS Writer bare-equation reopen preserves 0pt typing baseline on caret re-entry
When a WPS Writer document containing a bare inline MathType equation (saved before typing any following character) is closed and reopened on Windows or Linux, crossing the equation boundary with `Left`, `Right`, `Space`, and typing text SHALL produce ordinary prose at `0pt` baseline with the equation's persisted prose font size, while leaving the equation's own baseline offset and any unrelated intentionally raised or lowered text unchanged.

#### Scenario: Reopen a bare 72pt inline equation and type after Left, Right, Space
- **WHEN** a user inserts a 72pt MathType fraction in WPS Writer, saves and closes the document without typing after it, reopens the document, places the caret flush right of the equation, presses `Left`, `Right`, `Space`, and types text
- **THEN** the newly typed text has `Font.Position = 0` and `Font.Size = 72`
- **AND** the equation keeps its own stored negative baseline offset

#### Scenario: Reopened document with intentional raised or lowered prose remains untouched
- **WHEN** a user reopens a WPS Writer document containing ordinary `+3pt`/`-3pt` prose, subscript/superscript, or a `+3pt` suffix after an equation and navigates across it
- **THEN** the intentional raised/lowered text, suffixes, and paragraph formatting retain their exact positions and properties
