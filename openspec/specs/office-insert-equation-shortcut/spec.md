# office-insert-equation-shortcut Specification

## Purpose

Give Word users one shortcut for inserting equations while respecting MathType and existing keyboard assignments.

## Requirements

### Requirement: Fixed Word shortcut
On supported Windows keyboard layouts Word SHALL use only Ctrl+Alt+Q for Insert Equation with no Desktop configuration or secondary shortcut.

#### Scenario: EqnTide only
- **WHEN** the key is free and MathType is absent from Word
- **THEN** Ctrl+Alt+Q opens the normal EqnTide insertion workflow in the current document

#### Scenario: MathType present
- **WHEN** Word loads MathType and Ctrl+Alt+Q is free or already assigned to MathType
- **THEN** the key opens MathType alone, including before its first Inline command
- **AND** the EqnTide Ribbon remains available

### Requirement: Safe ownership
The add-in SHALL preserve competing assignments and limit temporary bindings to its own template.

#### Scenario: Occupied or uncertain
- **WHEN** a competing binding exists or availability cannot be verified
- **THEN** EqnTide leaves the existing key untouched

#### Scenario: Unload
- **WHEN** the template unloads
- **THEN** only its own matching registration is released
