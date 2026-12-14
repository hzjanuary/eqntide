# Proposal

## Why

The desktop **About** tab currently checks GitHub Releases for newer stable versions but still forces users to open a browser, download the package manually, and run the installer by hand. Adding an in-app **Update & Restart** flow with SHA-256 integrity verification and automatic installation across Windows and Linux removes manual download friction while keeping updates strictly user-initiated and safe across all distribution formats.

## What Changes

- Publish a CI-generated `SHA256SUMS.txt` checksum manifest alongside every release's `.exe`, `.deb`, `.rpm`, and `.tar.gz` assets in `.github/workflows/release.yml`, and validate its presence and format in `scripts/packaging/check_release.py`.
- Extend the on-demand **About -> Check for updates** flow so when a newer stable release is available and eligible for in-app updating, the user can click **Update & Restart** (keeping zero automatic network checks at startup).
- Stream the matching platform installer/archive and `SHA256SUMS.txt` in a background worker with inline download progress and a **Cancel** action, enforcing HTTPS and a strict GitHub asset redirect host allowlist (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`), saving atomically under `<data_local_dir>/updates/`, and verifying the SHA-256 digest before execution.
- Support cross-platform installation and automatic restart based on runtime installation-mode detection:
  - **Windows (all-user NSIS):** invoke `eqntide-<ver>-windows-x64-setup.exe /S /RESTART /D=<current_install_dir>` (triggering a single UAC prompt; cancelling UAC keeps the app running in `Available`), releasing the single-instance lock and exiting cleanly once elevation succeeds.
  - **Linux `.deb`:** detect via `dpkg -S`, install via `pkexec apt-get install -y` (fallback `pkexec dpkg -i`), release the single-instance lock, spawn `/usr/bin/eqntide-desktop`, and exit.
  - **Linux `.rpm`:** detect via `rpm -qf`, install via `pkexec rpm -U --replacepkgs`, release the single-instance lock, spawn `/usr/bin/eqntide-desktop`, and exit.
  - **Linux `.tar.gz` portable:** detect writable user-owned bundle, extract to a sibling staging directory with strict Tar-Slip/symlink validation, atomically swap files, refresh WPS add-ins/bridge service, release the single-instance lock, spawn the updated binary, and exit.
  - **Dev builds / unknown installs / missing `SHA256SUMS.txt` or `pkexec`:** fall back cleanly to the existing **Open release** browser button.
- Guard against data loss by warning/requiring confirmation when an Office session is active or an unsaved equation draft exists, and clean up stale files in `<data_local_dir>/updates/` on startup.

## Capabilities

### New Capabilities

### Modified Capabilities

- `desktop-update-check`: Extend the on-demand About update flow with in-app streaming download, cancellation, SHA-256 integrity verification, cross-platform installation and restart (Windows NSIS, Linux `.deb`/`.rpm`/`.tar.gz`), active-session/unsaved-draft guards, update cache cleanup, and safe browser fallback.
- `release-packaging`: Emit and validate `SHA256SUMS.txt` alongside the four native release assets during release publication.

## Impact

- `.github/workflows/release.yml` and `scripts/packaging/check_release.py`: `SHA256SUMS.txt` generation, validation, and release attachment.
- `apps/desktop/src/update/` (split cleanly into submodules for check, download/verify, platform install/restart) and `apps/desktop/src/app/` (`about_ui.rs`, `events.rs`, `mod.rs` single-instance lock release & startup cache cleanup).
- `apps/desktop/Cargo.toml`: Evaluates minimal, `cargo-deny`-clean crates only if needed (e.g., `sha2`, `tar`/`flate2` on Linux, or zero-dep pure Rust SHA-256 / standard tools — finalized in `design.md`).
- Builds on `windows-all-user-installer` for Windows NSIS `/RESTART` and all-user Program Files updates.
