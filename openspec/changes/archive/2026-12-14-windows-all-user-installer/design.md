# Design

## Context

See `proposal.md` (Why) for motivation.

Currently on Windows:
- `scripts/packaging/installer.nsi` uses `RequestExecutionLevel user`, `InstallDir "$LOCALAPPDATA\Programs\EqnTide"`, `HKCU` registry keys (`Software\Classes\eqntide`, `Software\Microsoft\Windows\CurrentVersion\Uninstall\EqnTide`), and per-user Start Menu / Desktop shortcuts.
- `scripts/install/install-addin.ps1` and `scripts/install/install-bridge-startup.ps1` operate on `$env:APPDATA` / `HKCU` for the invoking user.
- On Linux (`.deb` / `.rpm`), `scripts/packaging/package_native.py` already installs binaries machine-wide (`/usr/bin`, `/usr/lib/eqntide`) while installing `/etc/xdg/autostart/eqntide-addins.desktop` so each user's login session runs `install-session-addins.py` under that user's own account.

Moving Windows to the same machine-wide binaries + per-user session architecture aligns both platforms and establishes the `/RESTART` handoff required by `desktop-in-app-self-update`.

## Goals / Non-Goals

**Goals:**
- Install EqnTide binaries, fonts, icons, templates, and scripts machine-wide in 64-bit Program Files (`$PROGRAMFILES64\EqnTide`) with `RequestExecutionLevel admin`, `SetRegView 64`, and `SetShellVarContext all`.
- Register `eqntide://` URI protocol, Add/Remove Programs uninstall metadata, Start Menu shortcuts, and Desktop shortcut machine-wide (`HKLM` / All Users).
- Ensure every Windows user account automatically gets per-user Word/PowerPoint/WPS add-ins and per-user bridge startup under their own `%APPDATA%` on login via `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` -> `scripts\install-session-addins.ps1` (without ever registering a machine-wide bridge service).
- Cleanly retire legacy per-user installations (`<= v1.10.0` in `%LOCALAPPDATA%\Programs\EqnTide`, `HKCU\Software\Classes\eqntide`, `HKCU\...\Uninstall\EqnTide`, per-user shortcuts and Startup bridge VBS) during upgrade while preserving user settings in `%APPDATA%\eqntide\EqnTide\config\`.
- Support silent `/RESTART` in NSIS and de-elevate `eqntide-desktop.exe` whenever launched from the elevated installer (Finish page or `/RESTART`) so the desktop app never inherits Administrator privileges.

**Non-Goals:**
- Implementing a machine-wide Windows Service for the HTTP bridge (bridge remains strictly per-user on `127.0.0.1:17890`).
- Providing a dual-mode ("All users" vs "Just me") NSIS wizard page (`MultiUser.nsh`); Windows uses a single clean all-user installer matching Linux `.deb`/`.rpm`.
- Implementing the in-app download/verify UI (handled in `desktop-in-app-self-update`).

## Decisions

### 1. 64-bit All-User NSIS Configuration (`HKLM` + `$PROGRAMFILES64`)
Configure `scripts/packaging/installer.nsi` with:
- `RequestExecutionLevel admin`
- `InstallDir "$PROGRAMFILES64\EqnTide"` (and `InstallDirRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\EqnTide" "InstallLocation"` so upgrades remember custom install paths)
- `SetRegView 64` and `SetShellVarContext all` in both `.onInit` / `un.onInit` and installer/uninstaller sections so shortcuts (`$SMPROGRAMS\EqnTide`, `$DESKTOP\EqnTide.lnk`) and registry writes (`HKLM\Software\Classes\eqntide`, `HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\EqnTide`) target native 64-bit All Users locations.
- **Why**: Prevents WOW6432Node registry redirection and guarantees upgrades land in the existing install directory even when the user chose a custom folder.

### 2. Per-User Login Hook (`HKLM\...\Run` -> `install-session-addins.ps1`)
Mirror Linux's `/etc/xdg/autostart/eqntide-addins.desktop` -> `install-session-addins.py` pattern on Windows:
- Stage `scripts/install/install-session-addins.ps1` (and a tiny hidden VBS/launcher wrapper `scripts/launch-session-setup.vbs` so no PowerShell console flashes on user login) into `$INSTDIR\scripts\`.
- Register `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` value `"EqnTideSession"` -> `wscript.exe "$INSTDIR\scripts\launch-session-setup.vbs"`.
- On each user login, `install-session-addins.ps1`:
  1. Checks a lightweight per-user marker file (`%LOCALAPPDATA%\EqnTide\session-setup-stamp.txt` recording `<version>|<install_dir>`).
  2. When the marker is missing or differs from the installed version/path (or when run explicitly), invokes `install-addin.ps1` (best-effort, non-fatal if Office is currently open) so Word, PowerPoint, and WPS add-ins in `%APPDATA%` stay synchronized with `$INSTDIR`.
  3. Ensures the per-user bridge supervisor (`install-bridge-startup.ps1 -Launch` / health check) is running for that user without writing duplicate per-user Startup `.vbs` files.
- During installation itself, NSIS still triggers immediate setup for the active interactive user session (de-elevated when possible, or for the current profile if running under the same user's UAC elevation) so the user who just installed can immediately use Word/PowerPoint/WPS without logging out.
- **Why**: Solves the Over-the-Shoulder UAC problem (when an Admin enters credentials for a standard user, `$APPDATA` inside the elevated installer belongs to the Admin, whereas `HKLM\...\Run` runs under each user's real account on login) and keeps add-ins updated across every account on the machine.

### 3. De-elevated Relaunch & Silent `/RESTART` Flag
- Use `FileFunc.nsh` (`${GetParameters}` and `${GetOptions}`, already included in `installer.nsi`) to detect `/RESTART` on the installer command line.
- Launch `eqntide-desktop.exe` non-elevated using Windows Explorer shell dispatch (`ExecShell` / `explorer.exe "$INSTDIR\eqntide-desktop.exe"` via a dedicated NSIS helper function `LaunchDesktopAsUser`, used by both `MUI_FINISHPAGE_RUN_FUNCTION` and the `/RESTART` post-install check).
- Why `explorer.exe` / Shell dispatch instead of direct `Exec`: On Windows, a child spawned directly by an elevated NSIS process inherits the Administrator token, breaking drag-and-drop from normal apps (UIPI) and Office COM/URI integration. Dispatching through the non-elevated desktop shell (`explorer.exe`) runs `eqntide-desktop.exe` at normal medium integrity.
- Behavior of `/RESTART`:
  - Only launches `eqntide-desktop.exe` when `/RESTART` is explicitly passed (so unattended IT silent installs running `/S` alone do not pop open a GUI window).
  - Runs at the very end of `SEC01` after all binaries, fonts, templates, and scripts are in place.

### 4. Automatic Retirement of Legacy Per-User Installations (`<= v1.10.0`)
During installation (before registering the new all-user paths), detect any legacy per-user installation under `$LOCALAPPDATA\Programs\EqnTide` or `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\EqnTide`:
1. Stop any running `eqntide-desktop.exe` and `eqntide-cli.exe` owned by the legacy per-user directory (`install-bridge-startup.ps1 -BaseDir "$LEGACY_DIR" -Stop -IncludeDesktop`).
2. Remove legacy per-user Startup VBS (`$APPDATA\Microsoft\Windows\Start Menu\Programs\Startup\EqnTide Bridge.vbs`).
3. Remove legacy `HKCU\Software\Classes\eqntide` (critical because Windows `HKCR` prioritizes `HKCU` over `HKLM`—leaving it behind would cause `eqntide://` links to keep invoking the old binary!).
4. Remove legacy `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\EqnTide` and legacy per-user shortcuts (`SetShellVarContext current` -> `$SMPROGRAMS\EqnTide`, `$DESKTOP\EqnTide.lnk`, then restore `SetShellVarContext all`).
5. Remove the legacy binary directory (`$LOCALAPPDATA\Programs\EqnTide`) while NEVER touching `%APPDATA%\eqntide\EqnTide\config\` so `settings.<version>.json` and managed backgrounds survive intact.

### 5. Uninstaller Behavior (`Section "Uninstall"`)
- Uses `SetRegView 64` and `SetShellVarContext all`.
- Stops running bridge/desktop processes for `$INSTDIR`, removes `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` (`EqnTideSession`), removes `HKLM\Software\Classes\eqntide`, removes `HKLM\...\Uninstall\EqnTide`, removes All Users Start Menu & Desktop shortcuts, runs `install-addin.ps1 -Uninstall` + fallback cleanup for the current user's add-ins, and deletes `$INSTDIR`.
- Preserves unrelated third-party Office/WPS add-ins and follows the same retry prompt pattern if Word/PowerPoint/WPS holds a file lock.

## Risks / Trade-offs

- **[Risk] Upgrading from `<= v1.10.0` via Over-the-Shoulder UAC (standard user elevates with a different Admin account)**: Inside the elevated NSIS process, `$LOCALAPPDATA` / `HKCU` refer to the Admin account rather than the standard user's account. -> **Mitigation**: `install-session-addins.ps1` (running on standard user login via `HKLM\...\Run`) also cleans up stale per-user `HKCU\Software\Classes\eqntide` and legacy per-user Startup VBS for that user when `$INSTDIR` is in Program Files, ensuring URI links and bridge startup switch over cleanly!
- **[Risk] `explorer.exe "<path>"` quoting with spaces in `C:\Program Files\EqnTide\eqntide-desktop.exe`**: Passing an improperly quoted path to `explorer.exe` can open a folder window instead of launching the exe. -> **Mitigation**: Use NSIS `Exec '"$WINDIR\explorer.exe" "$INSTDIR\eqntide-desktop.exe"'` (or PowerShell/COM `IShellDispatch2.ShellExecute` via `Shell.Application` if preferred, verified on Windows CI / manual smoke test).
- **[Risk] Existing Python integration tests assert legacy per-user NSIS lines**: `tests/python/test_native_integration.py` inspects `scripts/packaging/installer.nsi`. -> **Mitigation**: Update `test_native_integration.py` to assert all-user `RequestExecutionLevel admin`, `$PROGRAMFILES64\EqnTide`, `SetRegView 64`, `SetShellVarContext all`, `HKLM` keys, `/RESTART`, legacy cleanup, and `install-session-addins.ps1` staging.

## Migration Plan

1. Add `scripts/install/install-session-addins.ps1` and `scripts/install/launch-session-setup.vbs`, and stage them in `scripts/packaging/package_native.py`.
2. Update `scripts/install/install-bridge-startup.ps1` and `scripts/install/register-uri.ps1` to support all-user paths cleanly.
3. Refactor `scripts/packaging/installer.nsi` for 64-bit all-user install, legacy per-user retirement, `HKLM\...\Run` hook, de-elevated relaunch, and `/RESTART`.
4. Update `tests/python/test_native_integration.py`, `README.md`, and `.agents/skills/eqntide-release/SKILL.md`, and verify PowerShell syntax + Python test suite + NSIS compilation.

## Open Questions

None — all design choices are confirmed.
