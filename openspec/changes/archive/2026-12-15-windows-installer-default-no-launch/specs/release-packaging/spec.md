# Spec Delta

## MODIFIED Requirements

### Requirement: De-elevated relaunch and silent `/RESTART` handoff in Windows NSIS
The Windows NSIS installer SHALL support an explicit `/RESTART` command-line switch for silent updates, SHALL leave the Finish page **"Launch EqnTide now"** option unchecked by default, and SHALL launch `eqntide-desktop.exe` at normal (non-Administrator) user integrity when the user explicitly selects the Finish page launch option or invokes `/RESTART`, without launching the desktop GUI during silent `/S` installs that omit `/RESTART`.

#### Scenario: Interactive finish defaults to not launching desktop GUI
- **WHEN** a user completes interactive installation and clicks **Finish** without changing the **"Launch EqnTide now"** option
- **THEN** the option is unchecked by default and the installer exits without launching `eqntide-desktop.exe`

#### Scenario: Interactive finish launches desktop non-elevated when explicitly selected
- **WHEN** a user explicitly checks **"Launch EqnTide now"** on the Finish page and clicks **Finish**
- **THEN** the installer launches `$INSTDIR\eqntide-desktop.exe` as a non-elevated user process

#### Scenario: Silent install with `/S /RESTART` relaunches desktop non-elevated
- **WHEN** `eqntide-<version>-windows-x64-setup.exe` is invoked with `/S /RESTART`
- **THEN** installation completes silently and relaunches `$INSTDIR\eqntide-desktop.exe` as a non-elevated user process

#### Scenario: Silent install with `/S` alone does not launch desktop GUI
- **WHEN** `eqntide-<version>-windows-x64-setup.exe` is invoked with `/S` without `/RESTART`
- **THEN** installation completes silently without opening `eqntide-desktop.exe`
