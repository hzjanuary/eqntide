# Spec Delta

## Purpose

Defines how Apple Silicon users run EqnTide independently and connect WPS Writer and Presentation to their own local editing session.

## ADDED Requirements

### Requirement: Standalone Apple Silicon editing and conversion
The installed application SHALL support equation editing, system clipboard exchange, Command shortcuts and batch DOCX conversion on Apple Silicon without requiring an office suite.

#### Scenario: A Mac without WPS runs standalone workflows
- **WHEN** a user opens Desktop, edits a rendered formula, copies and pastes it using Command shortcuts and converts a supported DOCX fixture
- **THEN** the formula remains editable, the clipboard is available to other apps and Desktop and CLI produce equivalent converted equations

### Requirement: User-owned bridge and URI activation
EqnTide SHALL configure login startup per user, support first launch before the next login and route supported eqntide:// requests to the current user's editor without sharing credentials across accounts.

#### Scenario: First launch and subsequent login
- **WHEN** the user opens EqnTide after installation and later logs in with startup enabled
- **THEN** one authenticated bridge serves the user on loopback and the login launch does not open an unsolicited editor window

#### Scenario: Cold and warm activation
- **WHEN** WPS invokes eqntide://open while the editor is closed or already running
- **THEN** the editor opens or focuses once and the add-in can authenticate using the user's Application Support token

#### Scenario: Another account occupies the bridge port
- **WHEN** a session cannot authenticate an existing listener
- **THEN** setup reports a conflict without replacing the other account's token or terminating its process

### Requirement: Per-user WPS registration and removal
EqnTide SHALL automatically register and refresh Writer and Presentation add-ins for supported macOS WPS profiles, preserve unrelated entries and support removal of its own integration.

#### Scenario: WPS is installed later
- **WHEN** WPS is absent at setup and a supported profile becomes available before a later EqnTide launch
- **THEN** setup registers both add-ins for that user and indicates whether WPS must restart

#### Scenario: Upgrade and repeated setup
- **WHEN** setup runs twice after upgrading a profile with third-party extensions
- **THEN** each EqnTide ribbon appears once with current resources and all third-party registrations remain intact

#### Scenario: Registration is unavailable
- **WHEN** a profile is unsupported or its registration cannot be written
- **THEN** setup identifies the affected host, preserves prior configuration and allows standalone use and retry

#### Scenario: User removes integration
- **WHEN** the documented removal procedure is performed
- **THEN** EqnTide startup and both add-ins are removed without deleting unrelated extensions, user documents or preferences

### Requirement: WPS equation round trips on Apple Silicon
Both supported WPS hosts SHALL allow users to insert, reopen, edit and toggle LaTeX through the local bridge while retaining host-specific output restrictions.

#### Scenario: Writer document round trip
- **WHEN** a Writer user inserts an equation, saves and reopens the document and edits the equation
- **THEN** the edit updates the selected equation and Toggle LaTeX round-trips it without changing adjacent text

#### Scenario: Presentation picture round trip
- **WHEN** a Presentation user inserts, reopens and edits an equation and toggles it to LaTeX and back
- **THEN** the editable picture remains on its original slide with round-trip metadata and native OMML remains untouched
