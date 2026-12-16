# Spec Delta

## ADDED Requirements

### Requirement: Native Apple Silicon package
The build pipeline SHALL run native ARM64 workspace checks and deliver one full macOS installer named `eqntide-<release-version>-macos-arm64.pkg` with ad-hoc signed application code, an unsigned package and no notarization or paid credentials.

#### Scenario: Native candidate installation
- **WHEN** native checks pass and the package is installed on a supported Apple Silicon Mac
- **THEN** the default installation provides EqnTide.app, a CLI on PATH, bridge login setup and both WPS add-in resources without component selection
- **AND** both executables report the expected release version and contain only arm64 code

#### Scenario: Pre-release asset
- **WHEN** a matching v1.2.3-beta.1 tag is packaged
- **THEN** the asset is named eqntide-1.2.3-beta.1-macos-arm64.pkg

#### Scenario: Experimental package on stable and pre-release tags
- **WHEN** GitHub publishes an experimental Apple Silicon installer
- **THEN** only the macOS asset displays its filename followed by ` (Experimental)`
- **AND** the download name and checksum entry retain the original filename
- **AND** the workflow does not add a recurring macOS notice to the release notes

#### Scenario: Unsupported architecture
- **WHEN** an Intel or Universal macOS build is requested or staged binaries contain an unexpected slice
- **THEN** packaging fails before producing a distributable
- **AND** the ARM64 installer refuses installation on Intel Macs

#### Scenario: Existing installation
- **WHEN** a user installs a newer package over an older release
- **THEN** the app and CLI resolve to the new version without duplicate login entries or loss of preferences

## MODIFIED Requirements

### Requirement: Release publication emits and validates `SHA256SUMS.txt`
The release publication workflow and `scripts/packaging/check_release.py` SHALL generate, validate, and publish a `SHA256SUMS.txt` checksum manifest covering all five native release assets (`.tar.gz`, `.deb`, `.rpm`, `-setup.exe`, and `-macos-arm64.pkg`) in standard `<64-hex>  <filename>` format alongside every GitHub Release.

#### Scenario: Release workflow attaches verified `SHA256SUMS.txt` with all native assets
- **WHEN** `.github/workflows/release.yml` publishes a tagged release
- **THEN** `SHA256SUMS.txt` is generated with SHA-256 digests for the `.tar.gz`, `.deb`, `.rpm`, `-setup.exe`, and `-macos-arm64.pkg` assets, validated by `scripts/packaging/check_release.py --artifacts dist`, and uploaded as a release asset

#### Scenario: Missing or mismatched `SHA256SUMS.txt` fails release validation
- **WHEN** `scripts/packaging/check_release.py --artifacts dist` runs against artifacts whose `SHA256SUMS.txt` is missing, malformed, incomplete, or has a digest mismatch
- **THEN** validation fails with a non-zero exit code before GitHub Release publication

#### Scenario: Missing macOS package
- **WHEN** the four Windows and Linux assets are present but the ARM64 package is absent
- **THEN** publication fails even if the manifest matches the available files
