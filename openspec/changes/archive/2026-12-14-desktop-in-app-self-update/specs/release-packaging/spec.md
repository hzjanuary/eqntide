# Spec Delta

## ADDED Requirements

### Requirement: Release publication emits and validates `SHA256SUMS.txt`
The release publication workflow and `scripts/packaging/check_release.py` SHALL generate, validate, and publish a `SHA256SUMS.txt` checksum manifest covering all four native release assets (`.tar.gz`, `.deb`, `.rpm`, and `-setup.exe`) in standard `<64-hex>  <filename>` format alongside every GitHub Release.

#### Scenario: Release workflow attaches verified `SHA256SUMS.txt` with all native assets
- **WHEN** `.github/workflows/release.yml` publishes a tagged release
- **THEN** `SHA256SUMS.txt` is generated with SHA-256 digests for the `.tar.gz`, `.deb`, `.rpm`, and `-setup.exe` assets, validated by `scripts/packaging/check_release.py --artifacts dist`, and uploaded as a release asset

#### Scenario: Missing or mismatched `SHA256SUMS.txt` fails release validation
- **WHEN** `scripts/packaging/check_release.py --artifacts dist` runs against artifacts whose `SHA256SUMS.txt` is missing, malformed, incomplete, or has a digest mismatch
- **THEN** validation fails with a non-zero exit code before GitHub Release publication
