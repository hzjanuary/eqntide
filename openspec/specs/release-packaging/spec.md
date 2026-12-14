# release-packaging Specification

## Purpose

Defines unified release asset naming, tag-aware pre-release filename versioning, Windows installer-only output, and Linux package identity and upgrade continuity for EqnTide native distributions.

## Requirements

### Requirement: Unified release artifact naming convention
The packaging pipeline SHALL emit release artifacts using lowercase `eqntide-<release-version>-<os>-<arch>` naming with `x64` as the architecture label for 64-bit x86 builds, and SHALL NOT emit legacy `native-preview` prefixes, Rust target triples, or `README-WINDOWS.txt`.

#### Scenario: Windows release asset uses unified installer filename
- **WHEN** packaging runs for a 64-bit Windows build at release version `1.0.1`
- **THEN** the emitted Windows installer is named `eqntide-1.0.1-windows-x64-setup.exe` and no Windows `.zip` portable archive or `README-WINDOWS.txt` is produced

#### Scenario: Linux release assets use unified x64 filenames
- **WHEN** packaging runs for a 64-bit Linux build (`--format all`) at release version `1.0.1`
- **THEN** the emitted artifacts are named `eqntide-1.0.1-linux-x64.tar.gz`, `eqntide-1.0.1-linux-x64.deb`, and `eqntide-1.0.1-linux-x64.rpm`

### Requirement: Tag-aware pre-release version in artifact filenames
When building or packaging from a release tag whose `X.Y.Z` base matches the workspace crate manifests and includes a valid pre-release suffix (such as `v1.0.1-beta.1`), the packaging pipeline SHALL embed the full `X.Y.Z-<suffix>` string in output filenames and the Windows installer display version while keeping `Cargo.toml` manifests at clean `X.Y.Z`.

#### Scenario: Pre-release tag populates asset filenames
- **WHEN** packaging runs with matching release tag `v1.0.1-beta.1` and crate version `1.0.1`
- **THEN** the emitted filenames use `1.0.1-beta.1` (for example `eqntide-1.0.1-beta.1-windows-x64-setup.exe` and `eqntide-1.0.1-beta.1-linux-x64.deb`)

#### Scenario: Untyped or mismatched tag falls back to crate version
- **WHEN** packaging runs without a tag or with a tag whose `X.Y.Z` base does not match the crate manifests
- **THEN** the emitted filenames use the clean crate `X.Y.Z` version

#### Scenario: Linux DEB and RPM internal metadata remain valid for pre-release builds
- **WHEN** `.deb` and `.rpm` packages are built for a pre-release tag such as `v1.0.1-beta.1`
- **THEN** internal DEB `Version` (`1.0.1~beta.1`) and RPM `Version`/`Release` (`1.0.1` / `0.beta.1`) stay valid for `dpkg-deb` and `rpmbuild` and sort strictly lower than the subsequent `1.0.1` stable package

### Requirement: Windows installer-only distribution
Windows distribution packaging SHALL stage the files required by the NSIS installer without creating a portable `.zip` archive or standalone `README-WINDOWS.txt` release asset.

#### Scenario: Windows packaging skips portable archive and readme
- **WHEN** the packaging script runs for a Windows target and NSIS builds the installer
- **THEN** only `eqntide-<release-version>-windows-x64-setup.exe` is produced as a distributable Windows release asset

### Requirement: Linux package identity and upgrade continuity
Linux `.deb` and `.rpm` packages and desktop entries SHALL use the `eqntide` package name and `EqnTide` desktop entry name, and SHALL declare upgrade/replacement relationships for prior `eqntide-native-preview` and `eqn-tide` packages.

#### Scenario: Upgrading from eqntide-native-preview replaces the legacy package cleanly
- **WHEN** a user installs `eqntide-<version>-linux-x64.deb` or `eqntide-<version>-linux-x64.rpm` on a system with `eqntide-native-preview` installed
- **THEN** the package metadata (`Conflicts`/`Replaces`/`Provides` in DEB; `Provides`/`Obsoletes` in RPM) replaces `eqntide-native-preview` cleanly without file ownership conflicts

### Requirement: Packaging resolves the version from a workspace-only root
Native packaging and release validation SHALL resolve the clean `X.Y.Z` base version from `[workspace.package].version` in the repository root manifest when that manifest has no `[package]` table. Member inheritance SHALL not change the existing tag-derived release label or artifact naming behavior.

#### Scenario: The virtual workspace supplies a valid base version
- **WHEN** the root manifest declares `[workspace.package].version = "1.6.1"` without a `[package]` table and all workspace members inherit that version
- **THEN** release validation succeeds and packaging uses `1.6.1` as its base version

#### Scenario: An inherited base version supports a matching prerelease tag
- **WHEN** the inherited base version is `1.6.1` and the selected release tag is `v1.6.1-beta.1`
- **THEN** artifact names and the installer display version use `1.6.1-beta.1`, DEB metadata uses `1.6.1~beta.1`, and RPM metadata uses version `1.6.1` with release `0.beta.1`
- **AND** all compiled package versions remain the clean inherited base version

#### Scenario: The workspace base version is missing or invalid
- **WHEN** the root workspace version is missing or includes a prerelease suffix, build metadata, or another non-`X.Y.Z` value
- **THEN** packaging and release validation fail with an actionable error before staging output

### Requirement: Release validation checks version inheritance across every workspace member
Release validation SHALL require every workspace member, including both applications and all three libraries, to inherit the workspace version. Missing members, unreadable manifests, explicit member version overrides, and inconsistent resolved versions SHALL fail validation before package staging.

#### Scenario: Every product package is checked despite the CLI default member
- **WHEN** release validation runs with CLI selected as the default workspace member
- **THEN** it still validates `eqntide`, `eqntide-editor`, `eqntide-bridge`, `eqntide-cli`, and `eqntide-desktop`

#### Scenario: A member opts out of inheritance
- **WHEN** any workspace member declares an explicit package version instead of inheriting the workspace version, even if its value currently matches
- **THEN** release validation fails and identifies that member's manifest and the required inheritance declaration

#### Scenario: A new member or a broken member declaration cannot bypass validation
- **WHEN** a workspace member is added or a declared member manifest is missing, unreadable, or has an unresolved version
- **THEN** the validator includes the added member or fails on the invalid declaration rather than silently checking only a hardcoded subset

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

### Requirement: Release publication emits and validates `SHA256SUMS.txt`
The release publication workflow and `scripts/packaging/check_release.py` SHALL generate, validate, and publish a `SHA256SUMS.txt` checksum manifest covering all four native release assets (`.tar.gz`, `.deb`, `.rpm`, and `-setup.exe`) in standard `<64-hex>  <filename>` format alongside every GitHub Release.

#### Scenario: Release workflow attaches verified `SHA256SUMS.txt` with all native assets
- **WHEN** `.github/workflows/release.yml` publishes a tagged release
- **THEN** `SHA256SUMS.txt` is generated with SHA-256 digests for the `.tar.gz`, `.deb`, `.rpm`, and `-setup.exe` assets, validated by `scripts/packaging/check_release.py --artifacts dist`, and uploaded as a release asset

#### Scenario: Missing or mismatched `SHA256SUMS.txt` fails release validation
- **WHEN** `scripts/packaging/check_release.py --artifacts dist` runs against artifacts whose `SHA256SUMS.txt` is missing, malformed, incomplete, or has a digest mismatch
- **THEN** validation fails with a non-zero exit code before GitHub Release publication
