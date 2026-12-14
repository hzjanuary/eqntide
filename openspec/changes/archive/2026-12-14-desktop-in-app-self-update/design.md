# Design

## Context

See `proposal.md` (Why) for motivation.

Currently:
- `apps/desktop/src/update.rs` queries `https://api.github.com/repos/vananh2801/eqntide/releases/latest` via `ureq` (`rustls`), validates SemVer and `https://github.com/vananh2801/eqntide/` URLs, and hands off a URL to the system browser from `apps/desktop/src/app/about_ui.rs`.
- `.github/workflows/release.yml` publishes `.tar.gz`, `.deb`, `.rpm`, and `-setup.exe` without a checksum manifest.
- `apps/desktop/src/instance.rs` holds an exclusive per-user `Instance` lock (`_lock: File`, `endpoint_path`, `socket_path`) that releases cleanly on `Drop`.
- `windows-all-user-installer` (prerequisite) provides all-user Windows installation in Program Files with silent `/S /RESTART` and de-elevated relaunch.
- `versioned-settings-migration` (already shipped in `v1.10.0`) automatically migrates settings when the new version first launches.

Workspace constraints: `#![forbid(unsafe_code)]`, narrow `pub`, 7-layer file order, `cargo-deny` policy compliance, atomic `tempfile` writes, and zero outbound network calls unless the user clicks **Check for updates**.

## Goals / Non-Goals

**Goals:**
- Generate and validate `SHA256SUMS.txt` in CI (`release.yml` + `scripts/packaging/check_release.py`) covering all four native release assets.
- Detect the active installation mode at runtime (`WindowsNsis`, `LinuxDeb`, `LinuxRpm`, `LinuxPortableTarGz`, or `ManualFallback` for dev/unknown installs).
- Provide streaming download with byte/percentage progress, cancellation, strict HTTPS + GitHub asset host allowlisting on redirects, atomic staging under `<data_local_dir>/updates/`, and SHA-256 verification prior to execution.
- Execute the matching installer cleanly (Windows NSIS `/S /RESTART /D=...`, Linux `pkexec` `.deb`/`.rpm`, or Linux `.tar.gz` portable atomic swap + add-in/bridge refresh), release `Instance` lock before spawning the restarted desktop process, and exit cleanly.
- Guard active Office sessions and unsaved drafts before restarting, handle UAC / Polkit cancellation without exiting, and purge `<data_local_dir>/updates/` on startup.

**Non-Goals:**
- Automatic background update checks at startup or periodic polling.
- Ed25519 / Authenticode signature key management (integrity uses `SHA256SUMS.txt` over HTTPS with strict host allowlisting).
- Running a `SYSTEM` Windows updater service (Windows uses elevated NSIS with a single UAC prompt, matching Linux `pkexec`).
- Updating pre-release (`beta`/`rc`) channels automatically (remains stable-only `/releases/latest`).

## Decisions

### 1. CI `SHA256SUMS.txt` Generation & Validation
- In `.github/workflows/release.yml` (inside the `publish` job, right after `download-artifact` and before `check_release.py --artifacts dist`):
  - Generate `dist/SHA256SUMS.txt` using standard GNU format (`<64-lowercase-hex>  <basename>\n`) sorted deterministically by filename for all four release assets (`*.tar.gz`, `*.deb`, `*.rpm`, `*-setup.exe`).
  - Attach `dist/SHA256SUMS.txt` to the GitHub Release via `softprops/action-gh-release`.
- In `scripts/packaging/check_release.py --artifacts dist`:
  - Verify `SHA256SUMS.txt` exists, has valid 64-hex-char entries matching every expected release asset basename, and recompute each asset's SHA-256 to confirm it matches before publishing.
- **Why**: Guarantees every release from this point forward ships a verified checksum manifest without any manual release steps or secret key management. Older releases lacking `SHA256SUMS.txt` safely fall back to **Open release**.

### 2. Modular Desktop Updater Architecture (`apps/desktop/src/update/`)
Split `apps/desktop/src/update.rs` into a focused module directory (`apps/desktop/src/update/`):
- `mod.rs`: Public `UpdateRelease`, `UpdateAsset`, `InstallMode`, `UpdateState`, `UpdateProgress`, `spawn_update_check`, `spawn_update_download_and_install`, and startup cache cleanup (`cleanup_updates_dir`).
- `check.rs`: GitHub `/releases/latest` fetch, SemVer comparison, asset + `SHA256SUMS.txt` selection based on detected `InstallMode`, and URL validation.
- `download.rs`: Streaming HTTPS downloader with cancellation (`Arc<AtomicBool>`), redirect host allowlist (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com` — HTTPS only, max 5 redirects, rejecting any HTTP downgrade or third-party host), streaming SHA-256 computation, and atomic `tempfile::NamedTempFile` persistence into `<data_local_dir>/updates/`.
- `install.rs`: Runtime `InstallMode` detection, Windows NSIS launcher, Linux `.deb`/`.rpm` `pkexec` runner, Linux portable `.tar.gz` safe extractor/replacer, and lock-free restart handoff.
- **Zero-or-minimal dependencies**:
  - SHA-256: Use pure Rust SHA-256 helper (~70 lines, zero new crates) or `sha2` (pure Rust, MIT/Apache-2.0, `cargo-deny`-clean). Pure Rust SHA-256 or `sha2` both preserve `#![forbid(unsafe_code)]`; `sha2` (standard RustCrypto) is compact and already widely audited, while pure Rust avoids adding any manifest dependency—prefer `sha2` only if it passes `cargo deny` cleanly, otherwise zero-dep pure Rust FIPS 180-4 SHA-256 verified against NIST test vectors!
  - Linux `.tar.gz` extraction: `flate2` is already in `Cargo.lock` (from `zip`), and `tar` crate (MIT/Apache-2.0) or pure-Rust USTAR/PAX reader — prefer adding `tar` + `flate2` under `[target.'cfg(target_os = "linux")'.dependencies]` (verified via `cargo-deny`) so extraction has zero external shell-quoting risks and enforces strict path safety in Rust.

### 3. Runtime Installation Mode Detection (`detect_install_mode`)
Evaluate `std::env::current_exe()` (canonicalized) once when evaluating an available update:
- **Dev build guard (all OSes)**: If the executable path contains a Cargo `target/debug` or `target/release` directory alongside a repo `Cargo.toml` ancestor -> `InstallMode::ManualFallback`.
- **Windows**:
  - Verify `current_exe()` parent directory exists and contains `eqntide-desktop.exe` (and not a dev `target/` folder) -> `InstallMode::WindowsNsis { install_dir }`.
  - Asset match: `*-windows-x64-setup.exe`.
- **Linux**:
  1. If `pkexec` is available on `PATH`:
     - Run `dpkg -S <exe_path>` (if `dpkg` exists): if stdout matches `^eqntide:` -> `InstallMode::LinuxDeb { exe_path }`. Asset match: `*-linux-x64.deb`.
     - Else run `rpm -qf --qf %{NAME} <exe_path>` (if `rpm` exists): if stdout == `eqntide` -> `InstallMode::LinuxRpm { exe_path }`. Asset match: `*-linux-x64.rpm`.
  2. Else check portable layout: if parent directory is writable by the current user AND contains sibling `eqntide-cli` AND `scripts/install-addin.sh` -> `InstallMode::LinuxPortableTarGz { install_dir }`. Asset match: `*-linux-x64.tar.gz`.
  3. Otherwise -> `InstallMode::ManualFallback`.
- **Asset + Checksum requirement**: `Update & Restart` is offered ONLY when `InstallMode != ManualFallback`, the matching platform asset exists with a trusted `https://github.com/vananh2801/eqntide/` URL, AND a trusted `SHA256SUMS.txt` asset URL is present on the release. Otherwise the UI shows the existing **Open release** button.

### 4. Platform Install & Restart Mechanics
- **Windows (`WindowsNsis`)**:
  - After download + SHA-256 match, trigger elevation via Windows `ShellExecuteW` (`"runas"`) — or PowerShell `Start-Process -Verb RunAs -FilePath <setup.exe> -ArgumentList ...` (avoiding `unsafe` Win32 FFI to preserve `#![forbid(unsafe_code)]`!).
  - Exact NSIS argument order: `/S /RESTART /D=<install_dir>` (`/D=` MUST be last and unquoted per NSIS specification!).
  - Wait for the elevation handoff result:
    - If user clicks **No** on UAC (elevation cancelled), `Start-Process -Verb RunAs` exits with a recognizable cancellation error -> keep app open, return to `UpdateState::Available` with an inline notice ("Update cancelled.") and remove or keep cached installer safely.
    - Once the elevated setup process has launched (`Start-Process -Verb RunAs` without `-Wait` succeeds): drop `self._instance` (releasing single-instance lock + IPC socket) and request clean application exit (`ViewportCommand::Close` / `allow_close = true`) so NSIS replaces files and relaunches `eqntide-desktop.exe` non-elevated!
- **Linux `.deb` (`LinuxDeb`)**:
  - Transition UI to `UpdateState::Installing`.
  - Background worker runs `pkexec apt-get install -y <deb_path>` (if `apt-get` is present) or `pkexec dpkg -i <deb_path>`.
  - Exit codes `126` or `127` (Polkit dismissed/cancelled) -> return to `UpdateState::Available` with inline "Update cancelled." notice without closing the app.
  - Non-zero other exit -> `UpdateState::Error` with stderr summary and **Retry** / **Open Releases**.
  - Exit `0` -> emit `Event::UpdateReadyToRestart(exe_path)` -> main thread drops `self._instance`, spawns detached `Command::new(exe_path)`, and exits cleanly!
- **Linux `.rpm` (`LinuxRpm`)**:
  - Same as `.deb`, invoking `pkexec rpm -U --replacepkgs <rpm_path>`.
  - Exit `126`/`127` -> cancelled cleanly; Exit `0` -> drop `self._instance` -> spawn detached `exe_path` -> exit cleanly!
- **Linux Portable `.tar.gz` (`LinuxPortableTarGz`)**:
  - Extract archive into a temporary sibling staging directory inside `<install_dir>` (validating every tar entry: reject `..`, root/absolute paths, symlinks/hardlinks pointing outside the single top-level `eqntide-<ver>-linux-x64/` directory).
  - Verify extracted payload contains `eqntide-desktop` and `eqntide-cli` with executable permissions.
  - Atomically swap binaries and payload directories (`fonts`, `icons`, `scripts`, `wps-addin`, `wps-slides-addin`, `word-template`, `powerpoint-template`) inside `<install_dir>` (Linux allows renaming over a running executable).
  - Best-effort refresh WPS add-ins (`scripts/install-addin.sh`) and user bridge service (`scripts/install-bridge-service.sh --ensure` when `eqntide.service` exists).
  - Emit `Event::UpdateReadyToRestart(<install_dir>/eqntide-desktop)` -> drop `self._instance`, spawn updated binary, and exit cleanly!

### 5. UI States, Session/Draft Guard, & Cache Cleanup
- Extend `UpdateState` in `apps/desktop/src/update/`:
  - `Idle` | `Checking` | `UpToDate` | `Available(UpdateRelease)` | `ConfirmRestart(UpdateRelease)` (when `draft_dirty || session.is_some()`) | `Downloading { release, downloaded, total }` | `Verifying(UpdateRelease)` | `Installing(UpdateRelease)` | `Error(String)`.
- On **Update & Restart** click:
  - If `self.session.is_some()` or `self.draft_dirty`, show an inline confirmation warning in the About updates card ("You have an active Office session or unsaved equation. Save or close it before updating, or click **Proceed anyway**.") instead of silently discarding work.
  - On Windows, include a concise hint beside the action noting that closing Word, PowerPoint, or WPS ensures Office add-ins update cleanly.
- Startup cache cleanup: On desktop startup (non-blocking background thread or fast best-effort pass), remove files inside `<data_local_dir>/updates/` older than the current process launch so previously downloaded installers/archives do not accumulate.

## Risks / Trade-offs

- **[Risk] Preserving `#![forbid(unsafe_code)]` when triggering Windows UAC elevation**: Direct Win32 `ShellExecuteW` requires `unsafe`. -> **Mitigation**: Invoke PowerShell `Start-Process -FilePath <setup.exe> -ArgumentList ... -Verb RunAs` via safe `std::process::Command` with `CREATE_NO_WINDOW` (safe `CommandExt::creation_flags` on Windows) and pass paths safely without shell interpolation, keeping `#![forbid(unsafe_code)]` intact.
- **[Risk] GitHub release asset redirects**: `https://github.com/.../releases/download/...` responds with HTTP 302 to `objects.githubusercontent.com` or `release-assets.githubusercontent.com`. -> **Mitigation**: Configure `ureq` with manual redirect handling (`max_redirects(0)` loop up to 5 hops), validating every `Location` header is `https://` and its host is on the explicit allowlist (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`) before following.
- **[Risk] Windows NSIS `/D=` quoting gotcha**: NSIS ignores `/D=` if wrapped in quotes or not last. -> **Mitigation**: Format `/S /RESTART /D=<raw_path>` as the exact final argument and unit-test argument construction including paths containing spaces (`C:\Program Files\EqnTide`).
- **[Risk] Portable `.tar.gz` partial swap failure**: Swapping multiple subdirectories on Linux could leave mixed versions if an I/O error occurs mid-way. -> **Mitigation**: Extract and validate the complete archive in a staging directory first, verify required binaries exist, and swap binaries/directories sequentially with rollback on failure before spawning the new executable.

## Migration Plan

1. Add `SHA256SUMS.txt` generation to `.github/workflows/release.yml` and strict verification to `scripts/packaging/check_release.py` (with unit tests in `tests/python/`).
2. Refactor `apps/desktop/src/update.rs` into `apps/desktop/src/update/` submodules with SHA-256 verification, allowlisted redirect streaming downloader + cancel, and runtime `InstallMode` detection.
3. Implement platform installers (`WindowsNsis`, `LinuxDeb`, `LinuxRpm`, `LinuxPortableTarGz`), lock-dropping restart handoff, and startup `updates/` cleanup.
4. Wire About UI states (`Update & Restart`, progress bar, Cancel, active session/draft guard, fallback) and add comprehensive unit/integration tests using local mock HTTP servers and `tempfile::tempdir()`.

## Open Questions

None — all architectural, security, and UX decisions are confirmed.
