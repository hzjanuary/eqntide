# Proposal

## Why

EqnTide on Windows currently installs per-user under `%LOCALAPPDATA%\Programs\EqnTide` with `HKCU` registration, whereas Linux `.deb`/`.rpm` distributions install machine-wide (`/usr/bin`, `/usr/lib/eqntide`) and configure Office/WPS add-ins and bridge startup per user on login. Moving Windows to an all-user (`C:\Program Files\EqnTide`, `HKLM`) installation model unifies deployment across platforms, lets every Windows account on a machine use EqnTide, retires prior per-user installations cleanly without losing settings, and adds the silent `/RESTART` handoff needed by in-app self-updates.

## What Changes

- **BREAKING** Switch the Windows NSIS installer (`scripts/packaging/installer.nsi`) from per-user (`RequestExecutionLevel user`, `$LOCALAPPDATA\Programs\EqnTide`, `HKCU`) to 64-bit all-user (`RequestExecutionLevel admin`, `$PROGRAMFILES64\EqnTide`, `SetRegView 64`, `SetShellVarContext all`, `HKLM`).
- Register the `eqntide://` URI handler, Add/Remove Programs (`Uninstall\EqnTide`), Start Menu shortcuts, and Desktop shortcut machine-wide under `HKLM` / All Users shell folders.
- Add a machine-wide per-user login hook (`HKLM\Software\Microsoft\Windows\CurrentVersion\Run`) invoking a lightweight, idempotent per-user session setup script (`scripts/install/install-session-addins.ps1`) so every Windows user automatically receives per-user Word/PowerPoint/WPS add-ins and per-user bridge startup under their own `%APPDATA%` without running any machine-wide bridge service.
- Automatically detect and retire prior per-user installations (`<= v1.10.0` in `%LOCALAPPDATA%\Programs\EqnTide`, `HKCU\Software\Classes\eqntide`, `HKCU\...\Uninstall\EqnTide`, and per-user shortcuts/startup scripts) during upgrade while preserving `%APPDATA%\eqntide\EqnTide\config\` settings intact.
- De-elevate `eqntide-desktop.exe` when launched from the elevated NSIS Finish page or via a new silent `/RESTART` flag so the desktop app always starts at normal (non-Administrator) user integrity.
- Update packaging integration tests and Windows installer documentation to match the all-user layout.

## Capabilities

### New Capabilities

### Modified Capabilities

- `release-packaging`: Require Windows NSIS distribution packaging to install machine-wide under 64-bit Program Files (`HKLM`) with per-user login session setup, automatic retirement of legacy per-user installations, and de-elevated `/RESTART` relaunch support.

## Impact

- `scripts/packaging/installer.nsi` and `scripts/packaging/package_native.py`: All-user NSIS configuration, legacy per-user cleanup, `/RESTART` flag, de-elevated relaunch, and staging of the new Windows session setup script.
- `scripts/install/`: New `install-session-addins.ps1` (idempotent per-user login hook mirroring Linux's `install-session-addins.py`), plus alignment in `install-addin.ps1`, `install-bridge-startup.ps1`, and `register-uri.ps1`.
- `tests/python/test_native_integration.py` and `README.md` / `.agents/skills/eqntide-release/SKILL.md`: Updated assertions and installation/uninstall documentation.
- Prerequisite for `desktop-in-app-self-update` on Windows.
