# Spec Delta

## ADDED Requirements

### Requirement: Windows all-user installation with per-user session setup
The Windows NSIS installer SHALL install EqnTide machine-wide into 64-bit Program Files (`$PROGRAMFILES64\EqnTide`) with `RequestExecutionLevel admin`, `SetRegView 64`, `SetShellVarContext all`, and `HKLM` protocol/uninstaller registrations, while registering a per-user login hook under `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` so each Windows user receives per-user Office/WPS add-ins and per-user bridge startup without running a machine-wide bridge service.

#### Scenario: Installing on Windows registers machine-wide files and per-user session hook
- **WHEN** an administrator runs `eqntide-<version>-windows-x64-setup.exe`
- **THEN** binaries, fonts, icons, templates, and scripts are installed under `$PROGRAMFILES64\EqnTide`, URI and Uninstall metadata are written to 64-bit `HKLM`, All Users shortcuts are created, and `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` registers the hidden per-user session setup launcher

#### Scenario: Another Windows account logging in receives per-user add-ins and bridge startup
- **WHEN** a different Windows user logs in after all-user installation
- **THEN** the per-user login hook installs or synchronizes Word, PowerPoint, and WPS add-ins into that user's `%APPDATA%` and ensures that user's per-user bridge is running without overwriting unrelated third-party add-ins

### Requirement: Automatic retirement of legacy per-user Windows installations
When upgrading on Windows from a legacy per-user installation (`<= v1.10.0` under `%LOCALAPPDATA%\Programs\EqnTide`), the all-user installer and per-user session hook SHALL cleanly stop legacy processes and remove stale `HKCU` URI/uninstall keys, per-user shortcuts, legacy Startup bridge scripts, and the legacy binary folder while preserving `%APPDATA%\eqntide\EqnTide\config\` preferences.

#### Scenario: Upgrading from v1.10.0 per-user install avoids duplicate entries and stale URI routing
- **WHEN** a user with an existing `%LOCALAPPDATA%\Programs\EqnTide` installation runs the all-user installer
- **THEN** legacy processes are stopped, `HKCU\Software\Classes\eqntide`, `HKCU\...\Uninstall\EqnTide`, old per-user shortcuts, and `%LOCALAPPDATA%\Programs\EqnTide` are removed, `eqntide://` routes to the new Program Files executable, and saved settings in `%APPDATA%\eqntide\EqnTide\config\` remain intact

### Requirement: De-elevated relaunch and silent `/RESTART` handoff in Windows NSIS
The Windows NSIS installer SHALL support an explicit `/RESTART` command-line switch for silent updates and SHALL launch `eqntide-desktop.exe` at normal (non-Administrator) user integrity from both the Finish page and `/RESTART`, without launching the desktop GUI during silent `/S` installs that omit `/RESTART`.

#### Scenario: Silent install with `/S /RESTART` relaunches desktop non-elevated
- **WHEN** `eqntide-<version>-windows-x64-setup.exe` is invoked with `/S /RESTART`
- **THEN** installation completes silently and relaunches `$INSTDIR\eqntide-desktop.exe` as a non-elevated user process

#### Scenario: Silent install with `/S` alone does not launch desktop GUI
- **WHEN** `eqntide-<version>-windows-x64-setup.exe` is invoked with `/S` without `/RESTART`
- **THEN** installation completes silently without opening `eqntide-desktop.exe`
