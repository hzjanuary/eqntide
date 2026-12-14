# Tasks

## 1. Per-User Windows Login Session Setup Scripts

- [x] 1.1 Create `scripts/install/install-session-addins.ps1` and hidden launcher `scripts/install/launch-session-setup.vbs` to idempotently install/refresh Word, PowerPoint, and WPS add-ins into the logged-in user's `%APPDATA%`, clean up stale per-user `HKCU\Software\Classes\eqntide` and legacy Startup bridge VBS when running from Program Files, and ensure the per-user bridge supervisor is running; stage both in `scripts/packaging/package_native.py` and verify staging via `python3 -m unittest tests/python/test_native_integration.py`
- [x] 1.2 Align `scripts/install/install-bridge-startup.ps1` and `scripts/install/register-uri.ps1` so they work cleanly when `$INSTDIR` resides in `C:\Program Files\EqnTide` (spaces in path, non-writable `$INSTDIR` for standard users, per-user bridge state under `%LOCALAPPDATA%\EqnTide`); verify PowerShell syntax/tests pass via `python3 -m unittest discover -s tests/python -p "test_*.py"`

## 2. All-User 64-Bit NSIS Installer, Legacy Retirement, and `/RESTART`

- [x] 2.1 Update `scripts/packaging/installer.nsi` to 64-bit all-user installation (`RequestExecutionLevel admin`, `InstallDir "$PROGRAMFILES64\EqnTide"`, `InstallDirRegKey HKLM ...`, `SetRegView 64`, `SetShellVarContext all`), writing `HKLM\Software\Classes\eqntide`, `HKLM\...\Uninstall\EqnTide`, `HKLM\...\Run\EqnTideSession`, and All Users Start Menu / Desktop shortcuts; verify NSIS asset & script assertions in `tests/python/test_native_integration.py`
- [x] 2.2 Add automatic retirement of legacy per-user installations (`<= v1.10.0` at `$LOCALAPPDATA\Programs\EqnTide`, `HKCU\Software\Classes\eqntide`, `HKCU\...\Uninstall\EqnTide`, legacy per-user shortcuts and Startup VBS) in `scripts/packaging/installer.nsi` while preserving `%APPDATA%\eqntide\EqnTide\config\`, and add `Section "Uninstall"` cleanup for all-user `HKLM` / All Users shortcuts; verify updated assertions in `tests/python/test_native_integration.py`
- [x] 2.3 Implement de-elevated `LaunchDesktopAsUser` (via Explorer shell dispatch) and `/RESTART` option parsing via `FileFunc.nsh` (`GetParameters` / `GetOptions`) in `scripts/packaging/installer.nsi` so both Finish-page launch and silent `/S /RESTART` launch `eqntide-desktop.exe` non-elevated while `/S` alone stays headless; verify assertions in `tests/python/test_native_integration.py`

## 3. Documentation and Full Release Gate Checks

- [x] 3.1 Update `README.md` and `.agents/skills/eqntide-release/SKILL.md` to reflect the Windows all-user `Program Files` installation path, UAC prompt, and per-user session setup, and verify all checks pass (`python3 scripts/packaging/check_release.py`, `python3 -m unittest discover -s tests/python -p "test_*.py"`, `cargo fmt --all --check`, `cargo test --workspace --all-targets --locked`)
