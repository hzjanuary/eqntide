# Proposal

## Why

After completing interactive Windows installation, the NSIS Finish page currently pre-checks **"Launch EqnTide now"** by default, immediately opening the desktop editor window even though the installer has already configured the Office/WPS add-ins and started the background bridge. Leaving the launch option unchecked by default gives users a quieter, non-intrusive installation experience while still allowing an opt-in immediate launch.

## What Changes

- Configure the Windows NSIS installer Finish page so the **"Launch EqnTide now"** checkbox is unchecked by default (`!define MUI_FINISHPAGE_RUN_NOTCHECKED`).
- Preserve the existing de-elevated launch behavior (`LaunchDesktopAsUser` via `explorer.exe`) when the user explicitly checks **"Launch EqnTide now"** before clicking **Finish**.
- Preserve existing silent installer behavior (`/S` without `/RESTART` does not launch GUI; `/S /RESTART` used by in-app updates still relaunches `eqntide-desktop.exe` non-elevated).
- Add regression test coverage in the native packaging test suite verifying that the Finish-page launch option is defined as unchecked by default and that the NSIS script compiles cleanly.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `release-packaging`: Require the Windows NSIS Finish page **"Launch EqnTide now"** checkbox to default to unchecked while keeping opt-in de-elevated launch and silent `/S /RESTART` relaunch intact.

## Impact

- `scripts/packaging/installer.nsi` — Finish page macro configuration.
- `tests/python/test_native_integration.py` — NSIS configuration assertion for unchecked-by-default Finish page launch.
- No changes to Rust crates, Office/WPS add-ins, bridge startup, or in-app self-update `/S /RESTART` handoff.
