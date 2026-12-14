# Spec Delta

## MODIFIED Requirements

### Requirement: Error report directory is shared across Desktop, Bridge, and CLI with override support
The exporter SHALL resolve its target directory from the persisted `error_report_dir` value in the active versioned settings file (`settings.<version>.json`, falling back read-only to the highest SemVer existing `settings.<ver>.json` or legacy `settings.json` when the current version's file does not yet exist), falling back to the per-user `<data_local_dir>/error-reports` directory when unset or invalid, and `eqntide-cli` SHALL support an optional `--error-report-dir <DIR>` flag overriding the persisted setting for that invocation.

#### Scenario: CLI and bridge honor the folder configured in Desktop settings
- **WHEN** the user configures a custom `error_report_dir` in Desktop settings and runs `eqntide-cli` or `eqntide-cli --server`
- **THEN** error bundles are written inside that configured directory

#### Scenario: CLI and bridge fall back to newest prior versioned settings before first Desktop launch
- **WHEN** version `<V>` is installed over an older version whose `settings.<older>.json` (or legacy `settings.json`) configures a valid `error_report_dir`, and `eqntide-cli` or `eqntide-cli --server` runs before Desktop creates `settings.<V>.json`
- **THEN** the exporter reads `error_report_dir` from the highest SemVer existing settings file without modifying or renaming files in the configuration directory

#### Scenario: CLI flag overrides persisted export directory
- **WHEN** the user invokes `eqntide-cli --error-report-dir /custom/dir input.docx` and an error occurs
- **THEN** the bundle is written under `/custom/dir` without modifying any persisted settings file
